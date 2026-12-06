import { describe, expect, test } from "bun:test";
import { resolve } from "node:path";
import { buildExpertContextIndex, parseDossierMarkdown, resolveContextForQuery } from "./resolver.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");

describe("expert-context-resolver (PH-0033)", () => {
  test("indexes all 26 real dossiers and enforces EA-10 guardrail on kerangka dossiers", () => {
    const idx = buildExpertContextIndex(
      resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator"),
      resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan"),
    );
    expect(idx.totalDossiers).toBe(26);
    expect(idx.fieldExpertDocs.length).toBeGreaterThanOrEqual(3);
    const ipm = resolveContextForQuery(idx, "rpjmd.08");
    expect(ipm?.indicatorName).toContain("Indeks Pembangunan Manusia");
    expect(ipm?.priorityWave1).toBe(true);
    expect(ipm?.causalClaimsAllowed).toBe(false);
    expect(ipm?.epistemicGuardrail).toContain("EA-10");
  });

  test("unlocks expert context when dossier is genuinely filled (status: terisi + real notes)", () => {
    const filled = parseDossierMarkdown(
      "21-pertumbuhan-ekonomi.md",
      `---\nnomor: 21\nindikator: Pertumbuhan Ekonomi\nstatus: terisi\n---\n\n**Prioritas pengisian:** ya\n\n## Bagian Pakar\n\nLPE 2025 sebesar 8,24% didorong aktivitas smelter SGAR di sektor industri pengolahan.\nKeterbatasan: angka Q1 2026 bersifat sangat sementara (**) dan dapat direvisi pada rilis berikutnya.\n`,
    );
    expect(filled.expertNotesFilled).toBe(true);
    expect(filled.causalClaimsAllowed).toBe(true);
  });
});
