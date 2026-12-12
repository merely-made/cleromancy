// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The development guest approval exists only in `dev-guest` builds. Run with `--release`
//! as well, so the binary checked is the one that ships.

use std::path::Path;
use std::process::{Command, Output};

const COMMAND: &str = "dev-approve-guest";

fn approve(root: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cleromancy"))
        .arg(COMMAND)
        .arg(root)
        .output()
        .unwrap()
}

#[cfg(not(feature = "dev-guest"))]
#[test]
fn an_ordinary_build_has_no_guest_approval() {
    let root = tempfile::tempdir().unwrap();
    let refused = approve(root.path());
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("usage: cleromancy"));
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);

    let binary = std::fs::read(env!("CARGO_BIN_EXE_cleromancy")).unwrap();
    let holds = |text: &[u8]| binary.windows(text.len()).any(|window| window == text);
    assert!(holds(b"usage: cleromancy"), "the search reads the binary's strings");
    assert!(!holds(COMMAND.as_bytes()), "the command is compiled in");
}

#[cfg(feature = "dev-guest")]
#[test]
fn a_fresh_profile_takes_the_guest_only_once_it_has_a_persona() {
    use mere_resident::authority_guest::GuestStore;
    use mere_resident::domain_registry::DomainRegistry;

    let root = tempfile::tempdir().unwrap();
    let persona = personae::PersonaId::from_uuid(uuid::Uuid::from_u128(0x4445_5647));
    let store = GuestStore::at(root.path(), persona);
    let domains = || DomainRegistry::resident_defaults(persona, &store).unwrap().domains();

    assert!(!approve(root.path()).status.success());
    assert_eq!(domains(), ["personal-facts"]);

    // The persona index reads only which wallets exist.
    let wallet = sporran::wallet_store::persona_wallet_path(root.path(), persona);
    std::fs::create_dir_all(wallet.parent().unwrap()).unwrap();
    std::fs::write(wallet, b"{}").unwrap();
    let approved = approve(root.path());
    assert!(approved.status.success(), "{}", String::from_utf8_lossy(&approved.stderr));
    assert_eq!(domains(), ["divination", "personal-facts"]);
}
