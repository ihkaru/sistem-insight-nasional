import { assembleDeck } from "./assemble.ts";
import type { CalendarFile, DeckInputs } from "./types.ts";
import type { DeckModel } from "../analyze/model.ts";

export const PATHS = {
  model: "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/deck-model.json",
  calendar: "docs/references/00-index/kalender-tenggat.json",
  template: "src/features/insight-deck/render/vendor/template-swiss.html",
  motion: "src/features/insight-deck/render/vendor/motion.min.js",
  output: "prototype/deck-indikator-strategis/index.html",
  motionOutput: "prototype/deck-indikator-strategis/assets/motion.min.js",
} as const;

/** Minimal file access so the build and the staleness check run against memory in tests. */
export interface DeckFs {
  read(relativePath: string): string | null;
  write(relativePath: string, text: string): void;
}

function required(fs: DeckFs, rel: string): string {
  const text = fs.read(rel);
  if (text === null) throw new Error(`Berkas wajib tidak ditemukan: ${rel}`);
  return text;
}

export function loadInputs(fs: DeckFs): DeckInputs {
  const calendarText = fs.read(PATHS.calendar);
  return {
    model: JSON.parse(required(fs, PATHS.model)) as DeckModel,
    calendar: calendarText === null ? null : (JSON.parse(calendarText) as CalendarFile),
    template: required(fs, PATHS.template),
  };
}

/** Expected content of every generated file, keyed by repo-relative path. */
export function expectedFiles(fs: DeckFs): Record<string, string> {
  return {
    [PATHS.output]: assembleDeck(loadInputs(fs)),
    [PATHS.motionOutput]: required(fs, PATHS.motion),
  };
}

export function buildDeck(fs: DeckFs): string[] {
  const files = expectedFiles(fs);
  for (const [rel, text] of Object.entries(files)) fs.write(rel, text);
  return Object.keys(files);
}

export interface CheckResult {
  ok: boolean;
  problems: string[];
}

export function compareFile(current: string | null, expected: string): "ok" | "basi" | "belum-ada" {
  if (current === null) return "belum-ada";
  return current === expected ? "ok" : "basi";
}

export function checkDeck(fs: DeckFs): CheckResult {
  const problems: string[] = [];
  for (const [rel, expected] of Object.entries(expectedFiles(fs))) {
    const state = compareFile(fs.read(rel), expected);
    if (state !== "ok") problems.push(`${rel}: ${state === "belum-ada" ? "belum ada" : "basi terhadap model, kalender, atau template"}`);
  }
  return { ok: problems.length === 0, problems };
}
