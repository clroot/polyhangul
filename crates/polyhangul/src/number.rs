//! 숫자를 한글로 읽기.

const DIGITS: [&str; 10] = ["", "일", "이", "삼", "사", "오", "육", "칠", "팔", "구"];
const PLACES: [(u64, &str); 4] = [(1000, "천"), (100, "백"), (10, "십"), (1, "")];
const UNITS: [&str; 5] = ["", "만", "억", "조", "경"];

/// 네 자리씩 끊은 값을 높은 자리부터, 0인 묶음은 빼고 돌려준다.
fn groups(n: u64) -> Vec<(u64, &'static str)> {
    let mut rest = n;
    let mut out = Vec::new();
    for unit in UNITS {
        if !rest.is_multiple_of(10_000) {
            out.push((rest % 10_000, unit));
        }
        rest /= 10_000;
    }
    out.reverse();
    out
}

fn read_group(n: u64, say_one: bool) -> String {
    let mut out = String::new();
    for (place, name) in PLACES {
        let d = n / place % 10;
        if d == 0 {
            continue;
        }
        if d != 1 || say_one || place == 1 {
            out.push_str(DIGITS[d as usize]);
        }
        out.push_str(name);
    }
    out
}

/// 숫자를 말하듯 읽는다. `spacing`이면 맞춤법대로 만 단위로 띄어 쓴다.
///
/// ```
/// use polyhangul::number_to_hangul;
/// assert_eq!(number_to_hangul(101_000_000, true), "일억 백만");
/// assert_eq!(number_to_hangul(10_000, false), "만");
/// ```
pub fn number_to_hangul(n: i64, spacing: bool) -> String {
    if n == 0 {
        return "영".into();
    }
    let mut parts: Vec<String> = Vec::new();
    if n < 0 {
        parts.push("마이너스".into());
    }
    for (i, (value, unit)) in groups(n.unsigned_abs()).into_iter().enumerate() {
        // 맨 앞의 1만은 '일만'이 아니라 '만'으로 읽는다. 1억부터는 '일억'이다.
        let bare = i == 0 && value == 1 && unit == "만";
        let read = if bare { String::new() } else { read_group(value, false) };
        parts.push(read + unit);
    }
    parts.join(if spacing { " " } else { "" })
}

/// 금액을 계약서와 영수증에 쓰는 방식으로 읽는다. 고치기 어렵도록 모든 자리의 '일'을 쓴다.
///
/// ```
/// use polyhangul::amount_to_hangul;
/// assert_eq!(amount_to_hangul(101_000_000), "일억일백만");
/// assert_eq!(amount_to_hangul(113_560), "일십일만삼천오백육십");
/// ```
pub fn amount_to_hangul(n: u64) -> String {
    if n == 0 {
        return "영".into();
    }
    groups(n).into_iter().map(|(value, unit)| read_group(value, true) + unit).collect()
}

/// 숫자에 한글 단위를 섞어 쓴다.
///
/// ```
/// assert_eq!(polyhangul::number_to_mixed(123_456_789, true), "1억 2,345만 6,789");
/// ```
pub fn number_to_mixed(n: i64, spacing: bool) -> String {
    if n == 0 {
        return "0".into();
    }
    let parts: Vec<String> = groups(n.unsigned_abs())
        .into_iter()
        .map(|(value, unit)| match value {
            1000.. => format!("{},{:03}{unit}", value / 1000, value % 1000),
            _ => format!("{value}{unit}"),
        })
        .collect();
    let sign = if n < 0 { "-" } else { "" };
    sign.to_string() + &parts.join(if spacing { " " } else { "" })
}

/// 1부터 99까지를 고유어로 읽는다. `counter`이면 단위 앞에 쓰는 꼴(`한 개`, `스무 살`)이다.
/// 범위 밖이면 `None`.
///
/// ```
/// use polyhangul::native_number;
/// assert_eq!(native_number(21, false).as_deref(), Some("스물하나"));
/// assert_eq!(native_number(21, true).as_deref(), Some("스물한"));
/// ```
pub fn native_number(n: u32, counter: bool) -> Option<String> {
    const TENS: [&str; 10] =
        ["", "열", "스물", "서른", "마흔", "쉰", "예순", "일흔", "여든", "아흔"];
    const ONES: [&str; 10] = ["", "하나", "둘", "셋", "넷", "다섯", "여섯", "일곱", "여덟", "아홉"];
    if !(1..=99).contains(&n) {
        return None;
    }
    if counter && n == 20 {
        return Some("스무".into());
    }
    let one = match (counter, n % 10) {
        (true, 1) => "한",
        (true, 2) => "두",
        (true, 3) => "세",
        (true, 4) => "네",
        (_, d) => ONES[d as usize],
    };
    Some(format!("{}{one}", TENS[(n / 10) as usize]))
}
