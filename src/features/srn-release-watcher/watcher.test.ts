import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { evaluateSrnCompliance, renderSrnWatchMarkdown, type OpdReleaseEntry } from "./watcher.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");

describe("srn-release-watcher (PH-0107)", () => {
  test("classifies all 23 real Mempawah OPDs into SRN readiness & release-lag tiers", () => {
    const raw = JSON.parse(
      readFileSync(
        resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json"),
        "utf-8",
      ),
    ) as { opds: OpdReleaseEntry[] };
    const r = evaluateSrnCompliance(raw.opds, 2026);
    expect(r.counts.totalOpds).toBe(23);
    expect(r.counts.kritisTertinggal).toBe(8);
    expect(r.counts.patuhSiapSrn).toBeGreaterThanOrEqual(10);
    expect(renderSrnWatchMarkdown(r)).toContain("KRITIS_TERTINGGAL_GT12BLN");
  });
});
