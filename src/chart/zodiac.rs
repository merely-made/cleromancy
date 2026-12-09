// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tropical and sidereal zodiacs. A sidereal longitude is the apparent
//! tropical longitude less a shift: the ayanamsa of date, and for a mean
//! ayanamsa the nutation in longitude of date too. The shift is stored as
//! integers in the chart's receipt and every sidereal value is the tropical
//! integer less it, so aspects, which are differences, never change.

use serde::{Deserialize, Serialize};
use turquet::{
    ayanamsa::{Equinox, LinearAyanamsa, PrecessedAyanamsa},
    foundation::{Angle, JulianDate, TerrestrialTime},
    longitude::LongitudeSource,
    orientation,
};

use super::{FULL_CIRCLE, PointPosition, TROPICAL_MODEL, ZodiacReceipt, microdegrees, sign_of};
use crate::chart_settings::{HouseSystemChoice, Zodiac};
use crate::natal_houses::HouseOutcome;

pub const CUSTOM: &str = "custom";
const MICROARCSECONDS_PER_DEGREE: f64 = 3_600_000_000.0;
const FULL_CIRCLE_MICROARCSECONDS: i64 = 1_296_000_000_000;
const SIGN: i64 = 30_000_000;
const PRECESSED_MODEL: &str = "sidereal: apparent longitude less the IAU 2000A nutation in longitude of date and the mean ayanamsa, carried from its reference epoch by IAU 2006 general precession (p_A of SOFA p06e); a value published from the true equinox first has that epoch's nutation taken off; not modelled: projection onto the reference epoch's ecliptic; speeds stay rates against the true equinox of date";
const LINEAR_MODEL: &str = "sidereal: apparent longitude less the author's linear ayanamsa over Julian years of TT (2000.0 at J2000.0), with no nutation term, as the author applied it; speeds stay rates against the true equinox of date";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AyanamsaChoice {
    /// A named definition's id, or `custom`.
    pub id: String,
    pub label: String,
    pub rule: AyanamsaRule,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum AyanamsaRule {
    /// A value at an epoch, carried by IAU 2006 general precession.
    Precessed {
        /// Decimal text, kept exact.
        reference_epoch_tt_jd: String,
        value_microarcseconds: i64,
        equinox: EquinoxChoice,
    },
    /// An author's rule: zero in `zero_year`, growing by the rate.
    Linear {
        zero_year: i32,
        rate_microarcseconds: i64,
        per_julian_years: u32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EquinoxChoice {
    Mean,
    True,
}

impl EquinoxChoice {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mean => "mean equinox",
            Self::True => "true equinox",
        }
    }
}

/// The four named definitions (D4, D9, D10).
pub fn named() -> [AyanamsaChoice; 4] {
    [
        AyanamsaChoice {
            id: "lahiri".into(),
            label: "Lahiri".into(),
            rule: AyanamsaRule::Precessed {
                reference_epoch_tt_jd: "2435553.5".into(),
                value_microarcseconds: 83_700_000_000,
                equinox: EquinoxChoice::True,
            },
            source: "Report of the Calendar Reform Committee, Government of India, 1955: 23° 15′ 0″ on 21 March 1956 (taken at 0h TT). The report names no equinox; taken as true because its solar months begin at almanac tropical longitudes.".into(),
        },
        AyanamsaChoice {
            id: "fagan_bradley".into(),
            label: "Fagan-Bradley".into(),
            rule: AyanamsaRule::Precessed {
                reference_epoch_tt_jd: "2433282.4235".into(),
                value_microarcseconds: 86_551_360_000,
                equinox: EquinoxChoice::Mean,
            },
            source: "C. Fagan and D. Bradley: the synetic vernal point at mean longitude Pisces 5° 57′ 28.64″ for epoch 1950.0 (taken as B1950.0), an ayanamsa of 24° 02′ 31.36″; as restated in the sidereal literature, the original article not checked.".into(),
        },
        AyanamsaChoice {
            id: "raman".into(),
            label: "Raman".into(),
            rule: AyanamsaRule::Linear {
                zero_year: 397,
                rate_microarcseconds: 151_000_000,
                per_julian_years: 3,
            },
            source: "B. V. Raman, A Manual of Hindu Astrology: ayanamsa = (year − 397) × 50⅓″.".into(),
        },
        AyanamsaChoice {
            id: "krishnamurti".into(),
            label: "Krishnamurti (KP)".into(),
            rule: AyanamsaRule::Linear {
                zero_year: 291,
                rate_microarcseconds: 50_238_800,
                per_julian_years: 1,
            },
            source: "K. S. Krishnamurti: zero in A.D. 291, Newcomb's 50.2388″ a year. Not checked against the KP Reader's own table.".into(),
        },
    ]
}

impl AyanamsaChoice {
    /// A custom definition carried by precession from an epoch.
    pub fn custom(
        reference_epoch_tt_jd: String,
        value_microarcseconds: i64,
        equinox: EquinoxChoice,
    ) -> Self {
        Self {
            id: CUSTOM.into(),
            label: "Custom".into(),
            rule: AyanamsaRule::Precessed {
                reference_epoch_tt_jd,
                value_microarcseconds,
                equinox,
            },
            source: "Entered by the person.".into(),
        }
    }

    /// # Errors
    ///
    /// A named id whose definition differs from the cited one, an unknown
    /// id, unreadable epoch text, or a value or rate of a full circle or more.
    pub fn validate(&self) -> Result<(), String> {
        if self.id != CUSTOM {
            return match named().iter().find(|n| n.id == self.id) {
                Some(n) if n == self => Ok(()),
                Some(n) => Err(format!(
                    "The {} ayanamsa carries its cited definition; enter other values as a custom ayanamsa",
                    n.label
                )),
                None => Err(format!("No ayanamsa named \"{}\"", self.id)),
            };
        }
        if self.label.trim().is_empty() {
            return Err("A custom ayanamsa needs a label".into());
        }
        self.evaluator().map(|_| ())
    }

    fn evaluator(&self) -> Result<Evaluator, String> {
        let angle = |microarcseconds: i64| {
            if microarcseconds.abs() >= FULL_CIRCLE_MICROARCSECONDS {
                return Err("An ayanamsa value or rate must be under a full circle".to_string());
            }
            Angle::from_degrees(microarcseconds as f64 / MICROARCSECONDS_PER_DEGREE)
                .map_err(|e| format!("{e:?}"))
        };
        Ok(match &self.rule {
            AyanamsaRule::Precessed {
                reference_epoch_tt_jd,
                value_microarcseconds,
                equinox,
            } => Evaluator::Precessed(PrecessedAyanamsa {
                reference_epoch: epoch(reference_epoch_tt_jd)?,
                value_at_reference: angle(*value_microarcseconds)?,
                published_from: match equinox {
                    EquinoxChoice::Mean => Equinox::Mean,
                    EquinoxChoice::True => Equinox::True,
                },
            }),
            AyanamsaRule::Linear {
                zero_year,
                rate_microarcseconds,
                per_julian_years,
            } => {
                if *per_julian_years == 0 {
                    return Err("A linear ayanamsa's rate needs a period of at least a year".into());
                }
                let rate = angle(*rate_microarcseconds)?;
                Evaluator::Linear(LinearAyanamsa {
                    zero_year: f64::from(*zero_year),
                    rate_per_year: Angle::from_radians(
                        rate.radians() / f64::from(*per_julian_years),
                    )
                    .map_err(|e| format!("{e:?}"))?,
                })
            },
        })
    }
}

/// Decimal text only: digits with an optional fraction.
fn epoch(text: &str) -> Result<JulianDate<TerrestrialTime>, String> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, "0"));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(fraction) {
        return Err(format!(
            "The reference epoch \"{text}\" is not a decimal Julian day"
        ));
    }
    let day: f64 = text
        .parse()
        .map_err(|_| format!("Unreadable epoch \"{text}\""))?;
    if !(1_000_000.0..=4_000_000.0).contains(&day) {
        return Err(format!(
            "The reference epoch {text} is outside Julian days 1,000,000 to 4,000,000"
        ));
    }
    JulianDate::from_julian_day(day).map_err(|e| format!("{e:?}"))
}

