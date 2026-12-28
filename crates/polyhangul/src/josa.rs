//! 앞말의 끝소리에 맞는 조사 고르기.

use crate::jamo::*;

/// 받침에 따라 꼴이 바뀌는 조사.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Josa {
    /// 이/가
    IGa,
    /// 을/를
    EulReul,
    /// 은/는
    EunNeun,
    /// 과/와
    GwaWa,
    /// 으로/로
    EuroRo,
    /// 으로서/로서
    EuroseoRoseo,
    /// 으로써/로써
    EurosseoRosseo,
    /// 으로부터/로부터
    EurobuteoRobuteo,
    /// 이나/나
    INaNa,
    /// 이란/란
    IranRan,
    /// 이랑/랑
    IrangRang,
    /// 이라/라
    IraRa,
    /// 이며/며
    ImyeoMyeo,
    /// 이야/야
    IyaYa,
    /// 아/야
    AYa,
    /// 이에요/예요
    IeyoYeyo,
}

impl Josa {
    /// 지원하는 모든 조사.
    pub const ALL: [Josa; 16] = [
        Josa::IGa,
        Josa::EulReul,
        Josa::EunNeun,
        Josa::GwaWa,
        Josa::EuroRo,
        Josa::EuroseoRoseo,
        Josa::EurosseoRosseo,
        Josa::EurobuteoRobuteo,
        Josa::INaNa,
        Josa::IranRan,
        Josa::IrangRang,
        Josa::IraRa,
        Josa::ImyeoMyeo,
        Josa::IyaYa,
        Josa::AYa,
        Josa::IeyoYeyo,
    ];

    /// 받침 뒤 꼴, 모음 뒤 꼴, 끝소리를 모를 때 쓰는 꼴.
    fn forms(self) -> [&'static str; 3] {
        match self {
            Josa::IGa => ["이", "가", "이(가)"],
            Josa::EulReul => ["을", "를", "을(를)"],
            Josa::EunNeun => ["은", "는", "은(는)"],
            Josa::GwaWa => ["과", "와", "과(와)"],
            Josa::EuroRo => ["으로", "로", "(으)로"],
            Josa::EuroseoRoseo => ["으로서", "로서", "(으)로서"],
            Josa::EurosseoRosseo => ["으로써", "로써", "(으)로써"],
            Josa::EurobuteoRobuteo => ["으로부터", "로부터", "(으)로부터"],
            Josa::INaNa => ["이나", "나", "(이)나"],
            Josa::IranRan => ["이란", "란", "(이)란"],
            Josa::IrangRang => ["이랑", "랑", "(이)랑"],
            Josa::IraRa => ["이라", "라", "(이)라"],
            Josa::ImyeoMyeo => ["이며", "며", "(이)며"],
            Josa::IyaYa => ["이야", "야", "(이)야"],
            Josa::AYa => ["아", "야", "아(야)"],
            Josa::IeyoYeyo => ["이에요", "예요", "이에요(예요)"],
        }
    }

    /// `"을/를"` 같은 표기로 조사를 찾는다. 두 꼴의 순서는 상관없다.
    ///
    /// ```
    /// use polyhangul::Josa;
    /// assert_eq!(Josa::from_pair("와/과"), Some(Josa::GwaWa));
    /// ```
    pub fn from_pair(pair: &str) -> Option<Josa> {
        let (a, b) = pair.split_once('/')?;
        Josa::ALL.into_iter().find(|j| {
            let [c, v, _] = j.forms();
            (a, b) == (c, v) || (a, b) == (v, c)
        })
    }
}

/// 낱말을 읽었을 때 끝나는 소리.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FinalSound {
    /// 모음으로 끝난다.
    Vowel,
    /// ㄹ 받침으로 끝난다.
    Rieul,
    /// ㄹ이 아닌 받침으로 끝난다.
    Consonant,
    /// 읽는 소리를 알 수 없다(한자, 빈 문자열 등).
    Unknown,
}

use FinalSound::*;

