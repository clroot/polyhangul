package io.clroot.polyhangul

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class PolyhangulTest {
    @Test
    fun jamoAndSyllables() {
        assertEquals("ㄱㅏㅂㅅㅇㅣ", disassemble("값이"))
        assertEquals("값이", assemble("ㄱㅏㅂㅅㅇㅣ"))

        val syllable = assertNotNull(decompose('괜'))
        assertEquals(Syllable('ㄱ', 'ㅙ', 'ㄴ'), syllable)
        assertEquals('괜', syllable.compose())
        assertEquals('가', compose('ㄱ', 'ㅏ'))
        assertNull(decompose('a'))
        assertNull(decompose("ab"))
        assertEquals(Syllable('ㅎ', 'ㅏ', 'ㄴ'), decompose("\u1112\u1161\u11ab"))
        assertEquals("한글.txt", normalize("\u1112\u1161\u11ab글.txt"))
        assertEquals(11, strokeCount("한글"))

        assertEquals("ㄱㅏㅂㅅㅇㅣ", "값이".disassemble())
        assertEquals("값이", "ㄱㅏㅂㅅㅇㅣ".assemble())
        assertEquals(Syllable('ㄱ', 'ㅙ', 'ㄴ'), '괜'.decompose())
        assertEquals("한글.txt", "\u1112\u1161\u11ab글.txt".normalizeHangul())
        assertEquals(11, "한글".strokeCount())
    }

    @Test
    fun search() {
        val text = "😀 맛있는 사과"
        assertEquals("ㄴㅇㅂ 123", choseong("네이버 123"))
        assertTrue(matches(text, "ㅅㄱ"))
        assertTrue(matches(text, "사고"))
        assertTrue(matches(text, ""))

        val range = assertNotNull(find(text, "ㅅㄱ"))
        assertEquals("사과", text.substring(range))
        assertEquals(listOf(0 until 2, 2 until 4), findAll("가나가나", "ㄱㄴ"))
        assertTrue(findAll(text, "없음").isEmpty())

        assertEquals("ㄴㅇㅂ", "네이버".choseong())
        assertTrue(text.matchesHangul("ㅅㄱ"))
        assertEquals("사과", text.substring(assertNotNull(text.findHangul("ㅅㄱ"))))
        assertEquals(listOf(0 until 2, 2 until 4), "가나가나".findAllHangul("ㄱㄴ"))
    }

    @Test
    fun particles() {
        assertEquals("사과를", josa("사과", Josa.EUL_REUL))
        assertEquals("사과를", josa("사과", "을/를"))
        assertEquals("사과를", josa("사과", "를/을"))
        assertEquals("로", josaPick("서울(Seoul)", Josa.EURO_RO))
        assertEquals("로", josaPick("서울(Seoul)", "으로/로"))
        assertEquals(Josa.GWA_WA, Josa.fromPair("와/과"))
        assertNull(Josa.fromPair("을를"))
        assertEquals(FinalSound.UNKNOWN, finalSound("冊"))
        assertTrue(hasBatchim("한글"))
        assertFalse(hasBatchim("나무"))

        assertFailsWith<IllegalArgumentException> { josa("사과", "을를") }
        assertFailsWith<IllegalArgumentException> { josaPick("사과", "을를") }

        assertEquals("사과를", "사과".josa(Josa.EUL_REUL))
        assertEquals("사과를", "사과".josa("을/를"))
        assertEquals("로", "서울(Seoul)".josaPick(Josa.EURO_RO))
        assertEquals("로", "서울(Seoul)".josaPick("으로/로"))
        assertEquals(FinalSound.RIEUL, "서울(Seoul)".finalSound())
        assertTrue("한글".hasBatchim())
    }

    @Test
    fun pronunciationAndKeyboard() {
        assertEquals("궁물", pronounce("국물"))
        assertEquals("silla", romanize("신라"))
        assertEquals("안녕", qwertyToHangul("dkssud"))
        assertEquals("dkssud", hangulToQwerty("안녕"))

        assertEquals("궁물", "국물".pronounce())
        assertEquals("silla", "신라".romanize())
        assertEquals("안녕", "dkssud".qwertyToHangul())
        assertEquals("dkssud", "안녕".hangulToQwerty())
    }

    @Test
    fun numbers() {
        val intValue = 101_000_000
        val longValue = -101_000_000L
        assertEquals("일억 백만", numberToHangul(intValue))
        assertEquals("마이너스 일억 백만", numberToHangul(longValue))
        assertEquals("만", numberToHangul(10_000, spacing = false))
        assertEquals("1억 2,345만 6,789", numberToMixed(123_456_789))
        assertEquals("1억 2,345만 6,789", numberToMixed(123_456_789L))
        assertEquals("일십일만삼천오백육십", amountToHangul(113_560))
        assertEquals("일십일만삼천오백육십", amountToHangul(113_560L))
        assertFailsWith<IllegalArgumentException> { amountToHangul(-1) }
        assertFailsWith<IllegalArgumentException> { amountToHangul(-1L) }

        assertEquals("스무", nativeNumber(20, counter = true))
        assertEquals("스물하나", nativeNumber(21))
        assertNull(nativeNumber(-1))
        assertNull(nativeNumber(0))
        assertNull(nativeNumber(100))

        assertEquals("일억 백만", intValue.toHangul())
        assertEquals("마이너스 일억 백만", longValue.toHangul())
        assertEquals("1억 2,345만 6,789", 123_456_789.toMixedHangul())
        assertEquals("1억 2,345만 6,789", 123_456_789L.toMixedHangul())
        assertEquals("일십일만삼천오백육십", 113_560.toHangulAmount())
        assertEquals("일십일만삼천오백육십", 113_560L.toHangulAmount())
        assertEquals("스무", 20.toNativeHangul(counter = true))
        assertNull(100.toNativeHangul())
    }
}
