//! 두벌식 자판과 QWERTY 자판 변환.

use crate::{assemble, disassemble};

const KEYS: [(char, char); 33] = [
    ('q', 'ㅂ'),
    ('w', 'ㅈ'),
    ('e', 'ㄷ'),
    ('r', 'ㄱ'),
    ('t', 'ㅅ'),
    ('y', 'ㅛ'),
    ('u', 'ㅕ'),
    ('i', 'ㅑ'),
    ('o', 'ㅐ'),
    ('p', 'ㅔ'),
    ('a', 'ㅁ'),
    ('s', 'ㄴ'),
    ('d', 'ㅇ'),
    ('f', 'ㄹ'),
    ('g', 'ㅎ'),
    ('h', 'ㅗ'),
    ('j', 'ㅓ'),
    ('k', 'ㅏ'),
    ('l', 'ㅣ'),
    ('z', 'ㅋ'),
    ('x', 'ㅌ'),
    ('c', 'ㅊ'),
    ('v', 'ㅍ'),
    ('b', 'ㅠ'),
    ('n', 'ㅜ'),
    ('m', 'ㅡ'),
    ('Q', 'ㅃ'),
    ('W', 'ㅉ'),
    ('E', 'ㄸ'),
    ('R', 'ㄲ'),
    ('T', 'ㅆ'),
    ('O', 'ㅒ'),
    ('P', 'ㅖ'),
];

fn to_jamo(key: char) -> char {
    let find = |k| KEYS.iter().find(|p| p.0 == k).map(|p| p.1);
    find(key).or_else(|| find(key.to_ascii_lowercase())).unwrap_or(key)
}

/// 한영 전환을 잊고 영문으로 친 글을 두벌식 한글로 바꾼다.
///
/// ```
/// assert_eq!(polyhangul::qwerty_to_hangul("dkssudgktpdy!"), "안녕하세요!");
/// ```
pub fn qwerty_to_hangul(text: &str) -> String {
    assemble(&text.chars().map(to_jamo).collect::<String>())
}

/// 한글을 두벌식으로 칠 때 누르는 영문 자판 글자로 바꾼다.
///
/// ```
/// assert_eq!(polyhangul::hangul_to_qwerty("ㅗ디ㅣㅐ"), "hello");
/// ```
pub fn hangul_to_qwerty(text: &str) -> String {
    disassemble(text).chars().map(|c| KEYS.iter().find(|p| p.1 == c).map_or(c, |p| p.0)).collect()
}
