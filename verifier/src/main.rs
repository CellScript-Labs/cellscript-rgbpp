//! The external verification boundary keeps the reference's Bitcoin proof library.
#![no_std]
#![no_main]

use ckb_std::{
    ckb_constants::Source, ckb_types::prelude::*, default_alloc,
    high_level::{load_script, load_transaction, load_witness_args},
};
use rgbpp_core::{
    error::Error,
    on_chain::{bitcoin_light_client::check_btc_tx_exists, utils::load_config},
    schemas::rgbpp::{BTCTimeLock, BTCTimeLockConfig, BTCTimeUnlock},
};

ckb_std::entry!(entry);
default_alloc!();

fn verify() -> Result<(), Error> {
    let args = BTCTimeLock::from_slice(&load_script()?.args().raw_data()).map_err(|_| Error::BadBTCTimeLock)?;
    let cfg = load_config::<BTCTimeLockConfig>(&load_transaction()?.as_reader())?;
    let bytes = load_witness_args(0, Source::GroupInput)?.lock().to_opt().ok_or(Error::ItemMissing)?;
    let proof = BTCTimeUnlock::from_slice(&bytes.raw_data()).map_err(|_| Error::BadBTCTimeUnlock)?;
    check_btc_tx_exists(&cfg.btc_lc_type_hash(), &args.btc_txid(), args.after().unpack(), &proof.btc_tx_proof().raw_data())
}

fn entry() -> i8 {
    verify().err().map(|e| e as i8).unwrap_or(0)
}
