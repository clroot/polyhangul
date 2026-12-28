# polyhangul (TypeScript / WASM)

Rust 코어 [polyhangul](https://github.com/clroot/polyhangul)을 초경량 수동 WebAssembly ABI로 감싼 TypeScript 패키지다. 외부 런타임 의존성 없이 단일 `.wasm` 파일 하나로 Node.js, Bun, Deno, 브라우저, Cloudflare Workers에서 동일한 결과를 제공한다.

## 요구 사항

- 런타임: Node.js 20+ / Bun / Deno / 최신 브라우저 / Cloudflare Workers
- 소스 빌드 시: Rust 1.88+ (`wasm32-unknown-unknown` 타겟), Node.js 20+ (`wasm-opt`가 있으면 자동으로 `-Oz` 최적화 적용)

## 설치

```bash
npm install polyhangul
```

## 소스 빌드 및 테스트

```bash
cd bindings/typescript
npm install
npm test
```

## 런타임별 사용법

### Node.js / Bun / Deno (자동 동기 초기화)

```ts
import { josa, find, matchIndices, numberToHangul, pronounce, romanize } from "polyhangul";

josa("사과", "을/를");                        // "사과를"
josa("서울(Seoul)", "로/으로");                // "서울(Seoul)로" (순서 무관)
pronounce("국물");                             // "궁물"
romanize("신라");                              // "silla"
numberToHangul(101_000_000);                   // "일억 백만"
numberToHangul(10_000, { spacing: false });    // "만"

const text = "😀 맛있는 사과";
const m = find(text, "ㅅㄱ");
if (m) text.slice(m.start, m.end);             // "사과"

matchIndices(["맛있는 사과", "바나나", "서귀포"], "ㅅㄱ"); // [0, 2]
```

### 브라우저 (비동기 스트리밍 초기화)

```ts
import { init, josa } from "polyhangul";

await init(); // 생략 시 같은 디렉터리의 polyhangul.wasm을 fetch
josa("사과", "을/를"); // "사과를"
```

### Cloudflare Workers / 번들러 (`polyhangul/wasm` + `initSync`)

```ts
import { initSync, josa } from "polyhangul";
import wasm from "polyhangul/wasm";

initSync(wasm);
josa("사과", "을/를"); // "사과를"
```

### 인라인 동기 로드 (`polyhangul/inline`)

`.wasm` 파일을 별도로 서빙하기 어려운 환경을 위해 base64 인라인 엔트리를 제공한다. 첫 호출 시 자동으로 동기 초기화된다(raw 크기가 ~33% 커짐).

```ts
import { josa } from "polyhangul/inline";

josa("사과", "을/를"); // "사과를"
```

## 설계 원칙

- **초경량 수동 ABI**: `wasm-bindgen` 대신 8 KB 고정 스크래치 버퍼 + `TextEncoder.encodeInto`를 사용해 짧은 입력에서 `alloc`/`free`를 없앤다.
- **Zero-decode 반환**: `matches`, `hasBatchim`, `finalSound`, `strokeCount`, `find`, `josaPick`, `josa`, `compose`, `matchIndices`는 문자열 디코딩(`TextDecoder`)을 거치지 않는다.
- **배치 검색(`matchIndices`)**: 여러 문자열을 단일 버퍼에 패킹해 WASM 경계를 한 번만 넘어 대량 인메모리 필터링 오버헤드를 줄인다.
- **컴파일 타임 조사 타입**: `Josa`(16종)와 `JosaPair`(정방향·역방향 32종) 문자열 리터럴 유니온으로 자동 완성과 타입 검증을 제공한다.

## API 요약

| 영역 | 함수 / 상수 | 반환 |
|---|---|---|
| 자모·음절 | `disassemble`, `assemble`, `normalize` | `string` |
| 자모·음절 | `decompose(syllable)` | `Syllable \| null` |
| 자모·음절 | `compose(cho, jung, jong?)` | `string \| null` |
| 획수 | `strokeCount(text)` | `number` |
| 초성·검색 | `choseong(text)` | `string` |
| 초성·검색 | `matches(text, query)` | `boolean` |
| 초성·검색 | `find(text, query)` | `Match \| null` |
| 초성·검색 | `findAll(text, query)` | `Match[]` |
| 배치 검색 | `matchIndices(texts, query)` | `number[]` |
| 조사 | `josa(word, particle)`, `josaPick(word, particle)` | `string` |
| 조사 | `parseJosa(pair)`, `JOSA_LIST` | `Josa \| null`, `readonly Josa[]` |
| 끝소리 | `finalSound(word)`, `hasBatchim(word)` | `FinalSound`, `boolean` |
| 발음·로마자 | `pronounce(text)`, `romanize(text)` | `string` |
| 자판 변환 | `qwertyToHangul(text)`, `hangulToQwerty(text)` | `string` |
| 숫자 읽기 | `numberToHangul(n, options?)`, `numberToMixed(n, options?)` | `string` |
| 금액·고유어 | `amountToHangul(n)`, `nativeNumber(n, options?)` | `string`, `string \| null` |
| 초기화 | `init(source?)`, `initSync(source?)` | `Promise<void>`, `void` |

## 경계 동작 및 예외

- `josa` / `josaPick`: 런타임에 지원하지 않는 조사 표기를 넘기면 `RangeError`.
- `numberToHangul` / `numberToMixed`: `Number.MAX_SAFE_INTEGER`를 초과하거나 비정수 `number`, 또는 64비트 부호 있는 정수 범위를 벗어난 `bigint`는 `RangeError`.
- `amountToHangul`: 음수이거나 안전 범위 초과 `number`, 또는 64비트 부호 없는 정수 범위를 벗어난 `bigint`는 `RangeError`.
- `nativeNumber`: `1..99` 정수가 아니면 `null`.
- 브라우저 엔트리에서 `init()` / `initSync()` 호출 전 함수를 부르면 안내 `Error`.
- 발음·로마자·조사 추정 규칙의 한계는 [루트 README](../../README.md#동작-규칙과-한계)를 참고한다.

## 라이선스

MIT
