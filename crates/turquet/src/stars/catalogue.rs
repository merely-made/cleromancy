// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

//! A star catalogue read from text.
//!
//! The format is tab-separated, one star a row, under a header of
//! `# key: value` lines and one column line, [`COLUMNS`]. The header must
//! name the catalogue (`catalogue`, the short id used in point ids), its
//! epoch as a Julian year (`epoch`) and its frame (`frame`, `ICRS` or
//! `FK5 J2000`; FK5 is read as ICRS, a difference of tens of
//! milliarcseconds). Every other header line is kept for provenance.
//!
//! Positions are carried to J2000.0 once, when the catalogue is read, with
//! SOFA `pmsafe` (space motion, radial velocity and parallax included);
//! `atci13` then takes them to any date.

use std::collections::BTreeSet;
use std::f64::consts::PI;
use std::fmt;

/// The column line every catalogue file carries, in this order.
pub const COLUMNS: &str = "number\tname\tra_deg\tdec_deg\tpm_ra_cosdec_mas_yr\tpm_dec_mas_yr\tparallax_mas\tradial_velocity_km_s\tmagnitude";

const J2000_JD: f64 = 2_451_545.0;
const DAYS_PER_JULIAN_YEAR: f64 = 365.25;
const MAS_TO_RADIANS: f64 = PI / (180.0 * 3600.0 * 1000.0);

/// Catalogue values carried to J2000.0, in the units SOFA takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Astrometry {
    /// Right ascension, radians.
    pub right_ascension: f64,
    /// Declination, radians.
    pub declination: f64,
    /// Rate of change of right ascension (coordinate angle), radians a Julian year.
    pub right_ascension_rate: f64,
    /// Rate of change of declination, radians a Julian year.
    pub declination_rate: f64,
    /// Parallax, arcseconds.
    pub parallax: f64,
    /// Radial velocity, km/s, positive receding.
    pub radial_velocity: f64,
}

/// One catalogue star.
#[derive(Clone, Debug, PartialEq)]
pub struct Star {
    number: u32,
    name: Option<String>,
    magnitude: f64,
    j2000: Astrometry,
}

impl Star {
    pub fn number(&self) -> u32 {
        self.number
    }

    /// The proper name the catalogue gives, if any.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn magnitude(&self) -> f64 {
        self.magnitude
    }

    /// Position and motion at J2000.0 on the catalogue's axes.
    pub fn j2000(&self) -> Astrometry {
        self.j2000
    }
}

/// A parsed catalogue.
#[derive(Clone, Debug, PartialEq)]
pub struct Catalogue {
    id: String,
    header: Vec<(String, String)>,
    stars: Vec<Star>,
}

/// Why a catalogue file was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum CatalogueError {
    MissingHeader(&'static str),
    BadHeader { key: String, value: String },
    MissingColumns,
    BadRow { line: usize, reason: String },
    Unordered { line: usize },
}

impl fmt::Display for CatalogueError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CatalogueError::MissingHeader(key) => write!(f, "catalogue header has no {key}"),
            CatalogueError::BadHeader { key, value } => {
                write!(f, "catalogue header {key} has an unusable value {value:?}")
            },
            CatalogueError::MissingColumns => write!(f, "catalogue has no column line"),
            CatalogueError::BadRow { line, reason } => write!(f, "catalogue line {line}: {reason}"),
            CatalogueError::Unordered { line } => {
                write!(
                    f,
                    "catalogue line {line}: numbers must ascend without repeats"
                )
            },
        }
    }
}

