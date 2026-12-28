import Polyhangul
import Testing

@Test func jamoAndSyllables() throws {
    #expect(Hangul.disassemble("값이") == "ㄱㅏㅂㅅㅇㅣ")
    #expect(Hangul.assemble("ㄱㅏㅂㅅㅇㅣ") == "값이")

    let syllable = try #require(Hangul.decompose("괜"))
    #expect(syllable == Syllable(choseong: "ㄱ", jungseong: "ㅙ", jongseong: "ㄴ"))
    #expect(syllable.composed == "괜")
    #expect(Hangul.compose("ㄱ", "ㅏ") == "가")
    #expect(Hangul.decompose("a") == nil)

    let nfdSyllable: Character = "\u{1112}\u{1161}\u{11AB}"
    #expect(nfdSyllable.hangulSyllable == Syllable(choseong: "ㅎ", jungseong: "ㅏ", jongseong: "ㄴ"))
    #expect(Hangul.normalize("\u{1112}\u{1161}\u{11AB}글.txt") == "한글.txt")
    #expect(Hangul.strokeCount("한글") == 11)
}

@Test func search() throws {
    let text = "😀 맛있는 사과"
    #expect(Hangul.choseong("네이버 123") == "ㄴㅇㅂ 123")
    #expect("네이버".choseong == "ㄴㅇㅂ")
    #expect(Hangul.matches(text, query: "ㅅㄱ"))
    #expect(text.matchesHangul("사고"))
    #expect(Hangul.matches(text, query: ""))

    let range = try #require(Hangul.find(text, query: "ㅅㄱ"))
    #expect(text[range] == "사과")
    let extRange = try #require(text.rangeOfHangul("ㅅㄱ"))
    #expect(text[extRange] == "사과")
    #expect(Hangul.findAll("가나가나", query: "ㄱㄴ").map { "가나가나"[$0] } == ["가나", "가나"])
    #expect(text.rangesOfHangul("없음").isEmpty)
}

@Test func particles() {
    #expect(Josa.allCases.count == 16)
    #expect(FinalSound.allCases.count == 4)
    #expect(Josa(pair: "와/과") == .gwaWa)
    #expect(Josa(pair: "을를") == nil)

    #expect(Hangul.josa("사과", .eulReul) == "사과를")
    #expect(Hangul.josa("사과", pair: "을/를") == "사과를")
    #expect(Hangul.josa("사과", pair: "를/을") == "사과를")
    #expect(Hangul.josa("사과", pair: "을를") == nil)
    #expect(Hangul.josaPick("서울(Seoul)", .euroRo) == "로")
    #expect(Hangul.josaPick("서울(Seoul)", pair: "으로/로") == "로")
    #expect(Hangul.josaPick("서울(Seoul)", pair: "잘못") == nil)
    #expect(Hangul.finalSound("冊") == .unknown)
    #expect(Hangul.hasBatchim("한글"))
    #expect(!Hangul.hasBatchim("나무"))

    #expect("사과".josa(.eulReul) == "사과를")
    #expect("사과".josa(pair: "을/를") == "사과를")
    #expect("서울(Seoul)".josaPick(.euroRo) == "로")
    #expect("서울(Seoul)".josaPick(pair: "으로/로") == "로")
    #expect("한글".hasBatchim)
}

@Test func pronunciationAndKeyboard() {
    #expect(Hangul.pronounce("국물") == "궁물")
    #expect(Hangul.romanize("신라") == "silla")
    #expect(Hangul.qwertyToHangul("dkssud") == "안녕")
    #expect(Hangul.hangulToQwerty("안녕") == "dkssud")
}

@Test func numbers() {
    let positive: Int = 101_000_000
    let negative: Int = -101_000_000
    let amount: Int = 113_560
    #expect(Hangul.numberToHangul(positive) == "일억 백만")
    #expect(Hangul.numberToHangul(negative) == "마이너스 일억 백만")
    #expect(Hangul.numberToHangul(10_000, spacing: false) == "만")
    #expect(Hangul.numberToMixed(123_456_789) == "1억 2,345만 6,789")
    #expect(Hangul.amountToHangul(amount) == "일십일만삼천오백육십")
    #expect(Hangul.nativeNumber(20, counter: true) == "스무")
    #expect(Hangul.nativeNumber(21) == "스물하나")
    #expect(Hangul.nativeNumber(-1) == nil)
    #expect(Hangul.nativeNumber(0) == nil)
    #expect(Hangul.nativeNumber(100) == nil)
}