/// 끝에 붙은 괄호 묶음을 떼어 낸다. 괄호 앞에 읽을 말이 없으면 그대로 둔다.
fn strip_parenthetical(chars: &[char]) -> &[char] {
    let Some(last) = chars.iter().rposition(|c| !c.is_whitespace()) else { return chars };
    let open = match chars[last] {
        ')' => '(',
        ']' => '[',
        '）' => '（',
        _ => return chars,
    };
    let mut depth = 0;
    for i in (0..=last).rev() {
        if chars[i] == chars[last] {
            depth += 1;
        } else if chars[i] == open {
            depth -= 1;
            if depth == 0 {
                let head = &chars[..i];
                let readable = head.iter().any(|c| c.is_alphanumeric());
                return if readable { strip_parenthetical(head) } else { chars };
            }
        }
    }
    chars
}

fn digits_sound(chars: &[char]) -> FinalSound {
    let start = chars.iter().rposition(|c| !c.is_ascii_digit() && *c != ',').map_or(0, |i| i + 1);
    let run: Vec<char> = chars[start..].iter().copied().filter(|c| *c != ',').collect();
    let decimal = start >= 2 && chars[start - 1] == '.' && chars[start - 2].is_ascii_digit();
    match run[run.len() - 1] {
        '1' | '7' | '8' => Rieul,
        '3' | '6' => Consonant,
        '0' => {
            let zeros = run.iter().rev().take_while(|c| **c == '0').count();
            // 만(1) 억(2) 조(3) 경(4) 해(5) 자(6) 양(7) 구(8) 간(9) 정(10) 재(11) 극(12)
            // 항하사(13) 아승기(14) 나유타(15) 불가사의(16) 무량대수(17)
            // 모음으로 끝나는 단위: 조(3), 해(5), 자(6), 구(8), 재(11), 항하사(13)~무량대수(17)
            let vowel_unit =
                !decimal && zeros < run.len() && matches!(zeros / 4, 3 | 5 | 6 | 8 | 11 | 13..=17);
            if vowel_unit { Vowel } else { Consonant }
        }
        _ => Vowel,
    }
}

/// 대문자로만 쓴 말은 글자 이름으로 읽고, 나머지는 철자로 외래어 발음을 짐작한다.
fn latin_sound(chars: &[char]) -> FinalSound {
    let start = chars.iter().rposition(|c| !c.is_ascii_alphabetic()).map_or(0, |i| i + 1);
    let word: String = chars[start..].iter().collect();
    if word.chars().all(|c| c.is_ascii_uppercase()) {
        return match word.chars().next_back() {
            Some('L' | 'R') => Rieul,
            Some('M' | 'N') => Consonant,
            _ => Vowel,
        };
    }
    let word = word.to_ascii_lowercase();
    let ends = |list: &[&str]| list.iter().any(|e| word.ends_with(e));
    if ends(&["l", "le"]) {
        Rieul
    } else if ends(&["m", "n", "ng", "me", "ne", "ck", "ic", "ac", "ook", "ap", "op", "up", "pp"]) {
        Consonant
    } else {
        Vowel
    }
}

