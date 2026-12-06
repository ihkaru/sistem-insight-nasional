import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative, resolve } from "node:path";

/**
 * Deterministic Vertical Slice Architecture (VSA) boundary linter (`PH-0024`).
 * Enforces GEMINI.md §4: direct cross-slice imports under `src/features/<slice>/` are forbidden.
 * Slices may only import files within their own slice or shared contracts under `src/shared/`.
 */
const ROOT = resolve(import.meta.dir, "..");
const FEATURES_DIR = join(ROOT, "src", "features");

function walkTsFiles(dir: string): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(dir)) {
    const full = join(dir, entry);
    const st = statSync(full);
    if (st.isDirectory()) {
      out.push(...walkTsFiles(full));
    } else if (entry.endsWith(".ts") || entry.endsWith(".tsx")) {
      out.push(full);
    }
  }
  return out;
}

const IMPORT_RE =
  /(?:import|export)\s+(?:type\s+)?(?:[^"'()]*?\s+from\s+)?["']([^"']+)["']|import\(\s*["']([^"']+)["']\s*\)/g;

const violations: string[] = [];
let filesChecked = 0;

for (const slice of readdirSync(FEATURES_DIR)) {
  const sliceDir = join(FEATURES_DIR, slice);
  if (!statSync(sliceDir).isDirectory()) continue;

  for (const file of walkTsFiles(sliceDir)) {
    filesChecked++;
    const content = readFileSync(file, "utf8");
    const relFile = relative(ROOT, file);
    for (const m of content.matchAll(IMPORT_RE)) {
      const spec = m[1] || m[2] || "";
      if (!spec.startsWith(".")) continue;
      const targetAbs = resolve(file, "..", spec);
      const targetRel = relative(FEATURES_DIR, targetAbs);
      // If resolved target is inside src/features/ (does not start with "..")
      if (!targetRel.startsWith("..")) {
        const targetSlice = targetRel.split(/[\\/]/)[0];
        if (targetSlice && targetSlice !== slice) {
          violations.push(
            `${relFile}: forbidden cross-slice import "${spec}" (${slice} -> ${targetSlice}); route via src/shared/ contracts instead`,
          );
        }
      }
    }
  }
}

if (violations.length > 0) {
  console.error(`VSA Boundary Linter FAILED (${violations.length} violation(s) across ${filesChecked} files):`);
  for (const v of violations) console.error(`  - ${v}`);
  process.exit(1);
}

console.log(`VSA Boundary Linter PASS: ${filesChecked} TypeScript files checked, 0 cross-slice violations.`);
