import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { buildFiscalOutcomeAlignment, renderFiscalAlignmentMarkdown, type DjpkSeriesRow } from "./analyzer.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");

describe("fiscal-outcome-analyzer (PH-0035D)", () => {
  test("computes real DJPK 2020-2026 fiscal shifts and BPKAD data gaps with RISK-07 guardrail", () => {
    const djpk = JSON.parse(
      readFileSync(
        resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.json"),
        "utf-8",
      ),
    ) as { summary_series_2020_2026: DjpkSeriesRow[] };
    const r = buildFiscalOutcomeAlignment({
      djpkSeries: djpk.summary_series_2020_2026,
      bpkadProfile: { year_range_profiled: [2019, 2023], dssd_indicators_total: 100, dssd_indicators_non_zero: 40 },
      rpjmdLiveIds: ["rpjmd.01", "rpjmd.21"],
    });
    expect(r.fiscalSignals.pad2025Miliar).not.toBeNull();
    expect(r.bpkadDataHealth.rpjmdIpKdVerified).toBe(false);
    expect(r.bpkadDataHealth.gaps.length).toBeGreaterThanOrEqual(2);
    expect(renderFiscalAlignmentMarkdown(r)).toContain("RISK-07");
  });
});
