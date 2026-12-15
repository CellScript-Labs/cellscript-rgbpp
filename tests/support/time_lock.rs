use super::*;
use ckb_testtool::ckb_types::core::ScriptHashType;

fn word(v: usize) -> Vec<u8> {
    u32::try_from(v).unwrap().to_le_bytes().to_vec()
}

fn table(fields: &[Vec<u8>]) -> Vec<u8> {
    let mut pos = 4 * (fields.len() + 1);
    let mut offsets = vec![];
    for field in fields {
        offsets.extend(word(pos));
        pos += field.len();
    }
    [word(pos), offsets, fields.concat()].concat()
}

fn bytes(v: &[u8]) -> Vec<u8> {
    [word(v.len()), v.to_vec()].concat()
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
enum Change {
    Plain,
    Shifted,
    TwoInputs,
    TypePresent,
    OtherLock,
    ChangedData,
    LowerCapacity,
    ChangedType,
    SecondWrong,
    MissingClient,
    NoConfig,
    WrongTxid,
    MissingUnlock,
    NoDelegate,
    BadTable,
    BadEmbedded,
    MissingOutput,
}

fn run(elf: &[u8], delegate: Option<&[u8]>, vector: &Value, case: Change, accept: bool) -> Value {
    use Change::*;
    let read = |key: &str| hex::decode(vector[key].as_str().unwrap().trim_start_matches("0x")).unwrap();
    let mut ctx = Context::new_with_deterministic_rng();
    let aux = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let code = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let owner = ctx.build_script(&aux, vec![0x81; 20].into()).unwrap();
    let other = ctx.build_script(&aux, vec![0x82; 20].into()).unwrap();
    let ty = ctx.build_script(&aux, Bytes::from_static(b"token")).unwrap();
    let client_type = ctx.build_script(&aux, Bytes::from_static(b"client")).unwrap();
    let config = code.clone().as_builder().index(1u32).build();
    let client = packed::OutPoint::new_builder().tx_hash([0x43u8; 32].pack()).build();
    let cell = |lock: packed::Script, script: Option<packed::Script>, amount: u64| {
        packed::CellOutput::new_builder().lock(lock).type_(script.pack()).capacity(amount).build()
    };
    let cap = 300_000_000_000u64;
    ctx.create_cell_with_out_point(config.clone(), cell(other.clone(), None, cap), client_type.calc_script_hash().as_bytes());
    ctx.create_cell_with_out_point(client.clone(), cell(other.clone(), Some(client_type), cap), Bytes::from(read("client")));
    let mut txid = read("txid");
    if case == WrongTxid {
        txid[0] ^= 1;
    }
    let mut args = table(&[owner.as_slice().to_vec(), word(vector["confirmations"].as_u64().unwrap() as usize), txid]);
    if case == BadTable {
        args[4] ^= 1;
    }
    if case == BadEmbedded {
        args[16 + 4] ^= 1;
    }
    let lock = ctx.build_script_with_hash_type(&code, ScriptHashType::Data2, Bytes::from(args)).unwrap();
    let proof = table(&[bytes(&read("proof"))]);
    let witness = packed::WitnessArgs::new_builder().lock((case != MissingUnlock).then(|| Bytes::from(proof)).pack()).build();
    let mut deps = vec![code];
    if case != NoConfig {
        deps.push(config);
    }
    if case != MissingClient {
        deps.push(client);
    }
    deps.push(aux);
    if let Some(elf) = delegate.filter(|_| case != NoDelegate) {
        deps.push(ctx.deploy_cell(Bytes::copy_from_slice(elf)));
    }
    let mut builder = TransactionBuilder::default();
    for dep in deps {
        builder = builder.cell_dep(packed::CellDep::new_builder().out_point(dep).build());
    }
    let mut group_index = 0;
    for i in 0..if matches!(case, Shifted | TwoInputs | SecondWrong) { 2u32 } else { 1 } {
        let grouped = !(case == Shifted && i == 0);
        let input = if grouped { lock.clone() } else { other.clone() };
        let output = if !grouped || case == OtherLock || (case == SecondWrong && i == 1) { other.clone() } else { owner.clone() };
        let typed = matches!(case, TypePresent | ChangedType).then(|| ty.clone());
        let prev = packed::OutPoint::new_builder().tx_hash([0x91u8; 32].pack()).index(i).build();
        let data = Bytes::from_static(b"preserve");
        ctx.create_cell_with_out_point(prev.clone(), cell(input, typed.clone(), cap), data.clone());
        let data_out = if case == ChangedData { Bytes::from_static(b"modified") } else { data };
        let ty_out = if case == ChangedType { None } else { typed };
        let raw = if grouped && group_index == 0 { witness.as_bytes() } else { Bytes::new() };
        if grouped {
            group_index += 1;
        }
        builder = builder
            .input(packed::CellInput::new_builder().previous_output(prev).build())
            .output(cell(output, ty_out, cap - u64::from(case == LowerCapacity)))
            .output_data(data_out.pack())
            .witness(raw.pack());
    }
    if case == MissingOutput {
        builder = builder.set_outputs(vec![]).set_outputs_data(vec![]);
    }
    let tx = builder.build();
    let max = 100_000_000;
    let result = ctx.verify_tx(&tx, max);
    assert_eq!(result.is_ok(), accept, "full tx: {result:?}");
    let trace = cost_trace::measure(&ctx, &tx, &lock, ScriptGroupType::Lock, max);
    assert_eq!(trace.status, "measured", "{:?}", trace.unavailable_reason);
    assert_eq!(trace.exit_code == Some(0), accept);
    let delegated = delegate.is_some()
        && !matches!(
            case,
            OtherLock
                | ChangedData
                | LowerCapacity
                | ChangedType
                | SecondWrong
                | NoDelegate
                | BadTable
                | BadEmbedded
                | MissingOutput
        );
    assert_eq!(trace.vms.len(), if delegated { 2 } else { 1 });
    let mut generations = vec![];
    for (i, vm) in trace.vms.iter().enumerate() {
        let program = if i == 0 { elf } else { delegate.unwrap() };
        assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(program)));
        assert_eq!(vm.generation, i as u64);
        generations.push(json!({"sha256":vm.program_sha256,"elf_bytes":program.len(),
            "code_cell_shannons":(program.len() as u64+61)*100_000_000,"stack_bytes":vm.observed_stack_bytes,"touched_bytes":vm.touched_guest_page_bytes,
            "instructions":vm.instructions.values().sum::<u64>(), "ecalls":vm.syscalls.values().sum::<u64>()}));
    }
    json!({"exit":trace.exit_code,"group_cycles":trace.authoritative_cycles,"generations":generations,
        "witness_vector_bytes":tx.data().witnesses().as_slice().len(),
        "witness_payload_bytes":tx.data().witnesses().into_iter().map(|w|w.raw_data().len()).sum::<usize>(),
        "witnesses_sha256":hex::encode(Sha256::digest(tx.data().witnesses().as_slice())),
        "script_hash":hex::encode(lock.calc_script_hash().as_slice()),"tx_bytes":tx.data().as_slice().len()})
}

