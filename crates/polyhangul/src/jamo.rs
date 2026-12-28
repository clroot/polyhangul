//! 자모 표와 음절 하나의 분해, 조합.

pub(crate) const CHO: [char; 19] = [
    'ㄱ', 'ㄲ', 'ㄴ', 'ㄷ', 'ㄸ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅃ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅉ', 'ㅊ', 'ㅋ',
    'ㅌ', 'ㅍ', 'ㅎ',
];
/// 종성. 음절 번호로 바로 찾을 수 있게 유니코드 순서를 따르고, 받침 없음(0)은 뺐다.
pub(crate) const JONG: [char; 27] = [
    'ㄱ', 'ㄲ', 'ㄳ', 'ㄴ', 'ㄵ', 'ㄶ', 'ㄷ', 'ㄹ', 'ㄺ', 'ㄻ', 'ㄼ', 'ㄽ', 'ㄾ', 'ㄿ', 'ㅀ', 'ㅁ',
    'ㅂ', 'ㅄ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ',
];

/// 겹받침과 이중 모음을 이루는 두 자모.
const PAIRS: [(char, char, char); 18] = [
    ('ㄳ', 'ㄱ', 'ㅅ'),
    ('ㄵ', 'ㄴ', 'ㅈ'),
    ('ㄶ', 'ㄴ', 'ㅎ'),
    ('ㄺ', 'ㄹ', 'ㄱ'),
    ('ㄻ', 'ㄹ', 'ㅁ'),
    ('ㄼ', 'ㄹ', 'ㅂ'),
    ('ㄽ', 'ㄹ', 'ㅅ'),
    ('ㄾ', 'ㄹ', 'ㅌ'),
    ('ㄿ', 'ㄹ', 'ㅍ'),
    ('ㅀ', 'ㄹ', 'ㅎ'),
    ('ㅄ', 'ㅂ', 'ㅅ'),
    ('ㅘ', 'ㅗ', 'ㅏ'),
    ('ㅙ', 'ㅗ', 'ㅐ'),
    ('ㅚ', 'ㅗ', 'ㅣ'),
    ('ㅝ', 'ㅜ', 'ㅓ'),
    ('ㅞ', 'ㅜ', 'ㅔ'),
    ('ㅟ', 'ㅜ', 'ㅣ'),
    ('ㅢ', 'ㅡ', 'ㅣ'),
];

/// 음절 하나를 이루는 낱자. 값은 모두 호환 자모(`ㄱ`, `ㅏ`)이고 겹받침과 이중 모음은
/// 한 글자(`ㅄ`, `ㅘ`)다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Syllable {
    /// 초성.
    pub choseong: char,
    /// 중성.
    pub jungseong: char,
    /// 종성. 받침이 없으면 `None`.
    pub jongseong: Option<char>,
}

/// 완성형 음절을 낱자로 나눈다. 음절이 아니면 `None`.
///
/// ```
/// let s = polyhangul::decompose('값').unwrap();
/// assert_eq!((s.choseong, s.jungseong, s.jongseong), ('ㄱ', 'ㅏ', Some('ㅄ')));
/// ```
pub fn decompose(c: char) -> Option<Syllable> {
    if !('가'..='힣').contains(&c) {
        return None;
    }
    let i = c as usize - '가' as usize;
    Some(Syllable {
        choseong: CHO[i / 588],
        jungseong: char::from_u32('ㅏ' as u32 + (i % 588 / 28) as u32)?,
        jongseong: (i % 28).checked_sub(1).map(|j| JONG[j]),
    })
}

/// 낱자로 음절을 만든다. 음절이 되지 않는 조합이면 `None`.
///
/// ```
/// assert_eq!(polyhangul::compose('ㄱ', 'ㅘ', Some('ㄱ')), Some('곽'));
/// assert_eq!(polyhangul::compose('ㅏ', 'ㅏ', None), None);
/// ```
pub fn compose(choseong: char, jungseong: char, jongseong: Option<char>) -> Option<char> {
    let cho = CHO.iter().position(|&c| c == choseong)? as u32;
    if !is_vowel(jungseong) {
        return None;
    }
    let jung = jungseong as u32 - 'ㅏ' as u32;
    let jong = match jongseong {
        Some(j) => JONG.iter().position(|&c| c == j)? as u32 + 1,
        None => 0,
    };
    char::from_u32('가' as u32 + cho * 588 + jung * 28 + jong)
}

