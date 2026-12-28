# polyhangul (Kotlin)

[polyhangul](https://github.com/clroot/polyhangul)의 Kotlin(JVM) 바인딩이다. UniFFI가 생성한 내부 코드(`io.clroot.polyhangul.internal`)를 감추고, `io.clroot.polyhangul` 패키지에 Kotlin 네이티브 타입(`Char`, `Int`, `Long`, `IntRange`)으로 된 최상위 함수와 확장 함수를 제공한다.

## 요구 사항

- 런타임: JDK 17 이상
- 소스 빌드 시: Rust 1.88 이상 (`cargo`)

## 설치

Maven Central에 `io.clroot:polyhangul`로 배포된다. Linux(`x86_64`, `aarch64`), macOS(`arm64`, `x86_64`), Windows(`x64`) 네이티브 라이브러리가 JAR에 함께 포함되어 있어 별도 설치가 필요 없다.

```kotlin
// Gradle (Kotlin DSL)
dependencies {
    implementation("io.clroot:polyhangul:0.1.0")
}
```

```xml
<!-- Maven -->
<dependency>
    <groupId>io.clroot</groupId>
    <artifactId>polyhangul</artifactId>
    <version>0.1.0</version>
</dependency>
```

## 소스 빌드 및 테스트

Gradle 태스크 `generateBindings`가 `../../scripts/generate-bindings.sh`를 자동으로 호출해 Rust 라이브러리를 빌드하고 생성 코드와 네이티브 라이브러리를 `build/generated` 아래에 배치한다.

```bash
cd bindings/kotlin
sh gradlew test
```

## 설계 원칙

- **내부 FFI 격리**: `io.clroot.polyhangul.internal`의 타입과 함수는 공개 API 시그니처에 드러나지 않는다.
- **JVM 친화적 타입**: `UInt`/`ULong` 대신 `Int`/`Long`, 문자열 1글자 대신 `Char`, 커스텀 `Match` 대신 `IntRange`(UTF-16 인덱스)를 사용한다.
- **최상위 함수 + 확장 함수 병행**: 두 스타일을 자유롭게 섞어 쓸 수 있다. `java.lang.String.matches(String)`과 시그니처가 충돌하지 않도록 검색 확장은 `matchesHangul`, `findHangul`, `findAllHangul` 이름을 사용한다.
- **Java 상호운용**: 최상위 함수는 `Polyhangul`, 확장 함수는 `PolyhangulExtensions` 클래스로 묶이며 기본 인자가 있는 함수에는 `@JvmOverloads`, `Josa.fromPair`에는 `@JvmStatic`이 적용되어 있다.

## 사용 예제

```kotlin
import io.clroot.polyhangul.*

// 자모·음절
disassemble("값이")                 // "ㄱㅏㅂㅅㅇㅣ"
"ㄱㅏㅂㅅㅇㅣ".assemble()            // "값이"
val s = decompose('괜')             // Syllable(choseong='ㄱ', jungseong='ㅙ', jongseong='ㄴ')
s?.compose()                        // '괜'
"\u1112\u1161\u11ab글.txt".normalizeHangul() // "한글.txt"
"한글".strokeCount()                // 11

// 초성·입력 중 검색
"네이버 123".choseong()             // "ㄴㅇㅂ 123"
val text = "😀 맛있는 사과"
text.matchesHangul("ㅅㄱ")          // true
text.matchesHangul("사고")          // true
find(text, "ㅅㄱ")?.let { text.substring(it) } // "사과"
findAll("가나가나", "ㄱㄴ")          // [0..1, 2..3]

// 조사
josa("사과", Josa.EUL_REUL)         // "사과를"
"사과".josa("을/를")                // "사과를" (순서 무관: "를/을" 가능)
"서울(Seoul)".josaPick("으로/로")    // "로"
finalSound("冊")                    // FinalSound.UNKNOWN
"한글".hasBatchim()                 // true

// 발음·로마자·자판 변환
"국물".pronounce()                  // "궁물"
"신라".romanize()                   // "silla"
"dkssud".qwertyToHangul()           // "안녕"
"안녕".hangulToQwerty()             // "dkssud"

// 숫자 읽기
101_000_000.toHangul()              // "일억 백만"
(-101_000_000L).toHangul()          // "마이너스 일억 백만"
numberToHangul(10_000, spacing = false) // "만"
123_456_789.toMixedHangul()         // "1억 2,345만 6,789"
113_560.toHangulAmount()            // "일십일만삼천오백육십"
20.toNativeHangul(counter = true)   // "스무"
100.toNativeHangul()                // null
```

### Java에서 호출

```java
import io.clroot.polyhangul.Josa;
import io.clroot.polyhangul.Polyhangul;

Josa particle = Josa.fromPair("을/를");
String result = Polyhangul.josa("사과", particle);       // "사과를"
String spoken = Polyhangul.numberToHangul(10_000, false); // "만"
```

## API 요약

### 타입

| 타입 | 설명 |
|---|---|
| `Syllable(choseong: Char, jungseong: Char, jongseong: Char? = null)` | 완성형 음절의 자모 구성. `compose(): Char?` 멤버 함수 제공 |
| `Josa` | 조사 16종 enum. `Josa.fromPair("을/를"): Josa?` 팩토리 제공 |
| `FinalSound` | 끝소리 판별 결과 (`VOWEL`, `RIEUL`, `CONSONANT`, `UNKNOWN`) |

### 함수 및 확장 함수

| 최상위 함수 (`Polyhangul`) | 확장 함수 (`PolyhangulExtensions`) | 반환 타입 |
|---|---|---|
| `disassemble(text: String)` | `String.disassemble()` | `String` |
| `assemble(text: String)` | `String.assemble()` | `String` |
| `decompose(syllable: Char)` / `(String)` | `Char.decompose()` | `Syllable?` |
| `compose(choseong, jungseong, jongseong = null)` | — | `Char?` |
| `normalize(text: String)` | `String.normalizeHangul()` | `String` |
| `strokeCount(text: String)` | `String.strokeCount()` | `Int` |
| `choseong(text: String)` | `String.choseong()` | `String` |
| `matches(text, query)` | `String.matchesHangul(query)` | `Boolean` |
| `find(text, query)` | `String.findHangul(query)` | `IntRange?` |
| `findAll(text, query)` | `String.findAllHangul(query)` | `List<IntRange>` |
| `josa(word, particle: Josa \| String)` | `String.josa(particle: Josa \| String)` | `String` |
| `josaPick(word, particle: Josa \| String)` | `String.josaPick(particle: Josa \| String)` | `String` |
| `finalSound(word)` | `String.finalSound()` | `FinalSound` |
| `hasBatchim(word)` | `String.hasBatchim()` | `Boolean` |
| `pronounce(text)` | `String.pronounce()` | `String` |
| `romanize(text)` | `String.romanize()` | `String` |
| `qwertyToHangul(text)` | `String.qwertyToHangul()` | `String` |
| `hangulToQwerty(text)` | `String.hangulToQwerty()` | `String` |
| `numberToHangul(number: Int \| Long, spacing = true)` | `Int/Long.toHangul(spacing = true)` | `String` |
| `numberToMixed(number: Int \| Long, spacing = true)` | `Int/Long.toMixedHangul(spacing = true)` | `String` |
| `amountToHangul(amount: Int \| Long)` | `Int/Long.toHangulAmount()` | `String` |
| `nativeNumber(number: Int, counter = false)` | `Int.toNativeHangul(counter = false)` | `String?` |

## 경계 동작 및 예외

- `josa(word, particle: String)` / `josaPick(word, particle: String)`: 지원하지 않는 조사 표기이면 `IllegalArgumentException`.
- `amountToHangul(amount)` / `toHangulAmount()`: 음수이면 `IllegalArgumentException`.
- `nativeNumber(number)` / `toNativeHangul()`: `1..99` 범위 밖(음수, 0, 100 이상)이면 예외 없이 `null`.
- `find` / `findAll`: 이모지 등 서로게이트 쌍이 섞인 문자열에서도 `text.substring(range)`가 그대로 동작하도록 UTF-16 기준 `IntRange`를 반환한다.
- 발음·로마자·조사 추정 규칙의 한계는 [루트 README](../../README.md#동작-규칙과-한계)를 참고한다.
