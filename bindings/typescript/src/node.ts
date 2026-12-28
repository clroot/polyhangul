import { readFileSync } from "node:fs";
import { createBindings, createRuntime, type WasmRuntime } from "./abi.js";

let runtime: WasmRuntime | null = null;

function ensureRuntime(): WasmRuntime {
  if (runtime === null) {
    const bytes = readFileSync(new URL("./polyhangul.wasm", import.meta.url));
    const module = new WebAssembly.Module(bytes);
    const instance = new WebAssembly.Instance(module);
    runtime = createRuntime(instance);
  }
  return runtime;
}

/** Node.js 환경에서는 첫 호출 시 자동으로 동기 초기화되므로 호출하지 않아도 된다. */
export function initSync(): void {
  ensureRuntime();
}

/** 다른 런타임과의 호환성을 위해 제공되는 멱등 비동기 초기화 함수. */
export async function init(): Promise<void> {
  ensureRuntime();
}

const bindings = createBindings(ensureRuntime);

export const {
  disassemble,
  assemble,
  decompose,
  compose,
  normalize,
  strokeCount,
  choseong,
  matches,
  find,
  findAll,
  matchIndices,
  josaPick,
  josa,
  finalSound,
  hasBatchim,
  pronounce,
  romanize,
  qwertyToHangul,
  hangulToQwerty,
  numberToHangul,
  numberToMixed,
  amountToHangul,
  nativeNumber,
} = bindings;

export {
  JOSA_LIST,
  parseJosa,
  type FinalSound,
  type Josa,
  type JosaPair,
  type Match,
  type NativeNumberOptions,
  type NumberOptions,
  type Syllable,
  type WasmSource,
} from "./types.js";
