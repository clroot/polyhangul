//! 표준 발음과 로마자 표기.
//!
//! 표준 발음법에서 글자만 보고 정할 수 있는 규칙은 모두 적용한다. ㄴ 첨가, 한자어와
//! 합성어의 된소리되기처럼 낱말을 알아야 하는 규칙은 아래 표에 있는 말에만 적용한다.

use crate::jamo::*;

/// 발음과 로마자에 모두 적용하는 예외. 오른쪽은 규칙을 적용하기 전의 꼴이다.
const RESPELL: &[(&str, &str)] = &[
    // 표준 발음법 제29항: ㄴ 첨가
    ("솜이불", "솜니불"),
    ("홑이불", "홑니불"),
    ("막일", "막닐"),
    ("삯일", "삯닐"),
    ("맨입", "맨닙"),
    ("꽃잎", "꽃닢"),
    ("깻잎", "깯닢"),
    ("나뭇잎", "나묻닢"),
    ("내복약", "내복냑"),
    ("한여름", "한녀름"),
    ("남존여비", "남존녀비"),
    ("신여성", "신녀성"),
    ("색연필", "색년필"),
    ("직행열차", "직행녈차"),
    ("늑막염", "늑막념"),
    ("콩엿", "콩녓"),
    ("담요", "담뇨"),
    ("눈요기", "눈뇨기"),
    ("영업용", "영업뇽"),
    ("식용유", "식용뉴"),
    ("밤윷", "밤늋"),
    ("솔잎", "솔닢"),
    ("설익", "설닉"),
    ("물약", "물냑"),
    ("알약", "알냑"),
    ("불여우", "불녀우"),
    ("서울역", "서울녁"),
    ("물엿", "물녓"),
    ("휘발유", "휘발뉴"),
    ("유들유들", "유들뉴들"),
    ("학여울", "학녀울"),
    ("베갯잇", "베갣닛"),
    ("도리깻열", "도리깯녈"),
    ("뒷윷", "뒫늋"),
    ("뒷일", "뒫닐"),
    ("집안일", "집안닐"),
    ("부산역", "부산녁"),
    // 제15항: 실질 형태소 앞에서는 대표음으로 바꾸어 잇는다
    ("맛없", "맏업"),
    ("겉옷", "걷옷"),
    ("헛웃음", "헏웃음"),
    ("첫인상", "첟인상"),
    ("값어치", "갑어치"),
    ("값있", "갑있"),
    ("넋없", "넉없"),
    ("홑옷", "혿옷"),
    // 제10항: 넓-
    ("넓죽", "넙죽"),
    ("넓둥글", "넙둥글"),
    // 제20항: ㄹ을 ㄴ으로 발음하는 말
    ("의견란", "의견난"),
    ("임진란", "임진난"),
    ("생산량", "생산냥"),
    ("결단력", "결단녁"),
    ("공권력", "공권녁"),
    ("동원령", "동원녕"),
    ("상견례", "상견녜"),
    ("횡단로", "횡단노"),
    ("이원론", "이원논"),
    ("입원료", "입원뇨"),
    ("구근류", "구근뉴"),
    ("신문로", "신문노"),
];

/// 발음에만 적용하는 된소리되기. 로마자 표기법은 된소리되기를 적지 않는다.
const TENSE: &[(&str, &str)] = &[
    // 제26항: 한자어의 ㄹ 받침 뒤
    ("갈등", "갈뜽"),
    ("발동", "발똥"),
    ("절도", "절또"),
    ("말살", "말쌀"),
    ("불소", "불쏘"),
    ("일시", "일씨"),
    ("갈증", "갈쯩"),
    ("물질", "물찔"),
    ("발전", "발쩐"),
    ("몰상식", "몰쌍식"),
    ("불세출", "불쎄출"),
    ("활동", "활똥"),
    ("결정", "결쩡"),
    ("출장", "출짱"),
    ("열정", "열쩡"),
    // 제28항: 합성어
    ("문고리", "문꼬리"),
    ("눈동자", "눈똥자"),
    ("신바람", "신빠람"),
    ("손재주", "손째주"),
    ("길가", "길까"),
    ("물동이", "물똥이"),
    ("발바닥", "발빠닥"),
    ("굴속", "굴쏙"),
    ("술잔", "술짠"),
    ("바람결", "바람껼"),
    ("그믐달", "그믐딸"),
    ("아침밥", "아침빱"),
    ("강가", "강까"),
    ("초승달", "초승딸"),
    ("등불", "등뿔"),
    ("창살", "창쌀"),
    ("강줄기", "강쭐기"),
    ("인기척", "인기척"),
    ("인기", "인끼"),
    // 제24항: 어간 받침 ㄴ, ㅁ 뒤
    ("줄넘기", "줄넘끼"),
    ("껴안다", "껴안따"),
    ("껴안고", "껴안꼬"),
    // 제20항 예외와 함께 일어나는 된소리되기 (RESPELL 적용 뒤 키)
    ("공권녁", "공꿘녁"),
];

