import PolyhangulInternal

/// 한글 처리 기능을 제공하는 네임스페이스.
///
/// 모든 함수는 첫가끝 자모로 풀린 한글(NFD)을 완성형(NFC)과 동일하게 다룬다.
public enum Hangul {
    /// 한글을 자판으로 치는 낱자까지 나눈다(`"값이"` → `"ㄱㅏㅂㅅㅇㅣ"`).
    ///
    /// 겹받침과 이중 모음도 두 자모로 풀며, 된소리(`ㄲ`)와 한글이 아닌 문자는 그대로 둔다.
    public static func disassemble(_ text: String) -> String {
        PolyhangulInternal.disassemble(text)
    }

    /// 두벌식 입력기와 같은 규칙으로 낱자를 음절로 모은다(`"ㄱㅏㅂㅅㅇㅣ"` → `"값이"`).
    ///
    /// 이미 완성된 음절 뒤에 낱자를 이어 붙여도 자연스럽게 합쳐지며, 음절이 되지 않는 낱자는 남긴다.
    public static func assemble(_ text: String) -> String {
        PolyhangulInternal.assemble(text)
    }

    /// 한글 음절 하나를 초성·중성·종성으로 나눈다.
    ///
    /// 완성형 음절과 NFD 첫가끝 자모로 이루어진 단일 `Character`를 모두 처리하며,
    /// 한글 음절이 아니면 `nil`을 반환한다.
    public static func decompose(_ syllable: Character) -> Syllable? {
        guard let raw = PolyhangulInternal.decompose(String(syllable)) else {
            return nil
        }
        return Syllable(raw)
    }

    /// 호환 자모로 완성형 한글 음절 하나를 만든다.
    ///
    /// 음절이 되지 않는 조합이면 `nil`을 반환한다.
    public static func compose(
        _ choseong: Character,
        _ jungseong: Character,
        _ jongseong: Character? = nil
    ) -> Character? {
        guard
            let result = PolyhangulInternal.compose(
                String(choseong),
                String(jungseong),
                jongseong.map(String.init)
            ),
            result.count == 1
        else {
            return nil
        }
        return result.first
    }

    /// 첫가끝 자모로 풀린 한글(NFD)을 완성형(NFC)으로 모은다.
    ///
    /// macOS 파일 이름처럼 NFD로 저장된 문자열을 정리할 때 쓴다. 한글이 아닌 문자는 그대로 둔다.
    public static func normalize(_ text: String) -> String {
        PolyhangulInternal.normalize(text)
    }

    /// 한글을 쓰는 데 드는 획수의 합을 반환한다. 한글이 아닌 문자는 0획으로 센다.
    public static func strokeCount(_ text: String) -> Int {
        Int(PolyhangulInternal.strokeCount(text))
    }

    /// 음절을 초성으로 바꾼다(`"네이버 123"` → `"ㄴㅇㅂ 123"`). 나머지 문자는 그대로 둔다.
    public static func choseong(_ text: String) -> String {
        PolyhangulInternal.choseong(text)
    }

    /// 초성이나 입력 중인 글자로 검색해 맞는 곳이 있는지 확인한다.
    ///
    /// 빈 검색어는 언제나 `true`를 반환한다.
    public static func matches(_ text: String, query: String) -> Bool {
        PolyhangulInternal.matches(text, query)
    }

    /// 검색어와 처음 맞는 부분의 범위를 반환한다.
    ///
    /// `text[range]`로 바로 잘라 쓸 수 있으며, 맞는 곳이 없거나 빈 검색어이면 `nil`이다.
    public static func find(_ text: String, query: String) -> Range<String.Index>? {
        guard let match = PolyhangulInternal.find(text, query) else {
            return nil
        }
        return range(match, in: text)
    }

    /// 검색어와 맞는 모든 부분의 범위를 앞에서부터 반환한다.
    ///
    /// 겹치는 결과도 모두 포함하며, 빈 검색어이면 빈 배열을 반환한다.
    public static func findAll(_ text: String, query: String) -> [Range<String.Index>] {
        PolyhangulInternal.findAll(text, query).map { range($0, in: text) }
    }

    /// 낱말 뒤에 알맞은 조사를 붙인다(`Hangul.josa("사과", .eulReul)` → `"사과를"`).
    public static func josa(_ word: String, _ particle: Josa) -> String {
        PolyhangulInternal.josa(word, particle.ffiValue)
    }

    /// `"을/를"` 같은 조사 표기를 받아 낱말 뒤에 알맞은 조사를 붙인다.
    ///
    /// 지원하지 않는 표기이면 `nil`을 반환한다.
    public static func josa(_ word: String, pair: String) -> String? {
        guard let particle = Josa(pair: pair) else {
            return nil
        }
        return josa(word, particle)
    }

