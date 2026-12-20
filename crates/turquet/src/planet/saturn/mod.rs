use angle;

pub mod moon;
pub mod ring;

pub fn apprnt_mag_muller(delta: f64, r: f64, delU: f64, B: f64) -> f64 {
    -8.68 + 5.0 * (r * delta).log10() + 0.044 * delU.abs() - 2.6 * B.abs().sin()
        + 1.25 * B.sin().powi(2)
}

pub fn apprnt_mag_84(delta: f64, r: f64, delU: f64, B: f64) -> f64 {
    -8.88 + 5.0 * (r * delta).log10() + 0.044 * delU.abs() - 2.6 * B.abs().sin()
        + 1.25 * B.sin().powi(2)
}

#[inline(always)]
fn equatorial_unit_semidiameter() -> f64 {
    angle::deg_frm_dms(0, 0, 82.73).to_radians()
}

#[inline(always)]
fn polar_unit_semidiameter() -> f64 {
    angle::deg_frm_dms(0, 0, 73.82).to_radians()
}

pub fn pol_semidiameter(saturn_earth_dist: f64, earth_lat: f64) -> f64 {
    let a = equatorial_unit_semidiameter();
    let b = polar_unit_semidiameter();
    let k = 1.0 - (b / a).powi(2);

    (a / saturn_earth_dist) * (1.0 - k * earth_lat.cos().powi(2)).sqrt()
}

#[inline(always)]
pub fn eq_semidiameter(saturn_earth_dist: f64) -> f64 {
    equatorial_unit_semidiameter() / saturn_earth_dist
}
