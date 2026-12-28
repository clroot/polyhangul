package io.clroot.polyhangul

import io.clroot.polyhangul.internal.FinalSound as FfiFinalSound
import io.clroot.polyhangul.internal.Josa as FfiJosa
import io.clroot.polyhangul.internal.Match as FfiMatch
import io.clroot.polyhangul.internal.Syllable as FfiSyllable
import io.clroot.polyhangul.internal.josaFromPair

/**
 * 한글 완성형 음절 하나를 이루는 자모.
 *
 * 각 필드는 호환 자모(`ㄱ`, `ㅏ`, `ㅄ` 등)이며, 겹받침과 이중 모음도 한 글자 그대로 담는다.
 *
 * @property choseong 초성 자모.
 * @property jungseong 중성 모음 자모.
 * @property jongseong 종성 받침 자모. 받침이 없으면 `null`.
 */
data class Syllable(
    val choseong: Char,
    val jungseong: Char,
    val jongseong: Char? = null,
) {
    /** 이 자모들을 완성형 음절 하나로 조합한다. 유효하지 않은 조합이면 `null`을 반환한다. */
    fun compose(): Char? = compose(choseong, jungseong, jongseong)
}

/**
 * 앞말의 끝소리에 따라 꼴이 바뀌는 한국어 조사.
 */
enum class Josa {
    /** 이/가 */
    I_GA,

    /** 을/를 */
    EUL_REUL,

    /** 은/는 */
    EUN_NEUN,

    /** 과/와 */
    GWA_WA,

    /** 으로/로 */
    EURO_RO,

    /** 으로서/로서 */
    EUROSEO_ROSEO,

    /** 으로써/로써 */
    EUROSSEO_ROSSEO,

    /** 으로부터/로부터 */
    EUROBUTEO_ROBUTEO,

    /** 이나/나 */
    I_NA_NA,

    /** 이란/란 */
    IRAN_RAN,

    /** 이랑/랑 */
    IRANG_RANG,

    /** 이라/라 */
    IRA_RA,

    /** 이며/며 */
    IMYEO_MYEO,

    /** 이야/야 */
    IYA_YA,

    /** 아/야 */
    A_YA,

    /** 이에요/예요 */
    IEYO_YEYO,
    ;

    companion object {
        /**
         * `"을/를"` 같은 표기로 [Josa]를 찾는다. 두 꼴의 순서는 상관없으며(`"를/을"` 가능),
         * 지원하지 않는 표기이면 `null`을 반환한다.
         */
        @JvmStatic
        fun fromPair(pair: String): Josa? = josaFromPair(pair)?.toPublic()
    }
}

/**
 * 낱말을 읽었을 때 끝나는 소리.
 */
enum class FinalSound {
    /** 모음으로 끝난다. */
    VOWEL,

    /** ㄹ 받침으로 끝난다. */
    RIEUL,

    /** ㄹ이 아닌 받침으로 끝난다. */
    CONSONANT,

    /** 읽는 소리를 알 수 없다(한자, 빈 문자열 등). */
    UNKNOWN,
}

internal fun Josa.toFfi(): FfiJosa =
    when (this) {
        Josa.I_GA -> FfiJosa.I_GA
        Josa.EUL_REUL -> FfiJosa.EUL_REUL
        Josa.EUN_NEUN -> FfiJosa.EUN_NEUN
        Josa.GWA_WA -> FfiJosa.GWA_WA
        Josa.EURO_RO -> FfiJosa.EURO_RO
        Josa.EUROSEO_ROSEO -> FfiJosa.EUROSEO_ROSEO
        Josa.EUROSSEO_ROSSEO -> FfiJosa.EUROSSEO_ROSSEO
        Josa.EUROBUTEO_ROBUTEO -> FfiJosa.EUROBUTEO_ROBUTEO
        Josa.I_NA_NA -> FfiJosa.I_NA_NA
        Josa.IRAN_RAN -> FfiJosa.IRAN_RAN
        Josa.IRANG_RANG -> FfiJosa.IRANG_RANG
        Josa.IRA_RA -> FfiJosa.IRA_RA
        Josa.IMYEO_MYEO -> FfiJosa.IMYEO_MYEO
        Josa.IYA_YA -> FfiJosa.IYA_YA
        Josa.A_YA -> FfiJosa.A_YA
        Josa.IEYO_YEYO -> FfiJosa.IEYO_YEYO
    }

internal fun FfiJosa.toPublic(): Josa =
    when (this) {
        FfiJosa.I_GA -> Josa.I_GA
        FfiJosa.EUL_REUL -> Josa.EUL_REUL
        FfiJosa.EUN_NEUN -> Josa.EUN_NEUN
        FfiJosa.GWA_WA -> Josa.GWA_WA
        FfiJosa.EURO_RO -> Josa.EURO_RO
        FfiJosa.EUROSEO_ROSEO -> Josa.EUROSEO_ROSEO
        FfiJosa.EUROSSEO_ROSSEO -> Josa.EUROSSEO_ROSSEO
        FfiJosa.EUROBUTEO_ROBUTEO -> Josa.EUROBUTEO_ROBUTEO
        FfiJosa.I_NA_NA -> Josa.I_NA_NA
        FfiJosa.IRAN_RAN -> Josa.IRAN_RAN
        FfiJosa.IRANG_RANG -> Josa.IRANG_RANG
        FfiJosa.IRA_RA -> Josa.IRA_RA
        FfiJosa.IMYEO_MYEO -> Josa.IMYEO_MYEO
        FfiJosa.IYA_YA -> Josa.IYA_YA
        FfiJosa.A_YA -> Josa.A_YA
        FfiJosa.IEYO_YEYO -> Josa.IEYO_YEYO
    }

internal fun FfiFinalSound.toPublic(): FinalSound =
    when (this) {
        FfiFinalSound.VOWEL -> FinalSound.VOWEL
        FfiFinalSound.RIEUL -> FinalSound.RIEUL
        FfiFinalSound.CONSONANT -> FinalSound.CONSONANT
        FfiFinalSound.UNKNOWN -> FinalSound.UNKNOWN
    }

internal fun FfiSyllable.toPublic(): Syllable =
    Syllable(
        choseong = choseong.single(),
        jungseong = jungseong.single(),
        jongseong = jongseong?.single(),
    )

internal fun FfiMatch.toRange(): IntRange = utf16Start.toInt() until utf16End.toInt()
