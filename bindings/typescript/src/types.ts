/** 한글 완성형 음절 하나를 이루는 호환 자모. */
export interface Syllable {
  readonly choseong: string;
  readonly jungseong: string;
  readonly jongseong: string | null;
}

/** 검색어와 일치한 문자열의 UTF-16 반열린 범위 `[start, end)`. */
export interface Match {
  readonly start: number;
  readonly end: number;
}

/** 낱말을 읽었을 때 끝나는 소리. */
export type FinalSound = "vowel" | "rieul" | "consonant" | "unknown";

/** 지원하는 한국어 조사 16종. */
export type Josa =
  | "이/가"
  | "을/를"
  | "은/는"
  | "과/와"
  | "으로/로"
  | "으로서/로서"
  | "으로써/로써"
  | "으로부터/로부터"
  | "이나/나"
  | "이란/란"
  | "이랑/랑"
  | "이라/라"
  | "이며/며"
  | "이야/야"
  | "아/야"
  | "이에요/예요";

/** 조사 표기(정방향·역방향 모두 허용). */
export type JosaPair =
  | Josa
  | "가/이"
  | "를/을"
  | "는/은"
  | "와/과"
  | "로/으로"
  | "로서/으로서"
  | "로써/으로써"
  | "로부터/으로부터"
  | "나/이나"
  | "란/이란"
  | "랑/이랑"
  | "라/이라"
  | "며/이며"
  | "야/이야"
  | "야/아"
  | "예요/이에요";

/** 지원하는 모든 조사 목록(코어 `Josa::ALL` 순서와 동일). */
export const JOSA_LIST: readonly Josa[] = [
  "이/가",
  "을/를",
  "은/는",
  "과/와",
  "으로/로",
  "으로서/로서",
  "으로써/로써",
  "으로부터/로부터",
  "이나/나",
  "이란/란",
  "이랑/랑",
  "이라/라",
  "이며/며",
  "이야/야",
  "아/야",
  "이에요/예요",
];

/** 숫자 읽기 옵션. */
export interface NumberOptions {
  /** `true`이면 만 단위로 띄어 쓴다. 기본값: `true`. */
  readonly spacing?: boolean | undefined;
}

/** 고유어 수사 옵션. */
export interface NativeNumberOptions {
  /** `true`이면 단위 앞에 쓰는 꼴(`"한"`, `"스무"`)을 반환한다. 기본값: `false`. */
  readonly counter?: boolean | undefined;
}

/** 브라우저/Workers 초기화에 전달할 수 있는 WASM 소스. */
export type WasmSource =
  | URL
  | string
  | Response
  | PromiseLike<Response>
  | BufferSource
  | WebAssembly.Module;

/** 내부: 조사 표기(정방향·역방향) → 코어 `Josa::ALL` 인덱스 매핑. */
export const JOSA_ID_MAP: ReadonlyMap<string, number> = new Map<string, number>([
  ["이/가", 0],
  ["가/이", 0],
  ["을/를", 1],
  ["를/을", 1],
  ["은/는", 2],
  ["는/은", 2],
  ["과/와", 3],
  ["와/과", 3],
  ["으로/로", 4],
  ["로/으로", 4],
  ["으로서/로서", 5],
  ["로서/으로서", 5],
  ["으로써/로써", 6],
  ["로써/으로써", 6],
  ["으로부터/로부터", 7],
  ["로부터/으로부터", 7],
  ["이나/나", 8],
  ["나/이나", 8],
  ["이란/란", 9],
  ["란/이란", 9],
  ["이랑/랑", 10],
  ["랑/이랑", 10],
  ["이라/라", 11],
  ["라/이라", 11],
  ["이며/며", 12],
  ["며/이며", 12],
  ["이야/야", 13],
  ["야/이야", 13],
  ["아/야", 14],
  ["야/아", 14],
  ["이에요/예요", 15],
  ["예요/이에요", 15],
]);

/** 내부: `josa_id * 3 + form_idx` (`0`: 받침, `1`: 모음, `2`: 미상) 상수 테이블. */
export const JOSA_FORMS: readonly string[] = [
  "이", "가", "이(가)",
  "을", "를", "을(를)",
  "은", "는", "은(는)",
  "과", "와", "과(와)",
  "으로", "로", "(으)로",
  "으로서", "로서", "(으)로서",
  "으로써", "로써", "(으)로써",
  "으로부터", "로부터", "(으)로부터",
  "이나", "나", "(이)나",
  "이란", "란", "(이)란",
  "이랑", "랑", "(이)랑",
  "이라", "라", "(이)라",
  "이며", "며", "(이)며",
  "이야", "야", "(이)야",
  "아", "야", "아(야)",
  "이에요", "예요", "이에요(예요)",
];

/**
 * `"을/를"` 같은 표기 문자열을 표준 {@link Josa} 값으로 바꾼다.
 * 두 꼴의 순서는 상관없으며(`"를/을"` 가능), 지원하지 않는 표기이면 `null`을 반환한다.
 */
export function parseJosa(pair: string): Josa | null {
  const id = JOSA_ID_MAP.get(pair);
  return id === undefined ? null : (JOSA_LIST[id] ?? null);
}
