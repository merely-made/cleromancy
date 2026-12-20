use serde::Serialize;
use serde::de::DeserializeOwned;

use super::NatalReference;

pub trait TimingRecord: Clone + Serialize + DeserializeOwned {
    const FACET: &'static str;
    const PATH: &'static str;
    const TITLE: &'static str;

    fn id(&self) -> &str;
    fn created_at_ms(&self) -> u64;
    fn natal(&self) -> Vec<&NatalReference>;

    fn validate(&self) -> Result<(), String>;

    fn address(&self) -> String {
        format!("cleromancy://{}/{}", Self::PATH, self.id())
    }

    fn title(&self) -> String {
        let names: Vec<&str> = self
            .natal()
            .iter()
            .map(|natal| natal.subject_label.as_str())
            .collect();
        format!("{} for {}", Self::TITLE, names.join(" and "))
    }
}

pub fn identity(record: &impl Serialize) -> String {
    let mut value = serde_json::to_value(record).expect("a serializable record");
    value.as_object_mut().expect("a record").remove("id");
    crate::context::canonical_digest(&value)
}

pub fn sealed(nonce: &str, id: &str, record: &impl Serialize) -> bool {
    nonce.len() == 32 && nonce.bytes().all(|c| c.is_ascii_hexdigit()) && id == identity(record)
}

pub const WORK_LIMIT: u64 = 20_000;

pub fn within_work_limit(work: u64, sealing: bool) -> Result<(), String> {
    let limit = if sealing {
        WORK_LIMIT / 10 * 9
    } else {
        WORK_LIMIT
    };
    if work <= limit {
        Ok(())
    } else {
        Err(format!(
            "This search is too large to store: it needs {}% of the work one record may take. Choose fewer moving points, fewer natal points or a shorter window.",
            work * 100 / WORK_LIMIT
        ))
    }
}