/// 숫자 뒤에 오는 기호·단위와 읽는 소리의 끝소리.
///
/// `5G`, `3M`, `4K` 같은 약어와 충돌하지 않도록 대소문자를 구분해 적는다.
const NUMBER_UNITS: &[(&str, FinalSound)] = &[
    // 비율
    ("%", Vowel),
    ("％", Vowel),
    ("%p", Vowel),
    ("％p", Vowel),
    ("‰", Rieul),
    ("ppm", Consonant),
    ("ppb", Vowel),
    // 통화
    ("$", Vowel),
    ("＄", Vowel),
    ("₩", Consonant),
    ("￦", Consonant),
    ("€", Vowel),
    ("£", Vowel),
    ("¥", Consonant),
    ("￥", Consonant),
    ("¢", Vowel),
    ("KRW", Consonant),
    ("krw", Consonant),
    ("USD", Vowel),
    ("usd", Vowel),
    ("EUR", Vowel),
    ("eur", Vowel),
    ("JPY", Consonant),
    ("jpy", Consonant),
    ("CNY", Consonant),
    ("cny", Consonant),
    ("GBP", Vowel),
    ("gbp", Vowel),
    // 온도·각도
    ("℃", Vowel),
    ("°C", Vowel),
    ("℉", Vowel),
    ("°F", Vowel),
    ("°", Vowel),
    // 길이
    ("km", Vowel),
    ("KM", Vowel),
    ("Km", Vowel),
    ("cm", Vowel),
    ("CM", Vowel),
    ("Cm", Vowel),
    ("mm", Vowel),
    ("MM", Vowel),
    ("Mm", Vowel),
    ("μm", Vowel),
    ("µm", Vowel),
    ("um", Vowel),
    ("nm", Vowel),
    ("m", Vowel),
    ("㎞", Vowel),
    ("㎝", Vowel),
    ("㎜", Vowel),
    ("㎛", Vowel),
    ("㎚", Vowel),
    ("in", Vowel),
    ("inch", Vowel),
    ("ft", Vowel),
    ("yd", Vowel),
    ("mi", Rieul),
    // 넓이·부피
    ("㎡", Vowel),
    ("㎠", Vowel),
    ("㎢", Vowel),
    ("㎟", Vowel),
    ("m²", Vowel),
    ("cm²", Vowel),
    ("km²", Vowel),
    ("mm²", Vowel),
    ("m2", Vowel),
    ("cm2", Vowel),
    ("km2", Vowel),
    ("mm2", Vowel),
    ("㎥", Vowel),
    ("㎤", Vowel),
    ("㎦", Vowel),
    ("㎣", Vowel),
    ("m³", Vowel),
    ("cm³", Vowel),
    ("km³", Vowel),
    ("mm³", Vowel),
    ("m3", Vowel),
    ("cm3", Vowel),
    ("km3", Vowel),
    ("mm3", Vowel),
    ("ha", Vowel),
    ("㏊", Vowel),
    ("L", Vowel),
    ("l", Vowel),
    ("mL", Vowel),
    ("ml", Vowel),
    ("ML", Vowel),
    ("㎖", Vowel),
    ("dL", Vowel),
    ("dl", Vowel),
    ("㎗", Vowel),
    ("kL", Vowel),
    ("kl", Vowel),
    ("㎘", Vowel),
    ("μL", Vowel),
    ("µL", Vowel),
    ("uL", Vowel),
    ("μl", Vowel),
    ("µl", Vowel),
    ("ul", Vowel),
    ("cc", Vowel),
    ("CC", Vowel),
    ("oz", Vowel),
    ("gal", Consonant),
    // 질량
    ("kg", Consonant),
    ("KG", Consonant),
    ("Kg", Consonant),
    ("㎏", Consonant),
    ("mg", Consonant),
    ("MG", Consonant),
    ("㎎", Consonant),
    ("μg", Consonant),
    ("µg", Consonant),
    ("ug", Consonant),
    ("㎍", Consonant),
    ("ng", Consonant),
    ("g", Consonant),
    ("t", Consonant),
    ("ton", Consonant),
    ("lb", Vowel),
    ("lbs", Vowel),
    // 시간·속도
    ("h", Consonant),
    ("hr", Consonant),
    ("hrs", Consonant),
    ("min", Consonant),
    ("s", Vowel),
    ("sec", Vowel),
    ("ms", Vowel),
    ("μs", Vowel),
    ("µs", Vowel),
    ("us", Vowel),
    ("ns", Vowel),
    ("km/h", Vowel),
    ("KM/H", Vowel),
    ("m/s", Vowel),
    ("rpm", Consonant),
    ("RPM", Consonant),
    ("bpm", Consonant),
    ("BPM", Consonant),
    // 에너지·전기·압력·음향·화면·정보
    ("kcal", Vowel),
    ("KCAL", Vowel),
    ("Kcal", Vowel),
    ("㎉", Vowel),
    ("cal", Vowel),
    ("CAL", Vowel),
    ("㎈", Vowel),
    ("J", Rieul),
    ("kJ", Rieul),
    ("MJ", Rieul),
    ("W", Vowel),
    ("mW", Vowel),
    ("kW", Vowel),
    ("MW", Vowel),
    ("GW", Vowel),
    ("Wh", Vowel),
    ("kWh", Vowel),
    ("MWh", Vowel),
    ("V", Vowel),
    ("mV", Vowel),
    ("kV", Vowel),
    ("A", Vowel),
    ("mA", Vowel),
    ("Ah", Vowel),
    ("mAh", Vowel),
    ("Ω", Consonant),
    ("Ω", Consonant),
    ("kΩ", Consonant),
    ("kΩ", Consonant),
    ("MΩ", Consonant),
    ("MΩ", Consonant),
    ("Hz", Vowel),
    ("kHz", Vowel),
    ("MHz", Vowel),
    ("GHz", Vowel),
    ("hz", Vowel),
    ("khz", Vowel),
    ("mhz", Vowel),
    ("ghz", Vowel),
    ("㎐", Vowel),
    ("㎑", Vowel),
    ("㎒", Vowel),
    ("㎓", Vowel),
    ("Pa", Rieul),
    ("hPa", Rieul),
    ("kPa", Rieul),
    ("MPa", Rieul),
    ("bar", Vowel),
    ("mbar", Vowel),
    ("atm", Consonant),
    ("mol", Rieul),
    ("mmol", Rieul),
    ("dB", Rieul),
    ("db", Rieul),
    ("㏈", Rieul),
    ("px", Rieul),
    ("PX", Rieul),
    ("pt", Vowel),
    ("PT", Vowel),
    ("B", Vowel),
    ("KB", Vowel),
    ("kB", Vowel),
    ("kb", Vowel),
    ("MB", Vowel),
    ("mb", Vowel),
    ("GB", Vowel),
    ("gb", Vowel),
    ("TB", Vowel),
    ("tb", Vowel),
    ("PB", Vowel),
    ("pb", Vowel),
    ("KiB", Vowel),
    ("MiB", Vowel),
    ("GiB", Vowel),
    ("TiB", Vowel),
    ("bps", Vowel),
    ("kbps", Vowel),
    ("Mbps", Vowel),
    ("Gbps", Vowel),
];

