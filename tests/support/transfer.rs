// SPDX-License-Identifier: MIT
use super::*;
use std::fs;

fn decode(v: &Value) -> Vec<u8> {
    hex::decode(v.as_str().unwrap()).unwrap()
}

fn run(case: &str, expected: i8, program: &[u8], proof: Option<&[u8]>) -> Value {
    let fixture: Value = serde_json::from_str(include_str!("../../fixtures/transfer.json")).unwrap();
    let mut ctx = Context::new_with_deterministic_rng();
    let tx = packed::Transaction::from_slice(&decode(&fixture["tx"])).unwrap().into_view();
    let mut deps: Vec<_> = tx.cell_deps().into_iter().collect();
    let mut lock = None;
    for row in fixture["inputs"].as_array().unwrap().iter().chain(fixture["deps"].as_array().unwrap()) {
        let point = packed::OutPoint::from_slice(&decode(&row["point"])).unwrap();
        let mut output = packed::CellOutput::from_slice(&decode(&row["output"])).unwrap();
        let mut data = match row["binary"].as_str() {
            Some("rgbpp-lock") => program.to_vec(),
            Some("simple_udt") => fs::read(".deps/rgbpp/tests/binaries/simple_udt").unwrap(),
            Some(name) => panic!("unexpected fixture code {name}"),
            None => decode(&row["data"]),
        };
        if point == tx.inputs().get(0).unwrap().previous_output() {
            let mut args = output.lock().args().raw_data().to_vec();
            match case {
                "short-seal" => args.truncate(35),
                "wrong-index" => args[0] ^= 1,
                "wrong-txid" | "seal-before-proof" => args[4] ^= 1,
                _ => (),
            }
            let script = output.lock().as_builder().args(Bytes::from(args).pack()).build();
            output = output.as_builder().lock(script.clone()).build();
            lock = Some(script);
        }
        if row["binary"].is_null() && data.len() == 66 {
            match case {
                "no-config" | "config-before-witness" => deps.retain(|d| d.out_point() != point),
                "short-config" => data.truncate(65),
                "missing-client" => data[2] ^= 1,
                _ => (),
            }
        }
        ctx.create_cell_with_out_point(point, output, Bytes::from(data));
    }
    let lock = lock.unwrap();
    if let Some(code) = proof.filter(|_| case != "no-proof-engine") {
        let point = ctx.deploy_cell(Bytes::copy_from_slice(code));
        deps.push(packed::CellDep::new_builder().out_point(point).build());
    }
    let mut outputs: Vec<_> = tx.outputs().into_iter().collect();
    let mut data: Vec<_> = tx.outputs_data().into_iter().collect();
    let saved = packed::WitnessArgs::from_slice(&tx.witnesses().get(0).unwrap().raw_data()).unwrap();
    let mut raw = saved.lock().to_opt().unwrap().raw_data().to_vec();
    match case {
        "malformed" | "config-before-witness" => raw[4] ^= 1,
        "version" => raw[20] = 1,
        "high-version" => raw[21] = 1,
        "empty-input-prefix" => raw[22] = 0,
        "empty-output-prefix" => raw[23] = 0,
        "extra-typed-output" => {
            outputs.push(outputs[0].clone());
            data.push(data[0].clone());
        }
        "changed-capacity" => outputs[0] = outputs[0].clone().as_builder().capacity(100u64).build(),
        "changed-data" => data[0] = Bytes::from(vec![1u8; 16]).pack(),
        "invalid-proof" | "seal-before-proof" | "proof-before-version" => {
            let proof = u32::from_le_bytes(raw[16..20].try_into().unwrap()) as usize;
            raw[proof + 4] ^= 1;
            if case == "proof-before-version" {
                raw[20] = 1;
            }
        }
        "successor-txid" => {
            let mut args = outputs[0].lock().args().raw_data().to_vec();
            args[4] ^= 1;
            let other = outputs[0].lock().as_builder().args(Bytes::from(args).pack()).build();
            outputs[0] = outputs[0].clone().as_builder().lock(other).build();
        }
        _ => (),
    }
    let wrap = |body: Option<Bytes>| saved.clone().as_builder().lock(body.pack()).build().as_bytes().pack();
    let full = wrap(Some(Bytes::from(raw)));
    let witnesses = match case {
        "redirect" => vec![wrap(Some(Bytes::from(1u32.to_le_bytes().to_vec()))), full],
        "redirect-self" => vec![wrap(Some(Bytes::from(vec![0; 4])))],
        "redirect-absent" => vec![wrap(Some(Bytes::from(vec![1, 0, 0, 0])))],
        "no-lock" => vec![wrap(None)],
        _ => vec![full],
    };
    let tx = tx.as_advanced_builder().set_cell_deps(deps).set_outputs(outputs).set_outputs_data(data).set_witnesses(witnesses).build();
    let budget = 100_000_000;
    let whole = ctx.verify_tx(&tx, budget);
    let trace = cost_trace::measure(&ctx, &tx, &lock, ScriptGroupType::Lock, budget);
    assert_eq!(trace.status, "measured");
    assert_eq!(trace.exit_code, Some(expected), "{case} {whole:?}");
    assert_eq!(whole.is_ok(), expected == 0, "{case} {whole:?}");
    assert_eq!(trace.authoritative_cycles, trace.stepped_cycles);
    let delegated = proof.is_some() && !matches!(case, "short-seal" | "no-proof-engine");
    assert_eq!(trace.vms.len(), if delegated { 2 } else { 1 });
    let mut generations = vec![];
    for (i, vm) in trace.vms.iter().enumerate() {
        let code = if i == 0 { program } else { proof.unwrap() };
        assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(code)));
        generations.push(json!({"sha256":vm.program_sha256,"elf_bytes":code.len(),
            "code_cell_shannons":(code.len() as u64+61)*100_000_000,"stack_bytes":vm.observed_stack_bytes,
            "touched_bytes":vm.touched_guest_page_bytes,"instructions":vm.instructions.values().sum::<u64>(),
            "ecalls":vm.syscalls.values().sum::<u64>()}));
    }
    let slots = tx.data().witnesses();
    json!({"exit":trace.exit_code,"group_cycles":trace.authoritative_cycles,"generations":generations,
        "witnesses_sha256":hex::encode(Sha256::digest(slots.as_slice())),"witness_vector_bytes":slots.as_slice().len(),
        "witness_payload_bytes":slots.into_iter().map(|w|w.raw_data().len()).sum::<usize>(),
        "script_hash":hex::encode(lock.calc_script_hash().as_slice()),"tx_bytes":tx.data().as_slice().len()})
}