pub(crate) fn is_vowel(c: char) -> bool {
    ('ㅏ'..='ㅣ').contains(&c)
}

pub(crate) fn is_consonant(c: char) -> bool {
    ('ㄱ'..='ㅎ').contains(&c)
}

pub(crate) fn split_pair(c: char) -> Option<(char, char)> {
    PAIRS.iter().find(|p| p.0 == c).map(|p| (p.1, p.2))
}

pub(crate) fn join_pair(a: char, b: char) -> Option<char> {
    PAIRS.iter().find(|p| p.1 == a && p.2 == b).map(|p| p.0)
}

/// 첫가끝 자모를 완성형으로 모은 글자와, 그 글자가 원문에서 차지하는 바이트 범위.
pub(crate) fn normalized(text: &str) -> Vec<(char, usize, usize)> {
    let mut out: Vec<(char, usize, usize)> = Vec::with_capacity(text.len() / 2);
    for (start, c) in text.char_indices() {
        let end = start + c.len_utf8();
        if let Some(last) = out.last_mut() {
            let (p, n) = (last.0 as u32, c as u32);
            let joined = if (0x1100..=0x1112).contains(&p) && (0x1161..=0x1175).contains(&n) {
                Some(0xAC00 + (p - 0x1100) * 588 + (n - 0x1161) * 28)
            } else if (0xAC00..=0xD7A3).contains(&p)
                && (p - 0xAC00) % 28 == 0
                && (0x11A8..=0x11C2).contains(&n)
            {
                Some(p + n - 0x11A7)
            } else {
                None
            };
            if let Some(j) = joined.and_then(char::from_u32) {
                last.0 = j;
                last.2 = end;
                continue;
            }
        }
        out.push((c, start, end));
    }
    out
}

/// 첫가끝 자모로 풀린 한글을 완성형으로 모은다. macOS 파일 이름처럼 NFD로 저장된
/// 문자열에 쓴다. 한글이 아닌 글자는 건드리지 않는다.
///
/// ```
/// assert_eq!(polyhangul::normalize("\u{1112}\u{1161}\u{11ab}글.txt"), "한글.txt");
/// ```
pub fn normalize(text: &str) -> String {
    normalized(text).into_iter().map(|(c, ..)| c).collect()
}

fn jamo_strokes(c: char) -> u32 {
    if let Some((a, b)) = split_pair(c) {
        return jamo_strokes(a) + jamo_strokes(b);
    }
    match c {
        'ㄱ' | 'ㄴ' | 'ㅇ' | 'ㅡ' | 'ㅣ' => 1,
        'ㄲ' | 'ㄷ' | 'ㅅ' | 'ㅋ' | 'ㅏ' | 'ㅓ' | 'ㅗ' | 'ㅜ' => 2,
        'ㄹ' | 'ㅁ' | 'ㅈ' | 'ㅌ' | 'ㅎ' | 'ㅐ' | 'ㅑ' | 'ㅔ' | 'ㅕ' | 'ㅛ' | 'ㅠ' => 3,
        'ㄸ' | 'ㅂ' | 'ㅆ' | 'ㅊ' | 'ㅍ' | 'ㅒ' | 'ㅖ' => 4,
        'ㅉ' => 6,
        'ㅃ' => 8,
        _ => 0,
    }
}

/// 한글을 쓰는 데 드는 획수의 합. 한글이 아닌 글자는 0획으로 센다.
///
/// ```
/// assert_eq!(polyhangul::stroke_count("한글"), 11);
/// ```
pub fn stroke_count(text: &str) -> u32 {
    normalized(text)
        .into_iter()
        .map(|(c, ..)| match decompose(c) {
            Some(s) => {
                jamo_strokes(s.choseong)
                    + jamo_strokes(s.jungseong)
                    + s.jongseong.map_or(0, jamo_strokes)
            }
            None => jamo_strokes(c),
        })
        .sum()
}
