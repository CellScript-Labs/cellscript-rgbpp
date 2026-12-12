//! Disposable, local-only replay. Never opens a wallet or a remote RPC endpoint.
use anyhow::{Context, Result, bail, ensure};
use cellscript_tools::ckb_devnet::*;
use ckb_types::{bytes::Bytes, packed, prelude::*};
use secp256k1::{Message, Secp256k1, SecretKey};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command, thread, time::Duration};

const AMOUNT: u64 = 1000 * SHANNONS;
const SECP: &str = "0x709f3fda12f561cfacf92273c57a98fede188a3f1a59b1f888d113f9cce08649";

fn user(secp_hash: &Value) -> Result<(SecretKey, Value)> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    let key = SecretKey::from_byte_array(&bytes)?;
    let pk = key.public_key(&Secp256k1::new()).serialize();
    let lock = json!({"code_hash":secp_hash,"hash_type":"data","args":hex0x(&ckb_hash(&pk)[..20])});
    Ok((key, lock))
}

fn witness(sig: &[u8], output_type: Option<&[u8]>) -> Vec<u8> {
    packed::WitnessArgs::new_builder()
        .lock(Some(Bytes::copy_from_slice(sig)).pack())
        .output_type(output_type.map(Bytes::copy_from_slice).pack())
        .build()
        .as_bytes()
        .to_vec()
}

fn packed_tx(tx: &Value) -> Result<packed::Transaction> {
    Ok(serde_json::from_value::<ckb_jsonrpc_types::Transaction>(tx.clone())?.into())
}

// Each trial signs one contiguous group starting at input zero. Other groups
// carry their own protocol witnesses. There are no extra witnesses.
fn sign(tx: &mut Value, key: &SecretKey, group: usize, output_type: Option<&[u8]>) -> Result<()> {
    let packed = packed_tx(tx)?;
    ensure!(group > 0 && group <= packed.raw().inputs().len() && packed.witnesses().len() == packed.raw().inputs().len());
    let mut bytes = packed.calc_tx_hash().as_slice().to_vec();
    for i in 0..group {
        let w = if i == 0 { witness(&[0; 65], output_type) } else { packed.witnesses().get(i).unwrap().raw_data().to_vec() };
        bytes.extend((w.len() as u64).to_le_bytes());
        bytes.extend(w);
    }
    let (id, sig) = Secp256k1::new().sign_ecdsa_recoverable(&Message::from_digest(ckb_hash(&bytes)), key).serialize_compact();
    let mut signature = sig.to_vec();
    signature.push(i32::from(id) as u8);
    tx["witnesses"][0] = json!(hex0x(&witness(&signature, output_type)));
    Ok(())
}

fn dep(hash: &str, index: u64) -> Value {
    json!({"out_point":out_point(hash,index),"dep_type":"code"})
}
fn secp_dep(genesis: &Value) -> Result<Value> {
    let base = &genesis["transactions"][0];
    ensure!(ckb_hash_hex(&decode_hex(base["outputs_data"][1].as_str().context("secp")?)?) == SECP);
    Ok(json!({"out_point":out_point(genesis["transactions"][1]["hash"].as_str().context("dep groups")?,0),"dep_type":"dep_group"}))
}
fn output(capacity: u64, lock: &Value) -> Value {
    json!({"capacity":format!("0x{capacity:x}"), "lock":lock,"type":null})
}

fn input(tx: &Value, index: u64) -> Value {
    json!({"tx_hash":tx["tx_hash"],"index":index})
}

fn commit(net: &CkbDevnet, tx: &Value, label: &str) -> Result<Value> {
    let dry = net.dry_run(tx).with_context(|| format!("dry run {label}"))?;
    ensure!(dry["cycles"].is_string(), "missing cycles {dry}");
    net.wait_tx_pool_tip(label)?;
    let hash = net.rpc("send_transaction", vec![tx.clone()]).with_context(|| format!("submit {label}"))?;
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    let packed: packed::Transaction = rpc.into();
    ensure!(hash == hex0x(packed.calc_tx_hash().as_slice()), "transaction hash mismatch");
    for _ in 0..80 {
        let status = net.rpc("get_transaction", vec![hash.clone()])?;
        let state = &status["tx_status"];
        ensure!(state["status"] != "rejected", "{label}: {state}");
        if state["status"] == "committed" {
            net.wait_tx_pool_tip(label)?;
            let mut committed = status["transaction"].clone();
            ensure!(committed.as_object_mut().context("committed body")?.remove("hash") == Some(hash.clone()));
            ensure!(packed_tx(&committed)?.as_slice() == packed.as_slice(), "committed bytes differ");
            let hash = hash.as_str().context("transaction hash")?;
            for (i, expected) in tx["outputs"].as_array().context("outputs")?.iter().enumerate() {
                let live = net.wait_live_cell(hash, i as u64)?;
                ensure!(live["cell"]["output"] == *expected);
                ensure!(live["cell"]["data"]["content"] == tx["outputs_data"][i]);
            }
            for inp in tx["inputs"].as_array().context("inputs")? {
                let prev = net.rpc("get_live_cell", vec![inp["previous_output"].clone(), json!(false)])?;
                ensure!(prev["status"] != "live");
            }
            eprintln!("{label}: {hash} {}", dry["cycles"]);
            return Ok(json!({"tx_hash":hash, "status":state, "cycles":dry["cycles"], "tx":tx}));
        }
        net.rpc("generate_block", vec![])?;
        thread::sleep(Duration::from_millis(60));
    }
    bail!("{label} did not commit")
}

