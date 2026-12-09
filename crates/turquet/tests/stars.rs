// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

//! Star places: the SOFA 2023-10-11 `atci13` vector through the wrapper,
//! the equinox and ecliptic steps against an independent SOFA route, and
//! the catalogue reader's rules.

extern crate sofars;
extern crate turquet;

use std::f64::consts::PI;

use turquet::apparent::ApparentBody;
use turquet::events::{SearchWindow, longitude_crossings};
use turquet::foundation::{Angle, JulianDate, TerrestrialTime};
use turquet::longitude::{BodyLongitude, LongitudeSource};
use turquet::provider::ANALYTICAL_EPHEMERIS;
use turquet::stars::{Catalogue, CatalogueError, STAR_ASTROMETRY, StarLongitude, apparent_place};

const MAS: f64 = PI / (180.0 * 3600.0 * 1000.0);
const HEADER: &str = "# catalogue: test\n# frame: ICRS\n";
const COLUMNS: &str = "number\tname\tra_deg\tdec_deg\tpm_ra_cosdec_mas_yr\tpm_dec_mas_yr\tparallax_mas\tradial_velocity_km_s\tmagnitude\n";

/// The SOFA test star: ICRS J2000.0 place in radians, proper motions in
/// radians a year (RA as coordinate angle), parallax in arcseconds.
const RC: f64 = 2.71;
const DC: f64 = 0.174;
const PR: f64 = 1e-5;
const PD: f64 = 5e-6;
const PX: f64 = 0.1;
const RV: f64 = 55.0;
const DATE: (f64, f64) = (2_456_165.5, 0.401_182_685);

fn row(number: u32, name: &str, a: [f64; 6], magnitude: f64) -> String {
    let [ra, dec, pmr, pmd, px, rv] = a;
    format!(
        "{number}\t{name}\t{}\t{}\t{}\t{}\t{}\t{rv}\t{magnitude}\n",
        ra.to_degrees(),
        dec.to_degrees(),
        pmr * dec.cos() / MAS,
        pmd / MAS,
        px * 1000.0,
    )
}

fn catalogue(epoch: &str, rows: &[String]) -> Catalogue {
    let text = format!("{HEADER}# epoch: {epoch}\n{COLUMNS}{}", rows.concat());
    Catalogue::parse(&text).expect("a well-formed test catalogue")
}

fn sofa_star_catalogue() -> Catalogue {
    catalogue("2000.0", &[row(1, "Probe", [RC, DC, PR, PD, PX, RV], 3.0)])
}

fn date() -> JulianDate<TerrestrialTime> {
    JulianDate::from_parts(DATE.0, DATE.1).expect("finite epoch")
}

fn angle_between(a: f64, b: f64) -> f64 {
    ((a - b + PI).rem_euclid(2.0 * PI) - PI).abs()
}

#[test]
#[allow(clippy::excessive_precision)]
fn the_sofa_atci13_vector_holds_through_the_wrapper() {
    // SOFA t_sofa_c.c, issue 2023-10-11, t_atci13.
    let ri = 2.710_121_572_968_696_744;
    let di = 0.172_937_136_721_953_913_7;
    let eo = -0.002_900_618_712_657_375_647;
    let cat = sofa_star_catalogue();
    let place = apparent_place(&cat.stars()[0], date());
    assert_eq!(place.model(), STAR_ASTROMETRY);
    let equator = place.into_value().equator;
    assert!(angle_between(equator.longitude().radians(), ri - eo) < 1e-12);
    assert!((equator.latitude().radians() - di).abs() < 1e-12);
}

#[test]
fn the_equinox_and_ecliptic_steps_match_an_independent_sofa_route() {
    // GCRS from the CIO-based matrix, then the equinox-based pnm06a for the
    // true equator, and the mean ecliptic (eqec06) plus nutation in
    // longitude for the true ecliptic.
    let (ri, di, _) = sofars::astro::atci13(RC, DC, PR, PD, PX, RV, DATE.0, DATE.1);
    let mut astrom = sofars::astro::IauAstrom::default();
    let mut eo = 0.0;
    sofars::astro::apci13(DATE.0, DATE.1, &mut astrom, &mut eo);
    let cirs = sofars::vm::s2c(ri, di);
    let gcrs = multiply_transposed(&astrom.bpn, &cirs);
    let true_equator = multiply(&sofars::pnp::pnm06a(DATE.0, DATE.1), &gcrs);
    let (ra, dec) = sofars::vm::c2s(&true_equator);
    let (gcrs_ra, gcrs_dec) = sofars::vm::c2s(&gcrs);
    let (mean_longitude, mean_latitude) = sofars::coords::eqec06(DATE.0, DATE.1, gcrs_ra, gcrs_dec);
    let (nutation_longitude, _) = sofars::pnp::nut06a(DATE.0, DATE.1);

    let cat = sofa_star_catalogue();
    let place = apparent_place(&cat.stars()[0], date()).into_value();
    assert!(angle_between(place.equator.longitude().radians(), ra) < 1e-11);
    assert!((place.equator.latitude().radians() - dec).abs() < 1e-11);
    assert!(
        angle_between(
            place.ecliptic.longitude().radians(),
            mean_longitude + nutation_longitude
        ) < 1e-11
    );
    assert!((place.ecliptic.latitude().radians() - mean_latitude).abs() < 1e-11);
}

