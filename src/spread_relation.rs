use mere::profile::core::{self as core_pack, ids};
use mere::profile::intern::TermId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutRelation {
    pub predicate: TermId,
    pub reversed: bool,
}

const STORED_NAMES: [(&str, TermId, bool); 5] = [
    ("supports", ids::REL_SUPPORTS, false),
    ("contradicts", ids::REL_CONTRADICTS, false),
    ("questions", ids::REL_QUESTIONS, false),
    ("next_step", ids::REL_NEXT_STEP, true),
    ("elaborates", ids::REL_ELABORATES, false),
];

pub fn resolve(text: &str) -> Option<LayoutRelation> {
    if let Some((_, predicate, reversed)) = STORED_NAMES.iter().find(|(name, ..)| *name == text) {
        return Some(LayoutRelation {
            predicate: *predicate,
            reversed: *reversed,
        });
    }
    authored(text).map(|predicate| LayoutRelation {
        predicate,
        reversed: false,
    })
}

pub fn authored(text: &str) -> Option<TermId> {
    let iri = core_pack::expand(text).unwrap_or_else(|| text.to_owned());
    let terms = core_pack::terms();
    (terms.family(&iri) == Some(ids::FAMILY_SEMANTIC))
        .then(|| terms.id(&iri))
        .flatten()
}

pub fn curie(id: TermId) -> String {
    let iri = core_pack::iri(id);
    core_pack::prefixes::PREFIXES
        .iter()
        .filter(|(_, namespace)| iri.starts_with(namespace))
        .max_by_key(|(_, namespace)| namespace.len())
        .map(|(name, namespace)| format!("{name}:{}", &iri[namespace.len()..]))
        .expect("a core prefix covers every core term")
}

pub fn order_key(text: &str) -> (usize, &str) {
    let rank = STORED_NAMES
        .iter()
        .position(|(name, ..)| *name == text)
        .unwrap_or(STORED_NAMES.len());
    (rank, text)
}

pub fn verb(predicate: TermId) -> String {
    kernel::workspace::relation_label(Some(predicate), false).to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_names_curies_and_iris_resolve_to_one_id() {
        let iri = core_pack::iri(ids::REL_SUPPORTS);
        for text in ["supports", "rel:supports", iri] {
            assert_eq!(
                resolve(text).map(|kind| kind.predicate),
                Some(ids::REL_SUPPORTS),
                "{text}"
            );
        }
        assert_eq!(curie(ids::REL_SUPPORTS), "rel:supports");
        assert_eq!(
            authored("supports"),
            None,
            "old names are read, not authored"
        );
        assert_eq!(
            authored("rel:containment.domain"),
            None,
            "a layout relation is semantic"
        );
        assert_eq!(authored("rel:no-such-term"), None);
        let next = resolve("next_step").unwrap();
        assert_eq!((next.predicate, next.reversed), (ids::REL_NEXT_STEP, true));
        assert!(!resolve(&curie(ids::REL_NEXT_STEP)).unwrap().reversed);
    }

    #[test]
    fn a_narrative_verb_is_the_lowercased_pack_label() {
        assert_eq!(verb(ids::REL_NEXT_STEP), "leads to");
        assert_eq!(verb(ids::REL_ELABORATES), "elaborates on");
        assert_eq!(verb(ids::REL_QUESTIONS), "questions");
    }

    #[test]
    fn old_names_keep_their_old_canonical_order() {
        let mut names = [
            "elaborates",
            "next_step",
            "supports",
            "questions",
            "contradicts",
        ];
        names.sort_by_key(|name| order_key(name));
        assert_eq!(
            names,
            [
                "supports",
                "contradicts",
                "questions",
                "next_step",
                "elaborates"
            ]
        );
        assert!(order_key("elaborates") < order_key("rel:contradicts"));
    }
}
