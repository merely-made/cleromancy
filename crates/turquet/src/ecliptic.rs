use angle;
use std::f64::consts::PI;
use time;

pub fn mn_oblq_laskar(JD: f64) -> f64 {
    let u = time::julian_cent(JD) / 100.0;

    Horner_eval!(
        u,
        angle::deg_frm_dms(23, 26, 21.448),
        -angle::deg_frm_dms(0, 0, 4680.93),
        -angle::deg_frm_dms(0, 0, 1.55),
        angle::deg_frm_dms(0, 0, 1999.25),
        -angle::deg_frm_dms(0, 0, 51.38),
        -angle::deg_frm_dms(0, 0, 249.67),
        -angle::deg_frm_dms(0, 0, 39.05),
        angle::deg_frm_dms(0, 0, 7.12),
        angle::deg_frm_dms(0, 0, 27.87),
        angle::deg_frm_dms(0, 0, 5.79),
        angle::deg_frm_dms(0, 0, 2.45)
    )
    .to_radians()
}

pub fn mn_oblq_IAU(JD: f64) -> f64 {
    let u = time::julian_cent(JD) / 100.0;

    Horner_eval!(
        u,
        angle::deg_frm_dms(23, 26, 21.448),
        -angle::deg_frm_dms(0, 0, 46.815),
        -angle::deg_frm_dms(0, 0, 0.00059),
        angle::deg_frm_dms(0, 0, 0.001813)
    )
    .to_radians()
}

pub fn eclip_points_on_hz(oblq_eclip: f64, observer_lat: f64, loc_sidreal: f64) -> (f64, f64) {
    let p = (-loc_sidreal.cos())
        .atan2(oblq_eclip.sin() * observer_lat.tan() + oblq_eclip.cos() * loc_sidreal.sin());

    (p, p + PI)
}

pub fn angl_betwn_eclip_and_hz(oblq_eclip: f64, observer_lat: f64, loc_sidreal: f64) -> f64 {
    (oblq_eclip.cos() * observer_lat.sin()
        - oblq_eclip.sin() * observer_lat.cos() * loc_sidreal.sin())
    .acos()
}
