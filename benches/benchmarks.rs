#![allow(clippy::result_large_err)] // UcumError is intentionally large, see src/lib.rs

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use octofhir_ucum::{
    Case, Number, UnitConverter, analyse, convert, evaluate, parse_expression, validate,
    validate_with_case,
};
use std::hint::black_box;

/// Parsing across expression complexities
fn bench_parsing_by_complexity(c: &mut Criterion) {
    let mut group = c.benchmark_group("parsing_by_complexity");
    let test_cases = [
        ("simple_unit", "m"),
        ("prefixed_unit", "kg"),
        ("basic_product", "kg.m"),
        ("simple_quotient", "m/s"),
        ("complex_expression", "kg.m/s2"),
        ("medical_units", "mg/dL"),
        ("multiple_powers", "m2.kg/s3/A"),
        ("nested_quotient", "J/mol/K"),
        ("leading_division", "/min"),
        ("annotation", "m{length}"),
        ("ten_power", "10*3.mol"),
        ("parentheses", "(kg.m)/s2"),
        ("square_brackets", "[in_i]"),
        ("celsius", "Cel"),
    ];
    for (name, expr) in &test_cases {
        group.bench_with_input(BenchmarkId::new("parse", name), expr, |b, &expr| {
            b.iter(|| parse_expression(black_box(expr)))
        });
    }
    group.finish();
}

/// Parsing of unit categories
fn bench_parsing_categories(c: &mut Criterion) {
    let mut group = c.benchmark_group("parsing_categories");
    let categories: [(&str, &[&str]); 4] = [
        ("base_units", &["m", "s", "g", "rad", "K", "C", "cd"]),
        (
            "prefixed",
            &["km", "mg", "us", "kPa", "mL", "cm", "mm", "ng"],
        ),
        (
            "medical",
            &["mg/dL", "mmol/L", "meq/L", "U/L", "mm[Hg]", "{beats}/min"],
        ),
        (
            "engineering",
            &["N", "Pa", "J", "W", "V", "Ohm", "Hz", "kPa"],
        ),
    ];
    for (category, units) in categories {
        for unit in units {
            group.bench_with_input(BenchmarkId::new(category, unit), unit, |b, &unit| {
                b.iter(|| parse_expression(black_box(unit)))
            });
        }
    }
    group.finish();
}

/// Evaluation of parsed expressions
fn bench_evaluation(c: &mut Criterion) {
    let mut group = c.benchmark_group("evaluation");
    for (name, expr) in [
        ("simple", "kg"),
        ("prefixed", "mg"),
        ("compound", "kg.m/s2"),
        ("complex", "mg/dL"),
        ("arbitrary", "[IU]/mL"),
        ("special", "dB[SPL]"),
    ] {
        let parsed = parse_expression(expr).unwrap();
        group.bench_function(name, |b| b.iter(|| evaluate(black_box(&parsed))));
    }
    group.finish();
}

/// High-level API functions
fn bench_api_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("api");
    group.bench_function("validate", |b| b.iter(|| validate(black_box("kg.m/s2"))));
    for code in [
        "mg", "mg/dL", "kg/m2", "mm[Hg]", "10*3/uL", "mg/kg/d", "/min",
    ] {
        group.bench_with_input(BenchmarkId::new("validate_unit", code), code, |b, code| {
            b.iter(|| validate(black_box(code)).unwrap())
        });
    }
    for code in ["pal", "mg/dl", "mg/kg/d"] {
        group.bench_with_input(
            BenchmarkId::new("validate_insensitive", code),
            code,
            |b, code| b.iter(|| validate_with_case(black_box(code), Case::Insensitive).unwrap()),
        );
    }
    group.bench_function("validate_invalid", |b| {
        b.iter(|| validate(black_box("kg.mx/s2")))
    });
    group.bench_function("analyse", |b| b.iter(|| analyse(black_box("kg.m/s2"))));
    group.finish();
}

/// Conversions: linear, with an offset and through a special function
fn bench_conversion(c: &mut Criterion) {
    let mut group = c.benchmark_group("conversion");
    for (name, from, to) in [
        ("linear", "mg/dL", "g/L"),
        ("speed", "km/h", "m/s"),
        ("acceleration", "m/s/s", "cm/s2"),
        ("reciprocal", "/min", "s-1"),
        ("customary", "[lb_av]", "kg"),
        ("temperature", "Cel", "[degF]"),
        ("levels", "dB", "Np"),
        ("logarithmic", "[pH]", "mol/L"),
        ("arbitrary", "[IU]/mL", "[IU]/L"),
    ] {
        group.bench_function(name, |b| {
            b.iter(|| convert(black_box(7.0), black_box(from), black_box(to)))
        });
        let converter = UnitConverter::new(from, to).unwrap();
        group.bench_function(BenchmarkId::new("prepared", name), |b| {
            b.iter(|| converter.convert(black_box(7.0)))
        });
    }
    group.finish();
}

