import {
  JOSA_FORMS,
  JOSA_ID_MAP,
  type FinalSound,
  type JosaPair,
  type Match,
  type NativeNumberOptions,
  type NumberOptions,
  type Syllable,
} from "./types.js";

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { ignoreBOM: true });

const I64_MIN = -(1n << 63n);
const I64_MAX = (1n << 63n) - 1n;
const U64_MAX = (1n << 64n) - 1n;

const FINAL_SOUNDS: readonly FinalSound[] = ["vowel", "rieul", "consonant", "unknown"];

interface WasmExports {
  memory: WebAssembly.Memory;
  in_buf_ptr(): number;
  in_buf_cap(): number;
  out_bytes_ptr(): number;
  out_u32_ptr(): number;
  alloc(len: number): number;
  dealloc(ptr: number, len: number): void;
  disassemble(ptr: number, len: number): number;
  assemble(ptr: number, len: number): number;
  normalize(ptr: number, len: number): number;
  stroke_count(ptr: number, len: number): number;
  decompose_char(cp: number): number;
  decompose_str(ptr: number, len: number): number;
  compose(cho: number, jung: number, jong: number): number;
  choseong(ptr: number, len: number): number;
  matches(tPtr: number, tLen: number, qPtr: number, qLen: number): number;
  find(tPtr: number, tLen: number, qPtr: number, qLen: number): number;
  find_all(tPtr: number, tLen: number, qPtr: number, qLen: number): number;
  match_indices(bPtr: number, bLen: number, qPtr: number, qLen: number): number;
  josa_pick_index(wPtr: number, wLen: number, josaId: number): number;
  final_sound(ptr: number, len: number): number;
  has_batchim(ptr: number, len: number): number;
  pronounce(ptr: number, len: number): number;
  romanize(ptr: number, len: number): number;
  qwerty_to_hangul(ptr: number, len: number): number;
  hangul_to_qwerty(ptr: number, len: number): number;
  number_to_hangul(n: bigint, spacing: number): number;
  number_to_mixed(n: bigint, spacing: number): number;
  amount_to_hangul(n: bigint): number;
  native_number(n: number, counter: number): number;
}

export interface WasmRuntime {
  readonly exports: WasmExports;
  readonly inPtr: number;
  readonly inCap: number;
  syncMemory(): void;
  u8(): Uint8Array;
  u32(): Uint32Array;
  dv(): DataView;
  decodeOut(len: number): string;
  withStr<R>(text: string, fn: (ptr: number, len: number) => R): R;
  withTwoStr<R>(
    first: string,
    second: string,
    fn: (p1: number, l1: number, p2: number, l2: number) => R,
  ): R;
}

