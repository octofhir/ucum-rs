//! FHIR Quantity comparison across unit scales and comparator boundaries.
#![cfg(feature = "fhir-quantity")]

use octofhir_ucum::ErrorKind;
use octofhir_ucum::fhir::{FhirError, FhirQuantity, are_equivalent, convert_quantity};

fn bound(value: f64, code: &str, comparator: &str) -> FhirQuantity {
    let mut quantity = FhirQuantity::with_ucum_code(value, code);
    quantity.comparator = Some(comparator.into());
    quantity
}

fn check_both(a: &FhirQuantity, b: &FhirQuantity, expected: bool) {
    for (left, right) in [(a, b), (b, a)] {
        assert_eq!(
            are_equivalent(left, right).unwrap(),
            expected,
            "{left:?}, {right:?}"
        );
    }
}

#[test]
fn questionnaire_values_use_codes_and_convert_into_the_limits_unit() {
    let mut answer = FhirQuantity::with_ucum_code(10_000.0, "m");
    answer.unit = Some("metres".into());
    let km = convert_quantity(&answer, "km").unwrap();
    assert_eq!(km.value, 10.0);
    assert!(km.value > 5.0 && km.value < 50.0);
    check_both(&answer, &km, true);
}

#[test]
fn relative_tolerance_does_not_turn_small_measurements_into_zero() {
    let gram = |n| FhirQuantity::with_ucum_code(n, "g");
    let nanogram = |n| FhirQuantity::with_ucum_code(n, "ng");
    check_both(&gram(1e-9), &gram(2e-9), false);
    check_both(&gram(1e-9), &nanogram(2.0), false);
    check_both(&gram(1e-9), &nanogram(1.0000005), true);
    check_both(&gram(0.0), &nanogram(1.0), false);
    check_both(&gram(0.0), &nanogram(-0.0), true);
}

#[test]
fn relative_comparison_is_symmetric_across_offset_scales() {
    let freezing = FhirQuantity::with_ucum_code(0.0, "Cel");
    check_both(&freezing, &FhirQuantity::with_ucum_code(273.15, "K"), true);
    check_both(
        &freezing,
        &FhirQuantity::with_ucum_code(273.1501, "K"),
        false,
    );
}

#[test]
fn a_bound_matches_only_the_same_kind_of_bound() {
    let exact = FhirQuantity::with_ucum_code(5.0, "mg");
    let below = bound(0.005, "g", "<");
    check_both(&exact, &below, false);
    check_both(&below, &bound(5.0, "mg", ">"), false);
    check_both(&below, &bound(5.0, "mg", "<="), false);
    check_both(&below, &bound(5.0, "mg", "<"), true);
    check_both(&exact, &bound(5.0, "mg", "ad"), false);
}

#[test]
fn decreasing_scales_reverse_inequalities_preserving_inclusion() {
    for (from, to) in [
        ("<", ">"),
        ("<=", ">="),
        (">", "<"),
        (">=", "<="),
        ("ad", "ad"),
    ] {
        let ph = bound(7.0, "[pH]", from);
        let mol = convert_quantity(&ph, "mol/L").unwrap();
        assert_eq!(mol.comparator.as_deref(), Some(to));
        let back = convert_quantity(&mol, "[pH]").unwrap();
        assert_eq!(back.comparator.as_deref(), Some(from));
        check_both(&ph, &bound(1e-7, "mol/L", to), true);
        if from != to {
            check_both(&ph, &bound(1e-7, "mol/L", from), false);
        }
        assert_eq!(
            convert_quantity(&ph, "[pH]").unwrap().comparator,
            ph.comparator
        );
    }
}

#[test]
fn either_operand_must_be_finite() {
    let real = FhirQuantity::with_ucum_code(1.0, "m");
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let invalid = FhirQuantity::with_ucum_code(value, "m");
        for result in [
            are_equivalent(&invalid, &real),
            are_equivalent(&real, &invalid),
        ] {
            assert!(
                matches!(result, Err(FhirError::UcumError(err)) if matches!(err.kind, ErrorKind::NonFiniteValue { .. }))
            );
        }
    }
}

#[test]
fn logarithmic_domain_errors_are_independent_of_operand_order() {
    let zero = FhirQuantity::with_ucum_code(0.0, "mol/L");
    let ph = FhirQuantity::with_ucum_code(7.0, "[pH]");
    for (left, right) in [(&zero, &ph), (&ph, &zero)] {
        assert!(
            matches!(are_equivalent(left, right), Err(FhirError::UcumError(err)) if matches!(err.kind, ErrorKind::OutOfDomain { .. }))
        );
    }
}
