// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! One civil birth date and time to one instant, with where its offset came
//! from. The zone database, an offset the person supplies and local mean
//! time are the three bases; none is substituted for another.

use chrono::{LocalResult, NaiveDate, NaiveDateTime, Offset, TimeZone};
use chrono_tz::OffsetName;
use serde::{Deserialize, Serialize};

use crate::natal::FoldChoice;

/// The calendar a recorded birth date is read in.
pub const PROLEPTIC_GREGORIAN: &str = "proleptic Gregorian, as recorded";
/// The widest offset a person may supply, sixteen hours either way.
pub const MAX_EXPLICIT_OFFSET_SECONDS: i32 = 57_600;
/// The first instant a chart accepts, 1885-01-01T00:00:00Z.
pub const FIRST_CHART_UNIX_MILLISECONDS: i64 = -2_682_288_000_000;
/// The first instant past the chart range, 2099-01-01T00:00:00Z. Pluto's
/// series ends at Julian year 2099.0.
pub const END_CHART_UNIX_MILLISECONDS: i64 = 4_070_908_800_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CivilTimeBasis {
    /// Resolve the recorded IANA zone through the zone database.
    ZoneDatabase { accept_pre_1970_history: bool },
    /// The person supplies the offset in force at the birth.
    ExplicitOffset {
        offset_seconds: i32,
        source: OffsetSource,
        note: String,
    },
    /// The birthplace's local mean time, 240 seconds per degree of longitude.
    /// A struct variant so that strict decoding refuses unknown fields.
    LocalMeanTime {},
}

impl Default for CivilTimeBasis {
    fn default() -> Self {
        Self::ZoneDatabase {
            accept_pre_1970_history: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OffsetSource {
    BirthRecord,
    HistoricalAtlas,
    StatedByPerson,
    Other,
}

impl OffsetSource {
    pub const ALL: [Self; 4] = [
        Self::BirthRecord,
        Self::HistoricalAtlas,
        Self::StatedByPerson,
        Self::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::BirthRecord => "birth record",
            Self::HistoricalAtlas => "historical atlas",
            Self::StatedByPerson => "stated by the person",
            Self::Other => "other",
        }
    }
}

/// Which part of a zone's history the zone database answered from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ZoneEra {
    From1970,
    Before1970,
    LocalMeanTimeRow,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum OffsetProvenance {
    ZoneDatabase {
        zone: String,
        tzdb: String,
        era: ZoneEra,
        fold: FoldChoice,
    },
    Explicit {
        source: OffsetSource,
        note: String,
    },
    LocalMeanTime {
        longitude_microdegrees: i32,
    },
    /// An unknown time with no zone or offset: a window end at the furthest
    /// offset in civil use.
    AnyZone {},
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolvedInstant {
    pub utc: String,
    pub unix_milliseconds: i64,
    pub offset_seconds: i32,
    pub calendar: String,
    pub provenance: OffsetProvenance,
}

impl ResolvedInstant {
    /// Whether the instant lies in the range a chart accepts.
    pub fn in_chart_range(&self) -> bool {
        (FIRST_CHART_UNIX_MILLISECONDS..END_CHART_UNIX_MILLISECONDS)
            .contains(&self.unix_milliseconds)
    }

    /// The zone database label this instant was resolved under, if any.
    pub fn tzdb(&self) -> Option<&str> {
        match &self.provenance {
            OffsetProvenance::ZoneDatabase { tzdb, .. } => Some(tzdb),
            _ => None,
        }
    }

    /// The same resolution under another zone database label.
    pub fn relabelled(&self, label: &str) -> Self {
        let mut value = self.clone();
        if let OffsetProvenance::ZoneDatabase { tzdb, .. } = &mut value.provenance {
            *tzdb = label.to_string();
        }
        value
    }
}

pub const CIVIL_TIME_BASIS_FACET: &str = "cleromancy.civil-time-basis/v1";

/// The last basis used for one birth revision, so the form can offer it again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RememberedBasis {
    pub schema: String,
    pub birth_revision: String,
    pub basis: CivilTimeBasis,
    pub fold: FoldChoice,
    pub saved_at_ms: u64,
}

impl RememberedBasis {
    pub fn address(birth_revision: &str) -> String {
        format!("cleromancy://civil-time-basis/{birth_revision}")
    }

    /// # Errors
    ///
    /// An unknown schema, an unusable revision, or a supplied offset the
    /// resolver would refuse.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != CIVIL_TIME_BASIS_FACET {
            return Err("Unknown civil time basis schema".into());
        }
        if self.birth_revision.is_empty()
            || !self
                .birth_revision
                .bytes()
                .all(|b| b.is_ascii_graphic() && b != b'/')
        {
            return Err("A remembered basis needs its birth revision".into());
        }
        if let CivilTimeBasis::ExplicitOffset {
            offset_seconds,
            note,
            ..
        } = &self.basis
            && (offset_seconds.unsigned_abs() > MAX_EXPLICIT_OFFSET_SECONDS.unsigned_abs()
                || note.trim().is_empty())
        {
            return Err("A remembered offset needs a note and at most 16 hours".into());
        }
        Ok(())
    }
}

/// The civil fields a resolution reads.
#[derive(Clone, Copy, Debug)]
pub struct CivilBirth<'a> {
    pub local: NaiveDateTime,
    pub zone: Option<&'a str>,
    pub longitude_microdegrees: Option<i32>,
}

