use super::*;
use turquet::ayanamsa::precession_between;

fn tt(day: f64) -> JulianDate<TerrestrialTime> {
    JulianDate::from_julian_day(day).unwrap()
}

fn sidereal(id: &str) -> Zodiac {
    Zodiac::Sidereal {
        ayanamsa: named().into_iter().find(|n| n.id == id).unwrap(),
    }
}

fn near(actual: u32, expected: u32) {
    assert!(
        actual.abs_diff(expected) <= 1,
        "{actual} against {expected}"
    );
}

#[test]
fn each_named_definition_gives_its_published_value_at_its_own_epoch() {
    for choice in named() {
        choice.validate().unwrap();
    }
    let lahiri = receipt(&sidereal("lahiri"), tt(2_435_553.5)).unwrap();
    near(shift(&lahiri).unwrap(), 23_250_000);
    let taken_off = lahiri.reference_nutation_microdegrees.unwrap();
    assert!((4_400..4_900).contains(&taken_off), "{taken_off}");
    assert_eq!(lahiri.nutation_in_longitude_microdegrees, Some(taken_off));
    let fagan = receipt(&sidereal("fagan_bradley"), tt(2_433_282.4235)).unwrap();
    near(fagan.ayanamsa_microdegrees.unwrap(), 24_042_044);
    assert_eq!(fagan.reference_nutation_microdegrees, None);
    let raman = receipt(&sidereal("raman"), tt(2_451_545.0)).unwrap();
    near(raman.ayanamsa_microdegrees.unwrap(), 22_412_315);
    assert_eq!(raman.nutation_in_longitude_microdegrees, None);
    assert_eq!(shift(&raman), raman.ayanamsa_microdegrees);
    let kp = receipt(&sidereal("krishnamurti"), tt(2_451_545.0)).unwrap();
    near(kp.ayanamsa_microdegrees.unwrap(), 23_849_475);
    assert!(
        receipt(&Zodiac::Tropical {}, tt(2_451_545.0))
            .unwrap()
            .ayanamsa_microdegrees
            .is_none()
    );
}

#[test]
fn a_precessed_ayanamsa_moves_by_the_general_precession() {
    let (from, to) = (tt(2_435_553.5), tt(2_469_807.5));
    let at = |day| {
        let Zodiac::Sidereal { ayanamsa } = sidereal("lahiri") else {
            unreachable!()
        };
        let Evaluator::Precessed(definition) = ayanamsa.evaluator().unwrap() else {
            unreachable!()
        };
        definition.mean_at(day).degrees()
    };
    let moved = at(to) - at(from);
    assert!((moved - precession_between(from, to).degrees()).abs() < 1e-12);
    assert!((moved - 0.0139 * 93.8).abs() < 0.01, "{moved}");
}

#[test]
fn altered_or_unknown_definitions_are_refused() {
    let mut lahiri = named()[0].clone();
    lahiri.rule = AyanamsaRule::Precessed {
        reference_epoch_tt_jd: "2435553.5".into(),
        value_microarcseconds: 83_700_658_000,
        equinox: EquinoxChoice::Mean,
    };
    assert!(lahiri.validate().unwrap_err().contains("custom"));
    lahiri.id = "yukteswar".into();
    assert!(lahiri.validate().unwrap_err().contains("yukteswar"));
    for (epoch, value) in [
        ("2.4e6", 0),
        ("2451545.", 0),
        ("-2451545", 0),
        ("99", 0),
        ("2451545.0", FULL_CIRCLE_MICROARCSECONDS),
    ] {
        let custom = AyanamsaChoice::custom(epoch.into(), value, EquinoxChoice::Mean);
        assert!(custom.validate().is_err(), "{epoch} {value}");
    }
    let custom = AyanamsaChoice::custom("2451545.0".into(), -3_600_000_000, EquinoxChoice::True);
    custom.validate().unwrap();
    let at = receipt(&Zodiac::Sidereal { ayanamsa: custom }, tt(2_451_545.0)).unwrap();
    near(shift(&at).unwrap(), 359_000_000);
}

#[test]
fn whole_sign_cusps_start_again_at_the_sidereal_sign() {
    let lahiri = receipt(&sidereal("lahiri"), tt(2_451_545.0)).unwrap();
    let offset = shift(&lahiri).unwrap();
    let cusps = |first: u32| std::array::from_fn(|i| (first + 30_000_000 * i as u32) % FULL_CIRCLE);
    let calculated = |cusps_microdegrees| HouseOutcome::Calculated {
        ascendant_microdegrees: 100_000_000,
        midheaven_microdegrees: 10_000_000,
        cusps_microdegrees,
        placements: Vec::new(),
    };
    let mut whole = calculated(cusps(90_000_000));
    place_houses(&lahiri, Some(HouseSystemChoice::WholeSign), &mut whole);
    let mut quadrant = calculated(cusps(100_000_000));
    place_houses(&lahiri, Some(HouseSystemChoice::Placidus), &mut quadrant);
    let (
        HouseOutcome::Calculated {
            cusps_microdegrees: whole,
            ascendant_microdegrees,
            ..
        },
        HouseOutcome::Calculated {
            cusps_microdegrees: quadrant,
            midheaven_microdegrees,
            ..
        },
    ) = (whole, quadrant)
    else {
        unreachable!()
    };
    assert_eq!(ascendant_microdegrees, less(100_000_000, offset));
    assert_eq!(whole[0], 60_000_000);
    assert!(whole.iter().all(|c| c % 30_000_000 == 0));
    assert_eq!(quadrant[0], ascendant_microdegrees);
    assert_eq!(midheaven_microdegrees, less(10_000_000, offset));
    assert_eq!(more(less(5, offset), offset), 5);
}

#[test]
fn a_source_read_in_the_zodiac_matches_the_receipt() {
    let fixed = turquet::longitude::FixedLongitude::new(
        turquet::foundation::Longitude::from_degrees(10.0).unwrap(),
    );
    for id in ["lahiri", "raman"] {
        let zodiac = sidereal(id);
        let at = tt(2_460_000.5);
        let read = InZodiac::new(&fixed, &zodiac)
            .unwrap()
            .longitude(at)
            .unwrap()
            .degrees();
        let stored = less(10_000_000, shift(&receipt(&zodiac, at).unwrap()).unwrap());
        assert!(
            (read * 1e6 - f64::from(stored)).abs() <= 1.0,
            "{id} {read} {stored}"
        );
    }
}
