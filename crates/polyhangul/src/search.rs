//! 초성 추출과 초성 검색.

use std::ops::Range;

use crate::jamo::*;

/// 음절을 초성으로 바꾼다. 나머지 글자는 그대로 둔다.
///
/// ```
/// assert_eq!(polyhangul::choseong("네이버 123"), "ㄴㅇㅂ 123");
/// ```
pub fn choseong(text: &str) -> String {
    normalized(text).into_iter().map(|(c, ..)| decompose(c).map_or(c, |s| s.choseong)).collect()
}

type Text = [(char, usize, usize)];

fn same(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

fn starts_with_consonant(target: char, consonant: char) -> bool {
    target == consonant || decompose(target).is_some_and(|s| s.choseong == consonant)
}

/// 입력 중인 마지막 음절 `q`가 `rest`의 앞부분과 맞으면 차지한 글자 수를 돌려준다.
fn typing(q: Syllable, rest: &Text) -> Option<usize> {
    let t = decompose(rest.first()?.0)?;
    if t.choseong != q.choseong {
        return None;
    }
    let first = |c: char| split_pair(c).map(|p| p.0);
    let Some(jong) = q.jongseong else {
        let vowel = t.jungseong == q.jungseong || first(t.jungseong) == Some(q.jungseong);
        return vowel.then_some(1);
    };
    if t.jungseong != q.jungseong {
        return None;
    }
    if t.jongseong == Some(jong) || t.jongseong.and_then(first) == Some(jong) {
        return Some(1);
    }
    // '갑'까지 친 상태는 '가방'의 앞부분일 수 있다.
    let (left, moved) = split_pair(jong).map_or((None, jong), |(a, b)| (Some(a), b));
    let next = decompose(rest.get(1)?.0)?;
    (t.jongseong == left && next.choseong == moved).then_some(2)
}

fn consumes(target: char, q: char) -> bool {
    same(target, q) || (is_consonant(q) && starts_with_consonant(target, q))
}

fn match_at(text: &Text, query: &[char]) -> Option<usize> {
    let mut at = 0;
    for (i, &q) in query.iter().enumerate() {
        if consumes(text.get(at)?.0, q) {
            at += 1;
            continue;
        }
        at += match split_pair(q) {
            // 자판으로 'ㄱㅅ'을 치면 'ㄳ'으로 묶이기도 한다.
            Some((a, b)) if is_consonant(q) => {
                let next = text.get(at + 1)?.0;
                (consumes(text[at].0, a) && consumes(next, b)).then_some(2)?
            }
            _ if i + 1 == query.len() => typing(decompose(q)?, &text[at..])?,
            _ => return None,
        };
    }
    Some(at)
}

fn query_letters(query: &str) -> Vec<char> {
    normalized(query).into_iter().map(|(c, ..)| c).collect()
}

/// 검색어와 맞는 모든 곳의 바이트 범위. 앞에서부터 찾고, 겹치는 결과도 모두 담는다.
/// 규칙은 [`find`]와 같다.
pub fn find_all(text: &str, query: &str) -> Vec<Range<usize>> {
    let (text, query) = (normalized(text), query_letters(query));
    if query.is_empty() {
        return Vec::new();
    }
    (0..text.len())
        .filter_map(|i| {
            let len = match_at(&text[i..], &query)?;
            Some(text[i].1..text[i + len - 1].2)
        })
        .collect()
}

/// 검색어와 처음 맞는 곳의 바이트 범위.
///
/// 검색어의 자음은 그 자음으로 시작하는 음절과 맞고, 마지막 음절은 아직 입력 중인 것으로
/// 본다. 영문 대소문자는 구분하지 않는다. 빈 검색어는 `None`이다.
///
/// ```
/// use polyhangul::find;
/// let text = "맛있는 사과";
/// assert_eq!(&text[find(text, "ㅅㄱ").unwrap()], "사과");
/// assert_eq!(&text[find(text, "사고").unwrap()], "사과");
/// ```
pub fn find(text: &str, query: &str) -> Option<Range<usize>> {
    let (text, query) = (normalized(text), query_letters(query));
    if query.is_empty() {
        return None;
    }
    (0..text.len()).find_map(|i| {
        let len = match_at(&text[i..], &query)?;
        Some(text[i].1..text[i + len - 1].2)
    })
}

/// 검색어와 맞는 곳이 있는지. 규칙은 [`find`]와 같고, 빈 검색어는 언제나 맞는다.
///
/// ```
/// assert!(polyhangul::matches("가방", "갑"));
/// ```
pub fn matches(text: &str, query: &str) -> bool {
    query.is_empty() || find(text, query).is_some()
}