#[test]
fn paired_time_lock() {
    use Change::*;
    let compiled = cellscript::compile_path_with_executable_surface_policy(
        "time-lock",
        cellscript::CompileOptions {
            target: Some("riscv64-elf".into()),
            target_profile: Some("ckb".into()),
            ..Default::default()
        },
        Some(cellscript::CompileEntryScope::Lock("unlock".into())),
        cellscript::ExecutableSurfacePolicy::DenyFailClosed,
    )
    .unwrap();
    compiled.validate().unwrap();
    let translated = cellscript::strip_vm_abi_trailer(&compiled.artifact_bytes);
    let original = std::fs::read("target/upstream.elf").unwrap();
    let delegate = std::fs::read("target/delegate.elf").unwrap();
    let runtime = serde_json::to_value(&compiled.metadata.runtime).unwrap();
    let verifier = &runtime["trusted_external_verifiers"][0];
    assert_eq!(verifier["code_hash"], hex::encode(ckb_testtool::ckb_hash::blake2b_256(&delegate)));
    assert_eq!(verifier["compiler_proves_internal_semantics"], false);
    let fixtures: Value = serde_json::from_str(include_str!("../../.deps/rgbpp/tests/fixtures/spv-proofs.json")).unwrap();
    let mut rows = vec![];
    let time = "genuine_btc_time";
    for (key, change, exit) in [
        (time, Plain, 0),
        ("genuine_rgbpp", Plain, 0),
        ("forged", Plain, 34),
        (time, Shifted, 0),
        (time, TwoInputs, 0),
        (time, TypePresent, 0),
        (time, OtherLock, 64),
        (time, ChangedData, 64),
        (time, LowerCapacity, 64),
        (time, ChangedType, 64),
        (time, SecondWrong, 64),
        (time, MissingClient, 32),
        (time, NoConfig, 16),
        (time, WrongTxid, 34),
        (time, MissingUnlock, 2),
        (time, BadTable, -1),
        (time, BadEmbedded, -1),
        (time, MissingOutput, 1),
    ] {
        eprintln!("{key} {change:?} original");
        let a = run(&original, None, &fixtures[key], change, exit == 0);
        assert_eq!(a["exit"], exit);
        eprintln!("{key} {change:?} translated");
        let b = run(translated, Some(&delegate), &fixtures[key], change, exit == 0);
        assert_eq!(b["exit"], a["exit"], "{change:?}");
        assert_eq!(a["witnesses_sha256"], b["witnesses_sha256"]);
        assert_eq!(a["tx_bytes"].as_u64().unwrap() + 37, b["tx_bytes"]);
        rows.push(json!({"fixture":key,"case":change,"upstream":a,"cellscript":b}));
    }
    let missing = run(translated, Some(&delegate), &fixtures[time], NoDelegate, false);
    let data = json!({"pairs":rows,"missing_delegate":missing});
    std::fs::write("target/time-lock.json", serde_json::to_string_pretty(&data).unwrap() + "\n").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&std::fs::read_to_string("docs/time-lock.json").unwrap()).unwrap(), data);
}
