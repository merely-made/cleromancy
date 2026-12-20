use foundation::{
    Direction, JulianDate, Modelled, TerrestrialTime, TrueEclipticEquinoxOfDate,
    TrueEquatorEquinoxOfDate,
};
use orientation;

pub fn declination_and_right_ascension(
    direction: Direction<TrueEclipticEquinoxOfDate>,
    epoch: JulianDate<TerrestrialTime>,
) -> Modelled<Direction<TrueEquatorEquinoxOfDate>> {
    let rotation = orientation::true_ecliptic_to_true_equator(epoch);
    let (model, accuracy) = (rotation.model(), rotation.accuracy());
    let equatorial = rotation
        .into_value()
        .apply(direction.to_unit_vector())
        .to_direction();
    Modelled::new(equatorial, model, accuracy)
}
