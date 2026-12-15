// SPDX-License-Identifier: MIT
// Append to the pinned non_mock_spv.rs integration test in a disposable copy.
// The upstream fixture mines a fresh regtest chain and verifies the spend first.
#[test]
fn export_transfer() {
    use serde_json::json;
    let f = fixture(Lock::Rgbpp);
    f.passes(&f.tx);
    let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let resolve = |point: OutPoint| {
        let (cell, bytes) = f.context.get_cell(&point).unwrap();
        let binary = if point == f.scripts.app.rgbpp.script_out_point {
            Some("rgbpp-lock")
        } else if point == f.scripts.sudt.sudt_scripts {
            Some("simple_udt")
        } else if point == f.scripts.app.btc_time_lock.script_out_point {
            Some("btc-time-lock")
        } else {
            None
        };
        json!({"point":hex(point.as_slice()), "output":hex(cell.as_slice()),
               "binary":binary, "data":binary.is_none().then(|| hex(&bytes))})
    };
    let inputs = f.tx.inputs().into_iter().map(|i| resolve(i.previous_output())).collect::<Vec<_>>();
    let deps = f.tx.cell_deps().into_iter().map(|d| resolve(d.out_point())).collect::<Vec<_>>();
    let case = json!({"tx":hex(f.tx.data().as_slice()),"inputs":inputs,"deps":deps});
    std::fs::write(std::env::var("TRANSFER_FIXTURE").unwrap(), serde_json::to_string_pretty(&case).unwrap() + "\n").unwrap();
}
