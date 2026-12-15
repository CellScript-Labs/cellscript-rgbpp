//! Archived observations. The executable differential is in research/failure-abi/replay.sh.
// SPDX-License-Identifier: MIT
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;

const LAB: &str = "research/failure-abi";

fn load(path: &str) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn digest(path: &str) -> String {
    hex::encode(Sha256::digest(fs::read(path).unwrap()))
}

fn rows(data: &Value) -> &[Value] {
    data.get("pairs").unwrap_or(data).as_array().unwrap()
}

fn code(row: &Value) -> i64 {
    let n = row["exit"].as_i64().unwrap();
    assert!((-128..=127).contains(&n));
    n
}

fn identity(row: &Value) -> &Value {
    row.get("elf_sha256").unwrap_or(&row["generations"][0]["sha256"])
}

#[test]
fn bind_upstream_programs_ordered_inputs_and_exits() {
    let report = load(&format!("{LAB}/report.json"));
    assert_eq!(report["compiler"], include_str!("../research/failure-abi/compiler.rev").trim());
    assert_eq!(report["baseline"], include_str!("../research/failure-abi/baseline.rev").trim());
    assert_eq!(report["upstream"], include_str!("../upstream.rev").trim());
    assert_eq!(report["equivalence_proven"], false);
    let mut counts = (0, 0, 0);
    for sample in report["samples"].as_array().unwrap() {
        let name = sample["name"].as_str().unwrap();
        let control = format!("{LAB}/control/{name}.json");
        let mapped = format!("{LAB}/candidate/{name}.json");
        assert_eq!(sample["unannotated_replay_sha256"], digest(&control));
        assert_eq!(sample["candidate_replay_sha256"], digest(&mapped));
        let data = [load(&format!("docs/{name}.json")), load(&control), load(&mapped)];
        let [current, before, after] = data.each_ref().map(rows);
        assert_eq!(before.len(), after.len());
        let (current, extra) = current.split_at(after.len());
        assert_eq!(extra.len(), 3);
        for (row, (case, exit)) in extra.iter().zip([("BadTable", -1), ("BadEmbedded", -1), ("MissingOutput", 1)]) {
            assert_eq!(row["case"], case);
            assert_eq!(code(&row["upstream"]), exit);
            assert_eq!(code(&row["cellscript"]), exit);
        }
        assert_eq!(sample["pairs"], after.len());
        let mut changed = 0;
        let mut rejects = 0;
        for ((h, a), b) in current.iter().zip(before).zip(after) {
            let upstream = code(&h["upstream"]);
            let previous = code(&a["cellscript"]);
            assert_eq!(upstream, code(&h["cellscript"]));
            assert_eq!(previous == 0, upstream == 0);
            assert_eq!(code(&b["cellscript"]), upstream, "{name}");
            assert_eq!(identity(&b["cellscript"]), &sample["mapped"]["elf_sha256"]);
            assert_eq!(identity(&a["cellscript"]), &sample["control"]["elf_sha256"]);
            assert_eq!(a["cellscript"]["tx_bytes"], b["cellscript"]["tx_bytes"]);
            assert!(b["cellscript"]["group_cycles"].as_u64().unwrap() > 0);
            assert_eq!(a["cellscript"]["witnesses_sha256"], b["cellscript"]["witnesses_sha256"]);
            let stable = |mut row: Value| {
                row.as_object_mut().unwrap().remove("cellscript").unwrap();

                row
            };
            // Compare the original fields exactly. The extended trace also records
            // payload/vector lengths and stepped instruction/syscall counts.
            let mut observed = stable(h.clone());
            let vm = &mut observed["upstream"]["generations"][0];
            for field in ["instructions", "ecalls"] {
                assert!(vm.as_object_mut().unwrap().remove(field).unwrap().as_u64().unwrap() > 0);
            }
            let arm = observed["upstream"].as_object_mut().unwrap();
            let packed = arm.remove("witness_vector_bytes").unwrap().as_u64().unwrap();
            let raw = arm.remove("witness_payload_bytes").unwrap().as_u64().unwrap();
            assert!(packed > raw);
            assert_eq!(observed, stable(a.clone()));
            assert_eq!(stable(a.clone()), stable(b.clone()));
            changed += usize::from(previous != upstream);
            rejects += usize::from(upstream != 0);
        }
        assert_eq!(sample["before_exit_differences"], changed);
        assert_eq!(sample["after_exit_differences"], 0);
        assert_eq!(sample["rejected"], rejects);
        counts.0 += after.len();
        counts.1 += rejects;
        counts.2 += changed;
        if let Some(extra) = data[1].get("missing_delegate") {
            assert_ne!(code(extra), 0);
            assert_eq!(code(extra), code(&data[2]["missing_delegate"]));
        }
    }
    assert_eq!(counts, (15, 10, 5));
}

