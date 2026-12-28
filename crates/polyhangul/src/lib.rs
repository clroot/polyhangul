//! 한글 처리 라이브러리.
//!
//! Rust 코어 하나로 자모 분해·조합, 초성 및 입력 중 검색, 조사 선택, 표준 발음,
//! 국어 로마자 표기, 숫자 읽기, 두벌식·QWERTY 자판 변환, NFD 정규화, 획수 계산을 제공한다.
//! 외부 런타임 의존성이 없으며 `#![forbid(unsafe_code)]`로 작성되었다.
//!
//! # 주요 기능
//!
//! - **자모·음절**: [`disassemble`], [`assemble`], [`decompose`], [`compose`], [`normalize`], [`stroke_count`]
//! - **초성·검색**: [`choseong`], [`matches()`], [`find`], [`find_all`]
//! - **조사**: [`josa`], [`josa_pick`], [`final_sound`], [`has_batchim`], [`Josa`], [`FinalSound`]
//! - **발음·로마자**: [`pronounce`], [`romanize`]
//! - **자판 변환**: [`qwerty_to_hangul`], [`hangul_to_qwerty`]
//! - **숫자 읽기**: [`number_to_hangul`], [`number_to_mixed`], [`amount_to_hangul`], [`native_number`]
//!
//! # 사용 예제
//!
//! ```
//! use polyhangul::{
//!     Josa, amount_to_hangul, assemble, decompose, disassemble, find, josa, matches,
//!     normalize, number_to_hangul, pronounce, qwerty_to_hangul, romanize,
//! };
//!
//! assert_eq!(disassemble("값이"), "ㄱㅏㅂㅅㅇㅣ");
//! assert_eq!(assemble("ㄱㅏㅂㅅㅇㅣ"), "값이");
//! assert_eq!(decompose('값').unwrap().jongseong, Some('ㅄ'));
//! assert_eq!(normalize("\u{1112}\u{1161}\u{11ab}글"), "한글");
//!
//! let text = "맛있는 사과";
//! assert!(matches(text, "ㅅㄱ"));
//! assert_eq!(&text[find(text, "사고").unwrap()], "사과");
//!
//! assert_eq!(josa("서울(Seoul)", Josa::EuroRo), "서울(Seoul)로");
//! assert_eq!(pronounce("국물"), "궁물");
//! assert_eq!(romanize("신라"), "silla");
//! assert_eq!(qwerty_to_hangul("dkssud"), "안녕");
//! assert_eq!(number_to_hangul(101_000_000, true), "일억 백만");
//! assert_eq!(amount_to_hangul(113_560), "일십일만삼천오백육십");
//! ```
//!
//! # 동작 규칙
//!
//! - 모든 함수는 어떤 문자열을 넣어도 패닉이나 오류 없이 결과를 돌려준다.
//! - 첫가끝 자모로 풀어 쓴 한글(NFD)은 완성형(NFC)과 동일하게 처리한다.
//! - [`pronounce`]와 [`romanize`]는 글자만으로 판별할 수 있는 규칙을 적용하며,
//!   ㄴ 첨가나 합성어 된소리되기처럼 어휘 정보가 필요한 경우는 내장된 표에 있는 낱말만 처리한다.
//!   띄어 쓴 어절 사이에서는 연음하지 않는다.
//! - [`josa`]와 [`final_sound`]는 숫자를 한자어로 읽고, 대문자로만 된 영문은 글자 이름으로,
//!   소문자가 섞인 영문은 철자 규칙으로 끝소리를 추정한다. 끝소리를 알 수 없으면 `을(를)`처럼
//!   두 꼴을 함께 반환한다.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod assemble;
mod jamo;
mod josa;
mod keyboard;
mod number;
mod pronounce;
mod search;

pub use assemble::{assemble, disassemble};
pub use jamo::{Syllable, compose, decompose, normalize, stroke_count};
pub use josa::{FinalSound, Josa, final_sound, has_batchim, josa, josa_pick};
pub use keyboard::{hangul_to_qwerty, qwerty_to_hangul};
pub use number::{amount_to_hangul, native_number, number_to_hangul, number_to_mixed};
pub use pronounce::{pronounce, romanize};
pub use search::{choseong, find, find_all, matches};
