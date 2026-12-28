import PolyhangulInternal

/// 한글 완성형 음절 하나를 이루는 자모.
///
/// 각 프로퍼티는 호환 자모(`ㄱ`, `ㅏ`, `ㅄ` 등)이며, 겹받침과 이중 모음도 한 글자 그대로 담는다.
public struct Syllable: Equatable, Hashable, Sendable {
    /// 초성 자모.
    public let choseong: Character
    /// 중성 모음 자모.
    public let jungseong: Character
    /// 종성 받침 자모. 받침이 없으면 `nil`.
    public let jongseong: Character?

    /// 자모로 ``Syllable`` 값을 생성한다.
    public init(choseong: Character, jungseong: Character, jongseong: Character? = nil) {
        self.choseong = choseong
        self.jungseong = jungseong
        self.jongseong = jongseong
    }

    /// 이 자모들을 완성형 음절 하나로 조합한다. 유효하지 않은 조합이면 `nil`.
    public var composed: Character? {
        Hangul.compose(choseong, jungseong, jongseong)
    }

    internal init?(_ raw: PolyhangulInternal.Syllable) {
        guard let cho = raw.choseong.first, raw.choseong.count == 1,
            let jung = raw.jungseong.first, raw.jungseong.count == 1
        else {
            return nil
        }
        let jong: Character?
        if let rawJong = raw.jongseong {
            guard let ch = rawJong.first, rawJong.count == 1 else {
                return nil
            }
            jong = ch
        } else {
            jong = nil
        }
        self.choseong = cho
        self.jungseong = jung
        self.jongseong = jong
    }
}

/// 앞말의 끝소리에 따라 꼴이 바뀌는 한국어 조사.
public enum Josa: Equatable, Hashable, CaseIterable, Sendable {
    /// 이/가
    case iGa
    /// 을/를
    case eulReul
    /// 은/는
    case eunNeun
    /// 과/와
    case gwaWa
    /// 으로/로
    case euroRo
    /// 으로서/로서
    case euroseoRoseo
    /// 으로써/로써
    case eurosseoRosseo
    /// 으로부터/로부터
    case eurobuteoRobuteo
    /// 이나/나
    case iNaNa
    /// 이란/란
    case iranRan
    /// 이랑/랑
    case irangRang
    /// 이라/라
    case iraRa
    /// 이며/며
    case imyeoMyeo
    /// 이야/야
    case iyaYa
    /// 아/야
    case aYa
    /// 이에요/예요
    case ieyoYeyo

    /// `"을/를"` 같은 표기로 ``Josa``를 찾는다. 두 꼴의 순서는 상관없으며(`"를/을"` 가능),
    /// 지원하지 않는 표기이면 `nil`을 반환한다.
    public init?(pair: String) {
        guard let raw = PolyhangulInternal.josaFromPair(pair) else {
            return nil
        }
        self.init(raw)
    }

    internal init(_ raw: PolyhangulInternal.Josa) {
        switch raw {
        case .iGa: self = .iGa
        case .eulReul: self = .eulReul
        case .eunNeun: self = .eunNeun
        case .gwaWa: self = .gwaWa
        case .euroRo: self = .euroRo
        case .euroseoRoseo: self = .euroseoRoseo
        case .eurosseoRosseo: self = .eurosseoRosseo
        case .eurobuteoRobuteo: self = .eurobuteoRobuteo
        case .iNaNa: self = .iNaNa
        case .iranRan: self = .iranRan
        case .irangRang: self = .irangRang
        case .iraRa: self = .iraRa
        case .imyeoMyeo: self = .imyeoMyeo
        case .iyaYa: self = .iyaYa
        case .aYa: self = .aYa
        case .ieyoYeyo: self = .ieyoYeyo
        }
    }

    internal var ffiValue: PolyhangulInternal.Josa {
        switch self {
        case .iGa: return .iGa
        case .eulReul: return .eulReul
        case .eunNeun: return .eunNeun
        case .gwaWa: return .gwaWa
        case .euroRo: return .euroRo
        case .euroseoRoseo: return .euroseoRoseo
        case .eurosseoRosseo: return .eurosseoRosseo
        case .eurobuteoRobuteo: return .eurobuteoRobuteo
        case .iNaNa: return .iNaNa
        case .iranRan: return .iranRan
        case .irangRang: return .irangRang
        case .iraRa: return .iraRa
        case .imyeoMyeo: return .imyeoMyeo
        case .iyaYa: return .iyaYa
        case .aYa: return .aYa
        case .ieyoYeyo: return .ieyoYeyo
        }
    }
}

/// 낱말을 읽었을 때 끝나는 소리.
public enum FinalSound: Equatable, Hashable, CaseIterable, Sendable {
    /// 모음으로 끝난다.
    case vowel
    /// ㄹ 받침으로 끝난다.
    case rieul
    /// ㄹ이 아닌 받침으로 끝난다.
    case consonant
    /// 읽는 소리를 알 수 없다(한자, 빈 문자열 등).
    case unknown

    internal init(_ raw: PolyhangulInternal.FinalSound) {
        switch raw {
        case .vowel: self = .vowel
        case .rieul: self = .rieul
        case .consonant: self = .consonant
        case .unknown: self = .unknown
        }
    }
}
