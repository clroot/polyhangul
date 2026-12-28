import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { brotliCompressSync, gzipSync } from "node:zlib";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const pkgDir = path.resolve(__dirname, "..");
const repoRoot = path.resolve(pkgDir, "../..");
const distDir = path.join(pkgDir, "dist");
const rawWasm = path.join(repoRoot, "target/wasm32-unknown-unknown/wasm/polyhangul_wasm.wasm");
const outWasm = path.join(distDir, "polyhangul.wasm");
const inlineTs = path.join(pkgDir, "src/wasm-inline.generated.ts");

execFileSync(
  "cargo",
  ["build", "--profile", "wasm", "--target", "wasm32-unknown-unknown", "--package", "polyhangul-wasm"],
  {
    cwd: repoRoot,
    stdio: "inherit",
    env: {
      ...process.env,
      CARGO_TARGET_DIR: path.join(repoRoot, "target"),
    },
  },
);

mkdirSync(distDir, { recursive: true });

let usedWasmOpt = false;
try {
  execFileSync("wasm-opt", ["--version"], { stdio: "ignore" });
  execFileSync(
    "wasm-opt",
    ["-Oz", "--enable-bulk-memory", "--enable-nontrapping-float-to-int", "-o", outWasm, rawWasm],
    { stdio: "inherit" },
  );
  usedWasmOpt = true;
} catch {
  copyFileSync(rawWasm, outWasm);
}

const bytes = readFileSync(outWasm);
const base64 = bytes.toString("base64");
writeFileSync(
  inlineTs,
  `// 이 파일은 scripts/build-wasm.mjs가 생성한다.\nexport const WASM_BASE64: string = "${base64}";\n`,
);

const gz = gzipSync(bytes, { level: 9 }).length;
const br = brotliCompressSync(bytes).length;
console.log(
  `polyhangul.wasm (${usedWasmOpt ? "wasm-opt -Oz" : "no wasm-opt"}): ${bytes.length} B raw, ${gz} B gzip, ${br} B brotli`,
);
