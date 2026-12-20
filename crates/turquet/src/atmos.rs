use angle;
use std::f64::consts::PI;

pub fn refrac_frm_apprnt_alt_15(apprnt_alt: f64) -> f64 {
    let x = angle::deg_frm_dms(0, 0, 0.0668).to_radians() * (PI - apprnt_alt).tan();

    angle::deg_frm_dms(0, 0, 58.294).to_radians() * (PI - apprnt_alt).tan() - x * x * x
}

pub fn refrac_frm_true_alt_15(true_alt: f64) -> f64 {
    let x = angle::deg_frm_dms(0, 0, 0.0824).to_radians() * (PI - true_alt).tan();

    angle::deg_frm_dms(0, 0, 58.276).to_radians() * (PI - true_alt).tan() - x * x * x
}

pub fn refrac_frm_apprnt_alt(apprnt_alt: f64) -> f64 {
    if apprnt_alt == PI {
        0.0
    } else {
        let apprnt_alt_deg = apprnt_alt.to_degrees();
        let a = apprnt_alt_deg + 7.31 / (apprnt_alt_deg + 4.4);
        let R = 1.0 / a.to_radians().tan();

        (R / 60.0).to_radians()
    }
}

pub fn refrac_frm_true_alt(true_alt: f64) -> f64 {
    if true_alt == PI {
        0.0
    } else {
        let true_alt_deg = true_alt.to_degrees();
        let a = true_alt_deg + 10.3 / (true_alt_deg + 5.11);
        let R = 1.02 / a.to_radians().tan();

        (R / 60.0).to_radians()
    }
}

#[inline(always)]
pub fn refrac_by_pressr(pressure: f64) -> f64 {
    pressure / 1010.0
}

#[inline(always)]
pub fn refrac_by_temp(temp: f64) -> f64 {
    283.0 / temp
}
