use polyhangul::*;

const PIECES: &[char] = &[
    'ㄱ', 'ㄳ', 'ㄸ', 'ㅏ', 'ㅗ', 'ㅘ', 'ㅣ', 'ㅎ', '가', '값', '괜', '힣', '귿', '이', 'a', 'Z',
    '1', '0', '.', ',', '(', ')', ' ', '\u{1100}', '\u{1161}', '\u{11a8}', '\u{0301}', 'é', '😀',
    '冊', 'İ',
];

fn random_texts(count: usize) -> impl Iterator<Item = String> {
    let mut x = 0x2026_1228_u64;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as usize
    };
    (0..count).map(move |_| (0..next() % 9).map(|_| PIECES[next() % PIECES.len()]).collect())
}

#[test]
fn every_syllable_survives_a_round_trip() {
    let all: String = ('가'..='힣').collect();
    assert_eq!(all.chars().count(), 11_172);
    assert_eq!(assemble(&disassemble(&all)), all);
    assert_eq!(qwerty_to_hangul(&hangul_to_qwerty(&all)), all);
    for c in all.chars() {
        let s = decompose(c).unwrap();
        assert_eq!(compose(s.choseong, s.jungseong, s.jongseong), Some(c));
        let nfd: String = {
            let i = c as u32 - 0xAC00;
            let mut v = vec![0x1100 + i / 588, 0x1161 + i % 588 / 28];
            if !i.is_multiple_of(28) {
                v.push(0x11A7 + i % 28);
            }
            v.into_iter().filter_map(char::from_u32).collect()
        };
        assert_eq!(normalize(&nfd), c.to_string());
    }
}

#[test]
fn any_text_is_accepted() {
    for text in random_texts(200_000) {
        for out in [
            disassemble(&text),
            assemble(&text),
            choseong(&text),
            pronounce(&text),
            romanize(&text),
        ] {
            assert!(!out.contains('\u{fffd}'));
        }
        hangul_to_qwerty(&text);
        qwerty_to_hangul(&text);
        stroke_count(&text);
        for j in Josa::ALL {
            assert!(josa(&text, j).starts_with(&text));
        }
        // 홀로 남은 첫가끝 받침은 앞에 새로 생긴 음절과 합쳐질 수 있어 뺀다.
        if !text.contains('\u{11a8}') {
            assert_eq!(disassemble(&assemble(&text)), disassemble(&text), "{text:?}");
        }
    }
}

#[test]
fn search_ranges_are_valid_and_whole_text_matches_itself() {
    let texts: Vec<String> = random_texts(4_000).filter(|t| !t.is_empty()).collect();
    for pair in texts.windows(2) {
        for r in find_all(&pair[0], &pair[1][..]) {
            assert!(pair[0].get(r).is_some());
        }
        assert_eq!(find(&pair[0], &pair[0]).map(|r| r.start), Some(0), "{:?}", pair[0]);
        assert_eq!(find(&pair[0], &pair[1]), find_all(&pair[0], &pair[1]).into_iter().next());
    }
}

#[test]
fn typing_a_word_keeps_matching_it() {
    // 검색창에 한 타씩 칠 때마다 결과가 사라지면 안 된다.
    for word in ["가방", "사과", "닭갈비", "값싼 옷", "괜찮아", "프론트엔드", "없어요", "의자"]
    {
        let keys: Vec<char> = disassemble(word).chars().collect();
        for n in 1..=keys.len() {
            let typed = assemble(&keys[..n].iter().collect::<String>());
            assert!(matches(word, &typed), "{word:?}에서 {typed:?}를 찾지 못함");
        }
    }
}

#[test]
fn search() {
    assert!(matches("검색", "ㄱㅅ"));
    assert!(matches("검색", "ㄳ"));
    assert!(matches("검색", "검ㅅ"));
    assert!(!matches("검색", "ㅅㄱ"));
    assert!(!matches("가방", "각"));
    assert!(!matches("바나나", "반다"));
    assert!(matches("iPhone 케이스", "iphone ㅋ"));
    assert!(matches("아무거나", ""));
    assert_eq!(find("아무거나", ""), None);
    assert_eq!(find_all("가나가나", "ㄱㄴ"), [0..6, 6..12]);
    let nfd = "\u{1112}\u{1161}\u{11ab}\u{1100}\u{1173}\u{11af}.txt";
    assert_eq!(find(nfd, "한글"), Some(0..18));
}

