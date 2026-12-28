extension Character {
    /// 한글 음절을 초성·중성·종성으로 나눈 값. 음절이 아니면 `nil`.
    public var hangulSyllable: Syllable? {
        Hangul.decompose(self)
    }
}

extension String {
    /// 각 음절을 초성으로 바꾼 문자열. 나머지 문자는 그대로 둔다.
    public var choseong: String {
        Hangul.choseong(self)
    }

    /// 마지막 글자가 받침 있는 한글 음절인지 여부. 숫자와 영문은 읽지 않고 `false`를 반환한다.
    public var hasBatchim: Bool {
        Hangul.hasBatchim(self)
    }

    /// 이 문자열 뒤에 알맞은 조사를 붙인다.
    public func josa(_ particle: Josa) -> String {
        Hangul.josa(self, particle)
    }

    /// `"을/를"` 같은 조사 표기를 받아 이 문자열 뒤에 알맞은 조사를 붙인다.
    /// 지원하지 않는 표기이면 `nil`.
    public func josa(pair: String) -> String? {
        Hangul.josa(self, pair: pair)
    }

    /// 이 문자열 뒤에 올 조사만 고른다.
    public func josaPick(_ particle: Josa) -> String {
        Hangul.josaPick(self, particle)
    }

    /// `"을/를"` 같은 조사 표기를 받아 이 문자열 뒤에 올 조사만 고른다.
    /// 지원하지 않는 표기이면 `nil`.
    public func josaPick(pair: String) -> String? {
        Hangul.josaPick(self, pair: pair)
    }

    /// 초성이나 입력 중인 글자로 검색해 맞는 곳이 있는지 확인한다.
    public func matchesHangul(_ query: String) -> Bool {
        Hangul.matches(self, query: query)
    }

    /// 검색어와 처음 맞는 부분의 범위를 반환한다.
    public func rangeOfHangul(_ query: String) -> Range<String.Index>? {
        Hangul.find(self, query: query)
    }

    /// 검색어와 맞는 모든 부분의 범위를 반환한다.
    public func rangesOfHangul(_ query: String) -> [Range<String.Index>] {
        Hangul.findAll(self, query: query)
    }
}
