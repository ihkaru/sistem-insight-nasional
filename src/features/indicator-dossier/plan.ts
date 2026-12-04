import { findCandidates, loadEntries } from "./match.ts";
import { AUTO_BEGIN, AUTO_END, PLACEHOLDER, fileName, renderAutoBlock, renderDossier } from "./render.ts";
import { parseRpjmd } from "../../shared/rpjmd.ts";
import type { Candidate, DossierStatus, Indicator } from "./types.ts";

export interface PlanInput {
  rpjmdMarkdown: string;
  catalog: unknown;
  aliases: Record<string, string[]>;
  /** Indicator names filled first. Every name must exist in the RPJMD table. */
  prioritas?: string[];
  /** Existing files in the dossier folder, name -> content. */
  existing: Record<string, string>;
}

export interface Plan {
  files: Record<string, string>;
  orphans: string[];
  indicators: Indicator[];
}

const STATUS_RE = /^status: (kerangka|terisi)$/m;
const NAMED_RE = /^\d{2}-.+\.md$/;

export const readStatus = (content: string | undefined): DossierStatus => (content?.match(STATUS_RE)?.[1] as DossierStatus) ?? "kerangka";

/** Replace only the auto block of an existing dossier. Front matter status and the expert zone are kept verbatim. */
export function mergeDossier(existing: string, indicator: Indicator, candidates: Candidate[], priority = false): string {
  const start = existing.indexOf(AUTO_BEGIN);
  const end = existing.indexOf(AUTO_END);
  if (start < 0 || end < start) return renderDossier(indicator, candidates, readStatus(existing), priority);
  return existing.slice(0, start) + renderAutoBlock(indicator, candidates, priority) + existing.slice(end + AUTO_END.length);
}

export function renderIndex(rows: { indicator: Indicator; candidates: number; status: DossierStatus; priority: boolean }[]): string {
  const bps = rows.filter((r) => r.indicator.bps).length;
  const withCand = rows.filter((r) => r.candidates > 0).length;
  const filled = rows.filter((r) => r.status === "terisi").length;
  const first = rows.filter((r) => r.priority).length;
  const lines = [
    "# Dosier Indikator RPJMD Kab. Mempawah 2025–2029",
    "",
    "> Berkas ini dibangkitkan oleh `bun run dossier:generate`. Jangan edit dengan tangan. Isi bagian pakar pada tiap dosier, bukan di sini.",
    "",
    `Total **${rows.length}** indikator Tabel 3.3 RPJMD. Kolom pengampu menyebut BPS pada **${bps}** indikator, **${withCand}** punya kandidat variabel WebAPI BPS, **${filled}** dosier berstatus terisi, **${first}** masuk gelombang pertama.`,
    "",
    "| No | Indikator | Tingkat | BPS di pengampu | Kandidat WebAPI | Gelombang | Status |",
    "|---:|---|---|:-:|:-:|:-:|---|",
    ...rows.map((r) => `| ${r.indicator.nomor} | [${r.indicator.nama}](${fileName(r.indicator)}) | ${r.indicator.level} | ${r.indicator.bps ? "ya" : "tidak"} | ${r.candidates} | ${r.priority ? "1" : "-"} | ${r.status} |`),
    "",
  ];
  return lines.join("\n");
}

/** Pure planning step: what the dossier folder should contain given the inputs. No I/O. */
export function buildPlan(input: PlanInput): Plan {
  const indicators = parseRpjmd(input.rpjmdMarkdown);
  const entries = loadEntries(input.catalog);
  const files: Record<string, string> = {};
  const rows: { indicator: Indicator; candidates: number; status: DossierStatus; priority: boolean }[] = [];
  const first = new Set(input.prioritas ?? []);
  const known = new Set(indicators.map((i) => i.nama));
  const unknown = [...first].filter((n) => !known.has(n));
  if (unknown.length) throw new Error(`prioritas memuat indikator yang tidak ada di RPJMD: ${unknown.join(", ")}`);
  for (const indicator of indicators) {
    const candidates = findCandidates(indicator, entries, input.aliases);
    const name = fileName(indicator);
    const prior = input.existing[name];
    const priority = first.has(indicator.nama);
    files[name] = prior === undefined ? renderDossier(indicator, candidates, "kerangka", priority) : mergeDossier(prior, indicator, candidates, priority);
    rows.push({ indicator, candidates: candidates.length, status: readStatus(files[name]), priority });
  }
  files["README.md"] = renderIndex(rows);
  const orphans = Object.keys(input.existing).filter((n) => NAMED_RE.test(n) && !(n in files));
  return { files, orphans, indicators };
}

/** Problems that make a dossier untrustworthy: claiming `terisi` while placeholders remain. */
export function validateFilled(files: Record<string, string>): string[] {
  const problems: string[] = [];
  for (const [name, content] of Object.entries(files)) {
    if (!NAMED_RE.test(name)) continue;
    if (!STATUS_RE.test(content)) problems.push(`${name}: front matter tanpa status valid`);
    if (readStatus(content) === "terisi" && content.includes(PLACEHOLDER)) problems.push(`${name}: berstatus terisi tetapi masih ada ${PLACEHOLDER}`);
  }
  return problems;
}
