// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Form state for shared birth facts and new natal readings.

use cambium::TextInput;

use crate::civil_time::{
    CivilTimeBasis, MAX_EXPLICIT_OFFSET_SECONDS, OffsetSource, RememberedBasis,
};
use crate::natal::FoldChoice;

/// Where a second-edition reading takes its UTC offset from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum BasisChoice {
    #[default]
    ZoneDatabase,
    ExplicitOffset,
    LocalMeanTime,
}

/// A place chosen from the place search, kept so the saved precision can
/// name it while its coordinates stand as filled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PickedPlace {
    pub(super) source_id: u32,
    pub(super) latitude: String,
    pub(super) longitude: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct NatalState {
    pub(super) birth_notice: String,
    pub(super) details: bool,
    pub(super) selected: Option<String>,
    pub(super) birth_catalog: Option<mere_resident::personal_facts::PersonalFactsCatalog>,
    pub(super) reflection: TextInput,
    pub(super) birth_subject: usize,
    pub(super) birth_revision: usize,
    pub(super) name: TextInput,
    pub(super) date: TextInput,
    pub(super) time: TextInput,
    pub(super) zone: TextInput,
    pub(super) place: TextInput,
    pub(super) place_search: TextInput,
    pub(super) picked_place: Option<PickedPlace>,
    pub(super) latitude: TextInput,
    pub(super) longitude: TextInput,
    pub(super) source: TextInput,
    pub(super) question: TextInput,
    pub(super) fold: TextInput,
    pub(super) house_system: Option<crate::natal_cap::HouseChoice>,
    pub(super) eop: TextInput,
    pub(super) aspects_enabled: bool,
    pub(super) aspect_orbs: [TextInput; 5],
    pub(super) basis: BasisChoice,
    pub(super) accept_pre_1970: bool,
    pub(super) offset: TextInput,
    pub(super) offset_source: OffsetSource,
    pub(super) offset_note: TextInput,
}

impl NatalState {
    pub(super) fn new() -> Self {
        Self {
            birth_notice: String::new(),
            details: false,
            selected: None,
            birth_catalog: None,
            reflection: TextInput::default(),
            birth_subject: 0,
            birth_revision: 0,
            name: TextInput::default(),
            date: TextInput::default(),
            time: TextInput::default(),
            zone: TextInput::default(),
            place: TextInput::default(),
            place_search: TextInput::default(),
            picked_place: None,
            latitude: TextInput::default(),
            longitude: TextInput::default(),
            source: TextInput::default(),
            question: TextInput::default(),
            fold: TextInput::default(),
            house_system: None,
            eop: TextInput::default(),
            aspects_enabled: false,
            aspect_orbs: ["8", "8", "6", "6", "4"].map(TextInput::new),
            basis: BasisChoice::default(),
            accept_pre_1970: false,
            offset: TextInput::default(),
            offset_source: OffsetSource::BirthRecord,
            offset_note: TextInput::default(),
        }
    }

    /// The civil time basis the form describes.
    pub(super) fn civil_time_basis(&self) -> Result<CivilTimeBasis, String> {
        Ok(match self.basis {
            BasisChoice::ZoneDatabase => CivilTimeBasis::ZoneDatabase {
                accept_pre_1970_history: self.accept_pre_1970,
            },
            BasisChoice::LocalMeanTime => CivilTimeBasis::LocalMeanTime {},
            BasisChoice::ExplicitOffset => CivilTimeBasis::ExplicitOffset {
                offset_seconds: offset_seconds(self.offset.text())?,
                source: self.offset_source,
                note: self.offset_note.text().trim().to_string(),
            },
        })
    }

    /// Fill the civil time group from a remembered basis.
    pub(super) fn offer_basis(&mut self, basis: &CivilTimeBasis) {
        match basis {
            CivilTimeBasis::ZoneDatabase {
                accept_pre_1970_history,
            } => {
                self.basis = BasisChoice::ZoneDatabase;
                self.accept_pre_1970 = *accept_pre_1970_history;
            },
            CivilTimeBasis::LocalMeanTime {} => self.basis = BasisChoice::LocalMeanTime,
            CivilTimeBasis::ExplicitOffset {
                offset_seconds,
                source,
                note,
            } => {
                self.basis = BasisChoice::ExplicitOffset;
                self.offset = TextInput::new(offset_text(*offset_seconds));
                self.offset_source = *source;
                self.offset_note = TextInput::new(note.clone());
            },
        }
    }

