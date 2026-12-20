use angle;

#[derive(Debug)]
pub struct GeographPoint {
    pub long: f64,
    pub lat: f64,
}

impl GeographPoint {
    pub fn anglr_sepr(&self, other_point: &GeographPoint) -> f64 {
        angle::anglr_sepr(self.long, self.lat, other_point.long, other_point.lat)
    }
}

#[derive(Debug)]
pub struct EqPoint {
    pub asc: f64,
    pub dec: f64,
}

impl EqPoint {
    pub fn anglr_sepr(&self, other_point: &EqPoint) -> f64 {
        angle::anglr_sepr(self.asc, self.dec, other_point.asc, other_point.dec)
    }
}

#[derive(Debug)]
pub struct EclPoint {
    pub long: f64,
    pub lat: f64,
}

impl EclPoint {
    pub fn anglr_sepr(&self, other_point: &EclPoint) -> f64 {
        angle::anglr_sepr(self.long, self.lat, other_point.long, other_point.lat)
    }
}

#[inline]
pub fn hr_angl_frm_observer_long(green_sidreal: f64, observer_long: f64, asc: f64) -> f64 {
    green_sidreal + observer_long - asc
}

#[inline]
pub fn hr_angl_frm_loc_sidr(local_sidreal: f64, asc: f64) -> f64 {
    local_sidreal - asc
}

pub fn ecl_long_frm_eq(asc: f64, dec: f64, oblq_eclip: f64) -> f64 {
    (asc.sin() * oblq_eclip.cos() + dec.tan() * oblq_eclip.sin()).atan2(asc.cos())
}

pub fn ecl_lat_frm_eq(asc: f64, dec: f64, oblq_eclip: f64) -> f64 {
    (dec.sin() * oblq_eclip.cos() - dec.cos() * oblq_eclip.sin() * asc.sin()).asin()
}

#[macro_export]
macro_rules! ecl_frm_eq {
    ($asc: expr, $dec: expr, $oblq_eclip: expr) => {{
        (
            $crate::compat::coords::ecl_long_frm_eq($asc, $dec, $oblq_eclip),
            $crate::compat::coords::ecl_lat_frm_eq($asc, $dec, $oblq_eclip),
        )
    }};
}

pub fn asc_frm_ecl(ecl_long: f64, ecl_lat: f64, oblq_eclip: f64) -> f64 {
    (ecl_long.sin() * oblq_eclip.cos() - ecl_lat.tan() * oblq_eclip.sin()).atan2(ecl_long.cos())
}

pub fn dec_frm_ecl(ecl_long: f64, ecl_lat: f64, oblq_eclip: f64) -> f64 {
    (ecl_lat.sin() * oblq_eclip.cos() + ecl_lat.cos() * oblq_eclip.sin() * ecl_long.sin()).asin()
}

#[macro_export]
macro_rules! eq_frm_ecl {
    ($ecl_long: expr, $ecl_lat: expr, $oblq_eclip: expr) => {{
        (
            $crate::compat::coords::asc_frm_ecl($ecl_long, $ecl_lat, $oblq_eclip),
            $crate::compat::coords::dec_frm_ecl($ecl_long, $ecl_lat, $oblq_eclip),
        )
    }};
}

pub fn az_frm_eq(hour_angle: f64, dec: f64, observer_lat: f64) -> f64 {
    hour_angle
        .sin()
        .atan2(hour_angle.cos() * observer_lat.sin() - dec.tan() * observer_lat.cos())
}

pub fn alt_frm_eq(hour_angle: f64, dec: f64, observer_lat: f64) -> f64 {
    (observer_lat.sin() * dec.sin() + observer_lat.cos() * dec.cos() * hour_angle.cos()).asin()
}

#[macro_export]
macro_rules! loc_hz_frm_eq {
    ($hour_angle: expr, $dec: expr, $observer_lat: expr) => {{
        (
            $crate::compat::coords::az_frm_eq($hour_angle, $dec, $observer_lat),
            $crate::compat::coords::alt_frm_eq($hour_angle, $dec, $observer_lat),
        )
    }};
}

pub fn hr_angl_frm_hz(az: f64, alt: f64, observer_lat: f64) -> f64 {
    az.sin()
        .atan2(az.cos() * observer_lat.sin() + alt.tan() * observer_lat.cos())
}

pub fn dec_frm_hz(az: f64, alt: f64, observer_lat: f64) -> f64 {
    (observer_lat.sin() * alt.sin() - observer_lat.cos() * alt.cos() * az.cos()).asin()
}

pub fn gal_long_frm_eq(asc: f64, dec: f64) -> f64 {
    303_f64.to_radians()
        - (192.25_f64.to_radians() - asc).sin().atan2(
            27.4_f64.to_radians().sin() * (192.25_f64.to_radians() - asc).cos()
                - 27.4_f64.to_radians().cos() * dec.tan(),
        )
}

pub fn gal_lat_frm_eq(asc: f64, dec: f64) -> f64 {
    (dec.sin() * 27.4_f64.to_radians().sin()
        + dec.cos() * 27.4_f64.to_radians().cos() * (192.25_f64.to_radians() - asc).cos())
    .asin()
}

#[macro_export]
macro_rules! gal_frm_eq {
    ($asc: expr, $dec: expr) => {{
        (
            $crate::compat::coords::gal_long_frm_eq($asc, $dec),
            $crate::compat::coords::gal_lat_frm_eq($asc, $dec),
        )
    }};
}

pub fn asc_frm_gal(gal_long: f64, gal_lat: f64) -> f64 {
    12.25_f64.to_radians()
        + (gal_long - 123_f64.to_radians()).sin().atan2(
            27.4_f64.to_radians().sin() * (gal_long - 123_f64.to_radians()).cos()
                - 27.4_f64.to_radians().cos() * gal_lat.tan(),
        )
}

pub fn dec_frm_gal(gal_long: f64, gal_lat: f64) -> f64 {
    (gal_lat.sin() * 27.4_f64.to_radians().sin()
        + gal_lat.cos() * 27.4_f64.to_radians().cos() * (gal_long - 123_f64.to_radians()).cos())
    .asin()
}

#[macro_export]
macro_rules! eq_frm_gal {
    ($gal_long: expr, $gal_lat: expr) => {{
        (
            $crate::compat::coords::asc_frm_gal($gal_long, $gal_lat),
            $crate::compat::coords::dec_frm_gal($gal_long, $gal_lat),
        )
    }};
}
