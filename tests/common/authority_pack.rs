use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use eidetic::pack::{PackHeader, Part, SignedPack, WASM_COMPONENT};
use mere_resident::authority_guest::{AuthorityReview, GuestStore, POWER, Pin};
use ostiary::app_admission::AppId;
use personae::{IdentityProvider, InMemoryProvider, PersonaId};

pub const TEST_SEED: [u8; 32] = [0xc1; 32];

pub fn guest_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("authority-guest")
}

pub fn build_guest() -> PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT
        .get_or_init(|| {
            let dir = guest_dir();
            let mut cmd = Command::new("cargo");
            cmd.current_dir(&dir)
                .args(["build", "--release", "--target", "wasm32-wasip2"]);
            for (key, _) in std::env::vars() {
                if key == "CARGO_HOME" || key == "CARGO_BUILD_JOBS" {
                    continue;
                }
                if key.starts_with("CARGO")
                    || key.starts_with("RUSTC")
                    || key.starts_with("RUSTUP")
                    || key == "RUSTFLAGS"
                    || key == "RUSTDOCFLAGS"
                    || key == "TARGET"
                {
                    cmd.env_remove(key);
                }
            }
            let status = cmd.status().expect("run cargo for the authority guest");
            assert!(
                status.success(),
                "the authority guest did not build; run by hand: cd authority-guest && cargo build --release --target wasm32-wasip2"
            );
            let wasm = dir.join("target/wasm32-wasip2/release/cleromancy_authority_guest.wasm");
            assert!(wasm.exists(), "{} is missing", wasm.display());
            wasm
        })
        .clone()
}

pub fn sign(component: &[u8], seed: [u8; 32], version: &str) -> (Vec<u8>, String) {
    let author = InMemoryProvider::from_seed(seed);
    let mut header = PackHeader::participant(
        "https://mere.computer/packs/cleromancy-divination-authority",
        version,
        env!("CARGO_PKG_LICENSE"),
        "cleromancy-divination-authority",
    );
    header.scopes = vec![POWER.into()];
    header.parts = vec![Part::of(
        "cleromancy-divination-authority.wasm",
        WASM_COMPONENT,
        "application/wasm",
        component,
    )];
    let bytes = SignedPack::seal(&header, author.master_keypair()).expect("seal the pack");
    let hash = SignedPack::open(&bytes).expect("reopen the pack").address.to_hex();
    (bytes, hash)
}

pub fn install_divination_guest(shared_root: &Path, persona: PersonaId) -> Pin {
    let component = std::fs::read(build_guest()).expect("read the guest component");
    let (pack, hash) = sign(&component, TEST_SEED, "0.0.0-test");
    let review = AuthorityReview::prepare(&pack, &hash, &component).expect("the guest verifies");
    assert_eq!(review.domain, "divination");
    review
        .approve(&GuestStore::at(shared_root, persona), AppId::new("cleromancy"), false)
        .expect("the owner approves the guest")
}
