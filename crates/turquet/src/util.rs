#[inline]
pub fn round_upto_digits(float: f64, decimal_digits: u32) -> f64 {
    let mut d = 1.0;

    for _ in 1..(decimal_digits + 1) {
        d *= 10.0;
    }

    (float * d).round() / d
}

#[macro_export]
macro_rules! Horner_eval
{
    ($x:expr, $c:expr, $($a:expr),*) =>
    {
        {
            let mut y = $c;
            let mut u = 1.0;
            $(
                u *= $x;
                y += u * $a;
            )*
            y
        }
    }
}
