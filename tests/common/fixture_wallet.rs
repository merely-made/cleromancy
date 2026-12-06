// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//
// A temporary persona wallet for tests that open a resident reservoir, which
// seals its stores under the wallet's released key.

use std::path::Path;

use castellan::custody::wallet::{
    WalletUnlock, add_wallet_passphrase_slot, ensure_wallet_state, unlock_wallet_with_passphrase,
};
use personae::{Ed25519Keypair, carry::PersonaChainRoot};

const PASSPHRASE: &str = "public cleromancy fixture wallet";

pub fn chain_root(seed: [u8; 32]) -> PersonaChainRoot {
    PersonaChainRoot(Ed25519Keypair::from_seed(seed).public_key().to_bytes())
}

/// Create the wallet under `root`. The creating process holds it unlocked.
pub fn provision(root: &Path, owner: PersonaChainRoot) {
    castellan::custody::os_kek::install_memory_os_kek(root);
    ensure_wallet_state(root, owner, "Cleromancy fixture").unwrap();
    add_wallet_passphrase_slot(root, &WalletUnlock::Os, PASSPHRASE).unwrap();
}

/// Release the wallet in a child process that did not create it.
pub fn unlock(root: &Path) {
    assert!(unlock_wallet_with_passphrase(root, PASSPHRASE).unwrap());
}
