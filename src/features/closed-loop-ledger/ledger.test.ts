import { describe, expect, test } from "bun:test";
import { reconcileClosedLoopLedger } from "./ledger.ts";

describe("closed-loop-ledger (PH-0036D)", () => {
  test("tracks anomaly remediation deltas and evaluates A1/A4/A5 assumptions", () => {
    const initial = reconcileClosedLoopLedger(
      null,
      {
        total_flagged_rows: 100,
        total_flagged_indicators: 5,
        by_flag: [{ flag: "year_as_value_leak", rows: 2, indicators: 2 }],
        rows: [],
      },
      "2026-12-06",
    );
    expect(initial.anomalyCohorts[0].status).toBe("terdeteksi");
    expect(initial.assumptions.find((a) => a.id === "A1")?.status).toBe("belum_diuji");

    // Simulate upstream fix + 1 forum usage under 12 hours
    initial.decisionUsages.push({
      usageId: "U-01",
      date: "2026-12-10",
      forum: "Rapat TPID Mempawah",
      userRole: "Kepala BPS Mempawah",
      artifactUsed: "Lembar Bahan TPID",
      responseHoursT1: 4.5,
      followUpRecorded: true,
      notes: "Dipakai saat bahas beras & cabai.",
    });
    const next = reconcileClosedLoopLedger(
      initial,
      {
        total_flagged_rows: 0,
        total_flagged_indicators: 0,
        by_flag: [{ flag: "year_as_value_leak", rows: 0, indicators: 0 }],
        rows: [],
      },
      "2026-12-15",
    );
    expect(next.anomalyCohorts[0].status).toBe("tuntas");
    expect(next.anomalyCohorts[0].deltaRows).toBe(-2);
    expect(next.assumptions.find((a) => a.id === "A1")?.status).toBe("lolos_sementara");
    expect(next.assumptions.find((a) => a.id === "A4")?.status).toBe("lolos_sementara");
    expect(next.assumptions.find((a) => a.id === "A5")?.status).toBe("lolos_sementara");
  });
});