fn script(s: &Value) -> Result<packed::Script> {
    Ok(serde_json::from_value::<ckb_jsonrpc_types::Script>(s.clone())?.into())
}

const RUST: &str = "target/upstream.elf";
const PARENT: &str = "target/artifacts/time-lock.elf";
const DELEGATE: &str = "target/delegate.elf";
const VECTORS: &str = ".deps/rgbpp/tests/fixtures/spv-proofs.json";
const BUDGET: u64 = 160_000 * SHANNONS;
const ID: &str = "0x00000000000000000000000000000000000000000000000000545950455f4944";

fn table(fields: &[&[u8]]) -> Vec<u8> {
    let mut n = (1 + fields.len()) as u32 * 4;
    let mut offsets = vec![];
    for data in fields {
        offsets.extend(n.to_le_bytes());
        n += data.len() as u32;
    }
    [n.to_le_bytes().to_vec(), offsets, fields.concat()].concat()
}

fn field(v: &Value, key: &str) -> Result<Vec<u8>> {
    decode_hex(v[key].as_str().context("fixture field")?)
}
fn proof(vector: &Value) -> Result<String> {
    let proof = field(vector, "proof")?;
    let payload = [(proof.len() as u32).to_le_bytes().to_vec(), proof].concat();
    Ok(hex0x(&packed::WitnessArgs::new_builder().lock(Some(Bytes::from(table(&[&payload]))).pack()).build().as_bytes()))
}

fn arguments(owner: &Value, vector: &Value) -> Result<Vec<u8>> {
    let id = field(vector, "txid")?;
    let conf = u32::try_from(vector["confirmations"].as_u64().context("confirmations")?)?;
    ensure!(id.len() == 32);
    Ok(table(&[script(owner)?.as_slice(), &conf.to_le_bytes(), &id]))
}

fn client_type(first: &packed::CellInput) -> Value {
    let args = ckb_hash(&[first.as_slice(), &0u64.to_le_bytes()].concat());
    json!({"code_hash":ID,"hash_type":"type","args":hex0x(&args)})
}

fn files(translated: bool) -> Vec<&'static str> {
    if translated { vec![PARENT, DELEGATE] } else { vec![RUST] }
}

struct Account {
    key: SecretKey,
    lock: Value,
}
impl Account {
    fn new() -> Result<Self> {
        let (key, lock) = user(&json!(SECP))?;
        Ok(Self { key, lock })
    }
}

struct Trial<'a> {
    setup: &'a Value,
    vector: &'a Value,
    sponsor: &'a Account,
    owner: &'a Account,
    secp: &'a Value,
    count: usize,
}

