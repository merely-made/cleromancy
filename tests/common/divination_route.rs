// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A `divination` mere served on an in-process route with the owner-approved
//! authority guest installed, shared by the natal and chart guest tests. The
//! including test declares `fixture_wallet` and `common::authority_pack`.

use std::collections::BTreeMap;
pub(crate) use std::sync::Arc;

use crate::common::authority_pack::install_divination_guest;

pub(crate) use chirograph::IntentResult;
use chirograph::{
    IntentInvocation, PortableCardV1, ProjectionSession, ProjectionSnapshot, ResourceRequest,
};
use djinn::door::app_admission::{AllowedAppRoutes, AppRouteGrants};
pub(crate) use graphshell_endpoint::IntentSink;
use graphshell_endpoint::{PresentationSource, ProjectionCatalog, ProjectionSource};
use graphshell_host::endpoint_catalog::{ResidentEndpointCatalog, ResidentEndpointSession};
use graphshell_host::lifecycle::AdmittedEndpointContext;
use mere_overmap::wire::{self as session_item, ApplyEditsV1};
use mere_resident::door::app_broker::AppEndpointCatalog;
use mere_resident::resident_mere::{MereRoutes, mere_route_id};
use mere_resident::resident_reservoir::{
    EnsureMereV1, RESERVOIR_ENSURE_MERE_INTENT, RESIDENT_RESERVOIR_ROUTE, ResidentReservoir,
};
use ostiary::app_admission::AppId;
#[allow(unused_imports)] // natal_authority_guest only
pub(crate) use pandect::mere_dir;
use personae::PersonaId;
use sceno::InstanceId;

pub(crate) const DOMAIN: &str = "divination";

/// Reservoir custody over an ephemeral in-memory vault.
pub(crate) fn custody(
    shared_root: &std::path::Path,
) -> mere_resident::reservoir_custody::ReservoirCustody {
    use castellan::custody::{IdentityVault, InMemoryStorage, Profile};
    let profile = Profile::new(
        personae::ProfileId("natal-fixture".into()),
        "Natal fixture",
        personae::Ed25519Keypair::from_seed(MASTER_SEED),
    );
    let host = Arc::new(castellan::authority::PersonaeHost::new(
        IdentityVault::with_profile(InMemoryStorage::new(), profile),
        None,
        dramatis::view::VaultProtectionView::Ephemeral,
    ));
    mere_resident::reservoir_custody::ReservoirCustody::new(
        host,
        shared_root.to_path_buf(),
        persona(),
    )
}

pub(crate) const MASTER_SEED: [u8; 32] = [0x4e; 32];

pub(crate) fn persona() -> PersonaId {
    crate::fixture_wallet::chain_root(MASTER_SEED).persona_id()
}

pub(crate) fn context(app: &str) -> AdmittedEndpointContext {
    AdmittedEndpointContext::new(ProjectionSession("v1:test".into()), [0x2b; 32])
        .with_application(app)
}

pub(crate) struct Fixture {
    pub(crate) _root: tempfile::TempDir,
    pub(crate) reservoir: ResidentReservoir,
    pub(crate) _routes: MereRoutes,
    pub(crate) catalog: AppEndpointCatalog,
    pub(crate) route: String,
}

impl Fixture {
    pub(crate) async fn attach(&self, app: &str) -> ResidentEndpointSession {
        self.catalog
            .update(|catalog| catalog.open(&self.route, &context(app)))
            .await
            .unwrap()
    }
}

