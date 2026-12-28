import { createBindings, createRuntime, type WasmRuntime } from "./abi.js";
import { WASM_BASE64 } from "./wasm-inline.generated.js";

let runtime: WasmRuntime | null = null;

function decodeBase64(base64: string): Uint8Array<ArrayBuffer> {
  const maybeBuffer = (globalThis as { Buffer?: typeof Buffer }).Buffer;
  if (maybeBuffer !== undefined) {
    const buf = maybeBuffer.from(base64, "base64");
    const copy = new Uint8Array(buf.byteLength);
    copy.set(buf);
    return copy;
  }
  const binary = atob(base64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) {
    bytes[i] = binary.charCodeAt(i);
  }
  return bytes;
}

function ensureRuntime(): WasmRuntime {
  if (runtime === null) {
    const bytes = decodeBase64(WASM_BASE64);
    const module = new WebAssembly.Module(bytes);
    const instance = new WebAssembly.Instance(module);
    runtime = createRuntime(instance);
  }
  return runtime;
}

/** 인라인 엔트리에서는 첫 호출 시 자동 동기 초기화된다. */
export function initSync(): void {
  ensureRuntime();
}

/** 다른 엔트리와의 호환성을 위해 제공되는 멱등 비동기 초기화 함수. */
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