impl Catalogue {
    /// Read a catalogue file.
    ///
    /// # Errors
    ///
    /// A missing or unusable header, a missing column line, a row that does
    /// not parse, a number out of order, or space motion SOFA refuses.
    pub fn parse(text: &str) -> Result<Self, CatalogueError> {
        let mut header = Vec::new();
        let mut lines = text.lines().enumerate();
        let mut columns = false;
        for (_, line) in lines.by_ref() {
            if let Some(entry) = line.strip_prefix('#') {
                if let Some((key, value)) = entry.split_once(':') {
                    header.push((key.trim().to_string(), value.trim().to_string()));
                }
                continue;
            }
            if line.trim().is_empty() {
                continue;
            }
            if line.trim_end() != COLUMNS {
                return Err(CatalogueError::MissingColumns);
            }
            columns = true;
            break;
        }
        if !columns {
            return Err(CatalogueError::MissingColumns);
        }
        let value = |key: &'static str| {
            header
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
                .ok_or(CatalogueError::MissingHeader(key))
        };
        let id = value("catalogue")?;
        if id.is_empty()
            || !id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        {
            return Err(CatalogueError::BadHeader {
                key: "catalogue".into(),
                value: id,
            });
        }
        let epoch_text = value("epoch")?;
        let epoch: f64 = epoch_text
            .parse()
            .ok()
            .filter(|year: &f64| year.is_finite())
            .ok_or_else(|| CatalogueError::BadHeader {
                key: "epoch".into(),
                value: epoch_text.clone(),
            })?;
        let frame = value("frame")?;
        if frame != "ICRS" && frame != "FK5 J2000" {
            return Err(CatalogueError::BadHeader {
                key: "frame".into(),
                value: frame,
            });
        }
        let mut stars = Vec::new();
        let mut seen = BTreeSet::new();
        for (index, line) in lines {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let star = row(line, epoch).map_err(|reason| CatalogueError::BadRow {
                line: index + 1,
                reason,
            })?;
            if stars
                .last()
                .is_some_and(|last: &Star| last.number >= star.number)
                || !seen.insert(star.number)
            {
                return Err(CatalogueError::Unordered { line: index + 1 });
            }
            stars.push(star);
        }
        Ok(Self { id, header, stars })
    }

    /// The short catalogue id, as in `star:<id>:<number>`.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// A header value, such as `source` or `licence`.
    pub fn header(&self, key: &str) -> Option<&str> {
        self.header
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Stars in ascending catalogue number.
    pub fn stars(&self) -> &[Star] {
        &self.stars
    }

    pub fn star(&self, number: u32) -> Option<&Star> {
        self.stars
            .binary_search_by_key(&number, |star| star.number)
            .ok()
            .map(|index| &self.stars[index])
    }

    /// The star with this proper name, ignoring case.
    pub fn named(&self, name: &str) -> Option<&Star> {
        self.stars.iter().find(|star| {
            star.name
                .as_deref()
                .is_some_and(|own| own.eq_ignore_ascii_case(name))
        })
    }

    /// The point id of a star: `star:<catalogue>:<number>`.
    pub fn point_id(&self, star: &Star) -> String {
        format!("star:{}:{}", self.id, star.number)
    }

    /// The star a point id names, if it names one in this catalogue.
    pub fn by_point_id(&self, id: &str) -> Option<&Star> {
        let rest = id.strip_prefix("star:")?.strip_prefix(self.id.as_str())?;
        let number = rest.strip_prefix(':')?;
        if number.starts_with('0') || number.starts_with('+') {
            return None;
        }
        self.star(number.parse().ok()?)
    }
}

fn row(line: &str, epoch: f64) -> Result<Star, String> {
    let fields: Vec<&str> = line.split('\t').collect();
    if fields.len() != 9 {
        return Err(format!("{} fields, expected 9", fields.len()));
    }
    let number: u32 = fields[0]
        .trim()
        .parse()
        .map_err(|_| format!("number {:?}", fields[0]))?;
    let name = Some(fields[1].trim().to_string()).filter(|name| !name.is_empty());
    let number_field = |index: usize, label: &str| -> Result<f64, String> {
        fields[index]
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .ok_or_else(|| format!("{label} {:?}", fields[index]))
    };
    let optional = |index: usize, label: &str| -> Result<f64, String> {
        if fields[index].trim().is_empty() {
            Ok(0.0)
        } else {
            number_field(index, label)
        }
    };
    let ra = number_field(2, "ra_deg")?.to_radians();
    let dec = number_field(3, "dec_deg")?.to_radians();
    if !(-PI / 2.0..=PI / 2.0).contains(&dec) {
        return Err("declination outside -90..90".into());
    }
    let pm_ra_cosdec = number_field(4, "pm_ra_cosdec_mas_yr")? * MAS_TO_RADIANS;
    let pm_dec = number_field(5, "pm_dec_mas_yr")? * MAS_TO_RADIANS;
    let parallax = optional(6, "parallax_mas")?.max(0.0) / 1000.0;
    let radial_velocity = optional(7, "radial_velocity_km_s")?;
    let magnitude = number_field(8, "magnitude")?;
    let cos_dec = dec.cos();
    if cos_dec <= 0.0 {
        return Err("a star at the pole has no right ascension".into());
    }
    let at_epoch = Astrometry {
        right_ascension: ra,
        declination: dec,
        right_ascension_rate: pm_ra_cosdec / cos_dec,
        declination_rate: pm_dec,
        parallax,
        radial_velocity,
    };
    Ok(Star {
        number,
        name,
        magnitude,
        j2000: to_j2000(at_epoch, epoch)?,
    })
}

/// Space motion from the catalogue epoch to J2000.0.
fn to_j2000(at: Astrometry, epoch: f64) -> Result<Astrometry, String> {
    if epoch == 2000.0 {
        return Ok(at);
    }
    let ([ra, dec, pmr, pmd, px, rv], _) = ::sofars::astro::pmsafe(
        at.right_ascension,
        at.declination,
        at.right_ascension_rate,
        at.declination_rate,
        at.parallax,
        at.radial_velocity,
        J2000_JD,
        (epoch - 2000.0) * DAYS_PER_JULIAN_YEAR,
        J2000_JD,
        0.0,
    )
    .map_err(|status| format!("SOFA pmsafe refused the space motion (status {status})"))?;
    Ok(Astrometry {
        right_ascension: ra.rem_euclid(2.0 * PI),
        declination: dec,
        right_ascension_rate: pmr,
        declination_rate: pmd,
        parallax: px,
        radial_velocity: rv,
    })
}