#[derive(Clone, Copy)]
struct Sound {
    /// 규칙이 낱말을 가려야 할 때 보는 원래 글자.
    letter: char,
    cho: char,
    jung: char,
    jong: Option<char>,
}

fn sound(letter: char) -> Option<Sound> {
    let s = decompose(letter)?;
    Some(Sound { letter, cho: s.choseong, jung: s.jungseong, jong: s.jongseong })
}

/// 받침이 자음 앞이나 말끝에서 내는 대표음.
fn representative(j: char) -> char {
    match j {
        'ㄲ' | 'ㅋ' | 'ㄳ' | 'ㄺ' => 'ㄱ',
        'ㅅ' | 'ㅆ' | 'ㅈ' | 'ㅊ' | 'ㅌ' | 'ㅎ' => 'ㄷ',
        'ㅍ' | 'ㄿ' | 'ㅄ' => 'ㅂ',
        'ㄵ' | 'ㄶ' => 'ㄴ',
        'ㄼ' | 'ㄽ' | 'ㄾ' | 'ㅀ' => 'ㄹ',
        'ㄻ' => 'ㅁ',
        _ => j,
    }
}

fn tensed(c: char) -> char {
    match c {
        'ㄱ' => 'ㄲ',
        'ㄷ' => 'ㄸ',
        'ㅂ' => 'ㅃ',
        'ㅅ' => 'ㅆ',
        'ㅈ' => 'ㅉ',
        _ => c,
    }
}

/// 받침 `j` 뒤의 첫소리가 된소리가 되는지(제23~25항).
fn makes_tense(a: &Sound, j: char, next: char) -> bool {
    match j {
        'ㄻ' => next != 'ㅂ' && !matches!(a.letter, '삶' | '앎'),
        'ㄼ' => a.letter != '덟',
        'ㄵ' | 'ㄽ' | 'ㄾ' => true,
        _ => matches!(representative(j), 'ㄱ' | 'ㄷ' | 'ㅂ'),
    }
}

/// 받침과 ㅎ을 합친 거센소리. (남는 받침, 첫소리)
fn aspirate(j: char, before_i: bool) -> Option<(Option<char>, char)> {
    Some(match j {
        'ㄱ' | 'ㄲ' | 'ㅋ' | 'ㄳ' => (None, 'ㅋ'),
        'ㄺ' => (Some('ㄹ'), 'ㅋ'),
        'ㄷ' if before_i => (None, 'ㅊ'),
        'ㅈ' => (None, 'ㅊ'),
        'ㄵ' => (Some('ㄴ'), 'ㅊ'),
        'ㄷ' | 'ㅅ' | 'ㅆ' | 'ㅊ' | 'ㅌ' => (None, 'ㅌ'),
        'ㅂ' | 'ㅍ' | 'ㅄ' => (None, 'ㅍ'),
        'ㄼ' => (Some('ㄹ'), 'ㅍ'),
        _ => return None,
    })
}

