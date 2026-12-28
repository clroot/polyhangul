extension Match {
    /// `text`에서 맞은 부분의 범위. `text`는 검색할 때 넘긴 문자열이어야 한다.
    public func range(in text: String) -> Range<String.Index> {
        let units = text.utf16
        return units.index(units.startIndex, offsetBy: Int(utf16Start))
            ..< units.index(units.startIndex, offsetBy: Int(utf16End))
    }
}
