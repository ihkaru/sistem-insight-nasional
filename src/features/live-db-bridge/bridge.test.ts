import { describe, expect, test } from "bun:test";
import type { SinRunner } from "../../shared/sin-client.ts";
import { buildLiveBridgeSnapshot } from "./bridge.ts";

describe("live-db-bridge (PH-0031D)", () => {
  test("maps live RPJMD realizations, applies scale conversion, and builds PDRB Q1 benchmark", () => {
    const stubRunner: SinRunner = (args) => {
      if (args[0] === "doctor") {
        return {
          overall_status: "agent_ready",
          summary: { passed_checks: 29, total_checks: 29, total_observations_current: 269047, total_indicators: 4427 },
        };
      }
      if (args[0] === "anomalies") {
        return { total_flagged_rows: 29815, total_flagged_indicators: 516, by_flag: [{ flag: "a", rows: 1, indicators: 1 }], rows: [] };
      }
      const indIdx = args.indexOf("--indicator");
      const ind = indIdx >= 0 ? args[indIdx + 1] : "";
      if (ind === "bps.6100.v243") {
        return {
          observations: [
            {
              obs_id: "o-pmdn",
              indicator_id: ind,
              indicator_name: "Realisasi Investasi PMDN",
              ref_area_code: "6104",
              time_period: "2025",
              obs_value: 4088038.48,
              obs_value_text: null,
              unit: "Juta Rupiah",
              attributes: { facets: { frequency: "annual", measure_type: "level" } },
            },
          ],
        };
      }
      if (ind === "dssd.2.11.000004") {
        return {
          observations: [
            {
              obs_id: "o-iklh",
              indicator_id: ind,
              indicator_name: "Data Capaian IKLH Per tahun",
              ref_area_code: "6104",
              time_period: "2025",
              obs_value: 67.3,
              obs_value_text: null,
              unit: "Poin",
              attributes: { facets: { frequency: "annual", measure_type: "index" } },
            },
          ],
        };
      }
      if (ind === "bps.6100.v443") {
        const isAdhb = args.includes("price_basis=ADHB");
        return {
          observations: [
            {
              obs_id: isAdhb ? "o-adhb" : "o-adhk",
              indicator_id: ind,
              indicator_name: "PDRB Triwulanan",
              ref_area_code: "6104",
              time_period: "2026 Triwulan I",
              obs_value: isAdhb ? 3604.96 : 1770.29,
              obs_value_text: null,
              unit: "Miliar Rupiah",
              attributes: { facets: { price_basis: isAdhb ? "ADHB" : "ADHK" } },
            },
          ],
        };
      }
      if (ind === "bps.6100.v445") {
        return {
          observations: [
            {
              obs_id: "o-yoy",
              indicator_id: ind,
              indicator_name: "Laju Pertumbuhan PDRB",
              ref_area_code: "6104",
              time_period: "2026 Triwulan I",
              obs_value: 8.25,
              obs_value_text: null,
              unit: "Persen",
              attributes: { facets: { growth_basis: "yoy" } },
            },
          ],
        };
      }
      return { observations: [] };
    };

    const snap = buildLiveBridgeSnapshot(stubRunner);
    expect(snap.doctorSummary.passedChecks).toBe(29);
    const iklh = snap.rpjmdRealizations.find((r) => r.rpjmdId === "rpjmd.19");
    expect(iklh?.latestValue).toBe(67.3);
    const pmdn = snap.rpjmdRealizations.find((r) => r.rpjmdId === "rpjmd.24");
    expect(pmdn?.latestValue).toBe(4.088);
    expect(snap.pdrbLatestQuarter.rows).toHaveLength(1);
    expect(snap.pdrbLatestQuarter.rows[0].adhbMiliar).toBe(3604.96);
    expect(snap.pdrbLatestQuarter.rows[0].adhkMiliar).toBe(1770.29);
    expect(snap.pdrbLatestQuarter.rows[0].yoyGrowthPct).toBe(8.25);
  });
});
