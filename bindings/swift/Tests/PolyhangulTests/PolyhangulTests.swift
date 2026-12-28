import Polyhangul
import Testing

@Test func text() {
    #expect(disassemble("값이") == "ㄱㅏㅂㅅㅇㅣ")
    #expect(assemble("ㄱㅏㅂㅅㅇㅣ") == "값이")
    #expect(decompose("괜") == Syllable(choseong: "ㄱ", jungseong: "ㅙ", jongseong: "ㄴ"))
    #expect(compose("ㄱ", "ㅏ") == "가")
    #expect(decompose("ab") == nil)
    #expect(pronounce("국물") == "궁물")
    #expect(romanize("신라") == "silla")
    #expect(qwertyToHangul("dkssud") == "안녕")
}

@Test func particles() {
    #expect(josa("사과", .eulReul) == "사과를")
    #expect(josaPick("서울(Seoul)", .euroRo) == "로")
    #expect(finalSound("冊") == .unknown)
}

@Test func numbers() {
    #expect(numberToHangul(-101_000_000) == "마이너스 일억 백만")
    #expect(amountToHangul(113_560) == "일십일만삼천오백육십")
    #expect(nativeNumber(20, true) == "스무")
    #expect(nativeNumber(100) == nil)
}

@Test func searchRange() throws {
    let text = "😀 맛있는 사과"
    let match = try #require(find(text, "ㅅㄱ"))
    #expect(text[match.range(in: text)] == "사과")
    #expect(findAll(text, "없음").isEmpty)
}
