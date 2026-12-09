// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

//! Terrestrial Time and UT1 for a civil universal-time label, 1885 to 2099.
//!
//! From 1972-01-01 the label is UTC. TT follows the IERS leap-second table
//! through hifitime exactly as [`JulianDate::from_epoch`] does, and UT1 is the
//! label plus a caller-supplied observed `UT1 - UTC`, or the label itself.
//! After hifitime's table ends, TT minus UTC holds at its last value.
//!
//! Before 1972 the label is civil universal time (GMT), which had no leap
//! seconds to apply. UT1 is taken as the label, and TT is UT1 plus delta-T
//! from the Espenak and Meeus polynomials evaluated at a continuous decimal
//! year. An observed offset is refused there: there was no UTC to offset.

use std::fmt;

use foundation::{JulianDate, Model, ScaleAwareEpoch, TerrestrialTime, TimeOffset, UniversalTime1};

/// TT and UT1 from a UTC label through the IERS leap-second table.
pub const UTC_LEAP_SECOND_SCALE: Model = Model::new("UTC with IERS leap seconds via hifitime", "1");

/// TT from a civil universal-time label plus modelled delta-T.
pub const UNIVERSAL_TIME_DELTA_T: Model = Model::new(
    "civil universal time plus Espenak-Meeus delta-T at a continuous decimal year",
    "1",
);

/// Unix milliseconds at 1972-01-01T00:00:00, when UTC gained leap seconds.
pub const UTC_LEAP_ERA_START_UNIX_MILLISECONDS: i64 = 63_072_000_000;

/// Unix milliseconds at 1885-01-01T00:00, the first supported label.
pub const FIRST_SUPPORTED_UNIX_MILLISECONDS: i64 = -2_682_288_000_000;

/// Unix milliseconds at 2100-01-01T00:00, the first label after the range.
pub const END_SUPPORTED_UNIX_MILLISECONDS: i64 = 4_102_444_800_000;

const J2000_JD: f64 = 2_451_545.0;
const UNIX_EPOCH_JD: f64 = 2_440_587.5;
const MILLISECONDS_PER_DAY: i64 = 86_400_000;
const TT_MINUS_TAI_SECONDS: f64 = 32.184;

/// How UT1 was obtained for a set of scales.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ut1Basis {
    /// UT1 was taken equal to the UTC label; no observed offset was supplied.
    TakenAsUtc,
    /// UT1 is the UTC label plus this observed `UT1 - UTC`.
    Observed(TimeOffset),
    /// The label precedes UTC; UT1 was taken as the civil universal time.
    CivilUniversalTime,
}

/// TT and UT1 for one civil universal-time label, with their basis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scales {
    tt: JulianDate<TerrestrialTime>,
    ut1: JulianDate<UniversalTime1>,
    tt_minus_ut: TimeOffset,
    model: Model,
    ut1_basis: Ut1Basis,
}

impl Scales {
    pub fn tt(self) -> JulianDate<TerrestrialTime> {
        self.tt
    }

    pub fn ut1(self) -> JulianDate<UniversalTime1> {
        self.ut1
    }

    /// TT minus the label: TT minus UTC from 1972, delta-T before.
    pub fn tt_minus_ut(self) -> TimeOffset {
        self.tt_minus_ut
    }

    /// [`UTC_LEAP_SECOND_SCALE`] or [`UNIVERSAL_TIME_DELTA_T`].
    pub fn model(self) -> Model {
        self.model
    }

    pub fn ut1_basis(self) -> Ut1Basis {
        self.ut1_basis
    }
}

/// A label the time scales cannot honestly convert.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScaleError {
    /// The label falls outside 1885-01-01 to 2099-12-31.
    OutsideSupportedRange { unix_milliseconds: i64 },
    /// An observed `UT1 - UTC` was supplied for a label before 1972.
    ObservedOffsetBeforeUtc,
}

impl fmt::Display for ScaleError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            ScaleError::OutsideSupportedRange { unix_milliseconds } => write!(
                formatter,
                "the label at Unix millisecond {} is outside 1885-01-01 to 2099-12-31",
                unix_milliseconds
            ),
            ScaleError::ObservedOffsetBeforeUtc => {
                formatter.write_str("an observed UT1-UTC offset needs a label from 1972 onward")
            },
        }
    }
}

impl ::std::error::Error for ScaleError {}

