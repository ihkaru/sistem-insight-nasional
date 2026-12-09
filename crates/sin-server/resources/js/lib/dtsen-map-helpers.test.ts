import { describe, expect, test } from "bun:test";
import type { DtsenPriorityVillageRow } from "./welfare-live-types";
import {
  MEMPAWAH_BOUNDS,
  MEMPAWAH_MAX_BOUNDS,
  buildFillExpression,
  computeColorScale,
  formatMetricValue,
  getMetricValue,
  getOfflineBaseStyle,
  parsePrioritasNum,
  resolveColorForValue,
  type DtsenMapMetricId,
} from "./dtsen-map-helpers";

function sampleRow(overrides: Partial<DtsenPriorityVillageRow> = {}): DtsenPriorityVillageRow {
  return {
    bps_code: "6104080001",
    kecamatan: "JONGKAT",
    desa: "SUNGAI NIPAH",
    prioritas: "Prioritas 2",
    keluarga: 120,
    penduduk: 410,
    belum_program: 12,
    rtlh: 25,
    belum_pangan: 64,
    belum_pkh: 50,
    usia_produktif_nganggur: 70,
    memiliki_usaha: 9,
    wilkerstat_kk: 1324,
    sls_count: 24,
    desil1_rate_pct: 9.1,
    ...overrides,
  };
}

describe("dtsen-map-helpers", () => {
  test("computeColorScale produces strictly ascending stops even on constant/zero data", () => {
    const allZero = Array.from({ length: 10 }, (_, idx) =>
      sampleRow({ bps_code: `61040800${idx}`, belum_program: 0, desil1_rate_pct: 0, rtlh: 0 })
    );
    const metrics: DtsenMapMetricId[] = [
      "rate_pct",
      "keluarga",
      "belum_program",
      "rtlh",
      "belum_pangan",
    ];
    for (const m of metrics) {
      const { stops, legend } = computeColorScale(allZero, m);
      expect(stops.length).toBeGreaterThanOrEqual(2);
      expect(legend.length).toBe(stops.length);
      for (let i = 1; i < stops.length; i++) {
        expect(stops[i][0]).toBeGreaterThan(stops[i - 1][0]);
      }
    }
  });

  test("computeColorScale handles empty villages safely with >= 2 ascending stops", () => {
    const { stops } = computeColorScale([], "rate_pct");
    expect(stops.length).toBeGreaterThanOrEqual(2);
    expect(stops[1][0]).toBeGreaterThan(stops[0][0]);
  });

  test("buildFillExpression guards null feature-state and coerces numeric interpolate input", () => {
    const { stops } = computeColorScale(
      [
        sampleRow({ desil1_rate_pct: 2.5 }),
        sampleRow({ desil1_rate_pct: 7.4 }),
        sampleRow({ desil1_rate_pct: 17.1 }),
      ],
      "rate_pct"
    );
    const expr = buildFillExpression("rate_pct", stops) as any[];
    expect(expr[0]).toBe("case");
    expect(expr[1]).toEqual(["==", ["feature-state", "metricVal"], null]);
    expect(expr[3][0]).toBe("interpolate");
    expect(expr[3][2]).toEqual(["to-number", ["feature-state", "metricVal"], -1]);

    // Extract stop pairs from interpolate expression and confirm strictly ascending
    const stopNums: number[] = [];
    for (let i = 3; i < expr[3].length; i += 2) {
      stopNums.push(expr[3][i]);
    }
    expect(stopNums.length).toBeGreaterThanOrEqual(2);
    for (let i = 1; i < stopNums.length; i++) {
      expect(stopNums[i]).toBeGreaterThan(stopNums[i - 1]);
    }
  });

  test("buildFillExpression prioritas uses match with numeric coercion", () => {
    const { stops } = computeColorScale([sampleRow()], "prioritas");
    const expr = buildFillExpression("prioritas", stops) as any[];
    expect(expr[0]).toBe("case");
    expect(expr[3][0]).toBe("match");
    expect(expr[3][1]).toEqual(["to-number", ["feature-state", "metricVal"], -1]);
  });

  test("resolveColorForValue aligns with prioritas and sequential stops", () => {
    const prioScale = computeColorScale([sampleRow()], "prioritas");
    expect(resolveColorForValue(1, "prioritas", prioScale.stops)).toBe("#b30000");
    expect(resolveColorForValue(null, "prioritas", prioScale.stops)).toBe("#dce3ea");

    const seqScale = computeColorScale(
      [sampleRow({ keluarga: 10 }), sampleRow({ keluarga: 400 })],
      "keluarga"
    );
    expect(resolveColorForValue(5, "keluarga", seqScale.stops)).toBe(seqScale.stops[0][1]);
    expect(resolveColorForValue(999, "keluarga", seqScale.stops)).toBe(
      seqScale.stops[seqScale.stops.length - 1][1]
    );
  });

  test("metrics, bounds, and offline style helpers are valid", () => {
    const row = sampleRow();
    expect(parsePrioritasNum("Prioritas 1")).toBe(1);
    expect(parsePrioritasNum("Tanpa label")).toBe(4);
    expect(getMetricValue(row, "rate_pct")).toBe(9.1);
    expect(getMetricValue(undefined, "keluarga")).toBeNull();
    expect(formatMetricValue(9.1, "rate_pct")).toBe("9,1%");
    expect(formatMetricValue(1, "prioritas")).toBe("Prioritas 1");
    expect(MEMPAWAH_BOUNDS[0][0]).toBeLessThan(MEMPAWAH_BOUNDS[1][0]);
    expect(MEMPAWAH_MAX_BOUNDS[0][0]).toBeLessThan(MEMPAWAH_BOUNDS[0][0]);
    expect(getOfflineBaseStyle(true).layers[0].paint["background-color"]).toBe("#0f172a");
    expect(getOfflineBaseStyle(false).layers[0].paint["background-color"]).toBe("#eef2f5");
  });
});
