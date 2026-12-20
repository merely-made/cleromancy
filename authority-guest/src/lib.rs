wit_bindgen::generate!({
    path: "wit",
    world: "authority-guest",
});

use exports::mere::script::domain_authority::{Claim, Guest};
use ::kernel::graph::{Graph, NodeFacetStore};
use serde::Deserialize;

const VERSION: &str = "v1";

pub const GRAPH_FORMAT: &str = "mere.graph-snapshot-and-facets/json";

#[derive(Deserialize)]
struct Candidate<S> {
    snapshot: S,
    facets: NodeFacetStore,
}

pub fn restore(candidate: &[u8]) -> Result<Graph, String> {
    let Candidate { snapshot, facets } =
        serde_json::from_slice::<Candidate<_>>(candidate).map_err(|error| format!("candidate: {error}"))?;
    let mut graph =
        Graph::try_from_snapshot(&snapshot).map_err(|error| format!("candidate: {error}"))?;
    graph
        .install_facets(facets)
        .map_err(|error| format!("candidate facets: {error:?}"))?;
    Ok(graph)
}

struct Divination;

impl Guest for Divination {
    fn describe() -> Claim {
        Claim {
            domain: "divination".into(),
            version: VERSION.into(),
            graph_format: GRAPH_FORMAT.into(),
            admission: true,
        }
    }

    fn validate(candidate: Vec<u8>) -> Result<(), String> {
        let graph = restore(&candidate)?;
        cleromancy::recompute::without_recomputation(|| {
            cleromancy::host::validate_divination_graph(&graph)
        })
        .map_err(|error| error.to_string())
    }

    fn admit(before: Vec<u8>, after: Vec<u8>) -> Result<(), String> {
        let (before, after) = (restore(&before)?, restore(&after)?);
        cleromancy::host::admit_divination_graph(&before, &after).map_err(|error| error.to_string())
    }
}

export!(Divination);
