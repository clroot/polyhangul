# polyhangul

Rust 코어로 만든 한글 처리 라이브러리 [polyhangul](https://github.com/clroot/polyhangul)의 Python 바인딩이다. 자모 분해·조합, 초성 및 입력 중 검색, 조사 선택, 표준 발음, 국어 로마자 표기, 숫자 읽기, 두벌식·QWERTY 자판 변환, NFD 정규화, 획수 계산을 제공한다.

## 요구 사항

- Python 3.10 이상
- 소스 빌드 시: Rust 1.88 이상 (`cargo`)

## 설치

PyPI에서 설치한다. Linux(`x86_64`, `aarch64`), macOS(`arm64`, `x86_64`), Windows(`x64`) 사전 빌드 휠을 제공한다.

```bash
pip install polyhangul
```

## 소스 빌드 및 테스트

```bash
cd bindings/python
pip install . pytest
pytest
```

## 설계 원칙

- **내부 FFI 격리**: UniFFI 생성 모듈은 `polyhangul._ffi`로 분리하고, 공개 심볼은 `polyhangul.__all__`에 명시된 26개(타입 4개 + 함수 22개)만 노출한다.
- **타입 정보 포함**: PEP 561 `py.typed` 마커와 전체 타입 어노테이션을 제공한다.
- **불변 데이터 클래스**: `Syllable`과 `Match`는 `@dataclass(frozen=True, slots=True)`로 해시 가능하며 불변이다.
- **파이썬다운 검색 범위**: `Match`는 유니코드 코드 포인트 기준 `start`, `end`와 함께 `slice`, `span` 프로퍼티를 제공한다.
- **유연한 조사 지정**: `Josa` enum 멤버 외에 `"을/를"`(순서 무관: `"를/을"` 가능) 문자열도 그대로 넘길 수 있다.

## 사용 예제

```python
import polyhangul as ph

# 자모·음절
ph.disassemble("값이")                         # "ㄱㅏㅂㅅㅇㅣ"
ph.assemble("ㄱㅏㅂㅅㅇㅣ")                    # "값이"
s = ph.decompose("괜")                         # Syllable(choseong='ㄱ', jungseong='ㅙ', jongseong='ㄴ')
s.compose()                                    # "괜"
ph.compose("ㄱ", "ㅏ")                         # "가"
ph.normalize("\u1112\u1161\u11ab글.txt")       # "한글.txt"
ph.stroke_count("한글")                        # 11

# 초성·입력 중 검색
ph.choseong("네이버 123")                      # "ㄴㅇㅂ 123"
text = "😀 맛있는 사과"
ph.matches(text, "ㅅㄱ")                       # True
ph.matches(text, "사고")                       # True
m = ph.find(text, "ㅅㄱ")
if m is not None:
    text[m.slice]                              # "사과"
    text[m.start : m.end]                      # "사과"
    m.span                                     # (6, 8)
[m.span for m in ph.find_all("가나가나", "ㄱㄴ")] # [(0, 2), (2, 4)]

# 조사
ph.josa("사과", ph.Josa.EUL_REUL)              # "사과를"
ph.josa("사과", "을/를")                       # "사과를"
ph.josa_pick("서울(Seoul)", ph.Josa.EURO_RO)   # "로"
ph.josa_pick("서울(Seoul)", "으로/로")         # "로"
ph.Josa.from_pair("와/과")                     # Josa.GWA_WA
ph.final_sound("冊")                           # FinalSound.UNKNOWN
ph.has_batchim("한글")                         # True

# 발음·로마자·자판 변환
ph.pronounce("국물")                           # "궁물"
ph.romanize("신라")                            # "silla"
ph.qwerty_to_hangul("dkssud")                  # "안녕"
ph.hangul_to_qwerty("안녕")                    # "dkssud"

# 숫자 읽기
ph.number_to_hangul(101_000_000)               # "일억 백만"
ph.number_to_hangul(-101_000_000)              # "마이너스 일억 백만"
ph.number_to_hangul(10_000, spacing=False)     # "만"
ph.number_to_mixed(123_456_789)                # "1억 2,345만 6,789"
ph.amount_to_hangul(113_560)                   # "일십일만삼천오백육십"
ph.native_number(20, counter=True)             # "스무"
ph.native_number(100)                          # None
```

## API 요약

### 타입

| 타입 | 설명 |
|---|---|
| `Syllable` | 불변 dataclass (`choseong`, `jungseong`, `jongseong: str \| None = None`). `compose() -> str \| None` 메서드 제공 |
| `Match` | 불변 dataclass (`start: int`, `end: int`). `slice`, `span` 프로퍼티 제공 |
| `Josa` | 조사 16종 `Enum` (값은 `"이/가"`, `"을/를"` 등). `Josa.from_pair(pair: str) -> Josa \| None` 클래스 메서드 제공 |
| `FinalSound` | 끝소리 `Enum` (`VOWEL`, `RIEUL`, `CONSONANT`, `UNKNOWN`) |

### 함수

- **자모·음절**: `disassemble`, `assemble`, `decompose`, `compose`, `normalize`, `stroke_count`
- **초성·검색**: `choseong`, `matches`, `find`, `find_all`
- **조사**: `josa`, `josa_pick`, `final_sound`, `has_batchim`
- **발음·로마자**: `pronounce`, `romanize`
- **자판 변환**: `qwerty_to_hangul`, `hangul_to_qwerty`
- **숫자 읽기**: `number_to_hangul`, `number_to_mixed`, `amount_to_hangul`, `native_number`

## 경계 동작 및 예외

- `josa` / `josa_pick`: 지원하지 않는 조사 표기 문자열이면 `ValueError`, `Josa`나 `str`이 아니면 `TypeError`.
- `number_to_hangul` / `number_to_mixed`: 64비트 부호 있는 정수 범위를 벗어나면 `OverflowError`, `bool` 등 정수가 아닌 값이면 `TypeError`.
- `amount_to_hangul`: 음수이면 `ValueError`, 64비트 부호 없는 정수 범위를 벗어나면 `OverflowError`, `bool` 등 비정수면 `TypeError`.
- `native_number`: `1 <= number <= 99` 범위 밖이면 예외 없이 `None`, `bool` 등 비정수면 `TypeError`.
- 발음·로마자·조사 추정 규칙의 한계는 [저장소 README](https://github.com/clroot/polyhangul#동작-규칙과-한계)를 참고한다.

## 라이선스

MIT
