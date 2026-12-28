import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, it } from "node:test";
import * as browserEntry from "../dist/browser.js";
import * as inlineEntry from "../dist/inline.js";
import * as ph from "../dist/node.js";

const EXPECTED_JOSA_TABLE: readonly (readonly [ph.Josa, string, string, string, string])[] = [
  ["이/가", "책", "이", "길", "이"],
  ["이/가", "나무", "가", "冊", "이(가)"],
  ["을/를", "책", "을", "길", "을"],
  ["을/를", "나무", "를", "冊", "을(를)"],
  ["은/는", "책", "은", "길", "은"],
  ["은/는", "나무", "는", "冊", "은(는)"],
  ["과/와", "책", "과", "길", "과"],
  ["과/와", "나무", "와", "冊", "과(와)"],
  ["으로/로", "책", "으로", "길", "로"],
  ["으로/로", "나무", "로", "冊", "(으)로"],
  ["으로서/로서", "책", "으로서", "길", "로서"],
  ["으로서/로서", "나무", "로서", "冊", "(으)로서"],
  ["으로써/로써", "책", "으로써", "길", "로써"],
  ["으로써/로써", "나무", "로써", "冊", "(으)로써"],
  ["으로부터/로부터", "책", "으로부터", "길", "로부터"],
  ["으로부터/로부터", "나무", "로부터", "冊", "(으)로부터"],
  ["이나/나", "책", "이나", "길", "이나"],
  ["이나/나", "나무", "나", "冊", "(이)나"],
  ["이란/란", "책", "이란", "길", "이란"],
  ["이란/란", "나무", "란", "冊", "(이)란"],
  ["이랑/랑", "책", "이랑", "길", "이랑"],
  ["이랑/랑", "나무", "랑", "冊", "(이)랑"],
  ["이라/라", "책", "이라", "길", "이라"],
  ["이라/라", "나무", "라", "冊", "(이)라"],
  ["이며/며", "책", "이며", "길", "이며"],
  ["이며/며", "나무", "며", "冊", "(이)며"],
  ["이야/야", "책", "이야", "길", "이야"],
  ["이야/야", "나무", "야", "冊", "(이)야"],
  ["아/야", "책", "아", "길", "아"],
  ["아/야", "나무", "야", "冊", "아(야)"],
  ["이에요/예요", "책", "이에요", "길", "이에요"],
  ["이에요/예요", "나무", "예요", "冊", "이에요(예요)"],
];