impl Trial<'_> {
    fn run(&self, net: &CkbDevnet, translated: bool) -> Result<Value> {
        let fund = &self.sponsor.lock;
        let owner = &self.owner.lock;
        let code = files(translated).into_iter().map(fs::read).collect::<std::io::Result<Vec<_>>>()?;
        let hash = ckb_hash_hex(&code[0]);
        let client_hash = hex0x(script(&self.setup["tx"]["outputs"][0]["type"])?.calc_script_hash().as_slice());
        let mut outputs = vec![output((code[0].len() as u64 + 100) * SHANNONS, fund), output(AMOUNT, fund)];
        let mut data = vec![hex0x(&code[0]), client_hash];
        if translated {
            outputs.push(output((code[1].len() as u64 + 100) * SHANNONS, fund));
            data.push(hex0x(&code[1]));
        }
        let budget = BUDGET - AMOUNT - code.iter().map(|b| (b.len() as u64 + 100) * SHANNONS).sum::<u64>();
        let cash = outputs.len() as u64;
        outputs.push(output(budget, fund));
        data.push("0x".into());
        let mut tx = transaction(
            &[input(self.setup, 1 + u64::from(translated))],
            outputs,
            data,
            vec![self.secp.clone()],
            vec!["0x".into()],
            vec![],
        )?;
        let unsigned = |tx: &Value, label: &str| net.dry_run_rejects(tx, label, Some("Inputs[0].Lock"), Some(SECP), Some(-2));
        let mut checks = serde_json::Map::new();
        checks.insert("unsigned_deploy".into(), unsigned(&tx, "unsigned deployment")?);
        sign(&mut tx, &self.sponsor.key, 1, None)?;
        let mut deployment = commit(net, &tx, "signed code and configuration")?;
        let deployed = committed_transaction_hash(&deployment)?;
        let time = json!({"code_hash":hash,"hash_type":"data2","args":hex0x(&arguments(owner,self.vector)?)});
        let change = budget - self.count as u64 * AMOUNT;
        let mut outputs = vec![output(change, fund)];
        let mut data = vec!["0x".to_string()];
        for i in 1..=self.count {
            outputs.push(output(AMOUNT, &time));
            data.push(hex0x(format!("asset {i}").as_bytes()));
        }
        let mut tx =
            transaction(&[input(&deployment, cash)], outputs, data.clone(), vec![self.secp.clone()], vec!["0x".into()], vec![])?;
        checks.insert("unsigned_lock".into(), unsigned(&tx, "unsigned asset lock")?);
        sign(&mut tx, &self.sponsor.key, 1, None)?;
        let locked = commit(net, &tx, "lock assets")?;
        let mut deps = vec![dep(deployed, 0), dep(deployed, 1), dep(committed_transaction_hash(self.setup)?, 0)];
        if translated {
            deps.push(dep(deployed, 2));
        }
        deps.push(self.secp.clone());
        let mut outputs = vec![output(change, fund)];
        outputs.extend((0..self.count).map(|_| output(AMOUNT, owner)));
        let mut witnesses = vec!["0x".into(); self.count + 1];
        witnesses[1] = proof(self.vector)?;
        let inputs = (0..=self.count).map(|i| input(&locked, i as u64)).collect::<Vec<_>>();
        let mut release = transaction(&inputs, outputs, data, deps, witnesses, vec![])?;
        checks.insert("unsigned_release".into(), unsigned(&release, "missing sponsor signature")?);
        let reject = |mut tx: Value, label: &str, exit: i64| {
            sign(&mut tx, &self.sponsor.key, 1, None)?;
            net.dry_run_rejects(&tx, label, Some("Inputs[1].Lock"), Some(&hash), Some(exit))
        };
        let mismatch = if translated { 5 } else { 64 };
        let mut wrong = release.clone();
        wrong["outputs"][self.count]["lock"] = fund.clone();
        checks.insert("recipient".into(), reject(wrong, "wrong final recipient", mismatch)?);
        let mut wrong = release.clone();
        wrong["outputs_data"][1] = json!("0x736f6d657468696e67");
        checks.insert("payload".into(), reject(wrong, "changed payload", mismatch)?);
        let mut wrong = release.clone();
        wrong["outputs"][1]["capacity"] = json!(format!("0x{:x}", AMOUNT - 1));
        wrong["outputs"][0]["capacity"] = json!(format!("0x{:x}", change + 1));
        checks.insert("capacity".into(), reject(wrong, "capacity reassignment", mismatch)?);
        for (key, index, exit) in [("config", 1, 16), ("client", 2, 32), ("delegate", 3, 5)] {
            if key == "delegate" && !translated {
                continue;
            }
            let mut wrong = release.clone();
            wrong["cell_deps"].as_array_mut().unwrap().remove(index);
            checks.insert(key.into(), reject(wrong, key, exit)?);
        }
        let mut wrong = release.clone();
        wrong["witnesses"][1] = json!(hex0x(packed::WitnessArgs::default().as_slice()));
        checks.insert("unlock".into(), reject(wrong, "missing unlock", 2)?);
        let mut wrong = release.clone();
        let mut altered = field(self.vector, "proof")?;
        *altered.last_mut().context("proof byte")? ^= 1;
        wrong["witnesses"][1] = json!(proof(&json!({"proof":hex0x(&altered)}))?);
        checks.insert("proof".into(), reject(wrong, "mutated inclusion proof", 34)?);
        sign(&mut release, &self.sponsor.key, 1, None)?;
        let mut released = commit(net, &release, "proof release with signed sponsor")?;
        let inputs = (1..=self.count).map(|i| input(&released, i as u64)).collect::<Vec<_>>();
        let mut tx = transaction(
            &inputs,
            vec![output(AMOUNT * self.count as u64, fund)],
            vec!["0x".into()],
            vec![self.secp.clone()],
            vec!["0x".into(); self.count],
            vec![],
        )?;
        sign(&mut tx, &self.sponsor.key, self.count, None)?;
        checks.insert(
            "wrong_owner".into(),
            net.dry_run_rejects(&tx, "sponsor cannot spend recipient assets", Some("Inputs[0].Lock"), Some(SECP), Some(-31))?,
        );
        sign(&mut tx, &self.owner.key, self.count, None)?;
        let spent = commit(net, &tx, "signed recipient spend")?;
        // Reconstruct upstream bytes from the pinned checkout during receipt checks.
        deployment["tx"]["outputs_data"][0] = Value::Null;
        if translated {
            deployment["tx"]["outputs_data"][2] = Value::Null;
        }
        released["tx"]["witnesses"][1] = Value::Null;
        Ok(json!({"sha256":code.iter().map(|b|sha256_hex(b)).collect::<Vec<_>>(),"deployment":deployment,"locked":locked,
        "released":released,"spent":spent,"checks":checks}))
    }
}

