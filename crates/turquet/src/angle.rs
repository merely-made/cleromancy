use std;

pub const TWO_PI: f64 = 2.0 * std::f64::consts::PI;

#[inline]
pub fn anglr_sepr(p1a1: f64, p1a2: f64, p2a1: f64, p2a2: f64) -> f64 {
    (p1a2.sin() * p2a2.sin() + p1a2.cos() * p2a2.cos() * (p1a1 - p2a1).cos()).acos()
}

#[inline]
pub fn deg_frm_dms(deg: i64, min: i64, sec: f64) -> f64 {
    let (M, S) = if deg < 0 {
        (-min.abs(), -sec.abs())
    } else {
        (min, sec)
    };

    (deg as f64) + (M as f64) / 60.0 + S / 3600.0
}

#[inline]
pub fn dms_frm_deg(deg: f64) -> (i64, i64, f64) {
    let degree = deg as i64;

    let minutes = (deg - (degree as f64)) * 60.0;
    let minute = minutes as i64;

    let seconds = (minutes - (minute as f64)) * 60.0;

    (degree, minute, seconds)
}

#[inline]
pub fn deg_frm_hms(hour: i64, min: i64, sec: f64) -> f64 {
    15.0 * ((hour as f64) + (min as f64) / 60.0 + sec / 3600.0)
}

#[inline]
pub fn hms_frm_deg(deg: f64) -> (i64, i64, f64) {
    let hours = deg / 15.0;
    let hour = hours as i64;

    let minutes = (hours - (hour as f64)) * 60.0;
    let minute = minutes as i64;

    let seconds = (minutes - (minute as f64)) * 60.0;

    (hour, minute, seconds)
}

#[inline]
pub fn limit_to_360(angl: f64) -> f64 {
    let n = (angl / 360.0) as i64;
    let limited_angl = angl - (360.0 * (n as f64));

    if limited_angl < 0.0 {
        limited_angl + 360.0
    } else {
        limited_angl
    }
}

#[inline]
pub fn limit_to_two_PI(angl: f64) -> f64 {
    let n = (angl / TWO_PI) as i64;
    let limited_angl = angl - (TWO_PI * (n as f64));

    if limited_angl < 0.0 {
        limited_angl + TWO_PI
    } else {
        limited_angl
    }
}
