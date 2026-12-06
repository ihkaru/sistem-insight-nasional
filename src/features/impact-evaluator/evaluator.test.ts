import { describe, expect, test } from "bun:test";
import { comparePrePostImpact, renderImpactDeltaMarkdown, type ImpactMetricsSnapshot } from "./evaluator.ts";

describe("impact-evaluator (PH-0056)", () => {
  test("measures objective pre- vs post-pembinaan deltas accurately", () => {
    const pre: ImpactMetricsSnapshot = {
      snapshotDate: "2026-12-06",
      label: "Pra",
      totalOpds: 23,
      staleOpdsLe2023: 8,
      lk01FilledOpds: 19,
      xlsLegacyFileCount: 50,
      dssdNonZeroPct: 43.6,
      rpjmdVerifiedCount: 16,
      rpjmdTotalCount: 26,
      liveFlaggedRows: 29815,
      epssReadyIndicators: 38,
      epssTotalIndicators: 38,
    };
    const post: ImpactMetricsSnapshot = {
      ...pre,
      snapshotDate: "2027-06-30",
      label: "Pasca Q2 2027",
      staleOpdsLe2023: 2,
      lk01FilledOpds: 23,
      xlsLegacyFileCount: 10,
      dssdNonZeroPct: 68.4,
      rpjmdVerifiedCount: 24,
      liveFlaggedRows: 12000,
    };
    const report = comparePrePostImpact(pre, post);
    expect(report.overallVerdict).toBe("membaik_terukur");
    expect(report.deltas.staleOpdsChange).toBe(-6);
    expect(report.deltas.lk01OpdsChange).toBe(4);
    expect(report.deltas.xlsLegacyReductionPct).toBe(80);
    expect(report.deltas.dssdFillPctPointDelta).toBe(24.8);
    expect(report.deltas.anomalyRowsReductionPct).toBe(59.8);
    expect(renderImpactDeltaMarkdown(report)).toContain("membaik_terukur");
  });
});