#[test]
fn transfer_with_regtest_inclusion() {
    let program = fs::read("target/artifacts/transfer-lock.elf").unwrap();
    let parent = cellscript::strip_vm_abi_trailer(&program);
    let reference = fs::read("target/rgbpp-original.elf").unwrap();
    let verifier = fs::read("target/transfer-proof.elf").unwrap();
    let meta: Value = serde_json::from_slice(&fs::read("target/artifacts/transfer-lock.elf.meta.json").unwrap()).unwrap();
    let contract = &meta["runtime"]["trusted_external_verifiers"][0];
    assert_eq!(contract["code_hash"], hex::encode(ckb_testtool::ckb_hash::blake2b_256(&verifier)));
    assert_eq!(contract["compiler_proves_internal_semantics"], false);
    let mut pairs = vec![];
    for (case, exit) in [
        ("transfer", 0),
        ("redirect", 0),
        ("short-seal", 49),
        ("wrong-index", 68),
        ("wrong-txid", 68),
        ("no-config", 16),
        ("short-config", 17),
        ("config-before-witness", 16),
        ("malformed", 52),
        ("no-lock", 2),
        ("redirect-self", 52),
        ("redirect-absent", 1),
        ("missing-client", 32),
        ("invalid-proof", 35),
        ("seal-before-proof", 68),
        ("proof-before-version", 35),
        ("version", 67),
        ("high-version", 67),
        ("empty-input-prefix", 51),
        ("empty-output-prefix", 51),
        ("extra-typed-output", 66),
        ("changed-capacity", 66),
        ("changed-data", 66),
        ("successor-txid", 65),
    ] {
        let rust = run(case, exit, &reference, None);
        let native = run(case, exit, parent, Some(&verifier));
        assert_eq!(rust["witnesses_sha256"], native["witnesses_sha256"]);
        assert_eq!(rust["tx_bytes"].as_u64().unwrap() + 37, native["tx_bytes"]);
        pairs.push(json!({"case":case,"rust":rust,"cellscript":native}));
    }
    let missing = run("no-proof-engine", 5, parent, Some(&verifier));
    let ledger = json!({"pairs":pairs,"missing_delegate":missing});
    fs::write("target/transfer.json", serde_json::to_string_pretty(&ledger).unwrap() + "\n").unwrap();
    assert_eq!(ledger, serde_json::from_str::<Value>(&fs::read_to_string("docs/transfer.json").unwrap()).unwrap());
}
