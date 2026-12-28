# polyhangul

Rust로 만든 단일 코어에서 **Rust, Kotlin(JVM), Swift, Python, TypeScript(WASM)**에 같은 결과를 제공하는 한글 처리 라이브러리다. Kotlin·Swift·Python은 [UniFFI](https://github.com/mozilla/uniffi-rs)로, TypeScript는 초경량 수동 WASM ABI로 연결하고 각 언어 위에 관용적인 래퍼를 얹었다.

## 핵심 특징

- **단일 코어, 동일한 동작**: 언어마다 규칙을 따로 구현하지 않고 하나의 Rust 코어 결과를 공유한다.
- **가볍고 안전한 코어**: `crates/polyhangul`은 외부 런타임 의존성이 없으며 `#![forbid(unsafe_code)]`로 작성되었다.
- **방어적인 입력 처리**: 어떤 문자열을 넣어도 패닉이나 예외 없이 결과를 반환한다.
- **NFD 자동 처리**: macOS 파일 이름처럼 첫가끝 자모(NFD)로 풀린 한글도 완성형(NFC)과 동일하게 다룬다.
- **언어별 관용적 API**: 내부 FFI 타입과 심볼은 감추고 각 언어의 네이티브 타입(`Char`, `Character`, `Int`, `Long`, `IntRange`, `Range<String.Index>`, `slice` 등)과 관례를 따른다.

## 지원 기능

| 영역 | 기능 | 예시 |
|---|---|---|
| 자모·음절 | 문자열 분해·조합(`disassemble`, `assemble`), 단일 음절 분해·조합(`decompose`, `compose`) | `값이` ↔ `ㄱㅏㅂㅅㅇㅣ`, `괜` ↔ `(ㄱ, ㅙ, ㄴ)` |
| 정규화·획수 | NFD → NFC 정리(`normalize`), 한글 획수 계산(`stroke_count`) | `\u1112\u1161\u11ab글` → `한글`, `한글` → `11` |
| 초성·검색 | 초성 추출(`choseong`), 초성·입력 중 검색(`matches`, `find`, `find_all`) | `네이버` → `ㄴㅇㅂ`, `사과`를 `ㅅㄱ`·`사고`로 검색 |
| 조사 | 조사 선택·부착(16종, `"을/를"` 표기 지원), 끝소리 판별, 받침 여부 | `서울(Seoul)` + `으로/로` → `서울(Seoul)로`, `3` + `을/를` → `3을` |
| 발음·로마자 | 표준 발음법 변환(`pronounce`), 국어의 로마자 표기법(`romanize`) | `국물` → `궁물`, `신라` → `silla` |
| 자판 변환 | 두벌식 ↔ QWERTY 변환(`qwerty_to_hangul`, `hangul_to_qwerty`) | `dkssud` ↔ `안녕` |
| 숫자 읽기 | 한자어 읽기, 혼합 표기, 계약서 금액 표기, 고유어 수사(1~99) | `101000000` → `일억 백만`, `123456789` → `1억 2,345만 6,789` |

## 설치

- **Rust (crates.io)**

  ```bash
  cargo add polyhangul
  ```

- **Kotlin / JVM (Maven Central)** — Linux(`x86_64`, `aarch64`), macOS(`arm64`, `x86_64`), Windows(`x64`) 네이티브 라이브러리가 JAR에 포함되어 있다.

  ```kotlin
  // build.gradle.kts
  dependencies {
      implementation("io.clroot:polyhangul:0.1.2")
  }
  ```

- **Python (PyPI)** — Linux(`x86_64`, `aarch64`), macOS(`arm64`, `x86_64`), Windows(`x64`) 사전 빌드 휠을 제공한다.

  ```bash
  pip install polyhangul
  ```

- **TypeScript / WASM (npm)** — 단일 `.wasm` 파일로 Node.js·Bun·Deno(자동 동기 로드), 브라우저(`init()`), Cloudflare Workers(`polyhangul/wasm`), 인라인(`polyhangul/inline`)을 지원한다.

  ```bash
  npm install polyhangul
  ```

- **Swift** — SwiftPM 원격 패키지는 배포 전이며, 로컬 소스에서 빌드해 사용한다. 자세한 방법은 [bindings/swift/README.md](bindings/swift/README.md)를 참고한다.

## 빠른 시작

### Rust

```rust
use polyhangul::{Josa, find, josa, number_to_hangul, pronounce, romanize};

assert_eq!(josa("서울(Seoul)", Josa::EuroRo), "서울(Seoul)로");
assert_eq!(pronounce("국물"), "궁물");
assert_eq!(romanize("신라"), "silla");
assert_eq!(number_to_hangul(101_000_000, true), "일억 백만");

let text = "😀 맛있는 사과";
assert_eq!(&text[find(text, "ㅅㄱ").unwrap()], "사과");
```

### Kotlin (JVM)

자세한 API와 Java 상호운용은 [bindings/kotlin/README.md](bindings/kotlin/README.md)를 참고한다.

```kotlin
import io.clroot.polyhangul.*

josa("사과", Josa.EUL_REUL)      // "사과를"
"서울(Seoul)".josa("으로/로")    // "서울(Seoul)로"
101_000_000.toHangul()           // "일억 백만"

val text = "😀 맛있는 사과"
text.findHangul("ㅅㄱ")?.let { text.substring(it) } // "사과"
```

### Swift

자세한 API와 플랫폼 요구 사항은 [bindings/swift/README.md](bindings/swift/README.md)를 참고한다.

```swift
import Polyhangul

Hangul.josa("사과", .eulReul)            // "사과를"
"서울(Seoul)".josa(pair: "으로/로")       // "서울(Seoul)로"
Hangul.numberToHangul(101_000_000)       // "일억 백만"

let text = "😀 맛있는 사과"
if let range = Hangul.find(text, query: "ㅅㄱ") {
    text[range]                          // "사과"
}
```

### Python

자세한 API와 타입 지원은 [bindings/python/README.md](bindings/python/README.md)를 참고한다.

```python
import polyhangul as ph

ph.josa("사과", ph.Josa.EUL_REUL)    # "사과를"
ph.josa("서울(Seoul)", "으로/로")     # "서울(Seoul)로"
ph.number_to_hangul(101_000_000)     # "일억 백만"

text = "😀 맛있는 사과"
m = ph.find(text, "ㅅㄱ")
if m is not None:
    text[m.slice]                    # "사과"
```

### TypeScript / WASM

자세한 런타임별 초기화(`init`, `initSync`, `polyhangul/inline`)와 API는 [bindings/typescript/README.md](bindings/typescript/README.md)를 참고한다.

```ts
import { find, josa, numberToHangul } from "polyhangul";

josa("사과", "을/를");             // "사과를"
josa("서울(Seoul)", "로/으로");     // "서울(Seoul)로"
numberToHangul(101_000_000);       // "일억 백만"

const text = "😀 맛있는 사과";
const m = find(text, "ㅅㄱ");
if (m) text.slice(m.start, m.end); // "사과"
```

## 동작 규칙과 한계

- **초성·입력 중 검색**: 검색어의 자음은 해당 초성을 가진 음절과 맞고, 마지막 음절은 아직 입력 중인 상태로 본다. 영문 대소문자는 구분하지 않으며, 빈 검색어에 대해 `matches`는 `true`, `find`는 없음(`None`/`null`/`nil`), `find_all`은 빈 컬렉션을 반환한다.
- **조사(16종)**: `이/가`, `을/를`, `은/는`, `과/와`, `으로/로`, `으로서/로서`, `으로써/로써`, `으로부터/로부터`, `이나/나`, `이란/란`, `이랑/랑`, `이라/라`, `이며/며`, `이야/야`, `아/야`, `이에요/예요`를 지원한다.
  - 끝에 붙은 괄호 묶음(예: `서울(Seoul)`)과 문장 부호·이모지는 건너뛰고 끝소리를 찾는다.
  - 숫자는 한자어로 읽으며, 큰 수 단위는 `무량대수`($10^{68}$, 끝의 0이 71개)까지 지원한다(그 이상은 받침 있는 소리로 처리).
  - 숫자 뒤(공백으로 띄어 쓴 `10 kg` 포함)에 오는 기호·단위는 읽는 소리로 판별한다. 숫자 뒤가 아닌 영문·기호와 `5G`, `3M`, `4K` 같은 약어는 기존 규칙을 유지한다.
    - 비율: `%`, `％`, `%p`, `％p`, `‰`, `ppm`, `ppb`
    - 통화: `$`, `＄`, `₩`, `￦`, `€`, `£`, `¥`, `￥`, `¢`, `KRW`, `USD`, `EUR`, `JPY`, `CNY`, `GBP`(소문자 포함)
    - 온도·각도: `℃`, `°C`, `℉`, `°F`, `°`
    - 길이: `km`, `cm`, `mm`, `μm`, `µm`, `um`, `nm`, `m`, `㎞`, `㎝`, `㎜`, `㎛`, `㎚`, `in`, `inch`, `ft`, `yd`, `mi`
    - 넓이·부피: `㎡`, `㎠`, `㎢`, `㎟`, `m²`, `cm²`, `km²`, `mm²`, `m2`, `cm2`, `km2`, `mm2`, `㎥`, `㎤`, `㎦`, `㎣`, `m³`, `cm³`, `km³`, `mm³`, `m3`, `cm3`, `km3`, `mm3`, `ha`, `㏊`, `L`, `l`, `mL`, `ml`, `㎖`, `dL`, `dl`, `㎗`, `kL`, `kl`, `㎘`, `μL`, `µL`, `uL`, `μl`, `µl`, `ul`, `cc`, `oz`, `gal`
    - 질량: `kg`, `mg`, `μg`, `µg`, `ug`, `ng`, `g`, `㎏`, `㎎`, `㎍`, `t`, `ton`, `lb`, `lbs`
    - 시간·속도: `h`, `hr`, `hrs`, `min`, `s`, `sec`, `ms`, `μs`, `µs`, `us`, `ns`, `km/h`, `m/s`, `rpm`, `bpm`
    - 에너지·전기·압력·음향·화면·정보: `kcal`, `cal`, `㎉`, `㎈`, `J`, `kJ`, `MJ`, `W`, `mW`, `kW`, `MW`, `GW`, `Wh`, `kWh`, `MWh`, `V`, `mV`, `kV`, `A`, `mA`, `Ah`, `mAh`, `Ω`, `Ω`, `kΩ`, `MΩ`, `Hz`, `kHz`, `MHz`, `GHz`, `㎐`, `㎑`, `㎒`, `㎓`, `Pa`, `hPa`, `kPa`, `MPa`, `bar`, `mbar`, `atm`, `mol`, `mmol`, `dB`, `㏈`, `px`, `pt`, `B`, `KB`, `kB`, `MB`, `GB`, `TB`, `PB`, `KiB`, `MiB`, `GiB`, `TiB`, `bps`, `kbps`, `Mbps`, `Gbps`
  - 대문자로만 된 영문은 알파벳 이름으로 읽고, 소문자가 섞인 영문은 철자 규칙으로 외래어 발음을 추정하므로 일부 단어는 실제 발음과 다를 수 있다.
  - 한자·빈 문자열처럼 읽을 수 없는 입력은 `을(를)`처럼 두 꼴을 함께 반환한다.
- **표준 발음과 로마자**: 글자만으로 판별할 수 있는 표준 발음법 규칙을 모두 적용한다. ㄴ 첨가(`솜이불`), 합성어·한자어 된소리되기(`문고리`, `갈등`)처럼 어휘 정보가 필요한 경우는 [내장 표](crates/polyhangul/src/pronounce.rs)에 포함된 낱말만 처리한다. 띄어 쓴 어절 사이에서는 연음하지 않는다.
- **로마자 표기**: 소문자로만 출력하며 붙임표나 대문자는 넣지 않는다. 인명처럼 관용 표기가 따로 있는 말은 다루지 않는다.
- **숫자 읽기**: 정수만 지원한다. `number_to_hangul`·`number_to_mixed`는 64비트 부호 있는 정수, `amount_to_hangul`은 0 이상의 64비트 정수 범위, `native_number`는 1~99 범위만 처리한다.

## 저장소 구조

```text
polyhangul/
├── crates/
│   ├── polyhangul/          # 한글 처리 코어 (외부 의존성 없음, unsafe 금지)
│   ├── polyhangul-ffi/      # UniFFI 브리지 (얇은 노출 계층, 로직 없음)
│   └── polyhangul-wasm/     # 초경량 수동 WASM ABI 브리지 (외부 의존성 없음)
├── bindings/
│   ├── kotlin/              # Kotlin(JVM) 관용 래퍼 및 Gradle 프로젝트
│   ├── swift/               # Swift 관용 래퍼 및 SwiftPM 패키지
│   ├── python/              # Python 관용 래퍼 및 Maturin 프로젝트
│   └── typescript/          # TypeScript(WASM) 관용 래퍼 및 npm 패키지
└── scripts/
    └── generate-bindings.sh # Kotlin, Swift UniFFI 코드 및 네이티브 라이브러리 생성
```

## 개발 및 테스트

Rust 1.88 이상이 필요하다.

```bash
# 코어 검사·테스트·문서
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo doc --no-deps --package polyhangul

# Kotlin (JDK 17 이상, 내부에서 generate-bindings.sh 자동 실행)
(cd bindings/kotlin && sh gradlew test)

# Swift (macOS, Swift 5.9 이상)
bash scripts/generate-bindings.sh
(cd bindings/swift && swift test)

# Python (3.10 이상, maturin이 Rust 빌드를 포함해 설치)
(cd bindings/python && pip install . pytest && pytest)

# TypeScript / WASM (Node.js 20 이상, wasm32-unknown-unknown 타겟 필요)
(cd bindings/typescript && npm install && npm test)
```

## 관련 자료

- [PostgreSQL 한글 초성 검색 (Gist)](https://gist.github.com/clroot/2dd7f42251c0ea1b6dc107f87a1bf6cb) — 네이티브 확장 없이 PostgreSQL 15+에서 `polyhangul`의 초성·입력 중 검색 규칙을 GIN 인덱스와 함께 쓰는 순수 SQL 구현.

## 참고한 프로젝트

기능 구성은 [es-hangul](https://github.com/toss/es-hangul)과 [go_hangul](https://github.com/suapapa/go_hangul)을 참고했다.

## 라이선스

[MIT](LICENSE)
