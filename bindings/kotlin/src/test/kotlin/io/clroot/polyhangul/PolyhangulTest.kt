package io.clroot.polyhangul

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class PolyhangulTest {
    @Test
    fun text() {
        assertEquals("ㄱㅏㅂㅅㅇㅣ", disassemble("값이"))
        assertEquals("값이", assemble("ㄱㅏㅂㅅㅇㅣ"))
        assertEquals(Syllable("ㄱ", "ㅙ", "ㄴ"), decompose("괜"))
        assertEquals("가", compose("ㄱ", "ㅏ"))
        assertNull(decompose("ab"))
        assertEquals("궁물", pronounce("국물"))
        assertEquals("silla", romanize("신라"))
        assertEquals("안녕", qwertyToHangul("dkssud"))
    }

    @Test
    fun particles() {
        assertEquals("사과를", josa("사과", Josa.EUL_REUL))
        assertEquals("로", josaPick("서울(Seoul)", Josa.EURO_RO))
        assertEquals(FinalSound.UNKNOWN, finalSound("冊"))
    }

    @Test
    fun numbers() {
        assertEquals("마이너스 일억 백만", numberToHangul(-101_000_000))
        assertEquals("일십일만삼천오백육십", amountToHangul(113_560uL))
        assertEquals("스무", nativeNumber(20u, counter = true))
        assertNull(nativeNumber(100u))
    }

    @Test
    fun searchRange() {
        val text = "😀 맛있는 사과"
        val match = assertNotNull(find(text, "ㅅㄱ"))
        assertEquals("사과", text.substring(match.range))
        assertTrue(findAll(text, "없음").isEmpty())
    }
}
