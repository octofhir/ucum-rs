# UCUM playground

[Open the playground](https://octofhir.github.io/ucum-rs/) to check unit expressions and convert measurements in your browser. The Rust library runs locally through WebAssembly.

| Try this | Where | Expected result |
| --- | --- | --- |
| Validate acceleration | **Validation** → `m/s2` | Valid UCUM expression |
| Convert a speed | **Unit Operations → Conversion** → `72` from `km/h` to `m/s` | `20` |
| Convert a temperature | **Unit Operations → Conversion** → `20` from `Cel` to `[degF]` | `68` |
| Inspect a pressure unit | **Unit Explorer** → `Pa` | Pascal and its dimensions |

## Run locally

Use stable Rust, `wasm-pack`, Node.js 20.19.x or 22.12+ and pnpm 10.
Start at the repository root. Build the bindings first because the playground
loads `@octofhir/ucum-wasm` from the generated `pkg/` directory.

```sh
wasm-pack build wasm --target web --out-dir ../pkg --out-name octofhir_ucum
cd playground
pnpm install
pnpm dev
```

Open [localhost:5555](http://localhost:5555/) or the address Vite prints if the port is busy.
After editing Rust, repeat the WASM build and install steps before restarting Vite.

Run `pnpm build` from `playground/` to type-check the app and produce `dist/`
for deployment under `/ucum-rs/`.
