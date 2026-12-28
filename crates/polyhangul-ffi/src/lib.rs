//! `polyhangul` 코어를 UniFFI로 Kotlin, Swift, Python 래퍼에 노출하는 얇은 FFI 브리지.
//! 비즈니스 로직은 모두 `polyhangul`에 있다.

use std::ops::Range;

use polyhangul as core;
use polyhangul::{FinalSound, Josa};

uniffi::setup_scaffolding!("polyhangul");

/// 받침에 따라 꼴이 바뀌는 조사.
#[uniffi::remote(Enum)]
pub enum Josa {
    IGa,
    EulReul,
    EunNeun,
    GwaWa,
    EuroRo,
    EuroseoRoseo,
    EurosseoRosseo,
    EurobuteoRobuteo,
    INaNa,
    IranRan,
    IrangRang,
    IraRa,
    ImyeoMyeo,
    IyaYa,
    AYa,
    IeyoYeyo,
}

/// 낱말을 읽었을 때 끝나는 소리.
#[uniffi::remote(Enum)]
pub enum FinalSound {
    Vowel,
    Rieul,
    Consonant,
    Unknown,
}

/// 음절 하나를 이루는 낱자. 받침이 없으면 `jongseong`은 비어 있다(null).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Syllable {
    pub choseong: String,
    pub jungseong: String,
    pub jongseong: Option<String>,
}

/// 검색어와 맞은 곳. 언어마다 문자열 위치를 세는 단위가 달라 둘 다 담는다.
/// Kotlin과 Swift의 NSString은 `utf16`, Python은 `scalar` 값을 쓴다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct Match {
    pub scalar_start: u32,
    pub scalar_end: u32,
    pub utf16_start: u32,
    pub utf16_end: u32,
}

fn count_units(s: &str) -> (u32, u32) {
    let mut scalar = 0u32;
    let mut utf16 = 0u32;
    for c in s.chars() {
        scalar += 1;
        utf16 += c.len_utf16() as u32;
    }
    (scalar, utf16)
}

fn to_match(text: &str, range: Range<usize>) -> Match {
    let (scalar_start, utf16_start) = count_units(&text[..range.start]);
    let (len_scalar, len_utf16) = count_units(&text[range.start..range.end]);
    Match {
        scalar_start,
        scalar_end: scalar_start + len_scalar,
        utf16_start,
        utf16_end: utf16_start + len_utf16,
    }
}

fn single(text: &str) -> Option<char> {
    let mut chars = text.chars();
    chars.next().filter(|_| chars.next().is_none())
}

/// 완성형 음절 하나를 낱자로 나눈다. 음절 하나가 아니면 null.
#[uniffi::export]
pub fn decompose(syllable: &str) -> Option<Syllable> {
    let s = core::decompose(single(&core::normalize(syllable))?)?;
    Some(Syllable {
        choseong: s.choseong.into(),
        jungseong: s.jungseong.into(),
        jongseong: s.jongseong.map(String::from),
    })
}

/// 낱자로 음절을 만든다. 음절이 되지 않는 조합이면 null.
#[uniffi::export(default(jongseong = None))]
pub fn compose(choseong: &str, jungseong: &str, jongseong: Option<String>) -> Option<String> {
    let jong = match &jongseong {
        Some(j) => Some(single(j)?),
        None => None,
    };
    core::compose(single(choseong)?, single(jungseong)?, jong).map(String::from)
}

/// 한글을 자판으로 치는 낱자까지 나눈다(`값` → `ㄱㅏㅂㅅ`).
#[uniffi::export]
pub fn disassemble(text: &str) -> String {
    core::disassemble(text)
}

/// 두벌식 입력기와 같은 규칙으로 낱자를 음절로 모은다.
#[uniffi::export]
pub fn assemble(text: &str) -> String {
    core::assemble(text)
}

/// 첫가끝 자모로 풀린 한글(NFD)을 완성형으로 모은다.
#[uniffi::export]
pub fn normalize(text: &str) -> String {
    core::normalize(text)
}

/// 한글을 쓰는 데 드는 획수의 합.
#[uniffi::export]
pub fn stroke_count(text: &str) -> u32 {
    core::stroke_count(text)
}

/// 음절을 초성으로 바꾼다. 나머지 글자는 그대로 둔다.
#[uniffi::export]
pub fn choseong(text: &str) -> String {
    core::choseong(text)
}

/// 초성이나 입력 중인 글자로 검색해 맞는 곳이 있는지. 빈 검색어는 언제나 맞는다.
#[uniffi::export]
pub fn matches(text: &str, query: &str) -> bool {
    core::matches(text, query)
}

/// 검색어와 처음 맞는 곳.
#[uniffi::export]
pub fn find(text: &str, query: &str) -> Option<Match> {
    core::find(text, query).map(|r| to_match(text, r))
}

/// 검색어와 맞는 모든 곳. 겹치는 결과도 담는다.
#[uniffi::export]
pub fn find_all(text: &str, query: &str) -> Vec<Match> {
    let ranges = core::find_all(text, query);
    let mut out = Vec::with_capacity(ranges.len());
    let mut cursor_byte = 0usize;
    let mut cursor_scalar = 0u32;
    let mut cursor_utf16 = 0u32;
    for range in ranges {
        if range.start >= cursor_byte {
            let (ds, du) = count_units(&text[cursor_byte..range.start]);
            cursor_scalar += ds;
            cursor_utf16 += du;
        } else {
            (cursor_scalar, cursor_utf16) = count_units(&text[..range.start]);
        }
        cursor_byte = range.start;
        let (len_scalar, len_utf16) = count_units(&text[range.start..range.end]);
        out.push(Match {
            scalar_start: cursor_scalar,
            scalar_end: cursor_scalar + len_scalar,
            utf16_start: cursor_utf16,
            utf16_end: cursor_utf16 + len_utf16,
        });
    }
    out
}