/// Exercise the number conversions on both whole and fractional readings.
fn bench_readings(c: &mut Criterion) {
    let readings = [
        0.0, 0.1, 97.5, 500.0, 300.0, -4.2, 85.75, 19.125, 35.1, 100.05, 3.55, 120.0, 30.0, 1.005,
        7.25, 2.1,
    ];
    let mut group = c.benchmark_group("prepared_readings");
    group.throughput(criterion::Throughput::Elements(readings.len() as u64));
    for (from, to) in [
        ("mg/dL", "g/L"),
        ("mg", "ug"),
        ("[IU]/mL", "[IU]/L"),
        ("km/h", "m/s"),
        ("Cel", "[degF]"),
        ("[lb_av]", "kg"),
        ("g", "g"),
    ] {
        let converter = UnitConverter::new(from, to).unwrap();
        group.bench_function(format!("{from} to {to}"), |b| {
            b.iter(|| {
                for &value in black_box(&readings) {
                    black_box(converter.convert(value).unwrap());
                }
            })
        });
    }
    group.finish();
}

/// Quantity values and long decimal factors with more digits than retained.
fn bench_decimal_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("decimal_parsing");
    let long = format!("1.{}", "3".repeat(1_000_000));
    for (name, input) in [
        ("measurement", "123.456789012345678e-10"),
        ("long_fraction", long.as_str()),
    ] {
        group.bench_function(name, |b| b.iter(|| Number::parse(black_box(input))));
    }
    group.finish();
}

/// Parser features: powers of ten and annotations
fn bench_parser_features(c: &mut Criterion) {
    let mut group = c.benchmark_group("parser_features");
    for expr in &["10*3", "10^-2", "10*6.mol", "10^-12.kg"] {
        group.bench_with_input(BenchmarkId::new("ten_power", expr), expr, |b, &expr| {
            b.iter(|| parse_expression(black_box(expr)))
        });
    }
    for expr in &["m{length}", "kg{mass}", "s{time}", "K{temperature}"] {
        group.bench_with_input(BenchmarkId::new("annotations", expr), expr, |b, &expr| {
            b.iter(|| parse_expression(black_box(expr)))
        });
    }
    group.finish();
}

/// Edge cases
fn bench_edge_cases(c: &mut Criterion) {
    let mut group = c.benchmark_group("edge_cases");
    group.bench_function("empty", |b| b.iter(|| parse_expression(black_box(""))));
    group.bench_function("single_char", |b| {
        b.iter(|| parse_expression(black_box("m")))
    });
    group.bench_function("nested_parens", |b| {
        b.iter(|| parse_expression(black_box("((kg.m)/s)/mol")))
    });
    let long_expr = "kg.m.s.A.K.mol.cd/kg.m.s.A.K.mol.cd";
    group.bench_function("long_expression", |b| {
        b.iter(|| parse_expression(black_box(long_expr)))
    });
    group.finish();
}

/// Look up compatible choices for a quantity before converting it.
fn bench_registry(c: &mut Criterion) {
    use octofhir_ucum::{get_defined_forms, validate_in_property};
    let mut group = c.benchmark_group("registry");
    for unit in ["m", "K", "[IU]", "kg.m/s2"] {
        group.bench_with_input(BenchmarkId::new("defined_forms", unit), unit, |b, code| {
            b.iter(|| get_defined_forms(black_box(code)))
        });
    }
    group.bench_function("check_property", |b| {
        b.iter(|| validate_in_property(black_box("mm[Hg]"), black_box("pressure")))
    });
    group.finish();
}

/// End-to-end usage patterns
fn bench_real_world_usage(c: &mut Criterion) {
    let mut group = c.benchmark_group("real_world_usage");
    group.bench_function("validate_parse_evaluate", |b| {
        b.iter(|| {
            let expr = "mg/dL";
            let _ = validate(black_box(expr));
            let parsed = parse_expression(black_box(expr)).unwrap();
            let _ = evaluate(black_box(&parsed));
        })
    });
    group.bench_function("medical_dosing", |b| {
        b.iter(|| convert(black_box(5.0), black_box("mg/kg/d"), black_box("ug/kg/h")))
    });
    group.bench_function("engineering_calc", |b| {
        b.iter(|| analyse(black_box("kPa.m2")))
    });
    group.finish();
}

criterion_group!(
    benches,
    bench_parsing_by_complexity,
    bench_parsing_categories,
    bench_evaluation,
    bench_api_operations,
    bench_conversion,
    bench_readings,
    bench_decimal_parsing,
    bench_parser_features,
    bench_edge_cases,
    bench_registry,
    bench_real_world_usage
);
criterion_main!(benches);
