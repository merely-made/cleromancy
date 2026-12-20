use crate::context::canonical_digest;
use crate::field::{Candidate, Field};
use crate::reading::{Reading, Receipt};

pub(crate) fn seal(field: &Field, candidate: &Candidate, receipt: Receipt) -> Reading {
    let id = canonical_digest(&(&field.system, &candidate.id, &receipt));
    let schema = if receipt.shuffle.is_some() {
        "cleromancy.reading/v3"
    } else if receipt.enrichment.is_some() {
        "cleromancy.reading/v2"
    } else {
        "cleromancy.reading/v1"
    };
    Reading {
        schema: schema.to_string(),
        id,
        system: field.system.clone(),
        candidate_id: candidate.id.clone(),
        title: candidate.title.clone(),
        interpretation: candidate.interpretation.clone(),
        receipt,
    }
}