#[derive(Clone, Copy)]
enum Evaluator {
    Precessed(PrecessedAyanamsa),
    Linear(LinearAyanamsa),
}

impl Evaluator {
    /// The ayanamsa of date and, for a mean one, the nutation of date.
    fn at(self, tt: JulianDate<TerrestrialTime>) -> (Angle, Option<Angle>) {
        match self {
            Self::Precessed(definition) => (
                definition.mean_at(tt),
                Some(orientation::nutation(tt).value().longitude()),
            ),
            Self::Linear(definition) => (definition.at(tt), None),
        }
    }
}

/// The zodiac's receipt at `tt`.
///
/// # Errors
///
/// An invalid ayanamsa choice.
pub fn receipt(zodiac: &Zodiac, tt: JulianDate<TerrestrialTime>) -> Result<ZodiacReceipt, String> {
    let Zodiac::Sidereal { ayanamsa: choice } = zodiac else {
        return Ok(ZodiacReceipt {
            zodiac: zodiac.clone(),
            ayanamsa_microdegrees: None,
            nutation_in_longitude_microdegrees: None,
            reference_nutation_microdegrees: None,
            model: TROPICAL_MODEL.into(),
        });
    };
    choice.validate()?;
    let evaluator = choice.evaluator()?;
    let (value, nutation) = evaluator.at(tt);
    let (reference, model) = match evaluator {
        Evaluator::Precessed(definition) => (
            (definition.published_from == Equinox::True)
                .then(|| signed(definition.reference_nutation())),
            PRECESSED_MODEL,
        ),
        Evaluator::Linear(_) => (None, LINEAR_MODEL),
    };
    Ok(ZodiacReceipt {
        zodiac: zodiac.clone(),
        ayanamsa_microdegrees: Some(microdegrees(value.degrees())),
        nutation_in_longitude_microdegrees: nutation.map(signed),
        reference_nutation_microdegrees: reference,
        model: model.into(),
    })
}

