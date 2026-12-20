use super::{rising, HouseError, HouseSystem, Houses, DIVISION_HOUSE_GEOMETRY};
use foundation::Longitude;
use std::f64::consts::{FRAC_PI_2, PI};

const STEP: f64 = PI / 6.0;
const OFFSETS: [f64; 4] = [STEP, 2.0 * STEP, 4.0 * STEP, 5.0 * STEP];
const INTERMEDIATE: [usize; 4] = [10, 11, 1, 2];

pub(super) fn houses(
    system: HouseSystem,
    theta: f64,
    epsilon: f64,
    phi: f64,
    ascendant: Longitude,
    midheaven: Longitude,
) -> Result<Houses, HouseError> {
    let (asc, mc) = (ascendant.radians(), midheaven.radians());
    let cusps = match system {
        HouseSystem::Porphyry => quadrants(asc, mc, porphyry(asc, mc)),
        HouseSystem::Alcabitius => quadrants(asc, mc, alcabitius(theta, epsilon, asc)),
        HouseSystem::Meridian => meridian(theta, epsilon),
        HouseSystem::Morinus => morinus(theta, epsilon),
        HouseSystem::Regiomontanus => {
            let tp = phi.tan();
            quadrants(
                asc,
                mc,
                oblique(theta, epsilon, OFFSETS.map(|h| (h, (tp * h.sin()).atan())))?,
            )
        },
        HouseSystem::Campanus => {
            let (sp, cp) = phi.sin_cos();
            let circles = OFFSETS.map(|z| {
                let (sz, cz) = z.sin_cos();
                ((cp * sz).atan2(cz), (sp * sz).asin())
            });
            quadrants(asc, mc, oblique(theta, epsilon, circles)?)
        },
        HouseSystem::Topocentric => {
            let tp = phi.tan();
            let (near, far) = ((tp / 3.0).atan(), (2.0 * tp / 3.0).atan());
            let circles = [
                (OFFSETS[0], near),
                (OFFSETS[1], far),
                (OFFSETS[2], far),
                (OFFSETS[3], near),
            ];
            quadrants(asc, mc, oblique(theta, epsilon, circles)?)
        },
        HouseSystem::Koch => quadrants(asc, mc, koch(theta, epsilon, phi, mc)?),
        HouseSystem::WholeSign | HouseSystem::Equal | HouseSystem::Placidus => {
            unreachable!("built by the parent module")
        },
    };
    let offsets = cusps.map(|c| (c - cusps[0]).rem_euclid(2.0 * PI));
    if offsets.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(HouseError::UnorderedCusps);
    }
    let mut longitudes = [ascendant; 12];
    for (slot, cusp) in longitudes.iter_mut().zip(cusps) {
        *slot = Longitude::from_radians(cusp).map_err(|_| HouseError::UnorderedCusps)?;
    }
    if !matches!(system, HouseSystem::Meridian | HouseSystem::Morinus) {
        longitudes[0] = ascendant;
        longitudes[9] = midheaven;
    }
    Ok(Houses {
        system,
        model: DIVISION_HOUSE_GEOMETRY,
        ascendant,
        midheaven,
        cusps: longitudes,
    })
}

fn quadrants(asc: f64, mc: f64, intermediate: [f64; 4]) -> [f64; 12] {
    let mut cusps = [asc; 12];
    cusps[9] = mc;
    for (index, cusp) in INTERMEDIATE.iter().zip(intermediate) {
        cusps[*index] = cusp;
    }
    for i in [0, 1, 2, 9, 10, 11] {
        cusps[(i + 6) % 12] = cusps[i] + PI;
    }
    cusps
}

fn porphyry(asc: f64, mc: f64) -> [f64; 4] {
    let upper = (asc - mc).rem_euclid(2.0 * PI);
    let lower = PI - upper;
    [
        mc + upper / 3.0,
        mc + 2.0 * upper / 3.0,
        asc + lower / 3.0,
        asc + 2.0 * lower / 3.0,
    ]
}

fn alcabitius(theta: f64, epsilon: f64, asc: f64) -> [f64; 4] {
    let ce = epsilon.cos();
    let ascension = (asc.sin() * ce).atan2(asc.cos());
    let diurnal = (ascension - theta).rem_euclid(2.0 * PI);
    let nocturnal = PI - diurnal;
    [
        theta + diurnal / 3.0,
        theta + 2.0 * diurnal / 3.0,
        theta + diurnal + nocturnal / 3.0,
        theta + diurnal + 2.0 * nocturnal / 3.0,
    ]
    .map(|alpha| on_ecliptic(alpha, ce))
}

fn on_ecliptic(alpha: f64, ce: f64) -> f64 {
    alpha.sin().atan2(alpha.cos() * ce)
}

fn meridian(theta: f64, epsilon: f64) -> [f64; 12] {
    let ce = epsilon.cos();
    std::array::from_fn(|i| on_ecliptic(theta + ((i + 3) % 12) as f64 * STEP, ce))
}

fn morinus(theta: f64, epsilon: f64) -> [f64; 12] {
    let ce = epsilon.cos();
    std::array::from_fn(|i| {
        let alpha = theta + ((i + 3) % 12) as f64 * STEP;
        (alpha.sin() * ce).atan2(alpha.cos())
    })
}

fn oblique(theta: f64, epsilon: f64, circles: [(f64, f64); 4]) -> Result<[f64; 4], HouseError> {
    let mut cusps = [0.0; 4];
    for (cusp, (offset, pole)) in cusps.iter_mut().zip(circles) {
        *cusp = rising(theta + offset - FRAC_PI_2, epsilon, pole)
            .ok_or(HouseError::UndefinedAscendant)?;
    }
    Ok(cusps)
}

fn koch(theta: f64, epsilon: f64, phi: f64, mc: f64) -> Result<[f64; 4], HouseError> {
    let declination = (epsilon.sin() * mc.sin()).asin();
    let ratio = phi.tan() * declination.tan();
    if !ratio.is_finite() || ratio.abs() >= 1.0 {
        return Err(HouseError::KochUnavailable);
    }
    let third = (FRAC_PI_2 + ratio.asin()) / 3.0;
    let mut cusps = [0.0; 4];
    for (cusp, j) in cusps.iter_mut().zip([-2.0, -1.0, 1.0, 2.0]) {
        *cusp = rising(theta + j * third, epsilon, phi).ok_or(HouseError::KochUnavailable)?;
    }
    Ok(cusps)
}