fn failures(value: &Value, out: &mut Vec<(String, String, i64)>) {
    if let Some(found) = value.get("matched_expected") {
        assert_eq!(found, true);
        let expected = &value["expected"];
        let exit = expected["error_code"].as_i64().unwrap();
        assert_ne!(exit, 0);
        out.push((value["label"].as_str().unwrap().into(), expected["source"].as_str().unwrap().into(), exit));
    } else if let Some(fields) = value.as_object() {
        for v in fields.values() {
            failures(v, out);
        }
    } else if let Some(items) = value.as_array() {
        for v in items {
            failures(v, out);
        }
    }
}

#[test]
fn signed_rejections_preserve_the_script_group_and_exit() {
    let mut pairs = 0;
    let mut additional = 0;
    let mut receipts = Vec::new();
    for file in ["signed.json"] {
        let evidence = load(&format!("{LAB}/{file}"));
        assert_eq!(evidence["revision"], include_str!("../node/ckb.rev").trim());
        assert_eq!(evidence["binary_sha256"], "0x1324c336361f7293914cccd691ce9fe249a122b49a02800d82607a49c6f9644b");
        let trials = evidence.get("trials").map(|v| v.as_array().unwrap().as_slice()).unwrap_or(std::slice::from_ref(&evidence));
        for trial in trials {
            let mut original = vec![];
            let mut candidate = vec![];
            failures(&trial["original"], &mut original);
            failures(&trial["cellscript"], &mut candidate);
            candidate.retain(|(label, source, exit)| {
                if label != "delegate" {
                    return true;
                }
                assert_eq!(source, "Inputs[1].Lock");
                assert_eq!(*exit, 5);
                additional += 1;
                false
            });
            original.sort();
            candidate.sort();
            assert_eq!(original, candidate);
            pairs += original.len();
        }
        receipts.push(evidence);
    }
    assert_eq!((pairs, additional), (22, 2));
    let evidence = serde_json::to_string(&receipts).unwrap();
    let report = load(&format!("{LAB}/report.json"));
    for sample in report["samples"].as_array().unwrap() {
        assert!(evidence.contains(sample["mapped"]["elf_sha256"].as_str().unwrap()));
    }
}

#[test]
fn check_archived_file_digests_and_selected_sources() {
    let manifest = fs::read_to_string(format!("{LAB}/SHA256SUMS")).unwrap();
    assert!(manifest.lines().count() >= 10);
    for line in manifest.lines() {
        let (expected, file) = line.split_once("  ").unwrap();
        assert_eq!(digest(&format!("{LAB}/{file}")), expected, "{file}");
    }
    let report = load(&format!("{LAB}/report.json"));
    for entry in report["entries"].as_object().unwrap().values() {
        let source = entry["source"].as_str().unwrap();
        let baseline = report["baseline"].as_str().unwrap();
        let original = std::process::Command::new("git").args(["show", &format!("{baseline}:{source}")]).output().unwrap();
        assert!(original.status.success(), "Full checkout required to verify {source} at {baseline}");
        assert_eq!(entry["control_source"]["sha256"], hex::encode(Sha256::digest(original.stdout)));
        assert_eq!(entry["checker_accepted"], true);
        assert_eq!(entry["strict_issues"], 0);
        if !entry["failure_abi"].is_null() {
            assert_eq!(entry["mapped_source"]["sha256"], digest(&format!("{LAB}/source/{source}")));
            assert!(entry["mapped_failure_proofs"].as_u64().unwrap() > 0);
        }
    }
}
