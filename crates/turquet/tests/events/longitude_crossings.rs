// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

use super::*;
use std::cell::Cell;
use turquet::events::{
    ApproachSearch, ApproachSearchError, CrossingDirection, CrossingError, CrossingRefinement,
    LONGITUDE_CROSSING_SEARCH, longitude_closest_approaches, longitude_crossings,
    longitude_crossings_with,
};
use turquet::foundation::Angle;
use turquet::longitude::LongitudeSource;
use turquet::longitude::{BodyLongitude, FIXED_TROPICAL_LONGITUDE, FixedLongitude};

fn degrees(value: f64) -> Angle {
    Angle::from_degrees(value).unwrap()
}

fn fixed(value: f64) -> FixedLongitude {
    FixedLongitude::new(Longitude::from_degrees(value).unwrap())
}

fn body<'a, P>(provider: &'a P, which: ApparentBody) -> BodyLongitude<'a, P> {
    BodyLongitude::new(provider, which)
}

/// Whether a longitude falls in a published whole arcminute, read as truncated.
fn in_published_minute(value: f64, published_degrees: f64, published_minutes: f64) -> bool {
    let low = published_degrees + published_minutes / 60.0;
    value > low - 0.002 && value < low + 1.0 / 60.0 + 0.002
}

#[test]
fn moon_reaching_the_sun_repeats_the_conjunction_search_bit_for_bit() {
    let start = tt_from_utc(2024, 4, 1, 0, 0, 0.0);
    let end = tt_from_utc(2024, 7, 1, 0, 0, 0.0);
    let window = SearchWindow::new(start, end, 0.5, 1.0 / 86_400.0).unwrap();
    let moon = body(&AnalyticalEphemeris, ApparentBody::Moon);
    let sun = body(&AnalyticalEphemeris, ApparentBody::Sun);
    let crossings = longitude_crossings(&moon, &sun, degrees(0.0), window).unwrap();
    let conjunctions = ecliptic_longitude_conjunctions(
        &AnalyticalEphemeris,
        ApparentBody::Moon,
        ApparentBody::Sun,
        window,
    )
    .unwrap();
    assert_eq!(crossings.len(), 3);
    assert_eq!(crossings.len(), conjunctions.len());
    for (crossing, conjunction) in crossings.iter().zip(&conjunctions) {
        assert_eq!(crossing.interval(), conjunction.interval());
        assert_eq!(crossing.direction(), CrossingDirection::Increasing);
        assert_eq!(crossing.longitudes().source_model(), ANALYTICAL_APPARENT);
        assert_eq!(crossing.longitudes().target_snapshot(), None);
    }
    assert_eq!(
        LONGITUDE_CROSSING_SEARCH.name(),
        "sampled longitude-difference crossing and closest approach"
    );
}

#[test]
fn full_moon_offset_matches_horizons_and_nasa() {
    let reference = tt_from_utc(2024, 4, 23, 23, 49, 0.0);
    let start = reference.offset_days(-10.0 / 1_440.0).unwrap();
    let end = reference.offset_days(10.0 / 1_440.0).unwrap();
    let window = SearchWindow::new(start, end, 10.0 / 1_440.0, 1.0 / 86_400.0).unwrap();
    let fixture = HorizonsFixtureProvider::lunar_phases();
    let fixture_events = longitude_crossings(
        &body(&fixture, ApparentBody::Moon),
        &body(&fixture, ApparentBody::Sun),
        degrees(180.0),
        window,
    )
    .unwrap();
    let analytical_events = longitude_crossings(
        &body(&AnalyticalEphemeris, ApparentBody::Moon),
        &body(&AnalyticalEphemeris, ApparentBody::Sun),
        degrees(180.0),
        window,
    )
    .unwrap();
    assert_eq!(fixture_events.len(), 1);
    assert_eq!(analytical_events.len(), 1);
    let fixture_root = fixture_events[0].interval().midpoint();
    let analytical_root = analytical_events[0].interval().midpoint();
    eprintln!(
        "full moon crossing: Horizons {:+.3}s from NASA minute; analytical {:+.3}s from Horizons",
        signed_seconds(fixture_root, reference),
        signed_seconds(analytical_root, fixture_root),
    );
    assert!(seconds_apart(fixture_root, reference) < 20.0);
    assert!(seconds_apart(analytical_root, fixture_root) < 10.0);
    assert_eq!(
        fixture_events[0].longitudes().source_snapshot(),
        Some("Horizons API 1.2 / DE441 / phase fixture generated 2026-08-24")
    );
}

