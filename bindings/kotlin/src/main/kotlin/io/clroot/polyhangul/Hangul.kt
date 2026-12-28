@file:JvmName("Polyhangul")

package io.clroot.polyhangul

import io.clroot.polyhangul.internal.amountToHangul as ffiAmountToHangul
import io.clroot.polyhangul.internal.assemble as ffiAssemble
import io.clroot.polyhangul.internal.choseong as ffiChoseong
import io.clroot.polyhangul.internal.compose as ffiCompose
import io.clroot.polyhangul.internal.decompose as ffiDecompose
import io.clroot.polyhangul.internal.disassemble as ffiDisassemble
import io.clroot.polyhangul.internal.finalSound as ffiFinalSound
import io.clroot.polyhangul.internal.find as ffiFind
import io.clroot.polyhangul.internal.findAll as ffiFindAll
import io.clroot.polyhangul.internal.hangulToQwerty as ffiHangulToQwerty
import io.clroot.polyhangul.internal.hasBatchim as ffiHasBatchim
import io.clroot.polyhangul.internal.josa as ffiJosa
import io.clroot.polyhangul.internal.josaPick as ffiJosaPick
import io.clroot.polyhangul.internal.matches as ffiMatches
import io.clroot.polyhangul.internal.nativeNumber as ffiNativeNumber
import io.clroot.polyhangul.internal.normalize as ffiNormalize
import io.clroot.polyhangul.internal.numberToHangul as ffiNumberToHangul
import io.clroot.polyhangul.internal.numberToMixed as ffiNumberToMixed
import io.clroot.polyhangul.internal.pronounce as ffiPronounce
import io.clroot.polyhangul.internal.qwertyToHangul as ffiQwertyToHangul
import io.clroot.polyhangul.internal.romanize as ffiRomanize
import io.clroot.polyhangul.internal.strokeCount as ffiStrokeCount

/**
 * 한글을 자판으로 치는 낱자까지 나눈다(`"값이"` → `"ㄱㅏㅂㅅㅇㅣ"`).
 *
 * 겹받침과 이중 모음도 두 자모로 풀며, 된소리(`ㄲ`)와 한글이 아닌 문자는 그대로 둔다.
 */
fun disassemble(text: String): String = ffiDisassemble(text)

/**
 * 두벌식 입력기와 같은 규칙으로 낱자를 음절로 모은다(`"ㄱㅏㅂㅅㅇㅣ"` → `"값이"`).
 *
 * 이미 완성된 음절 뒤에 낱자를 이어 붙여도 자연스럽게 합쳐지며, 음절이 되지 않는 낱자는 남긴다.
 */
fun assemble(text: String): String = ffiAssemble(text)

/**
 * 완성형 한글 음절 하나를 초성·중성·종성으로 나눈다.
 *
 * 한글 완성형 음절이 아니면 `null`을 반환한다.
 */
fun decompose(syllable: Char): Syllable? = ffiDecompose(syllable.toString())?.toPublic()

/**
 * 음절 하나를 이루는 문자열(완성형 또는 NFD 첫가끝 자모)을 초성·중성·종성으로 나눈다.
 *
 * 정규화했을 때 완성형 음절 하나가 아니면 `null`을 반환한다.
 */
fun decompose(syllable: String): Syllable? = ffiDecompose(syllable)?.toPublic()

/**
 * 호환 자모로 완성형 한글 음절 하나를 만든다.
 *
 * 음절이 되지 않는 조합이면 `null`을 반환한다.
 */
@JvmOverloads
fun compose(choseong: Char, jungseong: Char, jongseong: Char? = null): Char? =
    ffiCompose(choseong.toString(), jungseong.toString(), jongseong?.toString())?.single()

/**
 * 첫가끝 자모로 풀린 한글(NFD)을 완성형(NFC)으로 모은다.
 *
 * macOS 파일 이름처럼 NFD로 저장된 문자열을 정리할 때 쓴다. 한글이 아닌 문자는 그대로 둔다.
 */
fun normalize(text: String): String = ffiNormalize(text)

/**
 * 한글을 쓰는 데 드는 획수의 합을 반환한다. 한글이 아닌 문자는 0획으로 센다.
 */
fun strokeCount(text: String): Int = ffiStrokeCount(text).toInt()

/**
 * 음절을 초성으로 바꾼다(`"네이버 123"` → `"ㄴㅇㅂ 123"`). 나머지 문자는 그대로 둔다.
 */
fun choseong(text: String): String = ffiChoseong(text)

/**
 * 초성이나 입력 중인 글자로 검색해 맞는 곳이 있는지 확인한다.
 *
 * 빈 검색어는 언제나 `true`를 반환한다.
 */
fun matches(text: String, query: String): Boolean = ffiMatches(text, query)

/**
 * 검색어와 처음 맞는 부분의 UTF-16 [IntRange]를 반환한다.
 *
 * `text.substring(range)`로 바로 잘라 쓸 수 있으며, 맞는 곳이 없거나 빈 검색어이면 `null`이다.
 */
fun find(text: String, query: String): IntRange? = ffiFind(text, query)?.toRange()

/**
 * 검색어와 맞는 모든 부분의 UTF-16 [IntRange] 목록을 앞에서부터 반환한다.
 *
 * 겹치는 결과도 모두 포함하며, 빈 검색어이면 빈 목록을 반환한다.
 */
fun findAll(text: String, query: String): List<IntRange> = ffiFindAll(text, query).map { it.toRange() }