describe("polyhangul node entry", () => {
  it("handles jamo, syllables, normalization, and stroke counts", () => {
    assert.equal(ph.disassemble("값이"), "ㄱㅏㅂㅅㅇㅣ");
    assert.equal(ph.assemble("ㄱㅏㅂㅅㅇㅣ"), "값이");
    assert.deepEqual(ph.decompose("괜"), { choseong: "ㄱ", jungseong: "ㅙ", jongseong: "ㄴ" });
    assert.deepEqual(ph.decompose("가"), { choseong: "ㄱ", jungseong: "ㅏ", jongseong: null });
    assert.deepEqual(ph.decompose("\u1112\u1161\u11ab"), {
      choseong: "ㅎ",
      jungseong: "ㅏ",
      jongseong: "ㄴ",
    });
    assert.equal(ph.decompose("a"), null);
    assert.equal(ph.decompose("ab"), null);
    assert.equal(ph.decompose("😀"), null);
    assert.equal(ph.compose("ㄱ", "ㅏ"), "가");
    assert.equal(ph.compose("ㄱ", "ㅘ", "ㄱ"), "곽");
    assert.equal(ph.compose("ㄱ", "ㅏ", null), "가");
    assert.equal(ph.compose("ㅏ", "ㅏ"), null);
    assert.equal(ph.compose("ㄱㄱ", "ㅏ"), null);
    assert.equal(ph.compose("ㄱ", "ㅏ", "😀"), null);
    assert.equal(ph.normalize("\u1112\u1161\u11ab글.txt"), "한글.txt");
    assert.equal(ph.strokeCount("한글"), 11);
    assert.equal(ph.strokeCount("abc"), 0);
  });

  it("handles choseong and UTF-16 search ranges including emoji and overlap", () => {
    assert.equal(ph.choseong("네이버 123"), "ㄴㅇㅂ 123");
    const text = "😀 맛있는 사과";
    assert.equal(ph.matches(text, "ㅅㄱ"), true);
    assert.equal(ph.matches(text, "사고"), true);
    assert.equal(ph.matches(text, ""), true);
    assert.equal(ph.matches(text, "없는것"), false);

    const found = ph.find(text, "ㅅㄱ");
    assert.ok(found !== null);
    assert.equal(text.slice(found.start, found.end), "사과");
    assert.equal(ph.find(text, ""), null);
    assert.equal(ph.find(text, "없음"), null);

    assert.deepEqual(ph.findAll("가나가나", "ㄱㄴ"), [
      { start: 0, end: 2 },
      { start: 2, end: 4 },
    ]);
    assert.deepEqual(ph.findAll("가가가", "ㄱㄱ"), [
      { start: 0, end: 2 },
      { start: 1, end: 3 },
    ]);
    assert.deepEqual(ph.findAll(text, ""), []);
    assert.deepEqual(ph.findAll(text, "없음"), []);
  });

  it("matches every Josa form across all FinalSound categories", () => {
    assert.equal(ph.JOSA_LIST.length, 16);
    for (const [particle, w1, e1, w2, e2] of EXPECTED_JOSA_TABLE) {
      assert.equal(ph.josaPick(w1, particle), e1, `${w1} ${particle}`);
      assert.equal(ph.josa(w1, particle), `${w1}${e1}`);
      assert.equal(ph.josaPick(w2, particle), e2, `${w2} ${particle}`);
      assert.equal(ph.josa(w2, particle), `${w2}${e2}`);
    }
    assert.equal(ph.josa("사과", "를/을"), "사과를");
    assert.equal(ph.josa("서울(Seoul)", "로/으로"), "서울(Seoul)로");
    assert.equal(ph.parseJosa("와/과"), "과/와");
    assert.equal(ph.parseJosa("을를"), null);
    assert.throws(() => ph.josa("사과", "잘못" as ph.JosaPair), RangeError);
    assert.throws(() => ph.josaPick("사과", "잘못" as ph.JosaPair), RangeError);

    assert.equal(ph.finalSound("나무"), "vowel");
    assert.equal(ph.finalSound("서울(Seoul)"), "rieul");
    assert.equal(ph.finalSound("책"), "consonant");
    assert.equal(ph.finalSound("冊"), "unknown");
    assert.equal(ph.hasBatchim("한글"), true);
    assert.equal(ph.hasBatchim("나무"), false);
  });

  it("handles pronunciation, romanization, and keyboard conversion", () => {
    assert.equal(ph.pronounce("국물"), "궁물");
    assert.equal(ph.pronounce("꽃잎이 밟히다"), "꼰니피 발피다");
    assert.equal(ph.romanize("신라"), "silla");
    assert.equal(ph.romanize("종로 3가"), "jongno 3ga");
    assert.equal(ph.qwertyToHangul("dkssudgktpdy!"), "안녕하세요!");
    assert.equal(ph.hangulToQwerty("안녕"), "dkssud");
  });

  it("handles numbers, bigints, and validation errors", () => {
    assert.equal(ph.numberToHangul(101_000_000), "일억 백만");
    assert.equal(ph.numberToHangul(-101_000_000), "마이너스 일억 백만");
    assert.equal(ph.numberToHangul(10_000, { spacing: false }), "만");
    assert.equal(ph.numberToMixed(123_456_789), "1억 2,345만 6,789");
    assert.equal(ph.numberToMixed(-10_000, { spacing: false }), "-1만");
    assert.equal(ph.amountToHangul(113_560), "일십일만삼천오백육십");
    assert.equal(ph.nativeNumber(20, { counter: true }), "스무");
    assert.equal(ph.nativeNumber(21), "스물하나");
    assert.equal(ph.nativeNumber(0), null);
    assert.equal(ph.nativeNumber(100), null);
    assert.equal(ph.nativeNumber(1.5), null);

    // 64-bit bigint boundary values
    assert.equal(
      ph.numberToHangul(-(1n << 63n), { spacing: false }).startsWith("마이너스구백이십이경"),
      true,
    );
    assert.equal(
      ph.numberToHangul((1n << 63n) - 1n, { spacing: false }).startsWith("구백이십이경"),
      true,
    );
    assert.equal(
      ph.amountToHangul((1n << 64n) - 1n),
      "일천팔백사십사경육천칠백사십사조칠백삼십칠억구백오십오만일천육백일십오",
    );

    assert.throws(() => ph.numberToHangul(Number.MAX_SAFE_INTEGER + 1), RangeError);
    assert.throws(() => ph.numberToHangul(1.5), RangeError);
    assert.throws(() => ph.numberToHangul(1n << 63n), RangeError);
    assert.throws(() => ph.numberToMixed(-(1n << 63n) - 1n), RangeError);
    assert.throws(() => ph.amountToHangul(-1), RangeError);
    assert.throws(() => ph.amountToHangul(1n << 64n), RangeError);
  });

  it("handles strings larger than the 8 KB scratch buffer and memory growth", () => {
    const chunk = "한글테스트😀";
    const big = chunk.repeat(4000); // > 60 KB UTF-8
    const out = ph.choseong(big);
    assert.equal(out, "ㅎㄱㅌㅅㅌ😀".repeat(4000));
    assert.equal(ph.matches(big, "ㅎㄱㅌㅅㅌ"), true);
    const match = ph.find(big, "ㅌㅅㅌ");
    assert.ok(match !== null);
    assert.equal(big.slice(match.start, match.end), "테스트");
  });

  it("handles batch matchIndices on empty, normal, emoji, NUL, and >8KB batches", () => {
    assert.deepEqual(ph.matchIndices([], "ㄱ"), []);
    assert.deepEqual(ph.matchIndices(["가", "나"], ""), [0, 1]);
    const items = ["맛있는 사과", "바나나", "😀 서귀포\0여행", "사과 주스", "iPhone 케이스"];
    assert.deepEqual(ph.matchIndices(items, "ㅅㄱ"), [0, 2, 3]);
    assert.deepEqual(ph.matchIndices(items, "iphone ㅋ"), [4]);

    const largeItems = Array.from({ length: 1500 }, (_, i) =>
      i % 250 === 7 ? `특별 사과 항목 ${i}` : `일반 항목 내용 문자열 ${i}`,
    );
    assert.deepEqual(ph.matchIndices(largeItems, "ㅅㄱ"), [7, 257, 507, 757, 1007, 1257]);
  });
});