#[test]
fn sun_and_moon_reach_fixed_degrees_where_horizons_puts_them() {
    let fixture = HorizonsFixtureProvider::lunar_phases();
    let cases = [
        (
            ApparentBody::Sun,
            26.3,
            tt_from_utc(2024, 4, 15, 19, 3, 0.0),
        ),
        (
            ApparentBody::Moon,
            116.3,
            tt_from_utc(2024, 4, 15, 19, 3, 0.0),
        ),
        (
            ApparentBody::Moon,
            214.3,
            tt_from_utc(2024, 4, 23, 23, 39, 0.0),
        ),
    ];
    for &(source, target, start) in &cases {
        let end = start.offset_days(20.0 / 1_440.0).unwrap();
        let window = SearchWindow::new(start, end, 10.0 / 1_440.0, 0.01 / 86_400.0).unwrap();
        let fixture_events = longitude_crossings(
            &body(&fixture, source),
            &fixed(target),
            degrees(0.0),
            window,
        )
        .unwrap();
        let analytical_events = longitude_crossings(
            &body(&AnalyticalEphemeris, source),
            &fixed(target),
            degrees(0.0),
            window,
        )
        .unwrap();
        let mut roots = Vec::new();
        for events in &[fixture_events, analytical_events] {
            assert_eq!(events.len(), 1);
            assert_eq!(events[0].direction(), CrossingDirection::Increasing);
            assert_eq!(
                events[0].longitudes().target_model(),
                FIXED_TROPICAL_LONGITUDE
            );
            roots.push(events[0].interval().midpoint());
        }
        let delta = signed_seconds(roots[1], roots[0]);
        eprintln!(
            "{} reaching {} deg: analytical {:+.3}s from Horizons",
            source.name(),
            target,
            delta
        );
        // Measured 2026-12-08: Sun -4.6 s, Moon -4.9 s and +4.2 s.
        let ceiling = if source == ApparentBody::Sun {
            30.0
        } else {
            10.0
        };
        assert!(delta.abs() < ceiling);
    }
}

#[test]
fn the_sun_reaches_the_2024_equinoxes_and_solstices_at_the_published_minutes() {
    let published = [
        (0.0, (2024, 3, 20, 3, 6)),
        (90.0, (2024, 6, 20, 20, 51)),
        (180.0, (2024, 9, 22, 12, 44)),
        (270.0, (2024, 12, 21, 9, 20)),
    ];
    for &(target, (year, month, day, hour, minute)) in &published {
        let reference = tt_from_utc(year, month, day, hour, minute, 0.0);
        let window = SearchWindow::new(
            reference.offset_days(-1.0).unwrap(),
            reference.offset_days(1.0).unwrap(),
            0.25,
            0.1 / 86_400.0,
        )
        .unwrap();
        let events = longitude_crossings(
            &body(&AnalyticalEphemeris, ApparentBody::Sun),
            &fixed(target),
            degrees(0.0),
            window,
        )
        .unwrap();
        assert_eq!(events.len(), 1);
        let offset = signed_seconds(events[0].interval().midpoint(), reference);
        eprintln!(
            "Sun at {} deg: {:+.1}s from the published minute",
            target, offset
        );
        assert!(offset.abs() < 90.0);
    }
}