fn trial(net: &mut CkbDevnet, genesis: &Value, vector: &Value, key: &str, count: usize) -> Result<Value> {
    let base = &genesis["transactions"][0];
    let always = always_success_dep(base["hash"].as_str().context("genesis")?);
    let secp = secp_dep(genesis)?;
    let sponsor = Account::new()?;
    let owner = Account::new()?;
    ensure!(sponsor.lock != owner.lock);
    let funding = net.collect_spendable(2 * BUDGET + AMOUNT)?;
    let total = funding["total_capacity"].as_u64().context("funding")?;
    let cells = funding_cells(&funding);
    let mut tx = transaction(
        cells,
        vec![output(total - 2 * BUDGET, &sponsor.lock), output(BUDGET, &sponsor.lock), output(BUDGET, &sponsor.lock)],
        vec![vector["client"].as_str().context("client")?.into(), "0x".into(), "0x".into()],
        vec![always],
        vec!["0x".into(); cells.len()],
        vec![],
    )?;
    let first = packed_tx(&tx)?.raw().inputs().get(0).context("first input")?;
    tx["outputs"][0]["type"] = client_type(&first);
    let mut setup = commit(net, &tx, "client snapshot with native Type ID")?;
    let test = Trial { setup: &setup, vector, sponsor: &sponsor, owner: &owner, secp: &secp, count };
    let original = test.run(net, false)?;
    let translated = test.run(net, true)?;
    setup["tx"]["outputs_data"][0] = Value::Null;
    Ok(json!({"fixture":key,"asset_count":count,"client":setup,"original":original,"cellscript":translated,
    "client_sha256":sha256_hex(&field(vector,"client")?),"unlock_sha256":sha256_hex(&decode_hex(&proof(vector)?)?)}))
}
fn main() -> Result<()> {
    let repo = Path::new(".deps/ckb").canonicalize()?;
    let binary = Path::new(&std::env::var("CKB_BIN")?).canonicalize()?;
    let version = Command::new(&binary).arg("--version").output()?;
    let version = String::from_utf8(version.stdout)?;
    let pin = include_str!("../ckb.rev").trim();
    ensure!(version.starts_with(&format!("ckb 0.207.0 ({} ", &pin[..7])), "unexpected CKB version {version}");
    ensure!(version.contains("(f7fa443 "));
    let dir = fs::canonicalize(std::env::var("RUN_DIR")?)?;
    let mut net = CkbDevnet::new(repo, binary.clone(), dir.clone())?;
    net.start()?;
    let genesis = net.get_block_by_number(0)?;

    let raw = fs::read(VECTORS)?;
    let vectors: Value = serde_json::from_slice(&raw)?;
    let mut trials = vec![];
    for (name, count) in [("genuine_btc_time", 2), ("genuine_rgbpp", 1)] {
        trials.push(trial(&mut net, &genesis, &vectors[name], name, count)?);
    }
    let report = json!({"ckb":version.trim(),"revision":pin,"binary_sha256":sha256_hex(&fs::read(binary)?),
        "genesis":genesis["header"]["hash"],"trials":trials,"vectors_sha256":sha256_hex(&raw)});
    fs::write(dir.join("signed.json"), serde_json::to_string_pretty(&report)? + "\n")?;
    Ok(())
}
#[cfg(test)]
mod receipts;
