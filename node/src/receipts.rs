use super::*;
use secp256k1::ecdsa::{RecoverableSignature, RecoveryId};
use std::collections::BTreeSet;

const GENESIS: &str = "0xb1308c5915db1ae2ed1511f83daf95224bbdef11e226d7054b5720b9efee90d5";
const SECP_GROUP: &str = "0x9343826020c05fa36ed85c9d1c7d160f961f72368476ae040772bf8a4cb9d3ac";
const BASE: &str = "0xf45444cf5da12e571a468cb521b52ba1e0b79adfb1ca7b42ab925b0c5dc6fc7e";

fn group() -> Value {
    json!({"out_point":out_point(SECP_GROUP,0),"dep_type":"dep_group"})
}
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}
fn u64_hex(v: &Value) -> Result<u64> {
    Ok(u64::from_str_radix(v.as_str().context("hex field")?.strip_prefix("0x").context("hex prefix")?, 16)?)
}
fn link(tx: &Value, index: usize, from: &Value, slot: u64) -> Result<()> {
    ensure!(tx["inputs"][index] == json!({"previous_output":out_point(committed_transaction_hash(from)?,slot),"since":"0x0"}));
    Ok(())
}
fn committed(record: &Value, tx: &Value, seen: &mut BTreeSet<String>) -> Result<()> {
    ensure!(record["status"]["status"] == "committed" && u64_hex(&record["cycles"])? > 0);
    ensure!(decode_hex(record["status"]["block_hash"].as_str().context("block hash")?)?.len() == 32);
    let packed = packed_tx(tx)?;
    ensure!(packed.raw().inputs().len() == packed.witnesses().len());
    ensure!(packed.raw().outputs().len() == packed.raw().outputs_data().len());
    let hash = hex0x(packed.calc_tx_hash().as_slice());
    ensure!(hash == record["tx_hash"] && seen.insert(hash));
    Ok(())
}
// Rebuild SighashAll directly from serialized witnesses. Replace only the lock
// payload with zeros, preserving any protocol-specific output_type field.
fn signature(tx: &Value, owner: &Value, group_len: usize, expected_output: Option<&[u8]>) -> Result<()> {
    let tx = packed_tx(tx)?;
    ensure!(group_len > 0 && group_len <= tx.raw().inputs().len() && tx.witnesses().len() == tx.raw().inputs().len());
    let first = tx.witnesses().get(0).context("witness")?.raw_data();
    let args = packed::WitnessArgs::from_slice(&first)?;
    ensure!(args.input_type().is_none() && args.output_type().to_opt().map(|v| v.raw_data()).as_deref() == expected_output);
    let bytes = args.lock().to_opt().context("signature")?.raw_data();
    ensure!(bytes.len() == 65);
    let sig = RecoverableSignature::from_compact(&bytes[..64], RecoveryId::try_from(i32::from(bytes[64]))?)?;
    let mut digest = tx.calc_tx_hash().as_slice().to_vec();
    let mut first = first.to_vec();
    let start = u32::from_le_bytes(first[4..8].try_into()?) as usize + 4;
    ensure!(first.get(start..start + 65) == Some(bytes.as_ref()));
    first[start..start + 65].fill(0);
    digest.extend((first.len() as u64).to_le_bytes());
    digest.extend(first);
    for i in 1..group_len {
        let w = tx.witnesses().get(i).context("group witness")?.raw_data();
        ensure!(w.is_empty());
        digest.extend((w.len() as u64).to_le_bytes());
    }
    let key = Secp256k1::new().recover_ecdsa(&Message::from_digest(ckb_hash(&digest)), &sig)?;
    ensure!(*owner == json!({"code_hash":SECP,"hash_type":"data","args":hex0x(&ckb_hash(&key.serialize())[..20])}));
    Ok(())
}

fn rejected(entry: &Value, source: &str, hash: &str, exit: i64) -> Result<()> {
    ensure!(entry["status"] == "rejected" && entry["matched_expected"] == true);
    ensure!(entry["expected"] == json!({"source":source,"data_hash":hash,"error_code":exit}));
    let reason = entry["reason"].as_str().context("reason")?;
    ensure!(reason.contains(source) && reason.contains(&hash[2..]) && reason.contains(&format!("error code {exit} ")));
    Ok(())
}

