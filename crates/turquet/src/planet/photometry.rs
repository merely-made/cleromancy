use super::*;

#[inline]
pub fn illum_frac_frm_phase_angl(i: f64) -> f64 {
    (1.0 + i.cos()) / 2.0
}

#[inline]
pub fn illum_frac_frm_dist(r: f64, delta: f64, R: f64) -> f64 {
    let x = r + delta;

    (x * x - R * R) / (4.0 * r * delta)
}

#[inline]
pub fn phase_angl(r: f64, delta: f64, R: f64) -> f64 {
    (r * r + delta * delta - R * R) / (2.0 * r * delta)
}

pub fn pos_angle_of_bright_limb(
    sun_eq_point: coords::EqPoint,
    planet_eq_point: coords::EqPoint,
) -> f64 {
    let a = sun_eq_point.dec.cos();
    let n = a * (sun_eq_point.asc - planet_eq_point.asc).sin();
    let d = sun_eq_point.dec.sin() * planet_eq_point.dec.cos()
        - planet_eq_point.dec.sin() * (sun_eq_point.asc - planet_eq_point.asc).cos() * a;

    n.atan2(d)
}

pub fn semidiameter<'a>(planet: &Planet, planet_earth_dist: f64) -> Result<f64, &'a str> {
    let s = match *planet {
        Planet::Mercury => angle::deg_frm_dms(0, 0, 3.360).to_radians(),
        Planet::Venus => angle::deg_frm_dms(0, 0, 8.410).to_radians(),
        Planet::Mars => angle::deg_frm_dms(0, 0, 4.680).to_radians(),
        Planet::Uranus => angle::deg_frm_dms(0, 0, 35.02).to_radians(),
        Planet::Neptune => angle::deg_frm_dms(0, 0, 33.50).to_radians(),

        Planet::Jupiter => jupiter::eq_semidiameter(1.0),
        Planet::Saturn => saturn::eq_semidiameter(1.0),

        Planet::Earth => {
            return Err("Planet::Earth was passed to the function planet::semidiameter()");
        },
    };

    Ok(s / planet_earth_dist)
}

pub fn apprnt_mag_muller<'a>(planet: &Planet, i: f64, delta: f64, r: f64) -> Result<f64, &'a str> {
    let x = 5.0 * (r * delta).log10();

    match *planet {
        Planet::Mercury => Ok(x + 1.16 + (i - 50.0) * (0.02838 + (i - 50.0) * 0.000102)),
        Planet::Venus => Ok(x - 4.0 + i * (0.01322 + i * i * 0.0000004247)),
        Planet::Earth => {
            return Err("Planet::Earth was passed to the function planet::apprnt_mag_muller()");
        },
        Planet::Mars => Ok(x - 1.3 + i * 0.01486),
        Planet::Jupiter => Ok(x - 8.93),
        Planet::Saturn => {
            return Err(
                "Planet::Saturn was passed to the function planet::apprnt_mag_muller(). Use the function planet::saturn::apprnt_mag_muller() instead.",
            );
        },
        Planet::Uranus => Ok(x - 6.85),
        Planet::Neptune => Ok(x - 7.05),
    }
}

pub fn apprnt_mag_84<'a>(planet: &Planet, i: f64, delta: f64, r: f64) -> Result<f64, &'a str> {
    let x = 5.0 * (r * delta).log10();

    match *planet {
        Planet::Mercury => Ok(x - 0.42 + i * (0.0380 - i * (0.000273 - i * 0.00000200))),
        Planet::Venus => Ok(x - 4.40 + i * (0.0009 + i * (0.000239 - i * 0.00000065))),
        Planet::Earth => {
            return Err("Planet::Earth was passed to the function planet::apprnt_mag_84()");
        },
        Planet::Mars => Ok(x - 1.52 + i * 0.016),
        Planet::Jupiter => Ok(x - 9.4 + i * 0.005),
        Planet::Saturn => {
            return Err(
                "Planet::Saturn was passed to the function planet::apprnt_mag_84(). Use the function planet::saturn::apprnt_mag_84() instead.",
            );
        },
        Planet::Uranus => Ok(x - 7.19),
        Planet::Neptune => Ok(x - 6.87),
    }
}
