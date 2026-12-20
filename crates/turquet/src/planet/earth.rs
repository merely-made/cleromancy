use angle;
use coords;
use time;

#[inline(always)]
pub fn flat_fac() -> f64 {
    1.0 / 298.257223563
}

#[inline(always)]
pub fn eq_rad() -> f64 {
    6378.137
}

#[inline]
pub fn pol_rad() -> f64 {
    eq_rad() * (1.0 - flat_fac())
}

#[inline]
pub fn ecc_of_meridian() -> f64 {
    (flat_fac() * (2.0 - flat_fac())).sqrt()
}

#[inline]
pub fn approx_geodesic_dist(p1: &coords::GeographPoint, p2: &coords::GeographPoint) -> f64 {
    6371.0 * p1.anglr_sepr(&p2)
}

pub fn geodesic_dist(p1: &coords::GeographPoint, p2: &coords::GeographPoint) -> f64 {
    let f = (p1.lat + p2.lat) / 2.0;
    let g = (p1.lat - p2.lat) / 2.0;
    let lam = (p1.long - p2.long) / 2.0;

    let s = (g.sin() * lam.cos()).powi(2) + (f.cos() * lam.sin()).powi(2);
    let c = (g.cos() * lam.cos()).powi(2) + (f.sin() * lam.sin()).powi(2);
    let om = ((s / c).sqrt()).atan();

    let r = (s * c).sqrt() / om;
    let d = 2.0 * om * eq_rad();

    let h1 = (3.0 * r - 1.0) / (2.0 * c);
    let h2 = (3.0 * r + 1.0) / (2.0 * s);

    d * (1.0 + flat_fac() * h1 * (f.sin() * g.cos()).powi(2)
        - flat_fac() * h2 * (f.cos() * g.sin()).powi(2))
}

pub fn rho_sin_cos_phi(geograph_lat: f64, height: f64) -> (f64, f64) {
    let u = (geograph_lat.tan() * pol_rad() / eq_rad()).atan();
    let x = height / (eq_rad() * 1000.0);

    let rho_sin_phi = (u.sin() * pol_rad() / eq_rad()) + (geograph_lat.sin() * x);
    let rho_cos_phi = u.cos() + (geograph_lat.cos() * x);

    (rho_sin_phi, rho_cos_phi)
}

pub fn rho(geograph_lat: f64) -> f64 {
    0.9983271 + 0.0016764 * (2.0 * geograph_lat).cos() - 0.0000035 * (4.0 * geograph_lat).cos()
}

#[inline(always)]
pub fn rot_angular_velocity() -> f64 {
    0.00007292114992
}

pub fn rad_of_parll_lat(geograph_lat: f64) -> f64 {
    let e = ecc_of_meridian();

    eq_rad() * geograph_lat.cos() / (1.0 - (e * geograph_lat.sin()).powi(2)).sqrt()
}

#[inline(always)]
pub fn linear_velocity_at_lat(geograph_lat: f64) -> f64 {
    rot_angular_velocity() * rad_of_parll_lat(geograph_lat)
}

pub fn rad_curv_of_meridian(lat: f64) -> f64 {
    let e = ecc_of_meridian();

    eq_rad() * (1.0 - e * e) / (1.0 - (e * lat.sin()).powi(2)).powf(1.5)
}

pub fn geograph_geocent_lat_diff(geograph_lat: f64) -> f64 {
    angle::deg_frm_dms(0, 0, 692.73) * (2.0 * geograph_lat).sin()
        - angle::deg_frm_dms(0, 0, 1.16) * (4.0 * geograph_lat).sin()
}

pub fn equation_of_time(JD: f64, sun_asc: f64, nut_long: f64, tru_oblq: f64) -> f64 {
    let t = time::julian_mill(JD);
    let L = angle::limit_to_360(
        280.4664567
            + t * (360007.6982779
                + t * (0.030328 + t * (1.0 / 49931.0 - t * (1.0 / 15300.0 + t / 2000000.0)))),
    );

    (L - 0.0057183 - sun_asc.to_degrees() + nut_long.to_degrees() * tru_oblq.cos()).to_radians()
}

pub fn angl_betwn_diurnal_path_and_hz(dec: f64, observer_lat: f64) -> f64 {
    let B = dec.tan() * observer_lat.tan();
    let C = (1.0 - B * B).sqrt();

    (C * dec.cos()).atan2(observer_lat.tan())
}