fn is_unit_symbol(c: char) -> bool {
    matches!(
        c,
        '%' | '％'
            | '‰'
            | '$'
            | '＄'
            | '₩'
            | '￦'
            | '€'
            | '£'
            | '¥'
            | '￥'
            | '¢'
            | '℃'
            | '℉'
            | '°'
            | '㎞'
            | '㎝'
            | '㎜'
            | '㎛'
            | '㎚'
            | '㎡'
            | '㎠'
            | '㎢'
            | '㎟'
            | '㎥'
            | '㎤'
            | '㎦'
            | '㎣'
            | '㏊'
            | '㎖'
            | '㎗'
            | '㎘'
            | '㎏'
            | '㎎'
            | '㎍'
            | '㎉'
            | '㎈'
            | '㎐'
            | '㎑'
            | '㎒'
            | '㎓'
            | '㏈'
    )
}

fn strip_suffix_str<'a>(chars: &'a [char], suffix: &str) -> Option<&'a [char]> {
    let mut rest = chars;
    for sc in suffix.chars().rev() {
        let (&last, head) = rest.split_last()?;
        if last != sc {
            return None;
        }
        rest = head;
    }
    Some(rest)
}

fn number_unit_sound(chars: &[char]) -> Option<FinalSound> {
    let last = *chars.last()?;
    if ('가'..='힣').contains(&last)
        || is_consonant(last)
        || is_vowel(last)
        || (last.is_ascii_digit() && !matches!(last, '2' | '3'))
    {
        return None;
    }
    if !chars[..chars.len() - 1].iter().any(|c| c.is_ascii_digit()) {
        return None;
    }
    for &(unit, sound) in NUMBER_UNITS {
        if let Some(prefix) = strip_suffix_str(chars, unit)
            && prefix.iter().rev().find(|c| !c.is_whitespace()).is_some_and(|c| c.is_ascii_digit())
        {
            return Some(sound);
        }
    }
    None
}