describe("polyhangul browser and inline entries", () => {
  it("guards uninitialized browser calls and works with initSync and init", async () => {
    assert.throws(() => browserEntry.josa("사과", "을/를"), /초기화/);

    const wasmBytes = readFileSync(new URL("../dist/polyhangul.wasm", import.meta.url));
    browserEntry.initSync(wasmBytes);
    assert.equal(browserEntry.josa("사과", "을/를"), "사과를");
    assert.equal(browserEntry.romanize("신라"), "silla");
    assert.deepEqual(browserEntry.matchIndices(["사과", "포도"], "ㅅㄱ"), [0]);

    // Idempotent second init
    await browserEntry.init(new WebAssembly.Module(wasmBytes));
    assert.equal(browserEntry.pronounce("국물"), "궁물");
  });

  it("loads synchronously from inline base64 entry", async () => {
    assert.equal(inlineEntry.josa("서울(Seoul)", "으로/로"), "서울(Seoul)로");
    assert.equal(inlineEntry.disassemble("값이"), "ㄱㅏㅂㅅㅇㅣ");
    assert.deepEqual(inlineEntry.findAll("가나가나", "ㄱㄴ"), [
      { start: 0, end: 2 },
      { start: 2, end: 4 },
    ]);
    await inlineEntry.init();
    assert.equal(inlineEntry.numberToHangul(101_000_000), "일억 백만");
  });
});