/**
 * 낱말 뒤에 알맞은 조사를 붙인다(`josa("사과", Josa.EUL_REUL)` → `"사과를"`).
 */
fun josa(word: String, particle: Josa): String = ffiJosa(word, particle.toFfi())

/**
 * `"을/를"` 같은 조사 표기를 받아 낱말 뒤에 알맞은 조사를 붙인다.
 *
 * @throws IllegalArgumentException 지원하지 않는 조사 표기인 경우.
 */
fun josa(word: String, particle: String): String = josa(word, requireJosa(particle))

/**
 * 낱말 뒤에 올 조사만 고른다(`josaPick("서울(Seoul)", Josa.EURO_RO)` → `"로"`).
 *
 * 끝소리를 알 수 없으면 `"을(를)"`처럼 두 꼴을 함께 반환한다.
 */
fun josaPick(word: String, particle: Josa): String = ffiJosaPick(word, particle.toFfi())

/**
 * `"을/를"` 같은 조사 표기를 받아 낱말 뒤에 올 조사만 고른다.
 *
 * @throws IllegalArgumentException 지원하지 않는 조사 표기인 경우.
 */
fun josaPick(word: String, particle: String): String = josaPick(word, requireJosa(particle))

/**
 * 낱말을 읽었을 때 끝나는 소리를 판별한다.
 */
fun finalSound(word: String): FinalSound = ffiFinalSound(word).toPublic()

/**
 * 마지막 글자가 받침 있는 한글 음절인지 확인한다. 숫자와 영문은 읽지 않고 `false`를 반환한다.
 */
fun hasBatchim(word: String): Boolean = ffiHasBatchim(word)

/**
 * 표준 발음법에 따라 소리 나는 대로 적는다(`"국물"` → `"궁물"`).
 *
 * 띄어 쓴 어절 사이에서는 연음하지 않으며, 어휘 정보가 필요한 ㄴ 첨가·합성어 된소리되기는
 * 내장된 표에 있는 낱말에만 적용한다.
 */
fun pronounce(text: String): String = ffiPronounce(text)

/**
 * 국어의 로마자 표기법에 따라 소문자로 적는다(`"신라"` → `"silla"`).
 */
fun romanize(text: String): String = ffiRomanize(text)

/**
 * 한영 전환을 잊고 영문 자판으로 친 글을 두벌식 한글로 바꾼다(`"dkssud"` → `"안녕"`).
 */
fun qwertyToHangul(text: String): String = ffiQwertyToHangul(text)

/**
 * 한글을 두벌식으로 칠 때 누르는 영문 자판 글자로 바꾼다(`"안녕"` → `"dkssud"`).
 */
fun hangulToQwerty(text: String): String = ffiHangulToQwerty(text)

/**
 * 정수를 말하듯 한글로 읽는다(`101_000_000L` → `"일억 백만"`).
 *
 * @param spacing `true`이면 맞춤법대로 만 단위로 띄어 쓴다.
 */
@JvmOverloads
fun numberToHangul(number: Long, spacing: Boolean = true): String = ffiNumberToHangul(number, spacing)

/**
 * 정수를 말하듯 한글로 읽는다(`101_000_000` → `"일억 백만"`).
 *
 * @param spacing `true`이면 맞춤법대로 만 단위로 띄어 쓴다.
 */
@JvmOverloads
fun numberToHangul(number: Int, spacing: Boolean = true): String =
    numberToHangul(number.toLong(), spacing)

/**
 * 숫자에 한글 단위를 섞어 쓴다(`123_456_789L` → `"1억 2,345만 6,789"`).
 *
 * @param spacing `true`이면 만 단위로 띄어 쓴다.
 */
@JvmOverloads
fun numberToMixed(number: Long, spacing: Boolean = true): String = ffiNumberToMixed(number, spacing)

/**
 * 숫자에 한글 단위를 섞어 쓴다(`123_456_789` → `"1억 2,345만 6,789"`).
 *
 * @param spacing `true`이면 만 단위로 띄어 쓴다.
 */
@JvmOverloads
fun numberToMixed(number: Int, spacing: Boolean = true): String =
    numberToMixed(number.toLong(), spacing)

/**
 * 금액을 계약서·영수증 방식으로 읽는다(`113_560L` → `"일십일만삼천오백육십"`).
 *
 * @throws IllegalArgumentException [amount]가 음수인 경우.
 */
fun amountToHangul(amount: Long): String {
    require(amount >= 0) { "금액은 0 이상이어야 합니다: $amount" }
    return ffiAmountToHangul(amount.toULong())
}

/**
 * 금액을 계약서·영수증 방식으로 읽는다(`113_560` → `"일십일만삼천오백육십"`).
 *
 * @throws IllegalArgumentException [amount]가 음수인 경우.
 */
fun amountToHangul(amount: Int): String = amountToHangul(amount.toLong())

/**
 * 1부터 99까지의 정수를 고유어로 읽는다.
 *
 * @param counter `true`이면 단위 앞에 쓰는 꼴(`"한"`, `"스무"`)을 반환한다.
 * @return 1..99 범위 밖이면 `null`.
 */
@JvmOverloads
fun nativeNumber(number: Int, counter: Boolean = false): String? {
    if (number !in 1..99) return null
    return ffiNativeNumber(number.toUInt(), counter)
}

private fun requireJosa(pair: String): Josa =
    requireNotNull(Josa.fromPair(pair)) { "지원하지 않는 조사 표기입니다: $pair" }
