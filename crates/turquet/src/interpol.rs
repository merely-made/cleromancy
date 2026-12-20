#[inline]
pub fn three_values(y1: f64, y2: f64, y3: f64, n: f64) -> f64 {
    let a = y2 - y1;
    let b = y3 - y2;
    let c = b - a;

    y2 + n * (a + b + n * c) / 2.0
}

pub fn five_values(y1: f64, y2: f64, y3: f64, y4: f64, y5: f64, n: f64) -> f64 {
    let a = y2 - y1;
    let b = y3 - y2;
    let c = y4 - y3;
    let d = y5 - y4;

    let e = b - a;
    let f = c - b;
    let g = d - c;

    let h = f - e;
    let j = g - f;

    let k = (j - h) / 12.0;
    let h_j_12 = (h + j) / 6.0;

    y3 + Horner_eval!(n, 0.0, b + c - h_j_12, f - k, h_j_12, k) / 2.0
}
