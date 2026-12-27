import { readFile } from 'node:fs/promises';
import init, * as ucum from '../pkg/octofhir_ucum.js';
import { checkWasm } from './check-wasm.mjs';

const wasm = new URL('../pkg/octofhir_ucum_bg.wasm', import.meta.url);
await init({ module_or_path: await readFile(wasm) });
checkWasm(ucum);
console.log('UCUM web bindings passed');
