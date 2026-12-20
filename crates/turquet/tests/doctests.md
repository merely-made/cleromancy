```compile_fail
use turquet::{houses, foundation::*};
let tt = JulianDate::<TerrestrialTime>::from_julian_day(2451545.0).unwrap();
houses::calculate(tt, tt, Latitude::from_degrees(40.0).unwrap(),
    EastLongitude::from_degrees(-74.0).unwrap(), houses::HouseSystem::Equal);
```

```compile_fail
use turquet::foundation::{Angle, JulianDate, TerrestrialTime};
use turquet::observer::EarthOrientation;
let tt = JulianDate::<TerrestrialTime>::from_julian_day(2_451_545.0).unwrap();
EarthOrientation::new(tt, Angle::from_radians(0.0).unwrap(), Angle::from_radians(0.0).unwrap(), "IERS", "snapshot");
```

```compile_fail
use turquet::foundation::{JulianDate, TerrestrialTime, TrueEquatorEquinoxOfDate, UnitVector};
use turquet::orientation::gcrs_to_true_equator;
let epoch = JulianDate::<TerrestrialTime>::from_julian_day(2_451_545.0).unwrap();
let rotation = gcrs_to_true_equator(epoch).into_value();
let already_of_date = UnitVector::<TrueEquatorEquinoxOfDate>::new([1.0, 0.0, 0.0]).unwrap();
rotation.apply(already_of_date);
```

```compile_fail
use turquet::foundation::{JulianDate, UniversalTime1};
use turquet::orientation::gcrs_to_true_equator;
let ut1 = JulianDate::<UniversalTime1>::from_julian_day(2_451_545.0).unwrap();
gcrs_to_true_equator(ut1);
```
