import { mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync, existsSync } from "node:fs";
import { join } from "node:path";
import { buildPlan, validateFilled } from "./plan.ts";

const RPJMD = "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/rpjmd-2025-2029-target-indikator-kem-ppkf.md";
const CATALOG = "docs/references/05-standar-teknis-interoperabilitas/webapi-bps-katalog-6104.json";
const OUT = "docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator";
const ALIASES = `${OUT}/alias-indikator.json`;

const root = process.cwd();
const read = (rel: string) => readFileSync(join(root, rel), "utf-8");

function readExisting(): Record<string, string> {
  const dir = join(root, OUT);
  if (!existsSync(dir)) return {};
  return Object.fromEntries(readdirSync(dir).filter((n) => n.endsWith(".md")).map((n) => [n, readFileSync(join(dir, n), "utf-8")]));
}

function loadPlan() {
  const config = existsSync(join(root, ALIASES)) ? JSON.parse(read(ALIASES)) : {};
  return buildPlan({ rpjmdMarkdown: read(RPJMD), catalog: JSON.parse(read(CATALOG)), aliases: config.aliases ?? {}, prioritas: config.prioritas ?? [], existing: readExisting() });
}

function generate(): number {
  const plan = loadPlan();
  mkdirSync(join(root, OUT), { recursive: true });
  for (const name of plan.orphans) rmSync(join(root, OUT, name));
  for (const [name, content] of Object.entries(plan.files)) writeFileSync(join(root, OUT, name), content);
  console.log(`dossier: ${plan.indicators.length} indikator ditulis, ${plan.orphans.length} berkas yatim dihapus`);
  return 0;
}

function check(): number {
  const plan = loadPlan();
  const existing = readExisting();
  const problems: string[] = [];
  for (const [name, content] of Object.entries(plan.files)) {
    if (!(name in existing)) problems.push(`${name}: belum dibuat (jalankan bun run dossier:generate)`);
    else if (existing[name] !== content) problems.push(`${name}: bagian otomatis basi (jalankan bun run dossier:generate)`);
  }
  for (const name of plan.orphans) problems.push(`${name}: berkas yatim, indikatornya tidak ada di RPJMD`);
  problems.push(...validateFilled(existing));
  if (problems.length) {
    console.error(problems.join("\n"));
    return 1;
  }
  console.log(`dossier: OK (${plan.indicators.length} indikator)`);
  return 0;
}

const cmd = process.argv[2];
if (cmd === "generate") process.exit(generate());
else if (cmd === "check") process.exit(check());
else {
  console.error("usage: bun run src/features/indicator-dossier/cli.ts <generate|check>");
  process.exit(2);
}