export function createRuntime(instance: WebAssembly.Instance): WasmRuntime {
  const exports = instance.exports as unknown as WasmExports;
  const inPtr = exports.in_buf_ptr() >>> 0;
  const inCap = exports.in_buf_cap() >>> 0;
  let cachedBuf: ArrayBufferLike | null = null;
  let cachedU8 = new Uint8Array(0);
  let cachedU32 = new Uint32Array(0);
  let cachedDv = new DataView(new ArrayBuffer(0));

  function syncMemory(): void {
    const buf = exports.memory.buffer;
    if (buf !== cachedBuf) {
      cachedBuf = buf;
      cachedU8 = new Uint8Array(buf);
      cachedU32 = new Uint32Array(buf);
      cachedDv = new DataView(buf);
    }
  }

  function decodeOut(len: number): string {
    if (len === 0) return "";
    syncMemory();
    const ptr = exports.out_bytes_ptr() >>> 0;
    return decoder.decode(cachedU8.subarray(ptr, ptr + len));
  }

  function withStr<R>(text: string, fn: (ptr: number, len: number) => R): R {
    if (text.length === 0) return fn(inPtr, 0);
    if (text.length * 3 <= inCap) {
      syncMemory();
      const { written } = encoder.encodeInto(text, cachedU8.subarray(inPtr, inPtr + inCap));
      return fn(inPtr, written);
    }
    const bytes = encoder.encode(text);
    const ptr = exports.alloc(bytes.length) >>> 0;
    try {
      syncMemory();
      cachedU8.set(bytes, ptr);
      return fn(ptr, bytes.length);
    } finally {
      exports.dealloc(ptr, bytes.length);
    }
  }

  function withTwoStr<R>(
    first: string,
    second: string,
    fn: (p1: number, l1: number, p2: number, l2: number) => R,
  ): R {
    if (first.length * 3 + second.length * 3 <= inCap) {
      syncMemory();
      const r1 =
        first.length === 0
          ? { written: 0 }
          : encoder.encodeInto(first, cachedU8.subarray(inPtr, inPtr + inCap));
      const p2 = inPtr + r1.written;
      const r2 =
        second.length === 0
          ? { written: 0 }
          : encoder.encodeInto(second, cachedU8.subarray(p2, inPtr + inCap));
      return fn(inPtr, r1.written, p2, r2.written);
    }
    const b1 = encoder.encode(first);
    const b2 = encoder.encode(second);
    const total = b1.length + b2.length;
    if (total <= inCap) {
      syncMemory();
      cachedU8.set(b1, inPtr);
      cachedU8.set(b2, inPtr + b1.length);
      return fn(inPtr, b1.length, inPtr + b1.length, b2.length);
    }
    const p1 = exports.alloc(b1.length) >>> 0;
    const p2 = exports.alloc(b2.length) >>> 0;
    try {
      syncMemory();
      cachedU8.set(b1, p1);
      cachedU8.set(b2, p2);
      return fn(p1, b1.length, p2, b2.length);
    } finally {
      exports.dealloc(p2, b2.length);
      exports.dealloc(p1, b1.length);
    }
  }

  syncMemory();

  return {
    exports,
    inPtr,
    inCap,
    syncMemory,
    u8: () => cachedU8,
    u32: () => cachedU32,
    dv: () => cachedDv,
    decodeOut,
    withStr,
    withTwoStr,
  };
}

function singleCodePoint(s: string): number {
  const cp = s.codePointAt(0);
  if (cp === undefined) return -1;
  const charLen = cp > 0xffff ? 2 : 1;
  return s.length === charLen ? cp : -1;
}

function toI64(value: number | bigint, name: string): bigint {
  if (typeof value === "bigint") {
    if (value < I64_MIN || value > I64_MAX) {
      throw new RangeError(`${name}은(는) 64비트 부호 있는 정수 범위여야 합니다: ${value}`);
    }
    return value;
  }
  if (!Number.isSafeInteger(value)) {
    throw new RangeError(
      `${name}은(는) 안전한 정수여야 합니다. 더 큰 정수는 bigint로 전달하세요: ${value}`,
    );
  }
  return BigInt(value);
}

function toU64(value: number | bigint, name: string): bigint {
  if (typeof value === "bigint") {
    if (value < 0n || value > U64_MAX) {
      throw new RangeError(`${name}은(는) 0 이상 64비트 정수 범위여야 합니다: ${value}`);
    }
    return value;
  }
  if (!Number.isSafeInteger(value) || value < 0) {
    throw new RangeError(
      `${name}은(는) 0 이상의 안전한 정수여야 합니다. 더 큰 정수는 bigint로 전달하세요: ${value}`,
    );
  }
  return BigInt(value);
}

function resolveJosaId(particle: JosaPair): number {
  const id = JOSA_ID_MAP.get(particle);
  if (id === undefined) {
    throw new RangeError(`지원하지 않는 조사 표기입니다: ${String(particle)}`);
  }
  return id;
}

function readSyllable(rt: WasmRuntime): Syllable {
  rt.syncMemory();
  const base = (rt.exports.out_u32_ptr() >>> 0) >>> 2;
  const u32 = rt.u32();
  const cho = u32[base] ?? 0;
  const jung = u32[base + 1] ?? 0;
  const jong = u32[base + 2] ?? 0;
  return {
    choseong: String.fromCodePoint(cho),
    jungseong: String.fromCodePoint(jung),
    jongseong: jong === 0 ? null : String.fromCodePoint(jong),
  };
}

