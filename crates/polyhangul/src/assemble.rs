//! 문자열의 자모 분해와 조합.

use crate::jamo::*;

fn push_letters(c: char, out: &mut String) {
    match split_pair(c) {
        Some((a, b)) => out.extend([a, b]),
        None => out.push(c),
    }
}

/// 한글을 자판으로 치는 낱자까지 나눈다. 겹받침과 이중 모음도 나누고(`ㅄ` → `ㅂㅅ`),
/// 된소리(`ㄲ`)는 그대로 둔다.
///
/// ```
/// assert_eq!(polyhangul::disassemble("과자 a"), "ㄱㅗㅏㅈㅏ a");
/// ```
pub fn disassemble(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for (c, ..) in normalized(text) {
        match decompose(c) {
            Some(s) => {
                out.push(s.choseong);
                push_letters(s.jungseong, &mut out);
                if let Some(j) = s.jongseong {
                    push_letters(j, &mut out);
                }
            }
            None => push_letters(c, &mut out),
        }
    }
    out
}

/// 두벌식 입력기처럼 낱자를 하나씩 받아 음절을 만든다.
#[derive(Default)]
struct Composer {
    out: String,
    cho: Option<char>,
    jung: Option<char>,
    jong: Option<char>,
}

impl Composer {
    fn flush(&mut self) {
        match (self.cho.take(), self.jung.take(), self.jong.take()) {
            (Some(c), Some(v), j) => self.out.extend(compose(c, v, j)),
            (c, v, _) => self.out.extend(c.or(v)),
        }
    }

    fn consonant(&mut self, c: char) {
        if self.cho.is_some() && self.jung.is_some() {
            let joined = match self.jong {
                None => JONG.contains(&c).then_some(c),
                Some(j) => join_pair(j, c),
            };
            if joined.is_some() {
                self.jong = joined;
                return;
            }
        }
        self.flush();
        if CHO.contains(&c) {
            self.cho = Some(c);
        } else {
            self.out.push(c);
        }
    }

    fn vowel(&mut self, v: char) {
        if let Some(j) = self.jong {
            // 모음이 오면 마지막 받침은 다음 음절의 초성이 된다.
            let (rest, moved) = split_pair(j).map_or((None, j), |(a, b)| (Some(a), b));
            self.jong = rest;
            self.flush();
            self.cho = Some(moved);
        } else if let Some(old) = self.jung {
            if let Some(joined) = join_pair(old, v) {
                self.jung = Some(joined);
                return;
            }
            self.flush();
        }
        self.jung = Some(v);
    }

    fn feed(&mut self, c: char) {
        if is_consonant(c) {
            self.consonant(c);
        } else if is_vowel(c) {
            self.vowel(c);
        } else if let Some(s) = decompose(c) {
            self.consonant(s.choseong);
            self.vowel(s.jungseong);
            if let Some(j) = s.jongseong {
                self.consonant(j);
            }
        } else {
            self.flush();
            self.out.push(c);
        }
    }
}

/// 낱자를 음절로 모은다. 두벌식 입력기와 같은 규칙이라 이미 완성된 음절 뒤에 낱자를
/// 이어 붙여도 된다(`"안녕하ㅅㅔ요"` → `"안녕하세요"`). 음절이 되지 않는 낱자는 남긴다.
///
/// ```
/// assert_eq!(polyhangul::assemble("ㄱㅏㅂㅅㅇㅣ"), "값이");
/// assert_eq!(polyhangul::assemble("ㅋㅋ ㅗㅏㄱ"), "ㅋㅋ ㅘㄱ");
/// ```
pub fn assemble(text: &str) -> String {
    let mut composer = Composer::default();
    for (c, ..) in normalized(text) {
        composer.feed(c);
    }
    composer.flush();
    composer.out
}
