import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";

/**
 * Vertical Slice: expert-context-resolver (PH-0033)
 * Deterministically indexes indicator dossiers (`dosier-indikator/*.md`) and field-expert notes
 * (`pakar-lapangan/*.md`) to bind verified methodological context before analytical synthesis.
 * Enforces EA-10: a dossier still in `kerangka` status cannot authorize causal claims.
 */

export type DossierStatus = "kerangka" | "terisi" | "unknown";

export interface ResolvedDossierContext {
  nomor: number;
  fileName: string;
  indicatorName: string;
  status: DossierStatus;
  priorityWave1: boolean;
  pengampu: string;
  expertNotesFilled: boolean;
  expertSectionSnippet: string;
  causalClaimsAllowed: boolean;
  epistemicGuardrail: string;
}

export interface ExpertContextIndex {
  schemaVersion: "1.0.0";
  phaseId: "PH-0033";
  totalDossiers: number;
  filledDossiers: number;
  skeletonDossiers: number;
  fieldExpertDocs: string[];
  dossiers: ResolvedDossierContext[];
}

const TEMPLATE_PLACEHOLDER_PATTERNS = [
  "diisi bps mempawah. generator tidak menimpa bagian ini",
  "ubah `status` di atas menjadi `terisi`",
  "belum diisi",
  "todo",
];

export function parseDossierMarkdown(fileName: string, content: string): ResolvedDossierContext {
  const fmMatch = content.match(/^---\s*\n([\s\S]*?)\n---/);
  let nomor = 0;
  let indicatorName = fileName.replace(/\.md$/, "");
  let status: DossierStatus = "unknown";

  if (fmMatch) {
    for (const line of fmMatch[1].split(/\r?\n/)) {
      const mNo = line.match(/^nomor:\s*(\d+)/);
      if (mNo) nomor = Number(mNo[1]);
      const mInd = line.match(/^indikator:\s*(.+)$/);
      if (mInd) indicatorName = mInd[1].trim().replace(/^["']|["']$/g, "");
      const mSt = line.match(/^status:\s*(.+)$/);
      if (mSt) {
        const s = mSt[1].trim().toLowerCase();
        status = s === "terisi" ? "terisi" : s === "kerangka" ? "kerangka" : "unknown";
      }
    }
  }

  const priorityWave1 = /\*\*Prioritas pengisian:\*\*\s*ya/i.test(content);
  const pengampuMatch = content.match(/\*\*Pengampu data[^:]*:\*\*\s*(.+)/);
  const pengampu = pengampuMatch ? pengampuMatch[1].trim() : "-";

  const expertSplit = content.split(/^##\s+Bagian Pakar\b.*$/m);
  const expertRaw = expertSplit.length > 1 ? expertSplit[1].trim() : "";
  const expertCleanLines = expertRaw
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter((l) => l.length > 0 && !l.startsWith("#") && !l.startsWith("<!--"));
  const meaningfulLines = expertCleanLines.filter((l) => {
    const low = l.toLowerCase();
    return !TEMPLATE_PLACEHOLDER_PATTERNS.some((p) => low.includes(p));
  });

  const expertNotesFilled = status === "terisi" && meaningfulLines.length >= 2;
  const causalClaimsAllowed = expertNotesFilled;
  const epistemicGuardrail = causalClaimsAllowed
    ? "Dosier berstatus `terisi` oleh pakar; klaim tetap wajib menyertakan RSE/CI & batas metodologi."
    : "EA-10 AKTIF: Dosier masih berstatus `kerangka` (belum diisi pakar BPS Mempawah) — keluaran dibatasi deskriptif T1 (tren, selisih target, & caveat data) tanpa klaim sebab-akibat.";

  return {
    nomor,
    fileName,
    indicatorName,
    status,
    priorityWave1,
    pengampu,
    expertNotesFilled,
    expertSectionSnippet: meaningfulLines.slice(0, 3).join(" ").slice(0, 280),
    causalClaimsAllowed,
    epistemicGuardrail,
  };
}

export function buildExpertContextIndex(
  dosierDir: string,
  pakarDir: string,
): ExpertContextIndex {
  const dossiers: ResolvedDossierContext[] = [];
  if (existsSync(dosierDir)) {
    for (const f of readdirSync(dosierDir).sort()) {
      if (!f.endsWith(".md") || f.toLowerCase() === "readme.md") continue;
      const content = readFileSync(join(dosierDir, f), "utf-8");
      dossiers.push(parseDossierMarkdown(f, content));
    }
  }
  dossiers.sort((a, b) => a.nomor - b.nomor || a.fileName.localeCompare(b.fileName));

  const fieldExpertDocs: string[] = [];
  if (existsSync(pakarDir)) {
    for (const f of readdirSync(pakarDir).sort()) {
      if (f.endsWith(".md") || f.endsWith(".json")) {
        fieldExpertDocs.push(basename(f));
      }
    }
  }

  const filledDossiers = dossiers.filter((d) => d.expertNotesFilled).length;
  return {
    schemaVersion: "1.0.0",
    phaseId: "PH-0033",
    totalDossiers: dossiers.length,
    filledDossiers,
    skeletonDossiers: dossiers.length - filledDossiers,
    fieldExpertDocs,
    dossiers,
  };
}

export function resolveContextForQuery(
  index: ExpertContextIndex,
  query: string,
): ResolvedDossierContext | null {
  const q = query.trim().toLowerCase();
  if (!q) return null;
  const numMatch = q.match(/^rpjmd\.0*(\d+)$/);
  if (numMatch) {
    const n = Number(numMatch[1]);
    return index.dossiers.find((d) => d.nomor === n) ?? null;
  }
  return (
    index.dossiers.find(
      (d) =>
        d.indicatorName.toLowerCase().includes(q) ||
        d.fileName.toLowerCase().includes(q),
    ) ?? null
  );
}
