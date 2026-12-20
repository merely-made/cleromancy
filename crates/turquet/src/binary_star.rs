use angle;

#[inline]
pub fn mn_ann_motion_of_compan(P: f64) -> f64 {
    angle::TWO_PI / P
}

#[inline]
pub fn mn_anom_of_compan(n: f64, t: f64, T: f64) -> f64 {
    n * (t - T)
}

#[inline]
pub fn rad_vec(a: f64, e: f64, ecc_anom: f64) -> f64 {
    a * (1.0 - e * ecc_anom.cos())
}

#[inline]
pub fn true_anom(e: f64, ecc_anom: f64) -> f64 {
    2.0 * (((1.0 + e) / (1.0 - e)).sqrt() * (ecc_anom / 2.0).tan()).atan()
}

pub fn apprnt_coords_angl(asc_node_coords: f64, true_anom: f64, w: f64, i: f64) -> f64 {
    let x = ((true_anom + w).sin() * i.cos()).atan2((true_anom + w).cos());

    angle::limit_to_two_PI(x + asc_node_coords)
}

pub fn anglr_sepr(rad_vec: f64, true_anom: f64, w: f64, i: f64) -> f64 {
    rad_vec * (((true_anom + w).sin() * i.cos()).powi(2) + (true_anom + w).cos().powi(2)).sqrt()
}

pub fn ecc_of_apprnt_orb(e: f64, w: f64, i: f64) -> f64 {
    let i_cos = i.cos();
    let e_w_cos = e * w.cos();
    let e_w_cos_sqr = e_w_cos * e_w_cos;

    let a = (1.0 - e_w_cos_sqr) * i_cos * i_cos;
    let b = e * w.sin() * e_w_cos * i_cos;
    let c = 1.0 - e_w_cos_sqr;
    let d = ((a - c) * (a - c) + 4.0 * b * b).sqrt();

    ((2.0 * d) / (a + c + d)).sqrt()
}
