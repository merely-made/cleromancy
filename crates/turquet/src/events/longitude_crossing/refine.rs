// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

//! Narrowing a sampled bracket to the search tolerance: bisection or a
//! bracketed secant on `g`, and bisection on its rate for closest approaches.
//! The crossings also return the rate of `g` across the final interval, in
//! radians per TT day.

use super::super::{EventInterval, unwrap_near};
use super::{SearchResult, difference, rate};
use foundation::{Angle, JulianDate, TerrestrialTime};
use longitude::LongitudeSource;

pub(super) fn refine_difference<S, T>(
    source: &S,
    target: &T,
    offset: Angle,
    (mut left_epoch, mut left_value): (JulianDate<TerrestrialTime>, f64),
    (mut right_epoch, mut right_value): (JulianDate<TerrestrialTime>, f64),
    goal: f64,
    tolerance_days: f64,
) -> SearchResult<(EventInterval, f64), S, T>
where
    S: LongitudeSource,
    T: LongitudeSource,
{
    let mut rate = (right_value - left_value) / (right_epoch.day() - left_epoch.day());
    while right_epoch.day() - left_epoch.day() > tolerance_days {
        rate = (right_value - left_value) / (right_epoch.day() - left_epoch.day());
        let midpoint = JulianDate::from_julian_day((left_epoch.day() + right_epoch.day()) / 2.0)
            .expect("a finite bracket has a finite midpoint");
        let raw = difference(source, target, offset, midpoint)?;
        let middle_value = unwrap_near(raw, goal) - goal;
        if left_value == 0.0 {
            right_epoch = left_epoch;
            break;
        } else if right_value == 0.0 {
            left_epoch = right_epoch;
            break;
        } else if left_value.signum() == middle_value.signum() {
            left_epoch = midpoint;
            left_value = middle_value;
        } else {
            right_epoch = midpoint;
            right_value = middle_value;
        }
    }
    if right_epoch.day() > left_epoch.day() {
        rate = (right_value - left_value) / (right_epoch.day() - left_epoch.day());
    }
    Ok((
        EventInterval {
            start: left_epoch,
            end: right_epoch,
        },
        rate,
    ))
}

/// A bracket and the values of `g - goal` at its ends.
struct Bracket {
    left: (JulianDate<TerrestrialTime>, f64),
    right: (JulianDate<TerrestrialTime>, f64),
}

impl Bracket {
    fn width(&self) -> f64 {
        self.right.0.day() - self.left.0.day()
    }

    /// Keep the side of `point` that still changes sign.
    fn narrow(&mut self, point: (JulianDate<TerrestrialTime>, f64)) {
        if self.left.1.signum() == point.1.signum() {
            self.left = point;
        } else {
            self.right = point;
        }
    }
}

pub(super) fn refine_secant<S, T>(
    source: &S,
    target: &T,
    offset: Angle,
    left: (JulianDate<TerrestrialTime>, f64),
    right: (JulianDate<TerrestrialTime>, f64),
    goal: f64,
    tolerance_days: f64,
) -> SearchResult<(EventInterval, f64), S, T>
where
    S: LongitudeSource,
    T: LongitudeSource,
{
    let at = |day: f64| -> SearchResult<(JulianDate<TerrestrialTime>, f64), S, T> {
        let epoch = JulianDate::from_julian_day(day).expect("a point inside a finite bracket");
        let raw = difference(source, target, offset, epoch)?;
        Ok((epoch, unwrap_near(raw, goal) - goal))
    };
    let mut bracket = Bracket { left, right };
    let mut rate = (right.1 - left.1) / bracket.width();
    while bracket.width() > tolerance_days {
        if bracket.left.1 == 0.0 {
            bracket.right = bracket.left;
            break;
        } else if bracket.right.1 == 0.0 {
            bracket.left = bracket.right;
            break;
        }
        let start = bracket.width();
        rate = (bracket.right.1 - bracket.left.1) / start;
        let inset = (tolerance_days / 4.0).min(start / 4.0);
        let guess = (bracket.left.0.day() - bracket.left.1 / rate)
            .clamp(bracket.left.0.day() + inset, bracket.right.0.day() - inset);
        let point = at(guess)?;
        let rightward = bracket.left.1.signum() == point.1.signum();
        bracket.narrow(point);
        if bracket.width() > tolerance_days && point.1 != 0.0 {
            let probe = if rightward {
                (guess + 0.9 * tolerance_days).min(bracket.right.0.day())
            } else {
                (guess - 0.9 * tolerance_days).max(bracket.left.0.day())
            };
            if probe > bracket.left.0.day() && probe < bracket.right.0.day() {
                bracket.narrow(at(probe)?);
            }
        }
        if bracket.width() > start / 2.0 && bracket.width() > tolerance_days {
            let middle = (bracket.left.0.day() + bracket.right.0.day()) / 2.0;
            bracket.narrow(at(middle)?);
        }
    }
    if bracket.width() > 0.0 {
        rate = (bracket.right.1 - bracket.left.1) / bracket.width();
    }
    Ok((
        EventInterval {
            start: bracket.left.0,
            end: bracket.right.0,
        },
        rate,
    ))
}

pub(super) fn refine_rate<S, T>(
    source: &S,
    target: &T,
    (mut left_epoch, mut left_rate): (JulianDate<TerrestrialTime>, f64),
    (mut right_epoch, mut right_rate): (JulianDate<TerrestrialTime>, f64),
    span: f64,
    tolerance_days: f64,
) -> SearchResult<EventInterval, S, T>
where
    S: LongitudeSource,
    T: LongitudeSource,
{
    while right_epoch.day() - left_epoch.day() > tolerance_days {
        let midpoint = JulianDate::from_julian_day((left_epoch.day() + right_epoch.day()) / 2.0)
            .expect("a finite bracket has a finite midpoint");
        let middle_rate = rate(source, target, midpoint, span)?;
        if left_rate == 0.0 {
            right_epoch = left_epoch;
            break;
        } else if right_rate == 0.0 {
            left_epoch = right_epoch;
            break;
        } else if left_rate.signum() == middle_rate.signum() {
            left_epoch = midpoint;
            left_rate = middle_rate;
        } else {
            right_epoch = midpoint;
            right_rate = middle_rate;
        }
    }
    Ok(EventInterval {
        start: left_epoch,
        end: right_epoch,
    })
}