#[test]
fn mercury_crosses_a_retrograde_degree_three_times_and_turns_twice() {
    let start = tt_from_utc(2024, 3, 10, 0, 0, 0.0);
    let end = tt_from_utc(2024, 5, 20, 0, 0, 0.0);
    let window = SearchWindow::new(start, end, 0.5, 1.0 / 86_400.0).unwrap();
    let mercury = body(&AnalyticalEphemeris, ApparentBody::Mercury);
    let crossings = longitude_crossings(&mercury, &fixed(20.0), degrees(0.0), window).unwrap();
    let directions: Vec<CrossingDirection> = crossings.iter().map(|c| c.direction()).collect();
    assert_eq!(
        directions,
        vec![
            CrossingDirection::Increasing,
            CrossingDirection::Decreasing,
            CrossingDirection::Increasing
        ]
    );
    let search = ApproachSearch::new(window, 0.25).unwrap();
    let approaches =
        longitude_closest_approaches(&mercury, &fixed(20.0), degrees(0.0), search).unwrap();
    assert_eq!(approaches.len(), 2);
    let stations = ecliptic_longitude_stations(
        &AnalyticalEphemeris,
        ApparentBody::Mercury,
        StationSearch::new(window, 0.25).unwrap(),
    )
    .unwrap();
    assert_eq!(stations.len(), 2);
    // Published stations: 27 deg 13 min Aries on April 1, 15 deg 58 min on April 25.
    let published = [(27.0, 13.0), (15.0, 58.0)];
    let turns = [
        (LongitudeMotion::Direct, LongitudeMotion::Retrograde),
        (LongitudeMotion::Retrograde, LongitudeMotion::Direct),
    ];
    for index in 0..2 {
        let approach = &approaches[index];
        assert_eq!(
            (approach.motion_before(), approach.motion_after()),
            turns[index]
        );
        assert!(
            seconds_apart(
                approach.interval().midpoint(),
                stations[index].interval().midpoint()
            ) < 2.0
        );
        let station = approach.remaining().degrees() + 20.0;
        eprintln!("Mercury turn {}: {:.5} deg", index, station);
        assert!(in_published_minute(
            station,
            published[index].0,
            published[index].1
        ));
        assert_eq!(approach.derivative_span_days(), 0.25);
    }
}

#[test]
fn a_turn_short_of_the_target_is_an_approach_and_not_a_crossing() {
    let start = tt_from_utc(2024, 4, 25, 0, 0, 0.0);
    let end = tt_from_utc(2024, 4, 26, 0, 0, 0.0);
    let window = SearchWindow::new(start, end, 3.0 / 24.0, 1.0 / 86_400.0).unwrap();
    let search = ApproachSearch::new(window, 6.0 / 24.0).unwrap();
    let horizons_station = tt_from_utc(2024, 4, 25, 12, 54, 10.1);
    let fixture = HorizonsFixtureProvider::mercury_station();
    for provider_result in &[
        (
            longitude_crossings(
                &body(&fixture, ApparentBody::Mercury),
                &fixed(15.0),
                degrees(0.0),
                window,
            )
            .unwrap()
            .len(),
            longitude_closest_approaches(
                &body(&fixture, ApparentBody::Mercury),
                &fixed(15.0),
                degrees(0.0),
                search,
            )
            .unwrap(),
            // Measured 2026-12-08: 0.015 s.
            0.5,
        ),
        (
            longitude_crossings(
                &body(&AnalyticalEphemeris, ApparentBody::Mercury),
                &fixed(15.0),
                degrees(0.0),
                window,
            )
            .unwrap()
            .len(),
            longitude_closest_approaches(
                &body(&AnalyticalEphemeris, ApparentBody::Mercury),
                &fixed(15.0),
                degrees(0.0),
                search,
            )
            .unwrap(),
            // Measured 2026-12-08: 0.674 s, the station search's own 0.659 s.
            2.0,
        ),
    ] {
        let (crossings, ref approaches, ceiling) = *provider_result;
        assert_eq!(crossings, 0);
        assert_eq!(approaches.len(), 1);
        let approach = &approaches[0];
        let delta = seconds_apart(approach.interval().midpoint(), horizons_station);
        eprintln!(
            "Mercury turn short of 15 deg: {:.3}s from the Horizons station",
            delta
        );
        assert!(delta < ceiling);
        assert!((approach.remaining().degrees() - 0.981).abs() < 0.002);
        assert_eq!(approach.motion_before(), LongitudeMotion::Retrograde);
    }
}