    /// 낱말 뒤에 올 조사만 고른다(`Hangul.josaPick("서울(Seoul)", .euroRo)` → `"로"`).
    ///
    /// 끝소리를 알 수 없으면 `"을(를)"`처럼 두 꼴을 함께 반환한다.
    public static func josaPick(_ word: String, _ particle: Josa) -> String {
        PolyhangulInternal.josaPick(word, particle.ffiValue)
    }

    /// `"을/를"` 같은 조사 표기를 받아 낱말 뒤에 올 조사만 고른다.
    ///
    /// 지원하지 않는 표기이면 `nil`을 반환한다.
    public static func josaPick(_ word: String, pair: String) -> String? {
        guard let particle = Josa(pair: pair) else {
            return nil
        }
        return josaPick(word, particle)
    }

    /// 낱말을 읽었을 때 끝나는 소리를 판별한다.
    public static func finalSound(_ word: String) -> FinalSound {
        FinalSound(PolyhangulInternal.finalSound(word))
    }

    /// 마지막 글자가 받침 있는 한글 음절인지 확인한다. 숫자와 영문은 읽지 않고 `false`를 반환한다.
    public static func hasBatchim(_ word: String) -> Bool {
        PolyhangulInternal.hasBatchim(word)
    }

    /// 표준 발음법에 따라 소리 나는 대로 적는다(`"국물"` → `"궁물"`).
    ///
    /// 띄어 쓴 어절 사이에서는 연음하지 않으며, 어휘 정보가 필요한 ㄴ 첨가·합성어 된소리되기는
    /// 내장된 표에 있는 낱말에만 적용한다.
    public static func pronounce(_ text: String) -> String {
        PolyhangulInternal.pronounce(text)
    }

    /// 국어의 로마자 표기법에 따라 소문자로 적는다(`"신라"` → `"silla"`).
    public static func romanize(_ text: String) -> String {
        PolyhangulInternal.romanize(text)
    }

    /// 한영 전환을 잊고 영문 자판으로 친 글을 두벌식 한글로 바꾼다(`"dkssud"` → `"안녕"`).
    public static func qwertyToHangul(_ text: String) -> String {
        PolyhangulInternal.qwertyToHangul(text)
    }

    /// 한글을 두벌식으로 칠 때 누르는 영문 자판 글자로 바꾼다(`"안녕"` → `"dkssud"`).
    public static func hangulToQwerty(_ text: String) -> String {
        PolyhangulInternal.hangulToQwerty(text)
    }

    /// 정수를 말하듯 한글로 읽는다(`101_000_000` → `"일억 백만"`).
    ///
    /// - Parameter spacing: `true`이면 맞춤법대로 만 단위로 띄어 쓴다.
    public static func numberToHangul(_ number: Int, spacing: Bool = true) -> String {
        PolyhangulInternal.numberToHangul(Int64(number), spacing)
    }

    /// 숫자에 한글 단위를 섞어 쓴다(`123_456_789` → `"1억 2,345만 6,789"`).
    ///
    /// - Parameter spacing: `true`이면 만 단위로 띄어 쓴다.
    public static func numberToMixed(_ number: Int, spacing: Bool = true) -> String {
        PolyhangulInternal.numberToMixed(Int64(number), spacing)
    }

    /// 금액을 계약서·영수증 방식으로 읽는다(`113_560` → `"일십일만삼천오백육십"`).
    ///
    /// - Precondition: `amount`는 0 이상이어야 한다.
    public static func amountToHangul(_ amount: Int) -> String {
        precondition(amount >= 0, "금액은 0 이상이어야 합니다.")
        return PolyhangulInternal.amountToHangul(UInt64(amount))
    }

    /// 1부터 99까지의 정수를 고유어로 읽는다.
    ///
    /// - Parameter counter: `true`이면 단위 앞에 쓰는 꼴(`"한"`, `"스무"`)을 반환한다.
    /// - Returns: 1...99 범위 밖이면 `nil`.
    public static func nativeNumber(_ number: Int, counter: Bool = false) -> String? {
        guard (1...99).contains(number) else {
            return nil
        }
        return PolyhangulInternal.nativeNumber(UInt32(number), counter)
    }

    private static func range(_ match: PolyhangulInternal.Match, in text: String) -> Range<String.Index> {
        let units = text.utf16
        let start = units.index(units.startIndex, offsetBy: Int(match.utf16Start))
        let end = units.index(units.startIndex, offsetBy: Int(match.utf16End))
        return start..<end
    }
}