/// The whole shift a receipt takes off tropical longitudes, in
/// microdegrees: none in the tropical zodiac.
pub fn shift(receipt: &ZodiacReceipt) -> Option<u32> {
    let ayanamsa = receipt.ayanamsa_microdegrees?;
    let nutation = receipt.nutation_in_longitude_microdegrees.unwrap_or(0);
    Some((i64::from(ayanamsa) + i64::from(nutation)).rem_euclid(i64::from(FULL_CIRCLE)) as u32)
}

pub fn less(longitude: u32, shift: u32) -> u32 {
    (i64::from(longitude) - i64::from(shift)).rem_euclid(i64::from(FULL_CIRCLE)) as u32
}

pub fn more(longitude: u32, shift: u32) -> u32 {
    (i64::from(longitude) + i64::from(shift)).rem_euclid(i64::from(FULL_CIRCLE)) as u32
}

/// Move points into the receipt's zodiac, from their tropical integers.
pub fn place_points(receipt: &ZodiacReceipt, points: &mut [PointPosition]) {
    let shift = shift(receipt).unwrap_or(0);
    for point in points {
        point.longitude_microdegrees = less(point.tropical_longitude_microdegrees, shift);
        point.sign = sign_of(point.longitude_microdegrees);
    }
}

/// Move calculated houses into the receipt's zodiac. Quadrant and Equal
/// cusps shift with the ascendant; Whole Sign cusps start again at the
/// sidereal sign holding the shifted ascendant.
pub fn place_houses(
    receipt: &ZodiacReceipt,
    used: Option<HouseSystemChoice>,
    outcome: &mut HouseOutcome,
) {
    let Some(shift) = shift(receipt) else {
        return;
    };
    if let HouseOutcome::Calculated {
        ascendant_microdegrees,
        midheaven_microdegrees,
        cusps_microdegrees,
        ..
    } = outcome
    {
        *ascendant_microdegrees = less(*ascendant_microdegrees, shift);
        *midheaven_microdegrees = less(*midheaven_microdegrees, shift);
        if used == Some(HouseSystemChoice::WholeSign) {
            let first = i64::from(*ascendant_microdegrees) / SIGN * SIGN;
            for (index, cusp) in cusps_microdegrees.iter_mut().enumerate() {
                *cusp = ((first + SIGN * index as i64) % i64::from(FULL_CIRCLE)) as u32;
            }
        } else {
            for cusp in cusps_microdegrees.iter_mut() {
                *cusp = less(*cusp, shift);
            }
        }
    }
}