    /// The birth revision the form has selected.
    pub(super) fn selected_birth(&self) -> Option<&personal_facts::BirthResource> {
        self.birth_catalog
            .as_ref()
            .and_then(|catalog| catalog.births.get(self.birth_revision))
    }

    /// Fill the civil time group and the repeated-time choice from the basis
    /// last used for the selected revision, when there is one.
    pub(super) fn offer_remembered(&mut self, bases: &[RememberedBasis]) {
        let Some(revision) = self.selected_birth().map(|b| b.resource.revision.clone()) else {
            return;
        };
        if let Some(record) = bases.iter().find(|r| r.birth_revision == revision) {
            self.offer_basis(&record.basis);
            self.fold = TextInput::new(fold_text(record.fold));
        }
    }
}

pub(super) fn fold_choice(text: &str) -> Result<FoldChoice, String> {
    match text.trim() {
        "" | "refuse" => Ok(FoldChoice::Refuse),
        "earlier" => Ok(FoldChoice::Earlier),
        "later" => Ok(FoldChoice::Later),
        _ => Err("Choose refuse, earlier or later.".into()),
    }
}

pub(super) fn fold_text(fold: FoldChoice) -> &'static str {
    match fold {
        FoldChoice::Refuse => "refuse",
        FoldChoice::Earlier => "earlier",
        FoldChoice::Later => "later",
    }
}

/// `+05:30`, `-04:56:02` or `5:30` to seconds east of UTC.
pub(super) fn offset_seconds(text: &str) -> Result<i32, String> {
    let text = text.trim();
    let negative = text.starts_with('-');
    let unsigned = text.strip_prefix(['-', '+']).unwrap_or(text);
    let parts = unsigned
        .split(':')
        .map(|part| {
            (!part.is_empty() && part.len() <= 2 && part.bytes().all(|b| b.is_ascii_digit()))
                .then(|| part.parse::<i32>().ok())
                .flatten()
        })
        .collect::<Option<Vec<_>>>()
        .filter(|parts| (2..=3).contains(&parts.len()))
        .ok_or("Write the offset as +HH:MM or +HH:MM:SS east of UTC.")?;
    let (hours, minutes, seconds) = (parts[0], parts[1], parts.get(2).copied().unwrap_or(0));
    if minutes >= 60 || seconds >= 60 {
        return Err("Offset minutes and seconds run from 0 to 59.".into());
    }
    let total = hours * 3600 + minutes * 60 + seconds;
    if total > MAX_EXPLICIT_OFFSET_SECONDS {
        return Err("A supplied offset must be within 16 hours of UTC.".into());
    }
    Ok(if negative { -total } else { total })
}

pub(super) fn offset_text(seconds: i32) -> String {
    let sign = if seconds < 0 { '-' } else { '+' };
    let total = seconds.unsigned_abs();
    let (hours, minutes, rest) = (total / 3600, total / 60 % 60, total % 60);
    if rest == 0 {
        format!("{sign}{hours:02}:{minutes:02}")
    } else {
        format!("{sign}{hours:02}:{minutes:02}:{rest:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets_parse_and_print_both_ways() {
        assert_eq!(offset_seconds("+05:30"), Ok(19_800));
        assert_eq!(offset_seconds("5:30"), Ok(19_800));
        assert_eq!(offset_seconds("-04:56:02"), Ok(-17_762));
        assert_eq!(offset_seconds("+16:00"), Ok(57_600));
        assert!(offset_seconds("+16:00:01").is_err());
        assert!(offset_seconds("+05:60").is_err());
        assert!(offset_seconds("0530").is_err());
        assert!(offset_seconds("+5:3:1:2").is_err());
        for seconds in [19_800, -17_762, 0, 57_600, -12_600] {
            assert_eq!(offset_seconds(&offset_text(seconds)), Ok(seconds));
        }
        assert_eq!(offset_text(-17_762), "-04:56:02");
        assert_eq!(offset_text(0), "+00:00");
    }
}