/// 낱말에 알맞은 조사를 붙인다.
#[uniffi::export]
pub fn josa(word: &str, particle: Josa) -> String {
    core::josa(word, particle)
}

/// 낱말 뒤에 올 조사만 고른다.
#[uniffi::export]
pub fn josa_pick(word: &str, particle: Josa) -> String {
    core::josa_pick(word, particle).into()
}

/// `"을/를"` 같은 표기로 조사를 찾는다. 두 꼴의 순서는 상관없다.
#[uniffi::export]
pub fn josa_from_pair(pair: &str) -> Option<Josa> {
    Josa::from_pair(pair)
}

/// 낱말을 읽었을 때 끝나는 소리.
#[uniffi::export]
pub fn final_sound(word: &str) -> FinalSound {
    core::final_sound(word)
}

/// 마지막 글자가 받침 있는 음절인지.
#[uniffi::export]
pub fn has_batchim(word: &str) -> bool {
    core::has_batchim(word)
}

/// 표준 발음법에 따라 소리 나는 대로 적는다.
#[uniffi::export]
pub fn pronounce(text: &str) -> String {
    core::pronounce(text)
}

/// 국어의 로마자 표기법에 따라 소문자로 적는다.
#[uniffi::export]
pub fn romanize(text: &str) -> String {
    core::romanize(text)
}

/// 영문 자판으로 잘못 친 글을 두벌식 한글로 바꾼다.
#[uniffi::export]
pub fn qwerty_to_hangul(text: &str) -> String {
    core::qwerty_to_hangul(text)
}

/// 한글을 두벌식으로 칠 때 누르는 영문 자판 글자로 바꾼다.
#[uniffi::export]
pub fn hangul_to_qwerty(text: &str) -> String {
    core::hangul_to_qwerty(text)
}

/// 숫자를 말하듯 읽는다. `spacing`이면 만 단위로 띄어 쓴다.
#[uniffi::export(default(spacing = true))]
pub fn number_to_hangul(number: i64, spacing: bool) -> String {
    core::number_to_hangul(number, spacing)
}

/// 숫자에 한글 단위를 섞어 쓴다(`1억 2,345만`).
#[uniffi::export(default(spacing = true))]
pub fn number_to_mixed(number: i64, spacing: bool) -> String {
    core::number_to_mixed(number, spacing)
}

/// 금액을 계약서에 쓰는 방식으로 읽는다(`일십일만`).
#[uniffi::export]
pub fn amount_to_hangul(amount: u64) -> String {
    core::amount_to_hangul(amount)
}

/// 1부터 99까지를 고유어로 읽는다. `counter`이면 단위 앞에 쓰는 꼴이다. 범위 밖이면 null.
#[uniffi::export(default(counter = false))]
pub fn native_number(number: u32, counter: bool) -> Option<String> {
    core::native_number(number, counter)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn naive_to_match(text: &str, range: Range<usize>) -> Match {
        let scalar = |end: usize| text[..end].chars().count() as u32;
        let utf16 = |end: usize| text[..end].encode_utf16().count() as u32;
        Match {
            scalar_start: scalar(range.start),
            scalar_end: scalar(range.end),
            utf16_start: utf16(range.start),
            utf16_end: utf16(range.end),
        }
    }

    #[test]
    fn find_all_matches_naive_positions() {
        let cases = [
            ("😀 맛있는 사과 👨‍👩‍👧‍👦 사과!", "ㅅㄱ"),
            ("가가가가", "ㄱㄱ"),
            ("😀\u{1100}\u{1161}\u{1100}\u{1161}\u{1100}\u{1161}😀", "ㄱㄱ"),
            ("\u{1112}\u{1161}\u{11ab}\u{1100}\u{1173}\u{11af} 테스트 😀 한글", "ㅎㄱ"),
            ("사과👨‍👩‍👧‍👦사과", "ㅅㄱ"),
            ("시작 사과 끝", ""),
            ("사과", "없음"),
            ("사과", "사과"),
        ];
        for (text, query) in cases {
            let expected: Vec<Match> =
                core::find_all(text, query).into_iter().map(|r| naive_to_match(text, r)).collect();
            assert_eq!(find_all(text, query), expected, "text={text:?}, query={query:?}");
        }
    }

    #[test]
    fn find_all_large_input_positions() {
        let unit = "맛있는 사과와 배를 먹었습니다. ";
        let count = 8_000usize;
        let text = unit.repeat(count);
        let matches = find_all(&text, "ㅅㄱ");
        assert_eq!(matches.len(), count);
        let unit_len = unit.chars().count() as u32;
        assert_eq!(
            matches[0],
            Match { scalar_start: 4, scalar_end: 6, utf16_start: 4, utf16_end: 6 },
        );
        let last_start = (count as u32 - 1) * unit_len + 4;
        assert_eq!(
            matches[count - 1],
            Match {
                scalar_start: last_start,
                scalar_end: last_start + 2,
                utf16_start: last_start,
                utf16_end: last_start + 2,
            },
        );
    }
}