#[test]
fn particles_follow_the_sound() {
    use Josa::*;
    for (word, josa_kind, want) in [
        ("사과", EulReul, "사과를"),
        ("책", EulReul, "책을"),
        ("길", EuroRo, "길로"),
        ("집", EuroRo, "집으로"),
        ("책", GwaWa, "책과"),
        ("나무", GwaWa, "나무와"),
        ("'책'", EulReul, "'책'을"),
        ("서울(Seoul)", IGa, "서울(Seoul)이"),
        ("(주)토스", IGa, "(주)토스가"),
        ("삼성전자(주)", IGa, "삼성전자(주)가"),
        ("완료!", EunNeun, "완료!는"),
        ("3", EulReul, "3을"),
        ("10", EuroRo, "10으로"),
        ("7", EuroRo, "7로"),
        ("2", IGa, "2가"),
        ("1,000", IGa, "1,000이"),
        ("1000000000000", IGa, "1000000000000가"),
        ("3.0", IGa, "3.0이"),
        ("iPhone 7", EulReul, "iPhone 7을"),
        ("URL", EulReul, "URL을"),
        ("LG", IGa, "LG가"),
        ("Google", IGa, "Google이"),
        ("Rust", EulReul, "Rust를"),
        ("GitHub", EunNeun, "GitHub는"),
        ("Kotlin", EuroRo, "Kotlin으로"),
        ("ㄱ", EulReul, "ㄱ을"),
        ("ㄹ", EuroRo, "ㄹ로"),
        ("冊", EulReul, "冊을(를)"),
        ("", EuroRo, "(으)로"),
        ("\u{1112}\u{1161}\u{11ab}", EulReul, "\u{1112}\u{1161}\u{11ab}을"),
    ] {
        assert_eq!(josa(word, josa_kind), want);
    }
    assert_eq!(Josa::from_pair("을/를"), Some(EulReul));
    assert_eq!(Josa::from_pair("를/을"), Some(EulReul));
    assert_eq!(Josa::from_pair("을를"), None);
}

#[test]
fn large_number_particles() {
    use Josa::*;
    // 끝의 0이 11~23개인 수 전체: 천억(11), 조~천조(12~15), 경~천경(16~19), 해~천해(20~23)
    for zeros in 11..=23 {
        let num = format!("1{}", "0".repeat(zeros));
        let (eul_reul, euro_ro) =
            if matches!(zeros, 12..=15 | 20..=23) { ("를", "로") } else { ("을", "으로") };
        assert_eq!(josa_pick(&num, EulReul), eul_reul, "zeros={zeros}");
        assert_eq!(josa_pick(&num, EuroRo), euro_ro, "zeros={zeros}");
    }

    // 쉼표 포함 표기
    for (num, eul_reul, euro_ro) in [
        ("10,000,000,000,000", "를", "로"),
        ("1,000,000,000,000,000", "를", "로"),
        ("10,000,000,000,000,000", "을", "으로"),
        ("10,000,000,000,000,000,000,000", "를", "로"),
    ] {
        assert_eq!(josa_pick(num, EulReul), eul_reul, "{num}");
        assert_eq!(josa_pick(num, EuroRo), euro_ro, "{num}");
    }

    // 24개 이상 큰 수 단위 경계 (자~무량대수 지원, 72개 이상은 받침 폴백)
    for zeros in [24, 25, 26, 27, 32, 44, 52, 56, 60, 64, 68, 69, 70, 71] {
        let num = format!("1{}", "0".repeat(zeros));
        assert_eq!(josa_pick(&num, EulReul), "를", "zeros={zeros}");
    }
    for zeros in [28, 29, 30, 31, 36, 40, 48, 72] {
        let num = format!("1{}", "0".repeat(zeros));
        assert_eq!(josa_pick(&num, EulReul), "을", "zeros={zeros}");
    }

    // 소수와 전부 0인 수는 받침으로 끝난다.
    for num in ["1.000000000000", "1.0000000000000", "000000000000"] {
        assert_eq!(josa_pick(num, EulReul), "을", "{num}");
    }
}

