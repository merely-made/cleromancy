// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Approve the divination authority guest into a public synthetic fixture, for headed runs.
//!
//! `install_test_guest <isolated-root> <persona-uuid>` builds the guest, signs it with the
//! public test seed and approves it into `<isolated-root>/shared`'s guest store. It refuses
//! a root without the public synthetic marker, so it never touches a real persona's store.
//!
//! A fresh fixture needs it between the resident's `new` and `reopen` starts: the resident
//! registers `divination` only from guests already approved when it starts, so a fixture
//! served straight from `new` refuses the domain (`domain-not-registered: divination`).

#[allow(dead_code)]
#[path = "../tests/common/authority_pack.rs"]
mod authority_pack;

const MARKER: &[u8] = b"cleromancy-c1 public synthetic fixture/v1\n";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    assert_eq!(
        args.len(),
        2,
        "usage: install_test_guest <isolated-root> <persona-uuid>"
    );
    let root = std::path::PathBuf::from(&args[0]);
    let marker = std::fs::read(root.join(".c1-public-synthetic")).unwrap_or_default();
    assert_eq!(marker, MARKER, "only a marked public synthetic fixture takes a test guest");
    let uuid = uuid::Uuid::parse_str(&args[1]).expect("the persona is a UUID");
    let pin = authority_pack::install_divination_guest(
        &root.join("shared"),
        personae::PersonaId::from_uuid(uuid),
    );
    println!("approved {} guest {}", pin.domain, pin.component);
}
