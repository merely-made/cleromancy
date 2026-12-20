use std::ffi::OsString;
use std::path::Path;

#[allow(dead_code)]
#[path = "../tests/common/authority_pack.rs"]
mod authority_pack;

pub const COMMAND: &str = "dev-approve-guest";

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