#[test]
fn number_unit_particles() {
    use Josa::*;
    // 이슈 #1 표 6종 (을/를, 으로/로)
    for (word, eul_reul, euro_ro) in [
        ("10%", "를", "로"),
        ("5km", "를", "로"),
        ("3cm", "를", "로"),
        ("10kg", "을", "으로"),
        ("20℃", "를", "로"),
        ("100$", "를", "로"),
    ] {
        assert_eq!(josa(word, EulReul), format!("{word}{eul_reul}"));
        assert_eq!(josa(word, EuroRo), format!("{word}{euro_ro}"));
    }

    // 띄어 쓴 경우(일반 공백, 줄바꿈 없는 공백)
    for (word, eul_reul, euro_ro) in [
        ("10 kg", "을", "으로"),
        ("5 km", "를", "로"),
        ("3 cm", "를", "로"),
        ("10 %", "를", "로"),
        ("20 ℃", "를", "로"),
        ("100 $", "를", "로"),
        ("10\u{00a0}kg", "을", "으로"),
        ("500 mL", "를", "로"),
        ("1,000 ₩", "을", "으로"),
    ] {
        assert_eq!(josa_pick(word, EulReul), eul_reul, "{word:?}");
        assert_eq!(josa_pick(word, EuroRo), euro_ro, "{word:?}");
    }

    // 추가 주요 기호·단위
    for (word, eul_reul, euro_ro) in [
        ("10%p", "를", "로"),
        ("10‰", "을", "로"),
        ("1000₩", "을", "으로"),
        ("100¥", "을", "으로"),
        ("10€", "를", "로"),
        ("1000KRW", "을", "으로"),
        ("100JPY", "을", "으로"),
        ("100CNY", "을", "으로"),
        ("20°C", "를", "로"),
        ("20°", "를", "로"),
        ("68℉", "를", "로"),
        ("100m", "를", "로"),
        ("500g", "을", "으로"),
        ("5t", "을", "으로"),
        ("2L", "를", "로"),
        ("500ml", "를", "로"),
        ("84㎡", "를", "로"),
        ("84m²", "를", "로"),
        ("84m2", "를", "로"),
        ("10m3", "를", "로"),
        ("500kcal", "를", "로"),
        ("60dB", "을", "로"),
        ("16px", "을", "로"),
        ("100Ω", "을", "으로"),
        ("1013hPa", "을", "로"),
        ("10J", "을", "로"),
        ("5mi", "을", "로"),
        ("1gal", "을", "으로"),
        ("2h", "을", "으로"),
        ("100km/h", "를", "로"),
        ("100GB", "를", "로"),
        ("60Hz", "를", "로"),
    ] {
        assert_eq!(josa_pick(word, EulReul), eul_reul, "{word}");
        assert_eq!(josa_pick(word, EuroRo), euro_ro, "{word}");
    }

    // 소수·쉼표·부호·문장부호·괄호 결합
    for (word, eul_reul) in [
        ("10.5kg", "을"),
        ("1,000km", "를"),
        ("-20℃", "를"),
        ("10%!", "를"),
        ("'10%'", "를"),
        ("10%(할인)", "를"),
        ("(10%)", "를"),
        ("10kg!", "을"),
    ] {
        assert_eq!(josa_pick(word, EulReul), eul_reul, "{word}");
    }

    // 회귀 방지: 숫자 뒤가 아닌 영문·기호 및 충돌 약어는 기존 규칙 유지
    for (word, eul_reul, euro_ro) in [
        ("kg", "를", "로"),
        ("km", "을", "으로"),
        ("5G", "를", "로"),
        ("3M", "을", "으로"),
        ("4K", "를", "로"),
        ("2H", "를", "로"),
        ("2XL", "을", "로"),
        ("10am", "을", "으로"),
        ("%", "을(를)", "(으)로"),
        ("사과%", "를", "로"),
        ("50% 할인", "을", "으로"),
        ("iPhone 7", "을", "로"),
        ("iPhone 12", "를", "로"),
    ] {
        assert_eq!(josa_pick(word, EulReul), eul_reul, "{word}");
        assert_eq!(josa_pick(word, EuroRo), euro_ro, "{word}");
    }
}

#[test]
fn composing_like_an_input_method() {
    for (jamo, want) in [
        ("ㅎㅏㄴㄱㅡㄹ", "한글"),
        ("안녕하ㅅㅔ요", "안녕하세요"),
        ("ㅋㅋㅋ", "ㅋㅋㅋ"),
        ("ㅠㅠ", "ㅠㅠ"),
        ("ㄱㅏㅏ", "가ㅏ"),
        ("ㄱㅅㅏ", "ㄱ사"),
        ("ㅏㄸㅏ", "ㅏ따"),
        ("ㄱㅏㄸㅏ", "가따"),
        ("값ㅏ", "갑사"),
        ("", ""),
        ("a가ㄱ1", "a각1"),
    ] {
        assert_eq!(assemble(jamo), want);
    }
    assert_eq!(qwerty_to_hangul("hot"), "ㅙㅅ");
}

#[test]
fn numbers() {
    for (n, spoken, amount) in [
        (0, "영", "영"),
        (1, "일", "일"),
        (10, "십", "일십"),
        (1_100, "천백", "일천일백"),
        (10_000, "만", "일만"),
        (11_000, "만천", "일만일천"),
        (110_000, "십일만", "일십일만"),
        (100_000_000, "일억", "일억"),
        (100_010_000, "일억일만", "일억일만"),
        (101_000_000, "일억백만", "일억일백만"),
        (u64::MAX, "", "일천팔백사십사경육천칠백사십사조칠백삼십칠억구백오십오만일천육백일십오"),
    ] {
        assert_eq!(amount_to_hangul(n), amount);
        if let Ok(n) = i64::try_from(n) {
            assert_eq!(number_to_hangul(n, false), spoken);
        }
    }
    assert_eq!(number_to_hangul(-12_345, true), "마이너스 만 이천삼백사십오");
    assert!(number_to_hangul(i64::MIN, false).starts_with("마이너스구백이십이경"));
    assert_eq!(number_to_mixed(-10_000, false), "-1만");
    assert_eq!(number_to_mixed(1_005, false), "1,005");
    let counted: Vec<_> =
        [1, 2, 3, 4, 5, 20, 33].iter().filter_map(|n| native_number(*n, true)).collect();
    assert_eq!(counted, ["한", "두", "세", "네", "다섯", "스무", "서른세"]);
    assert_eq!((native_number(0, false), native_number(100, false)), (None, None));
}