/// TT and UT1 for a label counted in Unix milliseconds.
///
/// `unix_milliseconds` counts 86,400,000 per day from 1970-01-01T00:00, the
/// label arithmetic chrono uses. From 1972 the result is bit for bit what
/// [`JulianDate::from_epoch`] and [`JulianDate::from_utc_epoch`] give for
/// `ScaleAwareEpoch::from_unix_milliseconds`.
///
/// The range applies to the label, so every civil instant of 1885 through
/// 2099 is accepted. TT then runs from a few seconds before 1885 to about a
/// minute after 2099. Pluto's series ends at Julian year 2099.0
/// (2099-01-01T06:00 TT), so its positions are refused for most of 2099.
///
/// # Errors
///
/// [`ScaleError::OutsideSupportedRange`] for a label outside 1885 to 2099,
/// and [`ScaleError::ObservedOffsetBeforeUtc`] for an offset before 1972.
///
/// # Panics
///
/// Never: a leap-second count plus 32.184 s is always finite.
pub fn scales_at(
    unix_milliseconds: i64,
    observed_dut1: Option<TimeOffset>,
) -> Result<Scales, ScaleError> {
    if !(FIRST_SUPPORTED_UNIX_MILLISECONDS..END_SUPPORTED_UNIX_MILLISECONDS)
        .contains(&unix_milliseconds)
    {
        return Err(ScaleError::OutsideSupportedRange { unix_milliseconds });
    }
    Ok(
        if unix_milliseconds >= UTC_LEAP_ERA_START_UNIX_MILLISECONDS {
            let epoch = ScaleAwareEpoch::from_unix_milliseconds(unix_milliseconds as f64);
            let (dut1, ut1_basis) = match observed_dut1 {
                Some(offset) => (offset, Ut1Basis::Observed(offset)),
                None => (zero_offset(), Ut1Basis::TakenAsUtc),
            };
            Scales {
                tt: JulianDate::<TerrestrialTime>::from_epoch(epoch),
                ut1: JulianDate::<UniversalTime1>::from_utc_epoch(epoch, dut1),
                tt_minus_ut: TimeOffset::from_seconds(
                    f64::from(epoch.leap_seconds_iers()) + TT_MINUS_TAI_SECONDS,
                )
                .expect("leap-second offsets are finite"),
                model: UTC_LEAP_SECOND_SCALE,
                ut1_basis,
            }
        } else {
            if observed_dut1.is_some() {
                return Err(ScaleError::ObservedOffsetBeforeUtc);
            }
            let ut1_day2 =
                UNIX_EPOCH_JD - J2000_JD + unix_milliseconds as f64 / MILLISECONDS_PER_DAY as f64;
            let delta_t = espenak_meeus_delta_t(decimal_year(unix_milliseconds))
                .ok_or(ScaleError::OutsideSupportedRange { unix_milliseconds })?;
            Scales {
                tt: JulianDate::from_parts(J2000_JD, ut1_day2 + delta_t.days())
                    .expect("a finite label and delta-T give a finite TT"),
                ut1: JulianDate::from_parts(J2000_JD, ut1_day2)
                    .expect("a finite label gives a finite UT1"),
                tt_minus_ut: delta_t,
                model: UNIVERSAL_TIME_DELTA_T,
                ut1_basis: Ut1Basis::CivilUniversalTime,
            }
        },
    )
}

/// Delta-T (TT minus UT1) from the Espenak and Meeus polynomials.
///
/// The polynomials are the published ones (NASA, "Polynomial Expressions for
/// Delta T", 2007), evaluated at a continuous decimal year rather than the
/// page's month midpoint, so the value moves smoothly within a month. Only
/// the segments covering the supported pre-1972 labels are carried: `None`
/// outside 1860 to 1986. The inherited `compat::time::delta_t` transcribes the
/// 1800 to 1920 segments with sign errors and is not used here.
pub fn espenak_meeus_delta_t(decimal_year: f64) -> Option<TimeOffset> {
    let y = decimal_year;
    if !(1860.0..1986.0).contains(&y) {
        return None;
    }
    let seconds = if y < 1900.0 {
        let t = y - 1860.0;
        7.62 + t * (0.5737 - t * (0.251754 - t * (0.01680668 - t * (0.0004473624 - t / 233174.0))))
    } else if y < 1920.0 {
        let t = y - 1900.0;
        -2.79 + t * (1.494119 - t * (0.0598939 - t * (0.0061966 - t * 0.000197)))
    } else if y < 1941.0 {
        let t = y - 1920.0;
        21.20 + t * (0.84493 - t * (0.076100 - t * 0.0020936))
    } else if y < 1961.0 {
        let t = y - 1950.0;
        29.07 + t * (0.407 - t * ((1.0 / 233.0) - t / 2547.0))
    } else {
        let t = y - 1975.0;
        45.45 + t * (1.067 - t * ((1.0 / 260.0) + t / 718.0))
    };
    TimeOffset::from_seconds(seconds).ok()
}

/// Gregorian decimal year of a label: the year plus the elapsed fraction of it.
pub fn decimal_year(unix_milliseconds: i64) -> f64 {
    let year = civil_year(unix_milliseconds.div_euclid(MILLISECONDS_PER_DAY));
    let start = days_from_civil(year, 1, 1) * MILLISECONDS_PER_DAY;
    let end = days_from_civil(year + 1, 1, 1) * MILLISECONDS_PER_DAY;
    year as f64 + (unix_milliseconds - start) as f64 / (end - start) as f64
}

fn zero_offset() -> TimeOffset {
    TimeOffset::from_seconds(0.0).expect("zero is finite")
}

/// Days from 1970-01-01 to a proleptic Gregorian date (H. Hinnant's method).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let year_of_era = y - era * 400;
    let month_from_march = (month + 9) % 12;
    let day_of_year = (153 * month_from_march + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// Proleptic Gregorian year of a day counted from 1970-01-01.
fn civil_year(days: i64) -> i64 {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let year = year_of_era + era * 400;
    if month_from_march >= 10 {
        year + 1
    } else {
        year
    }
}
