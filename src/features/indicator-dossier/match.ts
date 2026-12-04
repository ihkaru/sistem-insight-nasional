import type { Candidate, Indicator } from "./types.ts";

const STOPWORDS = new Set(["dan", "di", "yang", "per", "atau", "dari", "ke", "dengan", "untuk", "menurut", "rata", "pada"]);
const MIN_OVERLAP = 2;
const MIN_COVERAGE = 0.75;
const MAX_CANDIDATES = 5;

export interface CatalogEntry {
  id: string;
  title: string;
  unit: string | null;
  kind: Candidate["kind"];
}

export const tokenize = (text: string): Set<string> =>
  new Set(
    text
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, " ")
      .split(" ")
      .filter((t) => t.length > 1 && !STOPWORDS.has(t)),
  );

function scorePhrase(phrase: string, entries: CatalogEntry[]): Candidate[] {
  const want = tokenize(phrase);
  if (want.size === 0) return [];
  const out: Candidate[] = [];
  for (const e of entries) {
    const have = tokenize(e.title);
    let overlap = 0;
    for (const t of want) if (have.has(t)) overlap++;
    const coverage = overlap / want.size;
    if (overlap < MIN_OVERLAP || coverage < MIN_COVERAGE) continue;
    out.push({ kind: e.kind, id: e.id, title: e.title, unit: e.unit, score: Math.round(coverage * 100) / 100 });
  }
  return out;
}

export function loadEntries(catalog: any): CatalogEntry[] {
  const vars = (catalog.var ?? []).map((v: any) => ({ id: String(v.var_id), title: String(v.title ?? ""), unit: v.unit ?? null, kind: "variabel" as const }));
  const tables = (catalog.statictable ?? []).map((t: any) => ({ id: String(t.table_id), title: String(t.title ?? ""), unit: null, kind: "tabel-statis" as const }));
  return [...vars, ...tables];
}

/**
 * Candidate BPS WebAPI variables/tables for an indicator, by token coverage of the indicator name.
 * Candidates are leads for the BPS expert to validate. They are not a confirmed mapping.
 */
export function findCandidates(indicator: Indicator, entries: CatalogEntry[], aliases: Record<string, string[]> = {}): Candidate[] {
  const phrases = [indicator.nama, ...(aliases[indicator.nama] ?? [])];
  const best = new Map<string, Candidate>();
  for (const phrase of phrases) {
    for (const c of scorePhrase(phrase, entries)) {
      const key = `${c.kind}:${c.id}`;
      if (!best.has(key) || best.get(key)!.score < c.score) best.set(key, c);
    }
  }
  const scored = [...best.values()];
  scored.sort((a, b) => b.score - a.score || a.title.length - b.title.length || a.id.localeCompare(b.id));
  return scored.slice(0, MAX_CANDIDATES);
}