/// 낱말을 읽었을 때 끝나는 소리를 찾는다.
///
/// 문장 부호, 따옴표, 이모지는 건너뛰고 끝에 붙은 괄호 묶음은 떼고 본다. 숫자는 한자어로
/// 읽으며, 숫자 뒤(공백으로 띄어 쓴 경우 포함)의 기호·단위는 읽는 소리 표를 먼저 따른다.
/// 그 밖의 영문 소문자가 섞인 말은 철자로 짐작하므로 틀릴 수 있다.
///
/// ```
/// use polyhangul::{FinalSound, final_sound};
/// assert_eq!(final_sound("서울(Seoul)"), FinalSound::Rieul);
/// assert_eq!(final_sound("10"), FinalSound::Consonant);
/// assert_eq!(final_sound("10%"), FinalSound::Vowel);
/// ```
pub fn final_sound(word: &str) -> FinalSound {
    let chars: Vec<char> = normalized(word).into_iter().map(|(c, ..)| c).collect();
    let chars = strip_parenthetical(&chars);
    if let Some(last) = chars.iter().rposition(|&c| c.is_alphanumeric() || is_unit_symbol(c))
        && let Some(sound) = number_unit_sound(&chars[..=last])
    {
        return sound;
    }
    let Some(last) = chars.iter().rposition(|c| c.is_alphanumeric()) else { return Unknown };
    let (chars, c) = (&chars[..=last], chars[last]);
    if let Some(s) = decompose(c) {
        match s.jongseong {
            None => Vowel,
            Some('ㄹ') => Rieul,
            Some(_) => Consonant,
        }
    } else if c == 'ㄹ' {
        Rieul // 리을
    } else if is_consonant(c) {
        Consonant // 기역, 니은, ...
    } else if is_vowel(c) {
        Vowel
    } else if c.is_ascii_digit() {
        digits_sound(chars)
    } else if c.is_ascii_alphabetic() {
        latin_sound(chars)
    } else {
        Unknown
    }
}

/// 마지막 글자가 받침 있는 음절인지. 숫자와 영문은 읽지 않고 `false`로 본다.
///
/// ```
/// assert!(polyhangul::has_batchim("한글"));
/// assert!(!polyhangul::has_batchim("나무"));
/// ```
pub fn has_batchim(word: &str) -> bool {
    normalized(word).last().and_then(|l| decompose(l.0)).is_some_and(|s| s.jongseong.is_some())
}

/// 낱말 뒤에 올 조사만 고른다. 끝소리를 알 수 없으면 `을(를)`처럼 두 꼴을 함께 쓴다.
///
/// ```
/// use polyhangul::{Josa, josa_pick};
/// assert_eq!(josa_pick("길", Josa::EuroRo), "로");
/// assert_eq!(josa_pick("冊", Josa::EulReul), "을(를)");
/// ```
pub fn josa_pick(word: &str, josa: Josa) -> &'static str {
    let [consonant, vowel, unknown] = josa.forms();
    match final_sound(word) {
        Vowel => vowel,
        Rieul if consonant.starts_with("으로") => vowel,
        Rieul | Consonant => consonant,
        Unknown => unknown,
    }
}

/// 낱말에 알맞은 조사를 붙인다.
///
/// ```
/// use polyhangul::{Josa, josa};
/// assert_eq!(josa("사과", Josa::EulReul), "사과를");
/// assert_eq!(josa("3", Josa::IGa), "3이");
/// ```
pub fn josa(word: &str, josa: Josa) -> String {
    format!("{word}{}", josa_pick(word, josa))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_units_match_symbol_and_fast_path_invariants() {
        for &(unit, expected) in NUMBER_UNITS {
            let last = unit.chars().next_back().unwrap();
            assert!(
                last.is_alphanumeric() || is_unit_symbol(last),
                "NUMBER_UNITS 항목 {unit:?}의 끝 문자 {last:?}가 is_unit_symbol에서 누락됨",
            );
            let sample = format!("10{unit}");
            let chars: Vec<char> = sample.chars().collect();
            assert_eq!(number_unit_sound(&chars), Some(expected), "{sample:?}");
            assert_eq!(final_sound(&sample), expected, "{sample:?}");
        }
    }
}