#[test]
fn a_catalogue_at_another_epoch_is_carried_to_j2000() {
    let at_1991 = sofars::astro::pmsafe(
        RC,
        DC,
        PR,
        PD,
        PX,
        RV,
        2_451_545.0,
        0.0,
        2_451_545.0,
        -8.75 * 365.25,
    )
    .expect("SOFA carries the test star")
    .0;
    let cat = catalogue("1991.25", &[row(7, "", at_1991, 4.0)]);
    let j2000 = cat.stars()[0].j2000();
    assert!(angle_between(j2000.right_ascension, RC) < 1e-11);
    assert!((j2000.declination - DC).abs() < 1e-11);
    assert!((j2000.right_ascension_rate - PR).abs() < 1e-13);
    assert!((j2000.declination_rate - PD).abs() < 1e-13);
    assert!(cat.stars()[0].name().is_none());
}

#[test]
fn point_ids_and_names_find_their_stars() {
    let cat = catalogue(
        "2000.0",
        &[
            row(5, "Alpha", [1.0, 0.2, 0.0, 0.0, 0.01, 0.0], 1.0),
            row(40, "Beta", [2.0, -0.3, 0.0, 0.0, 0.0, 0.0], 2.0),
        ],
    );
    let beta = cat.named("beta").expect("names ignore case");
    assert_eq!(cat.point_id(beta), "star:test:40");
    assert_eq!(cat.by_point_id("star:test:40"), Some(beta));
    assert_eq!(cat.by_point_id("star:test:040"), None);
    assert_eq!(cat.by_point_id("star:other:40"), None);
    assert_eq!(cat.by_point_id("star:test:6"), None);
    assert_eq!(cat.star(5).and_then(|s| s.name()), Some("Alpha"));
    assert_eq!(cat.header("frame"), Some("ICRS"));
}

#[test]
fn a_malformed_catalogue_is_refused() {
    let good = row(1, "A", [1.0, 0.2, 0.0, 0.0, 0.0, 0.0], 1.0);
    let parse = |text: String| Catalogue::parse(&text).map(|_| ());
    assert_eq!(
        parse(format!("# frame: ICRS\n# epoch: 2000.0\n{COLUMNS}{good}")),
        Err(CatalogueError::MissingHeader("catalogue"))
    );
    assert!(matches!(
        parse(format!(
            "# catalogue: test\n# frame: B1950\n# epoch: 2000.0\n{COLUMNS}{good}"
        )),
        Err(CatalogueError::BadHeader { .. })
    ));
    assert_eq!(
        parse(format!("{HEADER}# epoch: 2000.0\nnumber\tname\n{good}")),
        Err(CatalogueError::MissingColumns)
    );
    assert_eq!(
        parse(format!("{HEADER}# epoch: 2000.0\n{COLUMNS}{good}{good}")),
        Err(CatalogueError::Unordered { line: 6 })
    );
    assert!(matches!(
        parse(format!(
            "{HEADER}# epoch: 2000.0\n{COLUMNS}1\tA\t10\t95\t0\t0\t\t\t1\n"
        )),
        Err(CatalogueError::BadRow { line: 5, .. })
    ));
}

#[test]
fn the_sun_crosses_a_star_once_a_year() {
    let cat = catalogue(
        "2000.0",
        &[row(1, "", [2.65, 0.21, 0.0, 0.0, 0.0, 0.0], 1.0)],
    );
    let star = StarLongitude(&cat.stars()[0]);
    let sun = BodyLongitude::new(&ANALYTICAL_EPHEMERIS, ApparentBody::Sun);
    let start = JulianDate::from_julian_day(2_460_310.5).expect("finite");
    let end = JulianDate::from_julian_day(2_460_676.5).expect("finite");
    let window = SearchWindow::new(start, end, 1.0, 1e-6).expect("valid window");
    let crossings =
        longitude_crossings(&sun, &star, Angle::from_degrees(0.0).expect("zero"), window)
            .expect("both sources answer");
    assert_eq!(crossings.len(), 1);
    let at = crossings[0].interval().midpoint();
    let gap = sun.longitude(at).expect("the Sun answers").degrees()
        - star.longitude(at).expect("stars always answer").degrees();
    assert!(((gap + 180.0).rem_euclid(360.0) - 180.0).abs() < 1e-4);
}

fn multiply(m: &[[f64; 3]; 3], v: &[f64; 3]) -> [f64; 3] {
    let mut out = [0.0; 3];
    for (row, value) in m.iter().zip(out.iter_mut()) {
        *value = row[0] * v[0] + row[1] * v[1] + row[2] * v[2];
    }
    out
}

fn multiply_transposed(m: &[[f64; 3]; 3], v: &[f64; 3]) -> [f64; 3] {
    let mut out = [0.0; 3];
    for (column, value) in out.iter_mut().enumerate() {
        *value = m[0][column] * v[0] + m[1][column] * v[1] + m[2][column] * v[2];
    }
    out
}
