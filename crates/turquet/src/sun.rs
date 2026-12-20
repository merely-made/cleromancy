use angle;
use coords;
use planet;
use std;
use time;

#[inline]
pub fn semidiameter(sun_earth_dist: f64) -> f64 {
    angle::deg_frm_dms(0, 0, 959.63) / sun_earth_dist
}

pub fn geocent_ecl_pos(JD: f64) -> (coords::EclPoint, f64) {
    let (L, B, R) = planet::heliocent_coords(&planet::Planet::Earth, JD);

    let ecl_point = coords::EclPoint {
        long: angle::limit_to_two_PI(L + std::f64::consts::PI),
        lat: angle::limit_to_two_PI(-B),
    };

    (ecl_point, R)
}

pub fn ecl_coords_to_FK5(JD: f64, ecl_long: f64, ecl_lat: f64) -> (f64, f64) {
    let ecl_long_FK5 = ecl_long - angle::deg_frm_dms(0, 0, 0.09033).to_radians();

    let JC = time::julian_cent(JD);
    let lambda1 = ecl_long - JC * (1.397 + JC * 0.00031).to_radians();

    let ecl_lat_FK5 =
        ecl_lat + angle::deg_frm_dms(0, 0, 0.03916).to_radians() * (lambda1.cos() - lambda1.sin());

    (ecl_long_FK5, ecl_lat_FK5)
}

pub fn geocent_rect_coords(
    sun_geo_long: f64,
    sun_geo_lat: f64,
    sun_rad_vec: f64,
    mn_oblq: f64,
) -> (f64, f64, f64) {
    let x = sun_rad_vec * sun_geo_lat.cos() * sun_geo_long.cos();

    let y = sun_rad_vec
        * (sun_geo_lat.cos() * sun_geo_long.sin() * mn_oblq.cos()
            - sun_geo_lat.sin() * mn_oblq.sin());

    let z = sun_rad_vec
        * (sun_geo_lat.cos() * sun_geo_long.sin() * mn_oblq.sin()
            + sun_geo_lat.sin() * mn_oblq.cos());

    (x, y, z)
}

pub fn ephemeris(
    JD: f64,
    app_long: f64,
    app_long_with_nut: f64,
    oblq_eclip: f64,
) -> (f64, f64, f64) {
    let theta = angle::limit_to_360((JD - 2398220.0) * 360.0 / 25.38).to_radians();
    let I = 7.25_f64.to_radians();
    let K = (73.6667 + 1.3958333 * (JD - 2396758.0) / 36525.0).to_radians();

    let z = app_long - K;
    let sin_z = z.sin();
    let cos_z = z.cos();

    let mut x = (-app_long_with_nut.cos() * oblq_eclip.tan()).atan();
    let mut y = (-cos_z * I.tan()).atan();
    x = magnitude_limited_to_less_than_PI(x);
    y = magnitude_limited_to_less_than_PI(y);

    let B_0 = (sin_z * I.sin()).asin();
    let nu = (-sin_z * I.cos()).atan2(-cos_z);
    let L_0 = angle::limit_to_two_PI(nu - theta);

    let P = x + y;

    (P, B_0, L_0)
}

#[inline]
fn magnitude_limited_to_less_than_PI(a: f64) -> f64 {
    let PI_INTO_THREE_BY_TWO = std::f64::consts::PI * 3.0 / 2.0;

    if a > PI_INTO_THREE_BY_TWO {
        a - angle::TWO_PI
    } else {
        a
    }
}

pub fn synodic_rot(C: i64) -> f64 {
    let M = (281.96 + 26.882476 * (C as f64)).to_radians();

    2398140.227 + 27.2752316 * (C as f64) + 0.1454 * M.sin()
        - 0.0085 * (2.0 * M).sin()
        - 0.0141 * (2.0 * M).cos()
}