fn identity(report: &Value) -> Result<()> {
    ensure!(report["genesis"] == GENESIS && report["revision"] == include_str!("../ckb.rev").trim());
    ensure!(report["ckb"].as_str().context("version")?.starts_with("ckb 0.207.0 (f7fa443 "));
    ensure!(decode_hex(report["binary_sha256"].as_str().context("binary hash")?)?.len() == 32);
    Ok(())
}
#[test]
fn saved() -> Result<()> {
    verify(&serde_json::from_slice(&fs::read(root().join("docs/signed.json"))?)?)
}
#[test]
#[ignore = "requires an independent CKB integration run"]
fn fresh() -> Result<()> {
    let file = Path::new(&std::env::var("RUN_DIR")?).join("signed.json");
    let actual: Value = serde_json::from_slice(&fs::read(file)?)?;
    ensure!(actual["binary_sha256"] == sha256_hex(&fs::read(std::env::var("CKB_BIN")?)?));
    verify(&actual)
}

fn verify(report: &Value) -> Result<()> {
    identity(report)?;
    let raw = fs::read(root().join(VECTORS))?;
    ensure!(
        report["vectors_sha256"] == sha256_hex(&raw)
            && report["vectors_sha256"] == "0xc692febba24db537452a9b6e8f87a671436752662a9b05477846f719ba4c90b5"
    );
    let vectors: Value = serde_json::from_slice(&raw)?;
    let mut seen = BTreeSet::new();
    let trials = report["trials"].as_array().context("trials")?;
    ensure!(trials.len() == 2);
    for (t, (name, n)) in trials.iter().zip([("genuine_btc_time", 2usize), ("genuine_rgbpp", 1)]) {
        ensure!(t["fixture"] == name && t["asset_count"] == n);
        let v = &vectors[name];
        let client = &t["client"];
        let mut body = client["tx"].clone();
        ensure!(body["outputs_data"][0].is_null());
        body["outputs_data"][0] = v["client"].clone();
        let first = packed_tx(&body)?.raw().inputs().get(0).context("client creation input")?;
        let ty = client_type(&first);
        ensure!(body["outputs"][0]["type"] == ty && body["outputs"].as_array().context("outputs")?.len() == 3);
        ensure!(body["cell_deps"] == json!([always_success_dep(BASE)]));
        let sponsor = &body["outputs"][0]["lock"];
        for index in [1usize, 2] {
            ensure!(body["outputs"][index] == output(BUDGET, sponsor) && body["outputs_data"][index] == "0x");
        }
        committed(client, &body, &mut seen)?;
        let unlock = proof(v)?;
        ensure!(t["client_sha256"] == sha256_hex(&field(v, "client")?) && t["unlock_sha256"] == sha256_hex(&decode_hex(&unlock)?));
        let payee = &t["original"]["released"]["tx"]["outputs"][1]["lock"];
        ensure!(sponsor != payee);
        for (arm, translated) in [("original", false), ("cellscript", true)] {
            let a = &t[arm];
            let code = files(translated).into_iter().map(|f| fs::read(root().join(f))).collect::<std::io::Result<Vec<_>>>()?;
            ensure!(a["sha256"] == json!(code.iter().map(|b| sha256_hex(b)).collect::<Vec<_>>()));
            let hash = ckb_hash_hex(&code[0]);
            let d = &a["deployment"];
            let mut deployed = d["tx"].clone();
            let mut balance = BUDGET - AMOUNT;
            for (i, program) in code.iter().enumerate() {
                let slot = i * 2;
                let cap = (program.len() as u64 + 100) * SHANNONS;
                balance -= cap;
                ensure!(deployed["outputs_data"][slot].is_null() && deployed["outputs"][slot] == output(cap, sponsor));
                deployed["outputs_data"][slot] = json!(hex0x(program));
            }
            let cash = 1 + code.len();
            ensure!(deployed["outputs"][cash] == output(balance, sponsor) && deployed["outputs_data"][cash] == "0x");
            ensure!(deployed["outputs"][1] == output(AMOUNT, sponsor));
            ensure!(deployed["outputs_data"][1] == hex0x(script(&ty)?.calc_script_hash().as_slice()));
            link(&deployed, 0, client, 1 + u64::from(translated))?;
            let lock = json!({"code_hash":hash,"hash_type":"data2","args":hex0x(&arguments(payee,v)?)});
            let l = &a["locked"];
            let r = &a["released"];
            let mut release = r["tx"].clone();
            ensure!(release["witnesses"][1].is_null());
            release["witnesses"][1] = json!(unlock);
            let spent = &a["spent"]["tx"];
            let locked = &l["tx"];
            link(locked, 0, d, cash as u64)?;
            let change = output(balance - n as u64 * AMOUNT, sponsor);
            ensure!(locked["outputs"][0] == change && release["outputs"][0] == change);
            ensure!(locked["outputs_data"][0] == "0x" && locked["outputs_data"] == release["outputs_data"]);
            let mut deps = vec![
                dep(committed_transaction_hash(d)?, 0),
                dep(committed_transaction_hash(d)?, 1),
                dep(committed_transaction_hash(client)?, 0),
            ];
            if translated {
                deps.push(dep(committed_transaction_hash(d)?, 2));
            }
            deps.push(group());
            ensure!(release["cell_deps"] == json!(deps));
            for i in 0..=n {
                link(&release, i, l, i as u64)?;
                if i == 0 {
                    continue;
                }
                ensure!(locked["outputs"][i] == output(AMOUNT, &lock));
                ensure!(locked["outputs_data"][i] == hex0x(format!("asset {i}").as_bytes()));
                ensure!(release["outputs"][i] == output(AMOUNT, payee));
                if i > 1 {
                    ensure!(release["witnesses"][i] == "0x");
                }
                link(spent, i - 1, r, i as u64)?;
            }
            ensure!(spent["outputs"] == json!([output(AMOUNT * n as u64, sponsor)]) && spent["outputs_data"] == json!(["0x"]));
            for (tx, receipt, inputs, outputs, signer, count) in [
                (&deployed, d, 1, cash + 1, sponsor, 1),
                (locked, l, 1, n + 1, sponsor, 1),
                (&release, r, n + 1, n + 1, sponsor, 1),
                (spent, &a["spent"], n, 1, payee, n),
            ] {
                let packed = packed_tx(tx)?;
                ensure!(packed.raw().inputs().len() == inputs && packed.raw().outputs().len() == outputs);
                if receipt != r {
                    ensure!(tx["cell_deps"] == json!([group()]));
                }
                committed(receipt, tx, &mut seen)?;
                signature(tx, signer, count, None)?;
                ensure!(signature(tx, if signer == payee { sponsor } else { payee }, count, None).is_err());
            }
            let mismatch = if translated { 5 } else { 64 };
            let checks = &a["checks"];
            ensure!(checks.as_object().context("controls")?.len() == 11 + usize::from(translated));
            for key in ["unsigned_deploy", "unsigned_lock", "unsigned_release"] {
                rejected(&checks[key], "Inputs[0].Lock", SECP, -2)?;
            }
            rejected(&checks["wrong_owner"], "Inputs[0].Lock", SECP, -31)?;
            for (k, e) in [
                ("recipient", mismatch),
                ("capacity", mismatch),
                ("payload", mismatch),
                ("proof", 34),
                ("unlock", 2),
                ("client", 32),
                ("config", 16),
                ("delegate", 5),
            ] {
                if k != "delegate" || translated {
                    rejected(&checks[k], "Inputs[1].Lock", &hash, e)?;
                }
            }
        }
    }
    ensure!(seen.len() == 18);
    Ok(())
}

#[test]
fn changed_evidence_fails() -> Result<()> {
    let saved: Value = serde_json::from_slice(&fs::read(root().join("docs/signed.json"))?)?;
    for path in [
        "/trials/1/fixture",
        "/trials/0/client/tx/outputs/0/type/args",
        "/trials/0/cellscript/deployment/tx/outputs_data/1",
        "/trials/1/original/released/tx/witnesses/0",
        "/trials/0/cellscript/checks/proof/expected/error_code",
        "/trials/0/cellscript/released/tx/cell_deps/3/out_point/index",
        "/trials/0/cellscript/spent/tx/inputs/1/previous_output/index",
    ] {
        let mut bad = saved.clone();
        *bad.pointer_mut(path).unwrap() = json!("0xff");
        ensure!(verify(&bad).is_err(), "accepted a change at {path}");
    }
    Ok(())
}
