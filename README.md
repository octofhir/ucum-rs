# UCUM for Rust

<p align="center"><img src="https://raw.githubusercontent.com/octofhir/ucum-rs/main/.github/banner.png" alt="OctoFHIR UCUM" width="100%"></p>

[![CI](https://github.com/octofhir/ucum-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/octofhir/ucum-rs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/octofhir-ucum.svg)](https://crates.io/crates/octofhir-ucum)
[![API](https://docs.rs/octofhir-ucum/badge.svg)](https://docs.rs/octofhir-ucum)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/octofhir/ucum-rs/blob/main/LICENSE.md)

Parse units at runtime, check dimensions and convert measurements with the
[Unified Code for Units of Measure](https://ucum.org/) (UCUM). The library
embeds the unit tables, so a sensor gateway, data pipeline or browser app can
work offline. The Rust core runs on `no_std` targets with an allocator.

[Try it in your browser](https://octofhir.github.io/ucum-rs/) ·
[API reference](https://docs.rs/octofhir-ucum) ·
[Step-by-step tutorial](https://github.com/octofhir/ucum-rs/blob/main/TUTORIAL.md)

## Convert a reading

```sh
cargo add octofhir-ucum
```

A speed sensor reports kilometres per hour. Store each reading in metres per
second and reject inputs with an incompatible dimension.

```rust
use octofhir_ucum::{UcumError, convert, is_comparable};

fn main() -> Result<(), UcumError> {
    assert_eq!(convert(90.0, "km/h", "m/s")?, 25.0);
    assert!(is_comparable("kg.m/s2", "N")?);
    assert!(convert(90.0, "kg", "m/s").is_err());
    Ok(())
}
```

| Task | Call | Result |
| --- | --- | --- |
| Normalize a temperature | `convert(0.0, "Cel", "K")` | 273.15 K |
| Convert an imperial drawing | `convert(1.0, "[in_i]", "mm")` | 25.4 mm |
| Interpret a sound level | `convert(20.0, "dB[SPL]", "Pa")` | 0.0002 Pa |
| Check an acceleration unit | `validate("m/s2")` | Valid |
| Catch a common spelling error | `validate("m/s^2")` | Invalid |

UCUM codes are case-sensitive by default. Write `um` for micrometres and
`m2` for square metres. Use `.` for multiplication, as in `N.m`.

## Convert repeated readings

### Keep the result of every reading

With `octofhir-ucum` 0.9.4, call `convert` for each row. Keep the row ID
alongside the result so a bad reading can be reported without discarding
later rows. Here a power meter reports watts and the destination stores
bels relative to one watt.

```rust
use octofhir_ucum::convert;

fn main() {
    let readings = [(101, 1.0), (102, -1.0), (103, f64::NAN), (104, 10.0)];
    let results = readings.map(|(id, watts)| {
        let level = convert(watts, "W", "B[W]").map_err(|error| error.kind.code());
        (id, level)
    });
    assert_eq!(
        results,
        [
            (101, Ok(0.0)),
            (102, Err("out_of_domain")),
            (103, Err("non_finite_value")),
            (104, Ok(1.0)),
        ]
    );
}
```

### Prepare a unit pair once

`UnitConverter` is available in this checkout and was added after 0.9.4.
For a project next to a clone of this repository, use a local dependency.

```toml
[dependencies]
octofhir-ucum = { path = "../ucum-rs" }
```

`UnitConverter` checks compatibility up front and reuses the conversion
for each reading. The loop also works with `no_std` and `alloc`.

```rust
use octofhir_ucum::{UcumError, UnitConverter};

fn main() -> Result<(), UcumError> {
    let concentration = UnitConverter::new("mg/dL", "g/L")?;
    let mut readings = [25.0, 50.0, 125.0];
    for value in &mut readings {
        *value = concentration.convert(*value)?;
    }
    assert_eq!(readings, [0.25, 0.5, 1.25]);
    Ok(())
}
```

A reading can still fail, for example if it is non-finite. In this
in-place loop, earlier readings remain converted if a later one fails.

## Inspect a unit before converting

```rust
use octofhir_ucum::{UcumError, analyse, get_canonical_units, validate};

fn main() -> Result<(), UcumError> {
    let speed = analyse("km/h")?;
    assert_eq!(speed.dimension.to_string(), "L.T-1");

    let force = get_canonical_units("N")?;
    assert_eq!(force.unit, "g.m.s-2");
    assert_eq!(force.factor.to_string(), "1000");

    let error = validate("m/qq").unwrap_err();
    assert_eq!(error.kind.code(), "unit_not_found");
    Ok(())
}
```

`convert` accepts and returns `f64`. For a decimal scale factor, use
`analyse` or `get_canonical_units`. Their `Number` values retain up to 28
significant digits. For rounding, case-insensitive input or the factor and
offset of a linear conversion, use `convert_with_context`.

## Choose the dependencies

| Target | Cargo features | What you get |
| --- | --- | --- |
| Desktop or server | Default (`std`) | Native floating-point math, regex and fuzzy unit search |
| Embedded device | Disable defaults | Parsing, analysis, conversion and arithmetic with `alloc` and `libm` |
| Library using platform math | Disable defaults, add `platform-math` | Native floating-point math without regex or fuzzy search |
| Structured diagnostics | Add `serde` | Serializable errors, including codes and positions |
| Terminal | Add `cli` | The `octofhir-ucum` binary, including search |

For a bare-metal application with an allocator, use this dependency.

```toml
[dependencies]
octofhir-ucum = { version = "0.9.4", default-features = false }
```

To use platform math and serializable errors in a service, enable both features.

```toml
[dependencies]
octofhir-ucum = { version = "0.9.4", default-features = false, features = ["platform-math", "serde"] }
```

## Command line

```sh
cargo install octofhir-ucum --locked --features cli
octofhir-ucum convert 90 km/h m/s
octofhir-ucum convert 20 Cel '[degF]'
octofhir-ucum validate 'kg.m/s2'
octofhir-ucum analyze kPa
octofhir-ucum canonical N
octofhir-ucum comparable W J/s
octofhir-ucum search pascal
```

## Browser and WebAssembly

The [playground](https://octofhir.github.io/ucum-rs/) runs the Rust code in
your browser. To embed it in your own page, build the bindings from the
repository root with [wasm-pack](https://rustwasm.github.io/wasm-pack/).

```sh
wasm-pack build wasm --target web --out-dir ../pkg --out-name octofhir_ucum
```

Run `node playground/test-wasm.mjs` from the repository root to check the
generated bindings without installing the playground dependencies. To run
the same checks in a browser, serve the repository root over HTTP and visit
`/playground/test-wasm.html`.

Initialize the WebAssembly module before calling its exports from an ES
module.

```js
import init, { analyze, convert, comparable } from "./pkg/octofhir_ucum.js";

await init();
console.log(convert(90, "km/h", "m/s")); // 25
console.log(comparable("W", "J/s"));     // true
console.log(analyze("10*1000").factor_exact); // "1e1000"
```

When a nonzero factor overflows or underflows JavaScript's `Number` range,
`factor` is `undefined`. Use `factor_exact` for the decimal string. Invalid
expressions throw a structured error with a stable `code` and, when available,
a byte offset in `position`.

The [playground guide](https://github.com/octofhir/ucum-rs/blob/main/playground/README.md)
covers local development. The bindings are built from source.

## Optional FHIR integration

The `fhir-quantity` feature adds `FhirQuantity`, conversion and comparison
with support for `no_std` + `alloc`. Use `fhir` to include `std` and unit
search as well. Both features are off by default.

```toml
[dependencies]
octofhir-ucum = { version = "0.9.4", default-features = false, features = ["fhir-quantity"] }
```

```rust
use octofhir_ucum::fhir::{FhirError, FhirQuantity, are_equivalent, convert_quantity};

fn main() -> Result<(), FhirError> {
    let mut limit = FhirQuantity::with_ucum_code(500.0, "mg");
    limit.comparator = Some("<".into());
    let converted = convert_quantity(&limit, "g")?;
    assert_eq!(converted.value, 0.5);
    assert_eq!(converted.comparator.as_deref(), Some("<"));

    let exact = FhirQuantity::with_ucum_code(0.5, "g");
    assert!(!are_equivalent(&exact, &converted)?);
    Ok(())
}
```

Conversions use the coded unit even when the display label is localized.
A decreasing scale, such as pH to mol/L, reverses the inequality.

## Specification conformance

The registry comes from the UCUM 2.2 tables dated June 17, 2024. All **573**
active cases in the [bundled functional suite](https://github.com/octofhir/ucum-rs/tree/main/tests/official)
pass. They cover validation, display names, conversion, multiplication and
division. The [user guide](https://github.com/octofhir/ucum-rs/blob/main/USER_GUIDE.md)
explains special units, arbitrary units and how the library resolves differences
between the grammar, tables and tests.

Run the suite and a focused [Criterion benchmark](https://github.com/octofhir/ucum-rs/blob/main/benches/README.md)
from the repository root.

```sh
cargo test --locked --test official
cargo bench --locked --bench benchmarks -- conversion
```

[Changelog](https://github.com/octofhir/ucum-rs/blob/main/CHANGELOG.md) ·
[Contributing](https://github.com/octofhir/ucum-rs/blob/main/CONTRIBUTING.md) ·
[Apache 2.0 license](https://github.com/octofhir/ucum-rs/blob/main/LICENSE.md)
