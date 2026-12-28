from dataclasses import FrozenInstanceError

import pytest

import polyhangul as ph


def test_public_surface():
    assert len(ph.__all__) == 26
    assert "InternalError" not in ph.__all__
    assert "_ffi" not in ph.__all__
    assert len(ph.Josa) == 16
    assert len(ph.FinalSound) == 4


def test_jamo_and_syllables():
    assert ph.disassemble("값이") == "ㄱㅏㅂㅅㅇㅣ"
    assert ph.assemble("ㄱㅏㅂㅅㅇㅣ") == "값이"

    syllable = ph.decompose("괜")
    assert syllable == ph.Syllable(choseong="ㄱ", jungseong="ㅙ", jongseong="ㄴ")
    assert syllable.compose() == "괜"
    assert hash(syllable) == hash(ph.Syllable("ㄱ", "ㅙ", "ㄴ"))
    with pytest.raises(FrozenInstanceError):
        syllable.choseong = "ㄴ"  # type: ignore[misc]

    assert ph.decompose("\u1112\u1161\u11ab") == ph.Syllable("ㅎ", "ㅏ", "ㄴ")
    assert ph.compose("ㄱ", "ㅏ") == "가"
    assert ph.compose("ㄱ", "ㅘ", "ㄱ") == "곽"
    assert ph.decompose("ab") is None
    assert ph.normalize("\u1112\u1161\u11ab글.txt") == "한글.txt"
    assert ph.stroke_count("한글") == 11


def test_search():
    text = "😀 맛있는 사과"
    assert ph.choseong("네이버 123") == "ㄴㅇㅂ 123"
    assert ph.matches(text, "ㅅㄱ")
    assert ph.matches(text, "사고")
    assert ph.matches(text, "")

    match = ph.find(text, "ㅅㄱ")
    assert match is not None
    assert text[match.slice] == "사과"
    assert text[match.start : match.end] == "사과"
    assert match.span == (match.start, match.end)
    assert hash(match) == hash(ph.Match(start=match.start, end=match.end))
    with pytest.raises(FrozenInstanceError):
        match.start = 0  # type: ignore[misc]

    assert [m.span for m in ph.find_all("가나가나", "ㄱㄴ")] == [(0, 2), (2, 4)]
    assert ph.find_all(text, "없음") == []
    assert ph.find(text, "") is None


def test_particles():
    assert ph.Josa.EUL_REUL.value == "을/를"
    assert ph.Josa.from_pair("와/과") is ph.Josa.GWA_WA
    assert ph.Josa.from_pair("를/을") is ph.Josa.EUL_REUL
    assert ph.Josa.from_pair("을를") is None

    assert ph.josa("사과", ph.Josa.EUL_REUL) == "사과를"
    assert ph.josa("사과", "을/를") == "사과를"
    assert ph.josa("사과", "를/을") == "사과를"
    assert ph.josa_pick("서울(Seoul)", ph.Josa.EURO_RO) == "로"
    assert ph.josa_pick("서울(Seoul)", "으로/로") == "로"
    assert ph.final_sound("冊") is ph.FinalSound.UNKNOWN
    assert ph.has_batchim("한글") is True
    assert ph.has_batchim("나무") is False

    with pytest.raises(ValueError):
        ph.josa("사과", "을를")
    with pytest.raises(ValueError):
        ph.josa_pick("사과", "잘못")
    with pytest.raises(TypeError):
        ph.josa("사과", 123)  # type: ignore[arg-type]


def test_pronunciation_and_keyboard():
    assert ph.pronounce("국물") == "궁물"
    assert ph.romanize("신라") == "silla"
    assert ph.qwerty_to_hangul("dkssud") == "안녕"
    assert ph.hangul_to_qwerty("안녕") == "dkssud"


def test_numbers():
    assert ph.number_to_hangul(-101_000_000) == "마이너스 일억 백만"
    assert ph.number_to_hangul(10_000, spacing=False) == "만"
    assert ph.number_to_mixed(123_456_789) == "1억 2,345만 6,789"
    assert ph.amount_to_hangul(113_560) == "일십일만삼천오백육십"
    assert ph.native_number(20, counter=True) == "스무"
    assert ph.native_number(21) == "스물하나"
    assert ph.native_number(-1) is None
    assert ph.native_number(0) is None
    assert ph.native_number(100) is None

    with pytest.raises(ValueError):
        ph.amount_to_hangul(-1)
    with pytest.raises(OverflowError):
        ph.number_to_hangul(1 << 63)
    with pytest.raises(OverflowError):
        ph.number_to_mixed(-(1 << 63) - 1)
    with pytest.raises(OverflowError):
        ph.amount_to_hangul(1 << 64)
    for fn in (ph.number_to_hangul, ph.number_to_mixed, ph.amount_to_hangul, ph.native_number):
        with pytest.raises(TypeError):
            fn(True)