#[test]
fn source_and_target_failures_are_returned_with_their_epoch() {
    let start = tt_from_utc(2098, 12, 31, 0, 0, 0.0);
    let end = tt_from_utc(2099, 1, 2, 0, 0, 0.0);
    let window = SearchWindow::new(start, end, 0.5, 1.0 / 86_400.0).unwrap();
    let pluto = body(&AnalyticalEphemeris, ApparentBody::Pluto);
    assert!(matches!(
        longitude_crossings(&pluto, &fixed(0.0), degrees(0.0), window),
        Err(CrossingError::Source { .. })
    ));
    assert!(matches!(
        longitude_crossings(&fixed(0.0), &pluto, degrees(0.0), window),
        Err(CrossingError::Target { .. })
    ));
}

#[test]
fn approach_search_rejects_unsafe_derivative_spans() {
    let start = tt_from_utc(2024, 4, 25, 0, 0, 0.0);
    let end = tt_from_utc(2024, 4, 26, 0, 0, 0.0);
    let window = SearchWindow::new(start, end, 0.25, 1.0 / 86_400.0).unwrap();
    assert_eq!(
        ApproachSearch::new(window, f64::NAN),
        Err(ApproachSearchError::SpanNotFinite)
    );
    assert_eq!(
        ApproachSearch::new(window, 0.0),
        Err(ApproachSearchError::SpanNotPositive)
    );
    assert_eq!(
        ApproachSearch::new(window, MAX_STATION_VELOCITY_SPAN_DAYS + 0.1),
        Err(ApproachSearchError::SpanTooLarge)
    );
}

/// A source that counts how often it is evaluated.
struct Counted<S> {
    inner: S,
    calls: Cell<u32>,
}

impl<S: LongitudeSource> LongitudeSource for Counted<S> {
    type Error = S::Error;

    fn model(&self) -> turquet::foundation::Model {
        self.inner.model()
    }

    fn longitude(&self, epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, S::Error> {
        self.calls.set(self.calls.get() + 1);
        self.inner.longitude(epoch)
    }
}

#[test]
fn the_secant_refinement_finds_the_same_roots_in_fewer_evaluations() {
    let start = tt_from_utc(2024, 4, 1, 0, 0, 0.0);
    let end = tt_from_utc(2024, 7, 1, 0, 0, 0.0);
    let run = |refinement, tolerance: f64| {
        let window = SearchWindow::new(start, end, 0.25, tolerance).unwrap();
        let moon = Counted {
            inner: body(&AnalyticalEphemeris, ApparentBody::Moon),
            calls: Cell::new(0),
        };
        let found = [0.0, 90.0, 222.5]
            .iter()
            .flat_map(|target| {
                longitude_crossings_with(&moon, &fixed(*target), degrees(0.0), window, refinement)
                    .unwrap()
            })
            .collect::<Vec<_>>();
        (found, moon.calls.get())
    };
    // A tolerance of one step refines nothing: what remains is sampling.
    let (_, sampling) = run(CrossingRefinement::Bisection, 0.25);
    for tolerance_seconds in [1.0, 60.0] {
        let tolerance = tolerance_seconds / 86_400.0;
        let (bisected, bisection_calls) = run(CrossingRefinement::Bisection, tolerance);
        let (secant, secant_calls) = run(CrossingRefinement::BracketedSecant, tolerance);
        assert!(bisected.len() >= 9, "{}", bisected.len());
        assert_eq!(bisected.len(), secant.len());
        for (a, b) in bisected.iter().zip(&secant) {
            assert_eq!(a.direction(), b.direction());
            let width = b.interval().end().day() - b.interval().start().day();
            assert!(width <= tolerance, "{}", width);
            // Both brackets hold the root, so they overlap.
            assert!(a.interval().start().day() <= b.interval().end().day());
            assert!(b.interval().start().day() <= a.interval().end().day());
            let speed = b.rate_degrees_per_day();
            assert!((11.5..15.5).contains(&speed), "{}", speed);
            assert!((a.rate_degrees_per_day() - speed).abs() < 0.01);
        }
        let (secant, bisection) = (secant_calls - sampling, bisection_calls - sampling);
        assert!(
            secant * 2 < bisection,
            "{} s: {} refining evaluations against {}",
            tolerance_seconds,
            secant,
            bisection
        );
    }
}
