# polyhangul

한글 처리 라이브러리. Rust로 만든 코어 하나를 [UniFFI](https://github.com/mozilla/uniffi-rs)로 Kotlin(JVM), Swift, Python에 연결해 어느 언어에서나 같은 결과를 낸다.

아직 패키지 저장소에 배포하지 않았다. 지금은 소스에서 빌드해 쓴다.

## 기능

| 기능 | Rust, Python | Kotlin, Swift | 예 |
|---|---|---|---|
| 자모 분해, 조합 | `disassemble`, `assemble` | 같음 | `값이` ↔ `ㄱㅏㅂㅅㅇㅣ` |
| 음절 하나 분해, 조합 | `decompose`, `compose` | 같음 | `값` ↔ `ㄱ`, `ㅏ`, `ㅄ` |
| 초성 추출 | `choseong` | 같음 | `네이버` → `ㄴㅇㅂ` |
| 초성, 입력 중 검색 | `matches`, `find`, `find_all` | `matches`, `find`, `findAll` | `사과`를 `ㅅㄱ`, `사고`로 찾음 |
| 조사 | `josa`, `josa_pick`, `final_sound`, `has_batchim` | `josa`, `josaPick`, `finalSound`, `hasBatchim` | `서울(Seoul)로`, `3을` |
| 표준 발음 | `pronounce` | 같음 | `국물` → `궁물` |
| 로마자 | `romanize` | 같음 | `신라` → `silla` |
| 숫자 읽기 | `number_to_hangul`, `number_to_mixed`, `amount_to_hangul`, `native_number` | `numberToHangul`, `numberToMixed`, `amountToHangul`, `nativeNumber` | `101000000` → `일억 백만` |
| 한영 자판 | `qwerty_to_hangul`, `hangul_to_qwerty` | `qwertyToHangul`, `hangulToQwerty` | `dkssud` ↔ `안녕` |
| NFD 정리 | `normalize` | 같음 | macOS 파일 이름의 풀린 자모를 모음 |
| 획수 | `stroke_count` | `strokeCount` | `한글` → 11 |

어떤 문자열을 넣어도 오류를 내지 않는다. NFD로 풀린 한글도 완성형과 똑같이 다룬다.

## 사용

```rust
use polyhangul::{Josa, find, josa};

assert_eq!(josa("사과", Josa::EulReul), "사과를");
let text = "맛있는 사과";
assert_eq!(&text[find(text, "ㅅㄱ").unwrap()], "사과");
```

```kotlin
import io.clroot.polyhangul.*

josa("사과", Josa.EUL_REUL) // 사과를
val text = "맛있는 사과"
find(text, "ㅅㄱ")?.let { text.substring(it.range) } // 사과
```

```swift
import Polyhangul

josa("사과", .eulReul) // 사과를
let text = "맛있는 사과"
if let match = find(text, "ㅅㄱ") { text[match.range(in: text)] } // 사과
```

```python
import polyhangul as ph

ph.josa("사과", ph.Josa.EUL_REUL)  # 사과를
text = "맛있는 사과"
m = ph.find(text, "ㅅㄱ")
text[m.scalar_start:m.scalar_end]  # 사과
```

## 알아 둘 점

- **발음과 로마자**: 글자만 보고 정할 수 있는 표준 발음법 규칙을 적용한다. ㄴ 첨가(`솜이불`)와 합성어의 된소리되기(`문고리`)는 낱말을 알아야 하므로 [내장한 표](crates/polyhangul/src/pronounce.rs)에 있는 말만 처리한다. 띄어 쓴 말끼리는 이어 읽지 않는다.
- **로마자**: 소문자로만 적는다. 인명처럼 관용 표기가 있는 말은 다루지 않는다.
- **조사**: 숫자는 한자어로 읽는다. 대문자로만 쓴 영문은 글자 이름으로 읽고, 나머지 영문은 철자로 짐작하므로 틀릴 수 있다. 읽을 수 없는 말에는 `을(를)`처럼 두 꼴을 붙인다.
- **숫자**: 정수만 받는다.

## 개발

Rust 1.88 이상이 필요하다.

```bash
cargo test                                      # 코어
bash scripts/generate-bindings.sh              # Kotlin, Swift 코드 생성
(cd bindings/kotlin && sh gradlew test)         # JDK 17 이상
(cd bindings/swift && swift test)               # macOS, Xcode
(cd bindings/python && pip install . pytest && pytest)
```

- `crates/polyhangul`: 코어. 외부 의존성이 없다.
- `crates/polyhangul-ffi`: UniFFI로 내보내는 얇은 층. 로직을 두지 않는다.
- `bindings/`: 언어별 패키지와 테스트.

## 참고한 프로젝트

[es-hangul](https://github.com/toss/es-hangul)과 [go_hangul](https://github.com/suapapa/go_hangul)의 기능 구성을 참고했다.

## 라이선스

MIT
