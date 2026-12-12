//! Reusing a converter must preserve decimal arithmetic and per-reading errors.
use octofhir_ucum::{UnitConverter, convert};

#[test]
fn one_pair_can_be_shared_across_readings() {
    fn require_send_sync<T: Send + Sync>() {}
    require_send_sync::<UnitConverter>();
    let temperature = {
        let names = [String::from("[degF]"), String::from("Cel")];
        UnitConverter::new(&names[0], &names[1]).unwrap()
    };
    // A single floating-point slope and offset can leave a residue at zero.
    assert_eq!(temperature.convert(32.0).unwrap(), 0.0);
    assert_eq!(temperature.convert(-40.0).unwrap(), -40.0);
    assert_eq!(temperature.convert(212.0).unwrap(), 100.0);
}

#[test]
fn invalid_units_fail_during_setup() {
    for (from, to) in [
        ("kg//s", "g/s"),
        ("km", "unknown"),
        ("m", "kg"),
        ("[IU]/mL", "[arb'U]/L"),
    ] {
        let expected = convert(1.0, from, to).unwrap_err();
        let actual = UnitConverter::new(from, to).unwrap_err();
        assert_eq!(actual.kind.code(), expected.kind.code());
        assert_eq!(actual.to_string(), expected.to_string());
    }
}

#[test]
fn errors_apply_only_to_the_failing_reading() {
    let level = UnitConverter::new("W", "B[W]").unwrap();
    assert_eq!(level.convert(1.0).unwrap(), 0.0);
    assert_eq!(
        level.convert(-1.0).unwrap_err().kind.code(),
        "out_of_domain"
    );
    assert_eq!(level.convert(10.0).unwrap(), 1.0);
}

#[test]
fn every_measurement_matches_the_one_shot_result() {
    for (from, to) in [
        ("km/h", "m/s"),
        ("[IU]/mL", "[IU]/L"),
        ("Ym3", "ym3"),
        ("dB", "Np"),
        ("B[V]", "B[mV]"),
        ("mCel", "[degF]"),
        ("[pH]", "mol/L"),
        ("mol/L", "[pH]"),
    ] {
        let converter = UnitConverter::new(from, to).unwrap();
        for value in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::MAX,
            1e-323,
            -0.0,
            0.0,
            7.0,
            123.45,
            -1.0,
        ] {
            let actual = converter.convert(value);
            let expected = convert(value, from, to);
            assert_eq!(
                actual
                    .map(f64::to_bits)
                    .map_err(|err| (err.kind.code(), err.to_string())),
                expected
                    .map(f64::to_bits)
                    .map_err(|err| (err.kind.code(), err.to_string())),
                "{value} {from} to {to}"
            );
        }
    }
}
