# UCUM benchmarks

[The Criterion suite](benchmarks.rs) measures the Rust API from parsing a
unit code to converting a value. Run these commands from the repository root.

```sh
cargo bench --locked --bench benchmarks
cargo bench --locked --bench benchmarks -- 'conversion/temperature'
```

Use one of these filters after `--` to measure a particular workload.

| Filter | What runs |
| --- | --- |
| `parsing_categories/engineering` | Parse electrical and mechanical units including `Ohm`, `Hz` and `kPa` |
| `evaluation/compound` | Evaluate an already parsed `kg.m/s2` expression |
| `conversion/temperature` | Convert Celsius to Fahrenheit (`Cel` to `[degF]`) |
| `conversion/levels` | Convert decibels to nepers (`dB` to `Np`) |
| `registry/defined_forms` | Enumerate compatible atoms for length, temperature, arbitrary units and force |
| `registry/check_property` | Check that a measurement in `mm[Hg]` is a pressure |
| `real_world_usage/engineering_calc` | Analyse `kPa.m2`, pressure times area |

## Compare a change

Save a baseline before editing, then run the same filter again on the same
machine with the same Rust toolchain, features and target directory.

```sh
cargo bench --locked --bench benchmarks -- conversion --save-baseline before
# Apply the change, then compare.
cargo bench --locked --bench benchmarks -- conversion --baseline before
```

Open `target/criterion/report/index.html` for the HTML report. If you set
`CARGO_TARGET_DIR`, look under its `criterion/` directory instead.