/// 이어진 두 음절 사이의 규칙을 적용해 `a`의 받침과 `b`의 첫소리를 바꾼다.
fn link(a: &mut Sound, b: &mut Sound, roman: bool) {
    let Some(j) = a.jong else { return };
    let before_i = matches!(b.jung, 'ㅣ' | 'ㅕ');

    // 제12항: ㅎ 받침
    if let Some(rest) = match j {
        'ㅎ' => Some(None),
        'ㄶ' => Some(Some('ㄴ')),
        'ㅀ' => Some(Some('ㄹ')),
        _ => None,
    } {
        let strong = match b.cho {
            'ㄱ' => Some('ㅋ'),
            'ㄷ' => Some('ㅌ'),
            'ㅈ' => Some('ㅊ'),
            'ㅅ' => Some('ㅆ'),
            _ => None,
        };
        if let Some(c) = strong {
            (a.jong, b.cho) = (rest, c);
            return;
        }
        if b.cho == 'ㅇ' {
            a.jong = None;
            b.cho = rest.unwrap_or('ㅇ');
            return;
        }
    }

    if b.cho == 'ㅎ' {
        // 로마자 표기법 제3장 제1항: 체언의 ㄱ, ㄷ, ㅂ 뒤 ㅎ은 밝혀 적는다(묵호 Mukho).
        let suffix = matches!(b.letter, '히' | '힌' | '힐' | '힘' | '힙' | '혀' | '혔');
        let keep_h = roman && matches!(j, 'ㄱ' | 'ㄷ' | 'ㅂ') && !suffix;
        if !keep_h && let Some((rest, c)) = aspirate(j, before_i && suffix) {
            (a.jong, b.cho) = (rest, c);
            return;
        }
    }

    if b.cho == 'ㅇ' {
        let (rest, moved) = match j {
            'ㅇ' => return,
            // 제17항: 구개음화
            'ㄷ' if before_i => (None, 'ㅈ'),
            'ㅌ' if before_i => (None, 'ㅊ'),
            'ㄾ' if before_i => (Some('ㄹ'), 'ㅊ'),
            // 제13, 14항: 이어 읽기. 겹받침의 ㅅ은 된소리로 넘어간다.
            _ => match split_pair(j) {
                Some((x, 'ㅅ')) => (Some(x), 'ㅆ'),
                Some((x, y)) => (Some(x), y),
                None => (None, j),
            },
        };
        (a.jong, b.cho) = (rest, moved);
        return;
    }

    let mut last = match (a.letter, j) {
        ('밟', _) => 'ㅂ',
        // 제11항: 용언의 ㄺ은 ㄱ 앞에서 ㄹ로 읽는다.
        (_, 'ㄺ') if b.cho == 'ㄱ' && !matches!(a.letter, '닭' | '흙' | '칡' | '삵' | '슭') => {
            'ㄹ'
        }
        _ => representative(j),
    };
    if !roman && makes_tense(a, j, b.cho) {
        b.cho = tensed(b.cho);
    }
    // 제18~20항: 비음화와 유음화
    if b.cho == 'ㄹ' && !matches!(last, 'ㄴ' | 'ㄹ') {
        b.cho = 'ㄴ';
    }
    if matches!(b.cho, 'ㄴ' | 'ㅁ') {
        last = match last {
            'ㄱ' => 'ㅇ',
            'ㄷ' => 'ㄴ',
            'ㅂ' => 'ㅁ',
            other => other,
        };
    }
    match (last, b.cho) {
        ('ㄴ', 'ㄹ') => last = 'ㄹ',
        ('ㄹ', 'ㄴ') => b.cho = 'ㄹ',
        _ => {}
    }
    a.jong = Some(last);
}

/// 제16항: 한글 자모 이름의 받침은 모음 앞에서 ㅅ, ㄱ, ㅂ으로 바뀐다.
fn letter_name_final(first: char, second: char) -> Option<char> {
    Some(match (first, second) {
        ('디', '귿') | ('지', '읒') | ('치', '읓') | ('티', '읕') | ('히', '읗') => 'ㅅ',
        ('키', '읔') => 'ㄱ',
        ('피', '읖') => 'ㅂ',
        _ => return None,
    })
}

fn respell(word: &str, roman: bool) -> String {
    let mut word = word.to_string();
    for table in if roman { &[RESPELL][..] } else { &[RESPELL, TENSE][..] } {
        if let Some((from, to)) = table.iter().find(|(from, _)| word.starts_with(from)) {
            word = format!("{to}{}", &word[from.len()..]);
        }
    }
    word
}

fn word_sounds(word: &str, roman: bool) -> Vec<Sound> {
    let mut sounds: Vec<Sound> = respell(word, roman).chars().filter_map(sound).collect();
    let written = sounds.clone();
    for i in 0..sounds.len() {
        if i > 0
            && written.get(i + 1).is_some_and(|n| n.cho == 'ㅇ')
            && let Some(j) = letter_name_final(written[i - 1].letter, written[i].letter)
        {
            sounds[i].jong = Some(j);
        }
        let (left, right) = sounds.split_at_mut(i + 1);
        match right.first_mut() {
            Some(next) => link(&mut left[i], next, roman),
            None => left[i].jong = left[i].jong.map(representative),
        }
    }
    if !roman {
        for (s, w) in sounds.iter_mut().zip(&written) {
            // 제5항: 자음을 얹은 ㅢ는 ㅣ로, 져·쪄·쳐는 저·쩌·처로 읽는다.
            if s.jung == 'ㅢ' && w.cho != 'ㅇ' {
                s.jung = 'ㅣ';
            }
            if s.jung == 'ㅕ' && matches!(s.cho, 'ㅈ' | 'ㅉ' | 'ㅊ') {
                s.jung = 'ㅓ';
            }
        }
    }
    sounds
}

