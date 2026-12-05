import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import {
  buildTrajectoryReport,
  classifyStatus,
  computeMarginAgainstTarget,
  computeRequiredAnnualPace,
  parseTargetBound,
} from "./compute.ts";
import { renderTrajectoryMarkdown } from "./render.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");

describe("target-trajectory-tracker (PH-0035B)", () => {
  test("parses range and scalar RPJMD targets cleanly", () => {
    const r = parseTargetBound("6.80-7.20");
    expect(r.isRange).toBe(true);
    expect(r.low).toBe(6.8);
    expect(r.high).toBe(7.2);

    const s = parseTargetBound("4.74");
    expect(s.isRange).toBe(false);
    expect(s.low).toBe(4.74);
  });

  test("evaluates lower-is-better (Kemiskinan/TPT) and higher-is-better (LPE/IPM) trajectories accurately", () => {
    const tMiskin = parseTargetBound("4.80");
    expect(computeMarginAgainstTarget(4.49, tMiskin, false)).toBeCloseTo(0.31, 4);
    expect(classifyStatus(4.49, tMiskin, false)).toBe("tercapai");

    const tLpe2027 = parseTargetBound("6.80-7.20");
    expect(classifyStatus(5.09, tLpe2027, true)).toBe("perlu-percepatan");
    // From 5.09 in 2023 to 6.80 in 2027 = +1.71 / 4 = +0.4275/year
    expect(computeRequiredAnnualPace(5.09, 2023, tLpe2027, 2027, true)).toBeCloseTo(0.4275, 4);

    // Already met -> required pace is 0
    expect(computeRequiredAnnualPace(4.49, 2025, parseTargetBound("4.74"), 2027, false)).toBe(0);
  });

  test("builds deterministic report from real archived RPJMD bridge, deck-model, and DJPK fiscal JSON", () => {
    const bridge = JSON.parse(
      readFileSync(
        resolve(
          REPO_ROOT,
          "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/peta-26-rpjmd-rkpd-renja-lppd-dssd.json"
        ),
        "utf-8"
      )
    );
    const deck = JSON.parse(
      readFileSync(
        resolve(
          REPO_ROOT,
          "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/deck-model.json"
        ),
        "utf-8"
      )
    );
    const djpk = JSON.parse(
      readFileSync(
        resolve(
          REPO_ROOT,
          "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.json"
        ),
        "utf-8"
      )
    );
    const bpsStrategic = JSON.parse(
      readFileSync(
        resolve(
          REPO_ROOT,
          "docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.json"
        ),
        "utf-8"
      )
    );

    const r1 = buildTrajectoryReport(bridge, deck, djpk, 2026, bpsStrategic);
    const r2 = buildTrajectoryReport(bridge, deck, djpk, 2026, bpsStrategic);
    expect(r1).toEqual(r2);

    expect(r1.counts.totalIndicators).toBe(26);
    expect(r1.counts.withVerifiedLatestData).toBe(10);
    expect(r1.counts.belumAdaData).toBe(16);

    const miskin = r1.indicators.find((i) => i.rpjmdId === "rpjmd.25");
    expect(miskin?.status).toBe("tercapai");
    expect(miskin?.latestYear).toBe(2026);
    expect(miskin?.latestValue).toBeCloseTo(4.01, 2);

    const lpe = r1.indicators.find((i) => i.rpjmdId === "rpjmd.21");
    expect(lpe?.latestYear).toBe(2025);
    expect(lpe?.latestValue).toBeCloseTo(8.24, 2);
    expect(lpe?.status).toBe("tercapai");
    expect(lpe?.requiredAnnualPaceTo2027).toBe(0);

    const rls = r1.indicators.find((i) => i.rpjmdId === "rpjmd.11");
    expect(rls?.latestYear).toBe(2026);
    expect(rls?.latestValue).toBeCloseTo(7.41, 2);
    expect(rls?.status).toBe("mendekati");

    const gini = r1.indicators.find((i) => i.rpjmdId === "rpjmd.22");
    expect(gini?.latestYear).toBe(2025);
    expect(gini?.latestValue).toBeCloseTo(0.257, 3);
    expect(gini?.status).toBe("mendekati");

    // Fiscal squeeze metrics verified from DJPK JSON
    expect(r1.fiscalContext.djpkHistoricalLabel).toBe("Kab. Pontianak");
    expect(r1.fiscalContext.belanjaModal2024Pct).toBe(23.05);
    expect(r1.fiscalContext.belanjaModal2025Pct).toBe(7.91);
    expect(r1.fiscalContext.belanjaModal2026PaguPct).toBe(5.12);

    const md = renderTrajectoryMarkdown(r1);
    expect(md).toContain("Form 3 RKPD 2027");
    expect(md).toContain("Tanpa Klaim Sebab");
    expect(md).toContain("belum ada data");
    expect(md).not.toContain("/home/");
  });
});