export function createBindings(getRuntime: () => WasmRuntime) {
  return {
    /** 한글을 자판으로 치는 낱자까지 나눈다(`"값이"` → `"ㄱㅏㅂㅅㅇㅣ"`). */
    disassemble(text: string): string {
      const rt = getRuntime();
      return rt.decodeOut(rt.withStr(text, (p, l) => rt.exports.disassemble(p, l)));
    },

    /** 두벌식 입력기와 같은 규칙으로 낱자를 음절로 모은다(`"ㄱㅏㅂㅅㅇㅣ"` → `"값이"`). */
    assemble(text: string): string {
      const rt = getRuntime();
      return rt.decodeOut(rt.withStr(text, (p, l) => rt.exports.assemble(p, l)));
    },

    /** 완성형 음절 하나(또는 NFD 1음절)를 초성·중성·종성으로 나눈다. 음절 하나가 아니면 `null`. */
    decompose(syllable: string): Syllable | null {
      const rt = getRuntime();
      if (syllable.length === 1) {
        return rt.exports.decompose_char(syllable.charCodeAt(0)) === 1 ? readSyllable(rt) : null;
      }
      const ok = rt.withStr(syllable, (p, l) => rt.exports.decompose_str(p, l));
      return ok === 1 ? readSyllable(rt) : null;
    },

    /** 호환 자모로 완성형 한글 음절 하나를 만든다. 유효하지 않은 조합이면 `null`. */
    compose(choseong: string, jungseong: string, jongseong?: string | null): string | null {
      const rt = getRuntime();
      const cho = singleCodePoint(choseong);
      const jung = singleCodePoint(jungseong);
      if (cho < 0 || jung < 0) return null;
      let jong = 0;
      if (jongseong !== undefined && jongseong !== null) {
        jong = singleCodePoint(jongseong);
        if (jong < 0) return null;
      }
      const cp = rt.exports.compose(cho, jung, jong);
      return cp === 0 ? null : String.fromCodePoint(cp);
    },

    /** 첫가끝 자모로 풀린 한글(NFD)을 완성형(NFC)으로 모은다. */
    normalize(text: string): string {
      const rt = getRuntime();
      return rt.decodeOut(rt.withStr(text, (p, l) => rt.exports.normalize(p, l)));
    },

    /** 한글을 쓰는 데 드는 획수의 합을 반환한다. 한글이 아닌 문자는 0획으로 센다. */
    strokeCount(text: string): number {
      const rt = getRuntime();
      return rt.withStr(text, (p, l) => rt.exports.stroke_count(p, l)) >>> 0;
    },

    /** 음절을 초성으로 바꾼다(`"네이버 123"` → `"ㄴㅇㅂ 123"`). */
    choseong(text: string): string {
      const rt = getRuntime();
      return rt.decodeOut(rt.withStr(text, (p, l) => rt.exports.choseong(p, l)));
    },

    /** 초성이나 입력 중인 글자로 검색해 맞는 곳이 있는지 확인한다. 빈 검색어는 `true`. */
    matches(text: string, query: string): boolean {
      const rt = getRuntime();
      return rt.withTwoStr(text, query, (p1, l1, p2, l2) => rt.exports.matches(p1, l1, p2, l2)) === 1;
    },

    /** 검색어와 처음 맞는 UTF-16 범위를 반환한다. 없으면 `null`. */
    find(text: string, query: string): Match | null {
      const rt = getRuntime();
      const found = rt.withTwoStr(text, query, (p1, l1, p2, l2) => rt.exports.find(p1, l1, p2, l2));
      if (found === 0) return null;
      rt.syncMemory();
      const base = (rt.exports.out_u32_ptr() >>> 0) >>> 2;
      const u32 = rt.u32();
      return { start: u32[base] ?? 0, end: u32[base + 1] ?? 0 };
    },

    /** 검색어와 맞는 모든 UTF-16 범위를 앞에서부터 반환한다(겹치는 결과 포함). */
    findAll(text: string, query: string): Match[] {
      const rt = getRuntime();
      const count = rt.withTwoStr(text, query, (p1, l1, p2, l2) =>
        rt.exports.find_all(p1, l1, p2, l2),
      );
      if (count === 0) return [];
      rt.syncMemory();
      const base = (rt.exports.out_u32_ptr() >>> 0) >>> 2;
      const u32 = rt.u32();
      const out: Match[] = new Array(count);
      for (let i = 0; i < count; i++) {
        out[i] = { start: u32[base + i * 2] ?? 0, end: u32[base + i * 2 + 1] ?? 0 };
      }
      return out;
    },

    /**
     * 여러 문자열을 단일 WASM 호출로 검색해 일치하는 0-based 인덱스 배열을 반환한다.
     * 대량 인메모리 필터링 시 JS ↔ WASM 경계 왕복 비용을 N회에서 1회로 줄인다.
     */
    matchIndices(texts: readonly string[], query: string): number[] {
      if (texts.length === 0) return [];
      if (query.length === 0) {
        return Array.from({ length: texts.length }, (_, i) => i);
      }
      const rt = getRuntime();
      let batchWorst = 0;
      for (let i = 0; i < texts.length; i++) {
        batchWorst += 4 + (texts[i] as string).length * 3;
      }
      const queryWorst = query.length * 3;

      let count: number;
      if (batchWorst + queryWorst <= rt.inCap) {
        rt.syncMemory();
        const u8 = rt.u8();
        const dv = rt.dv();
        let offset = rt.inPtr;
        for (let i = 0; i < texts.length; i++) {
          const item = texts[i] as string;
          const lenPos = offset;
          offset += 4;
          const { written } = encoder.encodeInto(item, u8.subarray(offset, rt.inPtr + rt.inCap));
          dv.setUint32(lenPos, written, true);
          offset += written;
        }
        const batchLen = offset - rt.inPtr;
        const qPtr = offset;
        const { written: qLen } = encoder.encodeInto(query, u8.subarray(qPtr, rt.inPtr + rt.inCap));
        count = rt.exports.match_indices(rt.inPtr, batchLen, qPtr, qLen);
      } else {
        const encodedItems: Uint8Array[] = new Array(texts.length);
        let batchLen = 0;
        for (let i = 0; i < texts.length; i++) {
          const b = encoder.encode(texts[i] as string);
          encodedItems[i] = b;
          batchLen += 4 + b.length;
        }
        const qBytes = encoder.encode(query);
        const bPtr = rt.exports.alloc(batchLen) >>> 0;
        const qPtr = rt.exports.alloc(qBytes.length) >>> 0;
        try {
          rt.syncMemory();
          const u8 = rt.u8();
          const dv = rt.dv();
          let offset = bPtr;
          for (let i = 0; i < encodedItems.length; i++) {
            const b = encodedItems[i] as Uint8Array;
            dv.setUint32(offset, b.length, true);
            offset += 4;
            u8.set(b, offset);
            offset += b.length;
          }
          u8.set(qBytes, qPtr);
          count = rt.exports.match_indices(bPtr, batchLen, qPtr, qBytes.length);
        } finally {
          rt.exports.dealloc(qPtr, qBytes.length);
          rt.exports.dealloc(bPtr, batchLen);
        }
      }

      if (count === 0) return [];
      rt.syncMemory();
      const base = (rt.exports.out_u32_ptr() >>> 0) >>> 2;
      const u32 = rt.u32();
      const result: number[] = new Array(count);
      for (let i = 0; i < count; i++) {
        result[i] = u32[base + i] ?? 0;
      }
      return result;
    },

    /** 낱말 뒤에 올 조사만 고른다(`josaPick("서울(Seoul)", "으로/로")` → `"로"`). */
    josaPick(word: string, particle: JosaPair): string {
      const id = resolveJosaId(particle);
      const rt = getRuntime();
      const formIndex = rt.withStr(word, (p, l) => rt.exports.josa_pick_index(p, l, id));
      const picked = JOSA_FORMS[formIndex];
      if (picked === undefined) {
        throw new RangeError(`지원하지 않는 조사 표기입니다: ${String(particle)}`);
      }
      return picked;
    },

    /** 낱말 뒤에 알맞은 조사를 붙인다(`josa("사과", "을/를")` → `"사과를"`). */
    josa(word: string, particle: JosaPair): string {
      const id = resolveJosaId(particle);
      const rt = getRuntime();
      const formIndex = rt.withStr(word, (p, l) => rt.exports.josa_pick_index(p, l, id));
      const picked = JOSA_FORMS[formIndex];
      if (picked === undefined) {
        throw new RangeError(`지원하지 않는 조사 표기입니다: ${String(particle)}`);
      }
      return word + picked;
    },

    /** 낱말을 읽었을 때 끝나는 소리를 판별한다. */
    finalSound(word: string): FinalSound {
      const rt = getRuntime();
      const code = rt.withStr(word, (p, l) => rt.exports.final_sound(p, l));
      return FINAL_SOUNDS[code] ?? "unknown";
    },

    /** 마지막 글자가 받침 있는 한글 음절인지 확인한다. */
    hasBatchim(word: string): boolean {
      const rt = getRuntime();
      return rt.withStr(word, (p, l) => rt.exports.has_batchim(p, l)) === 1;
    },

    /** 표준 발음법에 따라 소리 나는 대로 적는다(`"국물"` → `"궁물"`). */
    pronounce(text: string): string {
      const rt = getRuntime();
      return rt.decodeOut(rt.withStr(text, (p, l) => rt.exports.pronounce(p, l)));
    },

    /** 국어의 로마자 표기법에 따라 소문자로 적는다(`"신라"` → `"silla"`). */
    romanize(text: string): string {
      const rt = getRuntime();
      return rt.decodeOut(rt.withStr(text, (p, l) => rt.exports.romanize(p, l)));
    },

    /** 영문 자판으로 잘못 친 글을 두벌식 한글로 바꾼다(`"dkssud"` → `"안녕"`). */
    qwertyToHangul(text: string): string {
      const rt = getRuntime();
      return rt.decodeOut(rt.withStr(text, (p, l) => rt.exports.qwerty_to_hangul(p, l)));
    },

    /** 한글을 두벌식으로 칠 때 누르는 영문 자판 글자로 바꾼다(`"안녕"` → `"dkssud"`). */
    hangulToQwerty(text: string): string {
      const rt = getRuntime();
      return rt.decodeOut(rt.withStr(text, (p, l) => rt.exports.hangul_to_qwerty(p, l)));
    },

    /** 정수를 말하듯 한글로 읽는다(`101_000_000` → `"일억 백만"`). */
    numberToHangul(number: number | bigint, options?: NumberOptions): string {
      const n = toI64(number, "number");
      const spacing = options?.spacing ?? true;
      const rt = getRuntime();
      return rt.decodeOut(rt.exports.number_to_hangul(n, spacing ? 1 : 0));
    },

    /** 숫자에 한글 단위를 섞어 쓴다(`123_456_789` → `"1억 2,345만 6,789"`). */
    numberToMixed(number: number | bigint, options?: NumberOptions): string {
      const n = toI64(number, "number");
      const spacing = options?.spacing ?? true;
      const rt = getRuntime();
      return rt.decodeOut(rt.exports.number_to_mixed(n, spacing ? 1 : 0));
    },

    /** 금액을 계약서·영수증 방식으로 읽는다(`113_560` → `"일십일만삼천오백육십"`). */
    amountToHangul(amount: number | bigint): string {
      const n = toU64(amount, "amount");
      const rt = getRuntime();
      return rt.decodeOut(rt.exports.amount_to_hangul(n));
    },

    /** 1부터 99까지의 정수를 고유어로 읽는다. 범위 밖이면 `null`. */
    nativeNumber(number: number, options?: NativeNumberOptions): string | null {
      if (!Number.isInteger(number) || number < 1 || number > 99) return null;
      const counter = options?.counter ?? false;
      const rt = getRuntime();
      const len = rt.exports.native_number(number, counter ? 1 : 0);
      return len === 0 ? null : rt.decodeOut(len);
    },
  };
}