/// 음절이 이어진 구간마다 `word`를, 나머지 글자마다 `other`를 부른다.
fn each_word(text: &str, mut word: impl FnMut(&str), mut other: impl FnMut(char)) {
    let mut run = String::new();
    for (c, ..) in normalized(text) {
        if decompose(c).is_some() {
            run.push(c);
            continue;
        }
        if !run.is_empty() {
            word(&run);
            run.clear();
        }
        other(c);
    }
    if !run.is_empty() {
        word(&run);
    }
}

/// 표준 발음법에 따라 소리 나는 대로 적는다.
///
/// 띄어 쓴 말끼리는 이어 읽지 않는다. ㄴ 첨가와 합성어의 된소리되기는 내장한 낱말에만
/// 적용하므로, 표에 없는 말은 사전 발음과 다를 수 있다.
///
/// ```
/// use polyhangul::pronounce;
/// assert_eq!(pronounce("국물"), "궁물");
/// assert_eq!(pronounce("동영상"), "동영상");
/// assert_eq!(pronounce("꽃잎이 밟히다"), "꼰니피 발피다");
/// ```
pub fn pronounce(text: &str) -> String {
    let out = std::cell::RefCell::new(String::with_capacity(text.len()));
    each_word(
        text,
        |w| {
            let sounds = word_sounds(w, false);
            out.borrow_mut().extend(sounds.iter().filter_map(|s| compose(s.cho, s.jung, s.jong)));
        },
        |c| out.borrow_mut().push(c),
    );
    out.into_inner()
}

fn roman_initial(c: char) -> &'static str {
    match c {
        'ㄱ' => "g",
        'ㄲ' => "kk",
        'ㄴ' => "n",
        'ㄷ' => "d",
        'ㄸ' => "tt",
        'ㄹ' => "r",
        'ㅁ' => "m",
        'ㅂ' => "b",
        'ㅃ' => "pp",
        'ㅅ' => "s",
        'ㅆ' => "ss",
        'ㅈ' => "j",
        'ㅉ' => "jj",
        'ㅊ' => "ch",
        'ㅋ' => "k",
        'ㅌ' => "t",
        'ㅍ' => "p",
        'ㅎ' => "h",
        _ => "",
    }
}

fn roman_vowel(c: char) -> &'static str {
    const VOWELS: [&str; 21] = [
        "a", "ae", "ya", "yae", "eo", "e", "yeo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo",
        "we", "wi", "yu", "eu", "ui", "i",
    ];
    VOWELS[c as usize - 'ㅏ' as usize]
}

fn roman_final(c: char) -> &'static str {
    match c {
        'ㄱ' => "k",
        'ㄴ' => "n",
        'ㄷ' => "t",
        'ㄹ' => "l",
        'ㅁ' => "m",
        'ㅂ' => "p",
        'ㅇ' => "ng",
        _ => "",
    }
}

/// 국어의 로마자 표기법에 따라 소문자로 적는다. 붙임표와 대문자는 넣지 않고, 한글이
/// 아닌 글자는 그대로 둔다. 사람 이름처럼 관용 표기가 따로 있는 말은 다루지 않는다.
///
/// ```
/// use polyhangul::romanize;
/// assert_eq!(romanize("종로 3가"), "jongno 3ga");
/// assert_eq!(romanize("압구정"), "apgujeong");
/// ```
pub fn romanize(text: &str) -> String {
    let out = std::cell::RefCell::new(String::with_capacity(text.len()));
    each_word(
        text,
        |w| {
            let mut out = out.borrow_mut();
            let mut after_l = false;
            for s in word_sounds(w, true) {
                out.push_str(if after_l && s.cho == 'ㄹ' { "l" } else { roman_initial(s.cho) });
                out.push_str(roman_vowel(s.jung));
                out.push_str(s.jong.map_or("", roman_final));
                after_l = s.jong == Some('ㄹ');
            }
        },
        |c| out.borrow_mut().push(c),
    );
    out.into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respell_does_not_introduce_tensing() {
        let is_tense = |c: char| matches!(c, 'ㄲ' | 'ㄸ' | 'ㅃ' | 'ㅆ' | 'ㅉ');
        for &(from, to) in RESPELL {
            for (a, b) in from.chars().zip(to.chars()) {
                let (sa, sb) = (decompose(a).unwrap(), decompose(b).unwrap());
                assert!(
                    !(is_tense(sb.choseong) && !is_tense(sa.choseong)),
                    "RESPELL 항목 {from:?} → {to:?}의 초성에 된소리되기가 섞임 ({a} → {b})",
                );
            }
        }
    }
}
