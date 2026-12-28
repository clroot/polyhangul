@file:JvmName("PolyhangulExtensions")

package io.clroot.polyhangul

/** 완성형 한글 음절 하나를 초성·중성·종성으로 나눈다. 음절이 아니면 `null`. */
fun Char.decompose(): Syllable? = io.clroot.polyhangul.decompose(this)

/** 한글을 자판으로 치는 낱자까지 나눈다(`"값이"` → `"ㄱㅏㅂㅅㅇㅣ"`). */
fun String.disassemble(): String = io.clroot.polyhangul.disassemble(this)

/** 두벌식 입력기와 같은 규칙으로 낱자를 음절로 모은다. */
fun String.assemble(): String = io.clroot.polyhangul.assemble(this)

/** 첫가끝 자모로 풀린 한글(NFD)을 완성형(NFC)으로 모은다. */
fun String.normalizeHangul(): String = normalize(this)

/** 한글을 쓰는 데 드는 획수의 합을 반환한다. */
fun String.strokeCount(): Int = io.clroot.polyhangul.strokeCount(this)

/** 음절을 초성으로 바꾼다. 나머지 문자는 그대로 둔다. */
fun String.choseong(): String = io.clroot.polyhangul.choseong(this)

/**
 * 초성이나 입력 중인 글자로 검색해 맞는 곳이 있는지 확인한다.
 *
 * `java.lang.String.matches(String)`과 충돌하지 않도록 [matchesHangul]이라는 이름을 쓴다.
 */
fun String.matchesHangul(query: String): Boolean = matches(this, query)

/** 검색어와 처음 맞는 부분의 UTF-16 [IntRange]를 반환한다. */
fun String.findHangul(query: String): IntRange? = find(this, query)

/** 검색어와 맞는 모든 부분의 UTF-16 [IntRange] 목록을 반환한다. */
fun String.findAllHangul(query: String): List<IntRange> = findAll(this, query)

/** 이 문자열 뒤에 알맞은 조사를 붙인다. */
fun String.josa(particle: Josa): String = io.clroot.polyhangul.josa(this, particle)

/**
 * `"을/를"` 같은 표기로 이 문자열 뒤에 알맞은 조사를 붙인다.
 *
 * @throws IllegalArgumentException 지원하지 않는 조사 표기인 경우.
 */
fun String.josa(particle: String): String = io.clroot.polyhangul.josa(this, particle)

/** 이 문자열 뒤에 올 조사만 고른다. */
fun String.josaPick(particle: Josa): String = io.clroot.polyhangul.josaPick(this, particle)

/**
 * `"을/를"` 같은 표기로 이 문자열 뒤에 올 조사만 고른다.
 *
 * @throws IllegalArgumentException 지원하지 않는 조사 표기인 경우.
 */
fun String.josaPick(particle: String): String = io.clroot.polyhangul.josaPick(this, particle)

/** 이 문자열을 읽었을 때 끝나는 소리를 판별한다. */
fun String.finalSound(): FinalSound = io.clroot.polyhangul.finalSound(this)

/** 마지막 글자가 받침 있는 한글 음절인지 확인한다. */
fun String.hasBatchim(): Boolean = io.clroot.polyhangul.hasBatchim(this)

/** 표준 발음법에 따라 소리 나는 대로 적는다. */
fun String.pronounce(): String = io.clroot.polyhangul.pronounce(this)

/** 국어의 로마자 표기법에 따라 소문자로 적는다. */
fun String.romanize(): String = io.clroot.polyhangul.romanize(this)

/** 영문 자판으로 잘못 친 글을 두벌식 한글로 바꾼다. */
fun String.qwertyToHangul(): String = io.clroot.polyhangul.qwertyToHangul(this)

/** 한글을 두벌식으로 칠 때 누르는 영문 자판 글자로 바꾼다. */
fun String.hangulToQwerty(): String = io.clroot.polyhangul.hangulToQwerty(this)

/** 이 정수를 말하듯 한글로 읽는다. */
fun Int.toHangul(spacing: Boolean = true): String = numberToHangul(this, spacing)

/** 이 정수를 말하듯 한글로 읽는다. */
fun Long.toHangul(spacing: Boolean = true): String = numberToHangul(this, spacing)

/** 이 정수에 한글 단위를 섞어 쓴다. */
fun Int.toMixedHangul(spacing: Boolean = true): String = numberToMixed(this, spacing)

/** 이 정수에 한글 단위를 섞어 쓴다. */
fun Long.toMixedHangul(spacing: Boolean = true): String = numberToMixed(this, spacing)

/**
 * 이 정수를 계약서·영수증 방식의 금액 한글 표기로 읽는다.
 *
 * @throws IllegalArgumentException 음수인 경우.
 */
fun Int.toHangulAmount(): String = amountToHangul(this)

/**
 * 이 정수를 계약서·영수증 방식의 금액 한글 표기로 읽는다.
 *
 * @throws IllegalArgumentException 음수인 경우.
 */
fun Long.toHangulAmount(): String = amountToHangul(this)

/** 1부터 99까지의 정수를 고유어로 읽는다. 범위 밖이면 `null`. */
fun Int.toNativeHangul(counter: Boolean = false): String? = nativeNumber(this, counter)
