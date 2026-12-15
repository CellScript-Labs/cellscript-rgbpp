// SPDX-License-Identifier: MIT
//! Bitcoin parsing, inclusion and commitment hashes for the transfer Lock.
//! The caller owns seal membership and CKB coverage. This ELF is a dependency,
//! never a standalone spending Lock. The two bytes come from the pinned parent.
#![no_std]
#![no_main]

use ckb_std::{
    ckb_constants::Source,
    ckb_types::{
        packed::{Byte32, Script, TransactionReader},
        prelude::*,
    },
    default_alloc, env,
    high_level::{load_script, load_transaction, load_witness_args},
};
use rgbpp_core::{
    bitcoin::{extract_commitment, parse_btc_tx, sha2, Digest, Sha256, MIN_BTC_TIME_LOCK_AFTER},
    error::Error,
    on_chain::{bitcoin_light_client::check_btc_tx_exists, utils::load_config},
    rgbpp::{check_btc_time_lock, check_utxo_seal, is_btc_time_lock},
    schemas::rgbpp::{BTCTimeLock, RGBPPConfig, RGBPPLock, RGBPPUnlock},
    utils::is_script_code_equal,
};

ckb_std::entry!(entry);
default_alloc!();

fn unlock() -> Result<RGBPPUnlock, Error> {
    let field = load_witness_args(0, Source::GroupInput)?.lock().to_opt().ok_or(Error::ItemMissing)?;
    let mut data = field.raw_data();
    if let Ok(bytes) = <[u8; 4]>::try_from(data.as_ref()) {
        let slot = u32::from_le_bytes(bytes) as usize;
        data = load_witness_args(slot, Source::Input)?.lock().to_opt().ok_or(Error::ItemMissing)?.raw_data();
    }
    RGBPPUnlock::from_slice(&data).map_err(|_| Error::BadRGBPPUnlock)
}

// Zero only the circular txid field. Preserve the whole serialized output,
// including all Type bytes, and the length-prefixed output data.
fn commitment(config: &RGBPPConfig, executing: &Script, tx: TransactionReader, witness: &RGBPPUnlock) -> Result<Byte32, Error> {
    let mut h = Sha256::new();
    h.update(b"RGB++");
    h.update(witness.version().as_slice());
    h.update(witness.extra_data().as_slice());
    let inputs: u8 = witness.extra_data().input_len().into();
    let outputs: u8 = witness.extra_data().output_len().into();
    let raw = tx.raw();
    for input in raw.inputs().iter().take(inputs as usize) {
        h.update(input.previous_output().as_slice());
    }
    for (out, data) in raw.outputs().iter().zip(raw.outputs_data().iter()).take(outputs as usize) {
        let lock = out.lock().to_entity();
        let args = lock.args().raw_data();
        let zeroed = if is_btc_time_lock(config, &lock) {
            let time = BTCTimeLock::from_slice(&args).map_err(|_| Error::BadBTCTimeLock)?;
            Some(time.as_builder().btc_txid(Byte32::default()).build().as_bytes())
        } else if is_script_code_equal(executing, &lock) {
            let seal = RGBPPLock::from_slice(&args).map_err(|_| Error::BadRGBPPLock)?;
            Some(seal.as_builder().btc_txid(Byte32::default()).build().as_bytes())
        } else {
            None
        };
        if let Some(bytes) = zeroed {
            let replaced = lock.as_builder().args(bytes.pack()).build();
            h.update(out.to_entity().as_builder().lock(replaced).build().as_slice());
        } else {
            h.update(out.as_slice());
        }
        h.update(data.as_slice());
    }
    Ok(sha2(&h.finalize()).pack())
}

fn verify() -> Result<(), Error> {
    let [seal, coverage] = env::argv() else { return Err(Error::Encoding) };
    let script = load_script()?;
    let tx = load_transaction()?;
    let config = load_config::<RGBPPConfig>(&tx.as_reader())?;
    let proof = unlock()?;
    let btc = parse_btc_tx(&proof.btc_tx().raw_data())?;
    match seal.to_bytes() {
        b"Y" => (),
        b"N" => return Err(Error::UtxoSealMismatch),
        _ => return Err(Error::BadRGBPPUnlock),
    }
    check_btc_tx_exists(&config.btc_lc_type_hash(), &btc.txid, 0, &proof.btc_tx_proof().raw_data())?;
    let expected = extract_commitment(&btc).ok_or(Error::BadBtcCommitment)?;
    match coverage.to_bytes() {
        b"Y" => (),
        b"V" => return Err(Error::UnknownCommitmentVersion),
        b"E" => return Err(Error::BadBtcCommitment),
        b"N" => return Err(Error::CommitmentMismatch),
        _ => return Err(Error::BadRGBPPUnlock),
    }
    if commitment(&config, &script, tx.as_reader(), &proof)? != expected {
        return Err(Error::CommitmentMismatch);
    }
    for output in tx.raw().outputs().into_iter().filter(|o| o.type_().is_some()) {
        let lock = output.lock();
        let data = lock.args().raw_data();
        if is_script_code_equal(&script, &lock) {
            let seal = RGBPPLock::from_slice(&data).map_err(|_| Error::BadRGBPPLock)?;
            if check_utxo_seal(&seal, &btc) {
                continue;
            }
        }
        if is_btc_time_lock(&config, &lock) {
            let time = BTCTimeLock::from_slice(&data).map_err(|_| Error::BadBTCTimeLock)?;
            if check_btc_time_lock(&time, &btc, MIN_BTC_TIME_LOCK_AFTER) {
                continue;
            }
        }
        return Err(Error::OutputCellWithUnknownLock);
    }
    Ok(())
}

fn entry() -> i8 {
    verify().err().map(|e| e as i8).unwrap_or(0)
}
