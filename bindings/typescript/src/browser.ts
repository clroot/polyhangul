import { createBindings, createRuntime, type WasmRuntime } from "./abi.js";
import type { WasmSource } from "./types.js";

let runtime: WasmRuntime | null = null;
let initPromise: Promise<void> | null = null;

function getRuntime(): WasmRuntime {
  if (runtime === null) {
    throw new Error(
      "polyhangul WASM 모듈이 초기화되지 않았습니다. 먼저 `await init()` 또는 `initSync(module)`을 호출하세요.",
    );
  }
  return runtime;
}

async function instantiateFromResponse(response: Response): Promise<WebAssembly.Instance> {
  if (typeof WebAssembly.instantiateStreaming === "function") {
    const fallbackResponse = response.clone();
    try {
      const { instance } = await WebAssembly.instantiateStreaming(response);
      return instance;
    } catch {
      const bytes = await fallbackResponse.arrayBuffer();
      const { instance } = await WebAssembly.instantiate(bytes);
      return instance;
    }
  }
  const bytes = await response.arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes);
  return instance;
}

async function load(source?: WasmSource): Promise<WebAssembly.Instance> {
  const input = source ?? new URL("./polyhangul.wasm", import.meta.url);
  if (input instanceof WebAssembly.Module) {
    return WebAssembly.instantiate(input);
  }
  if (typeof input === "string" || input instanceof URL) {
    const response = await fetch(input);
    if (!response.ok) {
      throw new Error(`polyhangul.wasm 다운로드 실패 (${response.status}): ${String(input)}`);
    }
    return instantiateFromResponse(response);
  }
  if (ArrayBuffer.isView(input) || input instanceof ArrayBuffer) {
    const { instance } = await WebAssembly.instantiate(input);
    return instance;
  }
  const response = await input;
  return instantiateFromResponse(response);
}

/**
 * 미리 로드한 `WebAssembly.Module` 또는 바이트 버퍼로 동기 초기화한다.
 * Cloudflare Workers 등에서 `import wasm from "polyhangul/wasm"`과 함께 쓸 수 있다.
 */
export function initSync(source: WebAssembly.Module | BufferSource): void {
  if (runtime !== null) return;
  const module = source instanceof WebAssembly.Module ? source : new WebAssembly.Module(source);
  runtime = createRuntime(new WebAssembly.Instance(module));
}

/**
 * 브라우저·Edge 환경에서 WASM 모듈을 비동기로 초기화한다.
 * 인자를 생략하면 같은 디렉터리의 `polyhangul.wasm`을 `fetch`한다.
 */
export async function init(source?: WasmSource): Promise<void> {
  if (runtime !== null) return;
  if (initPromise !== null) return initPromise;
  initPromise = load(source)
    .then((instance) => {
      runtime = createRuntime(instance);
    })
    .catch((err) => {
      initPromise = null;
      throw err;
    });
  return initPromise;
}

const bindings = createBindings(getRuntime);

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
