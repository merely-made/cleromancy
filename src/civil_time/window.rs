use chrono::{Days, LocalResult, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, TimeZone};
use dramatis::birth::{BirthFacts, BirthTime};
use serde::{Deserialize, Serialize};

use super::{CivilBirth, CivilTimeBasis, OffsetProvenance, PROLEPTIC_GREGORIAN, ResolvedInstant};
use crate::natal::FoldChoice;

pub const EARLIEST_OFFSET_SECONDS: i32 = 14 * 3600;
pub const LATEST_OFFSET_SECONDS: i32 = -12 * 3600;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeWindow {
    pub start: ResolvedInstant,
    pub end: ResolvedInstant,
    pub basis: WindowBasis,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum WindowBasis {
    CivilDay {},
    CivilDayAnyZone {},
    Approximate { uncertainty_seconds: u32 },
}

impl TimeWindow {
    pub fn duration_milliseconds(&self) -> i64 {
        self.end.unix_milliseconds - self.start.unix_milliseconds
    }

    pub fn in_chart_range(&self) -> bool {
        self.start.in_chart_range() && self.end.unix_milliseconds <= super::END_CHART_UNIX_MILLISECONDS
    }

    pub fn relabelled(&self, label: &str) -> Self {
        Self {
            start: self.start.relabelled(label),
            end: self.end.relabelled(label),
            basis: self.basis.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowResolution {
    Window {
        window: Box<TimeWindow>,
        stated: Option<ResolvedInstant>,
    },
    Missing { reason: String },
}

pub fn resolve_window(
    facts: &BirthFacts,
    basis: &CivilTimeBasis,
    fold: FoldChoice,
) -> Result<WindowResolution, String> {
    let date = NaiveDate::from_ymd_opt(
        facts.date.year,
        facts.date.month.into(),
        facts.date.day.into(),
    )
    .ok_or("Invalid civil birth date")?;
    let civil = |local: NaiveDateTime| CivilBirth {
        local,
        zone: facts.timezone.as_deref(),
        longitude_microdegrees: facts
            .place
            .as_ref()
            .and_then(|place| place.longitude_microdegrees),
    };
    match facts.time {
        BirthTime::Known { .. } => Err("A known birth time has an instant, not a window".into()),
        BirthTime::Approximate {
            hour,
            minute,
            second,
            uncertainty_seconds,
        } => {
            let stated = date
                .and_hms_opt(hour.into(), minute.into(), second.into())
                .ok_or("Invalid civil birth time")?;
            let radius = TimeDelta::seconds(uncertainty_seconds.into());
            let window = Box::new(TimeWindow {
                start: super::resolve(&civil(stated - radius), basis, fold)?,
                end: super::resolve(&civil(stated + radius), basis, fold)?,
                basis: WindowBasis::Approximate {
                    uncertainty_seconds,
                },
            });
            Ok(WindowResolution::Window {
                window,
                stated: Some(super::resolve(&civil(stated), basis, fold)?),
            })
        },
        BirthTime::Unknown => {
            let midnight = date.and_time(NaiveTime::MIN);
            let next = date
                .checked_add_days(Days::new(1))
                .ok_or("Invalid civil birth date")?
                .and_time(NaiveTime::MIN);
            if offset_unknown(&civil(midnight), basis) {
                return Ok(WindowResolution::Window {
                    window: Box::new(TimeWindow {
                        start: any_zone(midnight, EARLIEST_OFFSET_SECONDS)?,
                        end: any_zone(next, LATEST_OFFSET_SECONDS)?,
                        basis: WindowBasis::CivilDayAnyZone {},
                    }),
                    stated: None,
                });
            }
            let missing = || WindowResolution::Missing {
                reason: format!(
                    "The date {date} does not exist in {}: the zone skipped it.",
                    facts.timezone.as_deref().unwrap_or("this zone")
                ),
            };
            let (Some(start), Some(end)) = (
                first_at_or_after(&civil, midnight, basis)?,
                first_at_or_after(&civil, next, basis)?,
            ) else {
                return Ok(missing());
            };
            if start.unix_milliseconds >= end.unix_milliseconds {
                return Ok(missing());
            }
            Ok(WindowResolution::Window {
                window: Box::new(TimeWindow {
                    start,
                    end,
                    basis: WindowBasis::CivilDay {},
                }),
                stated: None,
            })
        },
    }
}

fn offset_unknown(civil: &CivilBirth<'_>, basis: &CivilTimeBasis) -> bool {
    match basis {
        CivilTimeBasis::ZoneDatabase { .. } => civil.zone.is_none(),
        CivilTimeBasis::LocalMeanTime {} => civil.longitude_microdegrees.is_none(),
        CivilTimeBasis::ExplicitOffset { .. } => false,
    }
}

fn any_zone(local: NaiveDateTime, offset_seconds: i32) -> Result<ResolvedInstant, String> {
    let unix_milliseconds =
        local.and_utc().timestamp_millis() - i64::from(offset_seconds) * 1000;
    let utc = chrono::DateTime::from_timestamp_millis(unix_milliseconds)
        .ok_or("The resolved instant is outside the calendar's range.")?;
    Ok(ResolvedInstant {
        utc: utc.to_rfc3339(),
        unix_milliseconds,
        offset_seconds,
        calendar: PROLEPTIC_GREGORIAN.into(),
        provenance: OffsetProvenance::AnyZone {},
    })
}

fn first_at_or_after<'a>(
    civil: &impl Fn(NaiveDateTime) -> CivilBirth<'a>,
    midnight: NaiveDateTime,
    basis: &CivilTimeBasis,
) -> Result<Option<ResolvedInstant>, String> {
    let zone = match (basis, civil(midnight).zone) {
        (CivilTimeBasis::ZoneDatabase { .. }, Some(zone)) => zone,
        _ => return super::resolve(&civil(midnight), basis, FoldChoice::Earlier).map(Some),
    };
    let tz: chrono_tz::Tz = zone
        .parse()
        .map_err(|_| format!("Unknown IANA timezone {zone}"))?;
    for minute in 0..2 * 24 * 60 {
        let local = midnight + TimeDelta::minutes(minute);
        if !matches!(tz.from_local_datetime(&local), LocalResult::None) {
            return super::resolve(&civil(local), basis, FoldChoice::Earlier).map(Some);
        }
    }
    Ok(None)
}
