package io.clroot.polyhangul

/** 검색할 때 넘긴 문자열에서 맞은 부분의 범위. `text.substring(match.range)`처럼 쓴다. */
val Match.range: IntRange
    get() = utf16Start.toInt() until utf16End.toInt()