impl<'a> CivilBirth<'a> {
    /// The recorded date at a given time of day.
    ///
    /// # Errors
    ///
    /// A date or time that does not exist in the proleptic Gregorian calendar.
    pub fn from_facts(
        facts: &'a dramatis::birth::BirthFacts,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Result<Self, String> {
        let local = NaiveDate::from_ymd_opt(
            facts.date.year,
            facts.date.month.into(),
            facts.date.day.into(),
        )
        .and_then(|date| date.and_hms_opt(hour.into(), minute.into(), second.into()))
        .ok_or("Invalid civil birth time")?;
        Ok(Self {
            local,
            zone: facts.timezone.as_deref(),
            longitude_microdegrees: facts
                .place
                .as_ref()
                .and_then(|place| place.longitude_microdegrees),
        })
    }
}

/// Local mean time offset for an east-positive longitude, rounded to a second.
pub fn local_mean_offset_seconds(longitude_microdegrees: i32) -> i32 {
    (f64::from(longitude_microdegrees) * 240.0 / 1e6).round() as i32
}

/// Resolve one civil time on one basis. A gap, an unconfirmed fold, an
/// unconfirmed zone history before 1970 and a missing input are refused.
///
/// # Errors
///
/// Each refusal above, with the reason the form shows.
pub fn resolve(
    birth: &CivilBirth<'_>,
    basis: &CivilTimeBasis,
    fold: FoldChoice,
) -> Result<ResolvedInstant, String> {
    let (offset_seconds, provenance) = match basis {
        CivilTimeBasis::ZoneDatabase {
            accept_pre_1970_history,
        } => zone_offset(birth, *accept_pre_1970_history, fold)?,
        CivilTimeBasis::ExplicitOffset {
            offset_seconds,
            source,
            note,
        } => {
            if !(-MAX_EXPLICIT_OFFSET_SECONDS..=MAX_EXPLICIT_OFFSET_SECONDS)
                .contains(offset_seconds)
            {
                return Err("A supplied offset must be within 16 hours of UTC.".into());
            }
            if note.trim().is_empty() {
                return Err("Say where the supplied offset comes from in its note.".into());
            }
            (
                *offset_seconds,
                OffsetProvenance::Explicit {
                    source: *source,
                    note: note.clone(),
                },
            )
        },
        CivilTimeBasis::LocalMeanTime {} => {
            let longitude = birth
                .longitude_microdegrees
                .ok_or("Local mean time needs the recorded birthplace longitude.")?;
            (
                local_mean_offset_seconds(longitude),
                OffsetProvenance::LocalMeanTime {
                    longitude_microdegrees: longitude,
                },
            )
        },
    };
    let unix_milliseconds =
        birth.local.and_utc().timestamp_millis() - i64::from(offset_seconds) * 1000;
    let utc = chrono::DateTime::from_timestamp_millis(unix_milliseconds)
        .ok_or("The resolved instant is outside the calendar's range.")?;
    Ok(ResolvedInstant {
        utc: utc.to_rfc3339(),
        unix_milliseconds,
        offset_seconds,
        calendar: PROLEPTIC_GREGORIAN.into(),
        provenance,
    })
}

fn zone_offset(
    birth: &CivilBirth<'_>,
    accept_pre_1970_history: bool,
    fold: FoldChoice,
) -> Result<(i32, OffsetProvenance), String> {
    let zone = birth.zone.ok_or(
        "The zone database needs a recorded IANA timezone. Supply the offset in force at the birth, or use local mean time.",
    )?;
    let tz: chrono_tz::Tz = zone
        .parse()
        .map_err(|_| format!("Unknown IANA timezone {zone}"))?;
    let resolved = match tz.from_local_datetime(&birth.local) {
        LocalResult::Single(value) => value,
        LocalResult::None => return Err(
            "This civil time falls in a timezone gap; correct the source time rather than shifting it automatically."
                .into(),
        ),
        LocalResult::Ambiguous(earlier, later) => match fold {
            FoldChoice::Earlier => earlier,
            FoldChoice::Later => later,
            FoldChoice::Refuse => return Err(
                "This civil time occurs twice. Explicitly choose the earlier or later occurrence."
                    .into(),
            ),
        },
    };
    let era = if resolved.offset().abbreviation() == Some("LMT") {
        ZoneEra::LocalMeanTimeRow
    } else if birth.local.date() < NaiveDate::from_ymd_opt(1970, 1, 1).expect("valid date") {
        ZoneEra::Before1970
    } else {
        ZoneEra::From1970
    };
    if era != ZoneEra::From1970 && !accept_pre_1970_history {
        return Err(match era {
            ZoneEra::LocalMeanTimeRow => format!(
                "The zone database gives only local mean time for {zone} on this date. Confirm it, supply the offset in force at the birth, or use local mean time from the birthplace."
            ),
            _ => format!(
                "Before 1970 the zone database's history for {zone} may be another city's. Confirm it, supply the offset in force at the birth, or use local mean time."
            ),
        });
    }
    Ok((
        resolved.offset().fix().local_minus_utc(),
        OffsetProvenance::ZoneDatabase {
            zone: zone.to_string(),
            tzdb: chrono_tz::IANA_TZDB_VERSION.into(),
            era,
            fold,
        },
    ))
}

pub mod window;

#[cfg(test)]
#[path = "civil_time/tests.rs"]
mod tests;