/// A longitude source read in a sidereal zodiac, unrounded, for searches.
pub struct InZodiac<'a, S> {
    pub source: &'a S,
    evaluator: Option<Evaluator>,
}

impl<'a, S> InZodiac<'a, S> {
    /// # Errors
    ///
    /// An invalid ayanamsa choice.
    pub fn new(source: &'a S, zodiac: &Zodiac) -> Result<Self, String> {
        let evaluator = match zodiac {
            Zodiac::Tropical {} => None,
            Zodiac::Sidereal { ayanamsa } => Some(ayanamsa.evaluator()?),
        };
        Ok(Self { source, evaluator })
    }
}

impl<S: LongitudeSource> LongitudeSource for InZodiac<'_, S> {
    type Error = S::Error;

    fn model(&self) -> turquet::foundation::Model {
        self.source.model()
    }

    fn longitude(
        &self,
        epoch: JulianDate<TerrestrialTime>,
    ) -> Result<turquet::foundation::Longitude, Self::Error> {
        let tropical = self.source.longitude(epoch)?;
        let Some(evaluator) = self.evaluator else {
            return Ok(tropical);
        };
        let (value, nutation) = evaluator.at(epoch);
        let degrees = tropical.degrees() - value.degrees() - nutation.map_or(0.0, |n| n.degrees());
        Ok(
            turquet::foundation::Longitude::from_degrees(degrees.rem_euclid(360.0))
                .expect("a finite longitude"),
        )
    }
}

/// One sentence on the zodiac a receipt records, for readings.
pub fn describe(receipt: &ZodiacReceipt) -> String {
    let Zodiac::Sidereal { ayanamsa } = &receipt.zodiac else {
        return "Longitudes are tropical, from the true equinox of date.".into();
    };
    let ayanamsa_value = receipt.ayanamsa_microdegrees.map_or(0, i64::from);
    let nutation = receipt
        .nutation_in_longitude_microdegrees
        .map_or(String::new(), |n| {
            format!(" and the nutation of date, {:+.2}″,", f64::from(n) * 0.0036)
        });
    format!(
        "Longitudes are sidereal: the {} ayanamsa of date, {}{nutation} is taken off each tropical longitude, {} in all. Source: {}",
        ayanamsa.label,
        dms(ayanamsa_value),
        dms(shift(receipt).map_or(0, i64::from)),
        ayanamsa.source
    )
}

fn dms(microdegrees: i64) -> String {
    let tenths = (microdegrees as f64 * 0.036).round() as i64;
    format!(
        "{}° {:02}′ {:02}.{}″",
        tenths / 36_000,
        tenths / 600 % 60,
        tenths / 10 % 60,
        tenths % 10
    )
}

fn signed(angle: Angle) -> i32 {
    (angle.degrees() * 1e6).round() as i32
}

#[cfg(test)]
#[path = "zodiac_tests.rs"]
mod tests;
