use orbit;
use std::f64::consts::PI;

#[inline]
pub fn true_anom(ecc_anom: f64, ecc: f64) -> f64 {
    2.0 * ((1.0 + ecc).sqrt() * (ecc_anom / 2.0).tan()).atan2((1.0 - ecc).sqrt())
}

#[inline]
pub fn rad_vec_frm_ecc_anom(ecc_anom: f64, a: f64, ecc: f64) -> f64 {
    a * (1.0 - ecc * ecc_anom.cos())
}

#[inline]
pub fn rad_vec_frm_true_anom(true_anom: f64, a: f64, ecc: f64) -> f64 {
    a * (1.0 - ecc * ecc) / (1.0 + ecc * true_anom.cos())
}

pub fn ecc_anom(mean_anom: f64, ecc: f64, accuracy: f64) -> f64 {
    let mut prev_E = 0.0;
    let mut E = mean_anom;

    while (E - prev_E).abs() > accuracy {
        prev_E = E;
        E = mean_anom + ecc * E.sin();
    }

    E
}

#[inline]
pub fn vel(r: f64, a: f64) -> f64 {
    42.1219 * (1.0 / r - 0.5 / a).sqrt()
}

#[inline]
pub fn perih_vel(a: f64, e: f64) -> f64 {
    29.7847 * ((1.0 + e) / ((1.0 - e) * a)).sqrt()
}

#[inline]
pub fn aph_vel(a: f64, e: f64) -> f64 {
    29.7847 * ((1.0 - e) / ((1.0 + e) * a)).sqrt()
}

#[inline]
pub fn length_ramanujan(a: f64, b: f64) -> f64 {
    PI * (3.0 * (a + b) - ((a + 3.0 * b) * (3.0 * a + b)).sqrt())
}

pub fn length(a: f64, b: f64) -> f64 {
    let A = (a + b) / 2.0;
    let G = (a * b).sqrt();
    let H = (2.0 * a * b) / (a + b);

    PI * (21.0 * A - 2.0 * G - 3.0 * H) / 8.0
}

#[inline(always)]
pub fn semimaj_axis(perih: f64, ecc: f64) -> f64 {
    perih / (1.0 - ecc)
}

#[inline(always)]
pub fn mn_motion(semimaj_ax: f64) -> f64 {
    0.01720209895 / semimaj_ax.powf(1.5)
}

#[inline]
pub fn passage_through_node(
    w: f64,
    n: f64,
    a: f64,
    e: f64,
    T: f64,
    node: &orbit::Node,
) -> (f64, f64) {
    match *node {
        orbit::Node::Ascend => pass_through_node(-w, n, a, e, T),
        orbit::Node::Descend => pass_through_node(PI - w, n, a, e, T),
    }
}

fn pass_through_node(v: f64, n: f64, a: f64, e: f64, T: f64) -> (f64, f64) {
    let E = 2.0 * ((1.0 - e).sqrt() * (v / 2.0).tan()).atan2((1.0 + e).sqrt());
    let M = E - e * E.sin();

    (T + M / n, a * (1.0 - e * E.cos()))
}
