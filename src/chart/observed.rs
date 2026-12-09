// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Earth orientation from a retained IERS excerpt, evaluated at the instant.
//! Nothing is fetched.

use turquet::{
    eop::EopSeries,
    foundation::{JulianDate, TerrestrialTime, TimeOffset},
    observer::EarthOrientation,
    timescale::Scales,
};

use super::PolarMotion;
use crate::natal_cap::OrientationSnapshot;

const MAX_SNAPSHOT_BYTES: usize = 1_000_000;
const UNIX_EPOCH_JD: f64 = 2_440_587.5;
const MILLISECONDS_PER_DAY: i64 = 86_400_000;

pub(super) struct Observed {
    pub(super) tt: JulianDate<TerrestrialTime>,
    pub(super) earth: EarthOrientation,
    pub(super) dut1: TimeOffset,
    pub(super) dut1_microseconds: i64,
    pub(super) polar_motion: PolarMotion,
}

/// UTC midnight and the day's offset stay separate TT parts, so an instant on
/// a retained daily knot evaluates on that knot rather than beside it.
pub(super) fn at(
    snapshot: &OrientationSnapshot,
    unix_milliseconds: i64,
    scales: &Scales,
) -> Result<Observed, String> {
    if snapshot.finals2000a.len() > MAX_SNAPSHOT_BYTES {
        return Err("Retain a bounded IERS excerpt of at most 1 MB".into());
    }
    let days = unix_milliseconds.div_euclid(MILLISECONDS_PER_DAY);
    let seconds = unix_milliseconds.rem_euclid(MILLISECONDS_PER_DAY) as f64 / 1000.0;
    let tt = JulianDate::<TerrestrialTime>::from_parts(
        UNIX_EPOCH_JD + days as f64,
        (seconds + scales.tt_minus_ut().seconds()) / 86_400.0,
    )
    .map_err(|e| format!("{e:?}"))?;
    let series = EopSeries::parse_finals2000a(
        &snapshot.finals2000a,
        "IERS finals2000A",
        &snapshot.digest(),
    )
    .map_err(|e| e.to_string())?;
    let value = series.evaluate(tt).map_err(|e| e.to_string())?;
    Ok(Observed {
        tt,
        earth: value.earth_orientation,
        dut1: TimeOffset::from_seconds(value.dut1_seconds).map_err(|e| format!("{e:?}"))?,
        dut1_microseconds: (value.dut1_seconds * 1e6).round() as i64,
        polar_motion: PolarMotion {
            x_microarcseconds: (value.xp_arcseconds * 1e6).round() as i64,
            y_microarcseconds: (value.yp_arcseconds * 1e6).round() as i64,
        },
    })
}
