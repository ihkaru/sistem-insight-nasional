#!/usr/bin/env bun
/**
 * Deterministic UI Component Modularity Gate (UI-01):
 * Enforces strict <= 300 lines per UI source file (.svelte, .ts, .js, .css, .html)
 * under crates/sin-server/resources/ and crates/sin-server/public/ (excluding compiled public/build/).
 * Runs offline, deterministically, in <50ms inside pre-commit & `bun run check:all`.
 */

import { readdirSync, readFileSync, statSync } from "node:fs";
import { extname, join, relative } from "node:path";

const ROOT = process.cwd();
const MAX_LINES = 300;
const ALLOWED_EXTS = new Set([".svelte", ".ts", ".tsx", ".js", ".mjs", ".css", ".html"]);
const SCAN_DIRS = [
  join(ROOT, "crates/sin-server/resources"),
  join(ROOT, "crates/sin-server/public"),
];
const IGNORED_SEGMENTS = new Set(["build", "node_modules", ".vite", "dist"]);

interface Violation {
  file: string;
  lines: number;
}

function walk(dir: string, out: string[]): void {
  let entries: string[];
  try {
    entries = readdirSync(dir);
  } catch {
    return;
  }
  for (const name of entries) {
    if (IGNORED_SEGMENTS.has(name)) continue;
    const full = join(dir, name);
    const st = statSync(full);
    if (st.isDirectory()) {
      walk(full, out);
    } else if (st.isFile() && ALLOWED_EXTS.has(extname(name).toLowerCase())) {
      out.push(full);
    }
  }
}

const files: string[] = [];
for (const dir of SCAN_DIRS) {
  walk(dir, files);
}
files.sort();

const violations: Violation[] = [];
let maxObserved = 0;

for (const file of files) {
  const raw = readFileSync(file, "utf-8");
  const lines = raw.length === 0 ? 0 : raw.split(/\r?\n/).length;
  if (lines > maxObserved) maxObserved = lines;
  if (lines > MAX_LINES) {
    violations.push({ file: relative(ROOT, file), lines });
  }
}

if (violations.length > 0) {
  console.error(
    `UI Modularity Gate FAILED: ${violations.length} file(s) exceed ${MAX_LINES} lines (decompose into smaller components):`
  );
  for (const v of violations) {
    console.error(`  - ${v.file}: ${v.lines} lines (limit <= ${MAX_LINES})`);
  }
  process.exit(1);
}

console.log(
  `UI Modularity Gate PASS: ${files.length} UI source files checked (max ${maxObserved}/${MAX_LINES} lines, 0 violations).`
);
