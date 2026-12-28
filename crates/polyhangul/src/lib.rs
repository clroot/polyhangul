//! 한글 처리 라이브러리.
//!
//! 모든 함수는 어떤 문자열을 넣어도 패닉이나 오류 없이 결과를 돌려준다. 첫가끝 자모로
//! 풀어 쓴 한글(NFD)은 완성형과 똑같이 다룬다.
//!
//! ```
//! use polyhangul::*;
//! assert_eq!(disassemble("값이"), "ㄱㅏㅂㅅㅇㅣ");
//! assert_eq!(assemble("ㄱㅏㅂㅅㅇㅣ"), "값이");
//! assert!(matches("프론트엔드", "ㅍㄹㅌ"));
//! assert_eq!(josa("서울(Seoul)", Josa::EuroRo), "서울(Seoul)로");
//! assert_eq!(romanize("신라"), "silla");
//! ```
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
