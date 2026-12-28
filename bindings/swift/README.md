# polyhangul (Swift)

[polyhangul](https://github.com/clroot/polyhangul)의 Swift 바인딩이다. UniFFI 생성 코드(`PolyhangulInternal`)와 C FFI 모듈(`PolyhangulFFI`)을 내부 타겟으로 분리하고, 공개 `Polyhangul` 모듈에서 `Hangul` 네임스페이스 enum 중심의 관용적인 Swift API와 선별된 확장 프로퍼티·메서드를 제공한다.

> 현재는 저장소 안에서 개발·시험하기 위한 로컬 SwiftPM 패키지이며, 배포 전이다.

## 요구 사항

- macOS 13+ / iOS 16+
- Swift 5.9 이상
- Rust 1.88 이상 (`cargo`)

## 빌드 및 테스트

먼저 루트에서 바인딩 코드와 정적 라이브러리를 생성한 뒤 `swift test`를 실행한다.

```bash
bash scripts/generate-bindings.sh
cd bindings/swift
swift test
```

## 설계 원칙

- **내부 FFI 격리**: `PolyhangulInternal`과 `PolyhangulFFI`는 공개 제품(product)에 노출되지 않는다.
- **`Hangul` 네임스페이스**: 모든 기능을 `Hangul.*` 정적 메서드로 모아 전역 이름 충돌을 피하고 자동 완성을 깔끔하게 유지한다.
- **선별된 확장**: 자주 쓰며 표준 라이브러리·Foundation과 충돌하지 않는 확장만 `Character`·`String`에 제공한다.
- **Swift 네이티브 타입 및 프로토콜**: `Int`, `Character`, `Range<String.Index>`, `nil`을 사용하고, `Syllable`·`Josa`·`FinalSound`는 모두 `Equatable`, `Hashable`, `Sendable`을 채택한다(`Josa`·`FinalSound`는 `CaseIterable` 포함).
- **명확한 인수 레이블**: `query:`, `pair:`, `spacing:`, `counter:` 등 Swift API Design Guidelines에 맞춘 레이블을 제공한다.
- **리터럴 모호성 방지**: `decompose(_:)`는 확장 그래핌 클러스터인 `Character` 단일 시그니처로 제공해 완성형 음절과 NFD 1음절 모두 리터럴 모호성 없이 받는다.

## 사용 예제

```swift
import Polyhangul

// 자모·음절
Hangul.disassemble("값이")                         // "ㄱㅏㅂㅅㅇㅣ"
Hangul.assemble("ㄱㅏㅂㅅㅇㅣ")                    // "값이"
let s = Hangul.decompose("괜")                     // Syllable(choseong: "ㄱ", jungseong: "ㅙ", jongseong: "ㄴ")
s?.composed                                        // "괜"
Hangul.compose("ㄱ", "ㅏ")                         // "가"
let nfd: Character = "\u{1112}\u{1161}\u{11AB}"
nfd.hangulSyllable                                 // Syllable(choseong: "ㅎ", jungseong: "ㅏ", jongseong: "ㄴ")
Hangul.normalize("\u{1112}\u{1161}\u{11AB}글.txt") // "한글.txt"
Hangul.strokeCount("한글")                         // 11

// 초성·입력 중 검색
Hangul.choseong("네이버 123")                      // "ㄴㅇㅂ 123"
"네이버".choseong                                  // "ㄴㅇㅂ"
let text = "😀 맛있는 사과"
Hangul.matches(text, query: "ㅅㄱ")                // true
text.matchesHangul("사고")                         // true
if let range = Hangul.find(text, query: "ㅅㄱ") {
    text[range]                                    // "사과"
}
text.rangeOfHangul("ㅅㄱ").map { text[$0] }        // "사과"
Hangul.findAll("가나가나", query: "ㄱㄴ").count     // 2

// 조사
Hangul.josa("사과", .eulReul)                      // "사과를"
"사과".josa(pair: "을/를")                         // "사과를" (순서 무관: "를/을" 가능)
Hangul.josaPick("서울(Seoul)", .euroRo)            // "로"
"서울(Seoul)".josaPick(pair: "으로/로")            // "로"
Josa(pair: "와/과")                                // .gwaWa
Hangul.finalSound("冊")                            // .unknown
"한글".hasBatchim                                  // true

// 발음·로마자·자판 변환
Hangul.pronounce("국물")                           // "궁물"
Hangul.romanize("신라")                            // "silla"
Hangul.qwertyToHangul("dkssud")                    // "안녕"
Hangul.hangulToQwerty("안녕")                      // "dkssud"

// 숫자 읽기
Hangul.numberToHangul(101_000_000)                 // "일억 백만"
Hangul.numberToHangul(-101_000_000)                // "마이너스 일억 백만"
Hangul.numberToHangul(10_000, spacing: false)      // "만"
Hangul.numberToMixed(123_456_789)                  // "1억 2,345만 6,789"
Hangul.amountToHangul(113_560)                     // "일십일만삼천오백육십"
Hangul.nativeNumber(20, counter: true)             // "스무"
Hangul.nativeNumber(100)                           // nil
```

## API 요약

### 타입

| 타입 | 설명 |
|---|---|
| `Syllable` | `choseong: Character`, `jungseong: Character`, `jongseong: Character?`, `composed: Character?` |
| `Josa` | 조사 16종 enum (`CaseIterable`, `Sendable`). `init?(pair: String)` 제공 |
| `FinalSound` | 끝소리 enum (`vowel`, `rieul`, `consonant`, `unknown`; `CaseIterable`, `Sendable`) |

### `Hangul` 네임스페이스

| 메서드 | 반환 타입 |
|---|---|
| `disassemble(_ text: String)` | `String` |
| `assemble(_ text: String)` | `String` |
| `decompose(_ syllable: Character)` | `Syllable?` |
| `compose(_ choseong: Character, _ jungseong: Character, _ jongseong: Character? = nil)` | `Character?` |
| `normalize(_ text: String)` | `String` |
| `strokeCount(_ text: String)` | `Int` |
| `choseong(_ text: String)` | `String` |
| `matches(_ text: String, query: String)` | `Bool` |
| `find(_ text: String, query: String)` | `Range<String.Index>?` |
| `findAll(_ text: String, query: String)` | `[Range<String.Index>]` |
| `josa(_ word: String, _ particle: Josa)` | `String` |
| `josa(_ word: String, pair: String)` | `String?` |
| `josaPick(_ word: String, _ particle: Josa)` | `String` |
| `josaPick(_ word: String, pair: String)` | `String?` |
| `finalSound(_ word: String)` | `FinalSound` |
| `hasBatchim(_ word: String)` | `Bool` |
| `pronounce(_ text: String)` | `String` |
| `romanize(_ text: String)` | `String` |
| `qwertyToHangul(_ text: String)` | `String` |
| `hangulToQwerty(_ text: String)` | `String` |
| `numberToHangul(_ number: Int, spacing: Bool = true)` | `String` |
| `numberToMixed(_ number: Int, spacing: Bool = true)` | `String` |
| `amountToHangul(_ amount: Int)` | `String` |
| `nativeNumber(_ number: Int, counter: Bool = false)` | `String?` |

### 선별 확장

- `Character.hangulSyllable: Syllable?`
- `String.choseong: String`
- `String.hasBatchim: Bool`
- `String.josa(_ particle: Josa) -> String` / `String.josa(pair: String) -> String?`
- `String.josaPick(_ particle: Josa) -> String` / `String.josaPick(pair: String) -> String?`
- `String.matchesHangul(_ query: String) -> Bool`
- `String.rangeOfHangul(_ query: String) -> Range<String.Index>?`
- `String.rangesOfHangul(_ query: String) -> [Range<String.Index>]`

## 경계 동작 및 전제조건

- `josa(_:pair:)` / `josaPick(_:pair:)` / `Josa(pair:)`: 지원하지 않는 조사 표기이면 `nil`.
- `amountToHangul(_:)`: `amount >= 0` 전제조건을 요구한다(음수 전달 시 트랩).
- `nativeNumber(_:counter:)`: `1...99` 범위 밖(음수, 0, 100 이상)이면 `nil`.
- `find` / `findAll`: 이모지 등 다중 UTF-16 코드 유닛 문자가 섞인 문자열에서도 `text[range]`가 정확히 동작한다.
- 발음·로마자·조사 추정 규칙의 한계는 [루트 README](../../README.md#동작-규칙과-한계)를 참고한다.
