"""한글 처리 라이브러리.

Rust 코어를 기반으로 자모 분해·조합, 초성 및 입력 중 검색, 조사 선택, 표준 발음,
국어 로마자 표기, 숫자 읽기, 두벌식·QWERTY 자판 변환, NFD 정규화, 획수 계산을 제공한다.
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import Enum

from . import _ffi

_I64_MIN = -(1 << 63)
_I64_MAX = (1 << 63) - 1
_U64_MAX = (1 << 64) - 1


@dataclass(frozen=True, slots=True)
class Syllable:
    """한글 완성형 음절 하나를 이루는 자모.

    각 필드는 호환 자모(``ㄱ``, ``ㅏ``, ``ㅄ`` 등)이며, 겹받침과 이중 모음도 한 글자 그대로 담는다.
    받침이 없으면 ``jongseong``은 ``None``이다.
    """

    choseong: str
    jungseong: str
    jongseong: str | None = None

    def compose(self) -> str | None:
        """이 자모들을 완성형 음절 하나로 조합한다. 유효하지 않은 조합이면 ``None``."""
        return compose(self.choseong, self.jungseong, self.jongseong)


@dataclass(frozen=True, slots=True)
class Match:
    """검색어와 일치한 문자열 범위(유니코드 코드 포인트 기준 반열린 구간 ``[start, end)``)."""

    start: int
    end: int

    @property
    def slice(self) -> slice:
        """``text[match.slice]``처럼 문자열을 바로 자를 수 있는 :class:`slice` 객체."""
        return slice(self.start, self.end)

    @property
    def span(self) -> tuple[int, int]:
        """``(start, end)`` 튜플."""
        return (self.start, self.end)


class Josa(Enum):
    """앞말의 끝소리에 따라 꼴이 바뀌는 한국어 조사."""

    I_GA = "이/가"
    EUL_REUL = "을/를"
    EUN_NEUN = "은/는"
    GWA_WA = "과/와"
    EURO_RO = "으로/로"
    EUROSEO_ROSEO = "으로서/로서"
    EUROSSEO_ROSSEO = "으로써/로써"
    EUROBUTEO_ROBUTEO = "으로부터/로부터"
    I_NA_NA = "이나/나"
    IRAN_RAN = "이란/란"
    IRANG_RANG = "이랑/랑"
    IRA_RA = "이라/라"
    IMYEO_MYEO = "이며/며"
    IYA_YA = "이야/야"
    A_YA = "아/야"
    IEYO_YEYO = "이에요/예요"

    @classmethod
    def from_pair(cls, pair: str) -> Josa | None:
        """``"을/를"`` 같은 표기로 :class:`Josa`를 찾는다.

        두 꼴의 순서는 상관없으며(``"를/을"`` 가능), 지원하지 않는 표기이면 ``None``을 반환한다.
        """
        raw = _ffi.josa_from_pair(pair)
        return None if raw is None else _FROM_FFI_JOSA[raw]


class FinalSound(Enum):
    """낱말을 읽었을 때 끝나는 소리."""

    VOWEL = "vowel"
    RIEUL = "rieul"
    CONSONANT = "consonant"
    UNKNOWN = "unknown"


_TO_FFI_JOSA: dict[Josa, _ffi.Josa] = {
    Josa.I_GA: _ffi.Josa.I_GA,
    Josa.EUL_REUL: _ffi.Josa.EUL_REUL,
    Josa.EUN_NEUN: _ffi.Josa.EUN_NEUN,
    Josa.GWA_WA: _ffi.Josa.GWA_WA,
    Josa.EURO_RO: _ffi.Josa.EURO_RO,
    Josa.EUROSEO_ROSEO: _ffi.Josa.EUROSEO_ROSEO,
    Josa.EUROSSEO_ROSSEO: _ffi.Josa.EUROSSEO_ROSSEO,
    Josa.EUROBUTEO_ROBUTEO: _ffi.Josa.EUROBUTEO_ROBUTEO,
    Josa.I_NA_NA: _ffi.Josa.I_NA_NA,
    Josa.IRAN_RAN: _ffi.Josa.IRAN_RAN,
    Josa.IRANG_RANG: _ffi.Josa.IRANG_RANG,
    Josa.IRA_RA: _ffi.Josa.IRA_RA,
    Josa.IMYEO_MYEO: _ffi.Josa.IMYEO_MYEO,
    Josa.IYA_YA: _ffi.Josa.IYA_YA,
    Josa.A_YA: _ffi.Josa.A_YA,
    Josa.IEYO_YEYO: _ffi.Josa.IEYO_YEYO,
}
_FROM_FFI_JOSA: dict[_ffi.Josa, Josa] = {v: k for k, v in _TO_FFI_JOSA.items()}
_FROM_FFI_FINAL_SOUND: dict[_ffi.FinalSound, FinalSound] = {
    _ffi.FinalSound.VOWEL: FinalSound.VOWEL,
    _ffi.FinalSound.RIEUL: FinalSound.RIEUL,
    _ffi.FinalSound.CONSONANT: FinalSound.CONSONANT,
    _ffi.FinalSound.UNKNOWN: FinalSound.UNKNOWN,
}


def _coerce_josa(particle: Josa | str) -> _ffi.Josa:
    if isinstance(particle, Josa):
        return _TO_FFI_JOSA[particle]
    if isinstance(particle, str):
        resolved = Josa.from_pair(particle)
        if resolved is None:
            raise ValueError(f"지원하지 않는 조사 표기입니다: {particle!r}")
        return _TO_FFI_JOSA[resolved]
    raise TypeError(f"particle은 Josa 또는 str이어야 합니다: {type(particle).__name__}")


def _require_int(value: int, name: str) -> int:
    if isinstance(value, bool) or not isinstance(value, int):
        raise TypeError(f"{name}은(는) int여야 합니다: {type(value).__name__}")
    return value


def _to_match(raw: _ffi.Match) -> Match:
    return Match(start=raw.scalar_start, end=raw.scalar_end)


def disassemble(text: str) -> str:
    """한글을 자판으로 치는 낱자까지 나눈다(``"값이"`` → ``"ㄱㅏㅂㅅㅇㅣ"``).

    겹받침과 이중 모음도 두 자모로 풀며, 된소리(``ㄲ``)와 한글이 아닌 문자는 그대로 둔다.
    """
    return _ffi.disassemble(text)


def assemble(text: str) -> str:
    """두벌식 입력기와 같은 규칙으로 낱자를 음절로 모은다(``"ㄱㅏㅂㅅㅇㅣ"`` → ``"값이"``).

    이미 완성된 음절 뒤에 낱자를 이어 붙여도 자연스럽게 합쳐지며, 음절이 되지 않는 낱자는 남긴다.
    """
    return _ffi.assemble(text)


def decompose(syllable: str) -> Syllable | None:
    """완성형 음절 하나(또는 NFD 1음절)를 초성·중성·종성으로 나눈다.

    정규화했을 때 완성형 음절 하나가 아니면 ``None``을 반환한다.
    """
    raw = _ffi.decompose(syllable)
    if raw is None:
        return None
    return Syllable(choseong=raw.choseong, jungseong=raw.jungseong, jongseong=raw.jongseong)


def compose(choseong: str, jungseong: str, jongseong: str | None = None) -> str | None:
    """호환 자모로 완성형 한글 음절 하나를 만든다.

    음절이 되지 않는 조합이면 ``None``을 반환한다.
    """
    return _ffi.compose(choseong, jungseong, jongseong)


def normalize(text: str) -> str:
    """첫가끝 자모로 풀린 한글(NFD)을 완성형(NFC)으로 모은다.

    macOS 파일 이름처럼 NFD로 저장된 문자열을 정리할 때 쓴다. 한글이 아닌 문자는 그대로 둔다.
    """
    return _ffi.normalize(text)


def stroke_count(text: str) -> int:
    """한글을 쓰는 데 드는 획수의 합을 반환한다. 한글이 아닌 문자는 0획으로 센다."""
    return _ffi.stroke_count(text)


def choseong(text: str) -> str:
    """음절을 초성으로 바꾼다(``"네이버 123"`` → ``"ㄴㅇㅂ 123"``). 나머지 문자는 그대로 둔다."""
    return _ffi.choseong(text)


def matches(text: str, query: str) -> bool:
    """초성이나 입력 중인 글자로 검색해 맞는 곳이 있는지 확인한다.

    빈 검색어는 언제나 ``True``를 반환한다.
    """
    return _ffi.matches(text, query)


def find(text: str, query: str) -> Match | None:
    """검색어와 처음 맞는 범위를 반환한다. 맞는 곳이 없거나 빈 검색어이면 ``None``."""
    raw = _ffi.find(text, query)
    return None if raw is None else _to_match(raw)


def find_all(text: str, query: str) -> list[Match]:
    """검색어와 맞는 모든 범위를 앞에서부터 반환한다.

    겹치는 결과도 모두 포함하며, 빈 검색어이면 빈 리스트를 반환한다.
    """
    return [_to_match(raw) for raw in _ffi.find_all(text, query)]


def josa(word: str, particle: Josa | str) -> str:
    """낱말 뒤에 알맞은 조사를 붙인다(``josa("사과", Josa.EUL_REUL)`` → ``"사과를"``).

    ``particle``에는 :class:`Josa` 또는 ``"을/를"`` 같은 표기 문자열을 넘길 수 있다.
    지원하지 않는 표기이면 ``ValueError``, 잘못된 타입이면 ``TypeError``를 발생시킨다.
    """
    return _ffi.josa(word, _coerce_josa(particle))


def josa_pick(word: str, particle: Josa | str) -> str:
    """낱말 뒤에 올 조사만 고른다(``josa_pick("서울(Seoul)", Josa.EURO_RO)`` → ``"로"``).

    끝소리를 알 수 없으면 ``"을(를)"``처럼 두 꼴을 함께 반환한다.
    ``particle``에는 :class:`Josa` 또는 ``"을/를"`` 같은 표기 문자열을 넘길 수 있다.
    지원하지 않는 표기이면 ``ValueError``, 잘못된 타입이면 ``TypeError``를 발생시킨다.
    """
    return _ffi.josa_pick(word, _coerce_josa(particle))


def final_sound(word: str) -> FinalSound:
    """낱말을 읽었을 때 끝나는 소리를 판별한다."""
    return _FROM_FFI_FINAL_SOUND[_ffi.final_sound(word)]


def has_batchim(word: str) -> bool:
    """마지막 글자가 받침 있는 한글 음절인지 확인한다. 숫자와 영문은 읽지 않고 ``False``."""
    return _ffi.has_batchim(word)


def pronounce(text: str) -> str:
    """표준 발음법에 따라 소리 나는 대로 적는다(``"국물"`` → ``"궁물"``).

    띄어 쓴 어절 사이에서는 연음하지 않으며, 어휘 정보가 필요한 ㄴ 첨가·합성어 된소리되기는
    내장된 표에 있는 낱말에만 적용한다.
    """
    return _ffi.pronounce(text)


def romanize(text: str) -> str:
    """국어의 로마자 표기법에 따라 소문자로 적는다(``"신라"`` → ``"silla"``)."""
    return _ffi.romanize(text)


def qwerty_to_hangul(text: str) -> str:
    """한영 전환을 잊고 영문 자판으로 친 글을 두벌식 한글로 바꾼다(``"dkssud"`` → ``"안녕"``)."""
    return _ffi.qwerty_to_hangul(text)


def hangul_to_qwerty(text: str) -> str:
    """한글을 두벌식으로 칠 때 누르는 영문 자판 글자로 바꾼다(``"안녕"`` → ``"dkssud"``)."""
    return _ffi.hangul_to_qwerty(text)


def number_to_hangul(number: int, spacing: bool = True) -> str:
    """정수를 말하듯 한글로 읽는다(``101_000_000`` → ``"일억 백만"``).

    ``spacing``이 ``True``이면 맞춤법대로 만 단위로 띄어 쓴다.
    64비트 부호 있는 정수 범위를 벗어나면 ``OverflowError``, ``bool`` 등 비정수면 ``TypeError``.
    """
    number = _require_int(number, "number")
    if not (_I64_MIN <= number <= _I64_MAX):
        raise OverflowError(f"number는 64비트 부호 있는 정수 범위여야 합니다: {number}")
    return _ffi.number_to_hangul(number, spacing)


def number_to_mixed(number: int, spacing: bool = True) -> str:
    """숫자에 한글 단위를 섞어 쓴다(``123_456_789`` → ``"1억 2,345만 6,789"``).

    ``spacing``이 ``True``이면 만 단위로 띄어 쓴다.
    64비트 부호 있는 정수 범위를 벗어나면 ``OverflowError``, ``bool`` 등 비정수면 ``TypeError``.
    """
    number = _require_int(number, "number")
    if not (_I64_MIN <= number <= _I64_MAX):
        raise OverflowError(f"number는 64비트 부호 있는 정수 범위여야 합니다: {number}")
    return _ffi.number_to_mixed(number, spacing)


def amount_to_hangul(amount: int) -> str:
    """금액을 계약서·영수증 방식으로 읽는다(``113_560`` → ``"일십일만삼천오백육십"``).

    음수이면 ``ValueError``, 64비트 부호 없는 정수 범위를 벗어나면 ``OverflowError``,
    ``bool`` 등 비정수면 ``TypeError``를 발생시킨다.
    """
    amount = _require_int(amount, "amount")
    if amount < 0:
        raise ValueError(f"금액은 0 이상이어야 합니다: {amount}")
    if amount > _U64_MAX:
        raise OverflowError(f"amount는 64비트 부호 없는 정수 범위여야 합니다: {amount}")
    return _ffi.amount_to_hangul(amount)


def native_number(number: int, counter: bool = False) -> str | None:
    """1부터 99까지의 정수를 고유어로 읽는다.

    ``counter``가 ``True``이면 단위 앞에 쓰는 꼴(``"한"``, ``"스무"``)을 반환한다.
    1~99 범위 밖이면 ``None``, ``bool`` 등 비정수면 ``TypeError``를 발생시킨다.
    """
    number = _require_int(number, "number")
    if not (1 <= number <= 99):
        return None
    return _ffi.native_number(number, counter)


__all__ = [
    "FinalSound",
    "Josa",
    "Match",
    "Syllable",
    "amount_to_hangul",
    "assemble",
    "choseong",
    "compose",
    "decompose",
    "disassemble",
    "final_sound",
    "find",
    "find_all",
    "hangul_to_qwerty",
    "has_batchim",
    "josa",
    "josa_pick",
    "matches",
    "native_number",
    "normalize",
    "number_to_hangul",
    "number_to_mixed",
    "pronounce",
    "qwerty_to_hangul",
    "romanize",
    "stroke_count",
]
