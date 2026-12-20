#[inline]
pub fn diameter(abs_mag: f64, albedo: f64) -> f64 {
    1000.0 * 10_f64.powf(3.12 - abs_mag / 5.0 - 0.217147 * albedo.log10())
}

#[inline]
pub fn apparent_diameter(true_diameter: f64, asteroid_earth_dist: f64) -> f64 {
    1.3788 * true_diameter / asteroid_earth_dist
}
