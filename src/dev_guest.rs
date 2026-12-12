// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! `cleromancy dev-approve-guest <shared-root> [persona-uuid]`, for development profiles.
//!
//! Builds the divination guest from `authority-guest/`, signs it with the public test key
//! and approves it into a scratch profile, standing in for the installer. Run it while no
//! resident serves that profile: a resident reads approved guests only when it starts, so
//! one served straight from a new profile refuses with `domain-not-registered: divination`.
//!
//! Only the `dev-guest` feature builds this, and `main.rs` refuses that feature without
//! debug assertions, so no release build can carry it.

use std::ffi::OsString;
use std::path::Path;

#[allow(dead_code)]
#[path = "../tests/common/authority_pack.rs"]
mod authority_pack;

pub const COMMAND: &str = "dev-approve-guest";

/// The person's own profile never takes a guest signed with a public key.
fn is_installed_profile(root: &Path) -> std::io::Result<bool> {
    let Some(installed) = dirs::data_dir().map(|data| data.join("mere")) else {
        return Ok(false);
    };
    Ok(installed.exists() && installed.canonicalize()? == root.canonicalize()?)
}

pub fn run(arguments: &[OsString]) -> Result<(), Box<dyn std::error::Error>> {
    let (root, persona) = match arguments {
        [_, root] => (Path::new(root), None),
        [_, root, persona] => {
            let uuid = persona.to_str().ok_or("the persona is a UUID")?.parse()?;
            (Path::new(root), Some(personae::PersonaId::from_uuid(uuid)))
        },
        _ => return Err(format!("usage: cleromancy {COMMAND} <shared-root> [persona-uuid]").into()),
    };
    if is_installed_profile(root)? {
        return Err(format!("{} is the installed profile; name a development one", root.display()).into());
    }
    let persona = sporran::wallet_store::resolve_persona(root, persona)?;
    let pin = authority_pack::install_divination_guest(root, persona);
    println!("approved {} guest {} with the public test key", pin.domain, pin.component);
    Ok(())
}
