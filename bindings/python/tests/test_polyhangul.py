import polyhangul as ph


def test_text():
    assert ph.disassemble("값이") == "ㄱㅏㅂㅅㅇㅣ"
    assert ph.assemble("ㄱㅏㅂㅅㅇㅣ") == "값이"
    assert ph.decompose("괜") == ph.Syllable(choseong="ㄱ", jungseong="ㅙ", jongseong="ㄴ")
    assert ph.compose("ㄱ", "ㅏ") == "가"
    assert ph.decompose("ab") is None
    assert ph.pronounce("국물") == "궁물"
    assert ph.romanize("신라") == "silla"
    assert ph.qwerty_to_hangul("dkssud") == "안녕"


def test_particles():
    assert ph.josa("사과", ph.Josa.EUL_REUL) == "사과를"
    assert ph.josa_pick("서울(Seoul)", ph.Josa.EURO_RO) == "로"
    assert ph.final_sound("冊") == ph.FinalSound.UNKNOWN


def test_numbers():
    assert ph.number_to_hangul(-101_000_000) == "마이너스 일억 백만"
    assert ph.amount_to_hangul(113_560) == "일십일만삼천오백육십"
    assert ph.native_number(20, counter=True) == "스무"
    assert ph.native_number(100) is None


def test_search_range():
    text = "😀 맛있는 사과"
    match = ph.find(text, "ㅅㄱ")
    assert text[match.scalar_start : match.scalar_end] == "사과"
    assert ph.find_all(text, "없음") == []