/// A `divination` mere served by Mere's defaults plus the approved guest.
pub(crate) async fn fixture() -> Fixture {
    let root = tempfile::tempdir().unwrap();
    install_divination_guest(root.path(), persona());
    crate::fixture_wallet::provision(root.path(), crate::fixture_wallet::chain_root(MASTER_SEED));
    let reservoir = ResidentReservoir::open(root.path(), custody(root.path()))
        .await
        .unwrap();
    let catalog = AppEndpointCatalog::new(ResidentEndpointCatalog::new());
    let grants = AppRouteGrants::new(AllowedAppRoutes::none());
    let declaration = mere_resident::resident_reservoir::mere_client_declaration();
    mere_resident::applications::install(
        &grants,
        ["turnstone", "knot-editor"]
            .map(|app| mere_resident::applications::grant_for(&AppId::new(app), &declaration, None))
            .to_vec(),
    );
    let routes = MereRoutes::new(
        root.path().to_path_buf(),
        persona(),
        catalog.clone(),
        grants,
    )
    .with_resident_defaults()
    .unwrap();
    catalog
        .update(|catalog| reservoir.register(catalog, Some(routes.clone())))
        .await
        .unwrap();
    let mut door = catalog
        .update(|catalog| catalog.open(RESIDENT_RESERVOIR_ROUTE, &context("turnstone")))
        .await
        .unwrap();
    let request = door.describe().projections.remove(0).request;
    let listed = door.snapshot(request).unwrap();
    let ensure = IntentInvocation {
        session: listed.session.clone(),
        target: InstanceId(0),
        observed_epoch: listed.scene.epoch,
        observed_revision: listed.scene.revision,
        intent: RESERVOIR_ENSURE_MERE_INTENT.into(),
        payload: chirograph::wire::encode(&EnsureMereV1::new(DOMAIN)).unwrap(),
    };
    assert_eq!(door.invoke(ensure).unwrap(), IntentResult::Accepted);
    Fixture {
        _root: root,
        reservoir,
        _routes: routes,
        catalog,
        route: mere_route_id(DOMAIN),
    }
}

pub(crate) fn session_tree_bytes(path: &std::path::Path) -> BTreeMap<std::path::PathBuf, Vec<u8>> {
    fn visit(
        root: &std::path::Path,
        path: &std::path::Path,
        files: &mut BTreeMap<std::path::PathBuf, Vec<u8>>,
    ) {
        for entry in std::fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(root, &path, files);
            } else {
                files.insert(
                    path.strip_prefix(root).unwrap().to_path_buf(),
                    std::fs::read(path).unwrap(),
                );
            }
        }
    }
    let mut files = BTreeMap::new();
    visit(path, path, &mut files);
    files
}

pub(crate) fn projection(
    session: &mut ResidentEndpointSession,
    index: usize,
) -> ProjectionSnapshot {
    let request = session.describe().projections[index].request.clone();
    session.snapshot(request).unwrap()
}

pub(crate) fn graph(session: &mut ResidentEndpointSession) -> ProjectionSnapshot {
    projection(session, 1)
}

pub(crate) fn session_item_of(snapshot: &ProjectionSnapshot) -> InstanceId {
    snapshot
        .scene
        .active_items_in_order()
        .into_iter()
        .find_map(|(instance, item)| {
            snapshot.scene.tables.sources[item.source.0 as usize]
                .as_ref()
                .filter(|source| source.adapter == session_item::SESSION_ITEM_SOURCE)
                .map(|_| instance)
        })
        .expect("the resident graph shows the session item")
}

pub(crate) fn on_item(
    snapshot: &ProjectionSnapshot,
    intent: &str,
    payload: Vec<u8>,
) -> IntentInvocation {
    IntentInvocation {
        session: snapshot.session.clone(),
        target: session_item_of(snapshot),
        observed_epoch: snapshot.scene.epoch,
        observed_revision: snapshot.scene.revision,
        intent: intent.into(),
        payload,
    }
}

pub(crate) fn apply(
    snapshot: &ProjectionSnapshot,
    edits: Vec<kernel::graph::CapturedDelta>,
) -> IntentInvocation {
    on_item(
        snapshot,
        session_item::APPLY_EDITS_INTENT,
        chirograph::wire::encode(&ApplyEditsV1::new(edits)).unwrap(),
    )
}

pub(crate) fn disclosed_graph(
    session: &mut impl PresentationSource<Error: std::fmt::Debug>,
    snapshot: &ProjectionSnapshot,
) -> session_item::SessionGraphV1 {
    let offer = &snapshot
        .presentation
        .offers_for(session_item_of(snapshot))
        .unwrap()[0];
    let card = session
        .resource(ResourceRequest {
            session: snapshot.session.clone(),
            resource: offer.resource,
        })
        .unwrap();
    assert!(card.has_valid_address());
    let card: PortableCardV1 = serde_json::from_slice(&card.bytes).unwrap();
    let graph = session
        .resource(ResourceRequest {
            session: snapshot.session.clone(),
            resource: card.media[0],
        })
        .unwrap();
    assert!(graph.has_valid_address());
    serde_json::from_slice(&graph.bytes).unwrap()
}
