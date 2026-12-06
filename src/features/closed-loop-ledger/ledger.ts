import type { SinAnomalySummary } from "../../shared/sin-client.ts";

/**
 * Vertical Slice: closed-loop-ledger (PH-0036D)
 * Tracks end-to-end remediation lifecycle of `sin anomalies` cohorts (for EPSS 20201/20502 MTTR)
 * and empirical decision-usage events in real scheduled forums (testing assumptions A1-A5).
 */

export interface AnomalyCohortEntry {
  flag: string;
  baselineRows: number;
  currentRows: number;
  indicatorsAffected: number;
  status: "terdeteksi" | "dilaporkan_opd" | "membaik_parsial" | "tuntas";
  deltaRows: number;
}

export interface DecisionUsageRecord {
  usageId: string;
  date: string;
  forum: string;
  userRole: string;
  artifactUsed: string;
  responseHoursT1: number | null;
  followUpRecorded: boolean;
  notes: string;
}

export interface AssumptionHealth {
  id: "A1" | "A2" | "A3" | "A4" | "A5";
  label: string;
  status: "belum_diuji" | "lolos_sementara" | "perlu_kalibrasi";
  evidenceSummary: string;
}

export interface ClosedLoopLedger {
  schemaVersion: "1.0.0";
  phaseId: "PH-0036D";
  updatedDate: string;
  anomalyCohorts: AnomalyCohortEntry[];
  decisionUsages: DecisionUsageRecord[];
  assumptions: AssumptionHealth[];
}

export function reconcileClosedLoopLedger(
  existing: ClosedLoopLedger | null,
  liveAnomalies: SinAnomalySummary,
  updatedDate: string,
): ClosedLoopLedger {
  const prevByFlag = new Map((existing?.anomalyCohorts ?? []).map((c) => [c.flag, c]));
  const anomalyCohorts: AnomalyCohortEntry[] = liveAnomalies.by_flag.map((f) => {
    const prev = prevByFlag.get(f.flag);
    const baseline = prev ? prev.baselineRows : f.rows;
    const delta = f.rows - baseline;
    const status: AnomalyCohortEntry["status"] =
      f.rows === 0
        ? "tuntas"
        : delta < 0
          ? "membaik_parsial"
          : prev?.status === "dilaporkan_opd"
            ? "dilaporkan_opd"
            : "terdeteksi";
    return {
      flag: f.flag,
      baselineRows: baseline,
      currentRows: f.rows,
      indicatorsAffected: f.indicators,
      status,
      deltaRows: delta,
    };
  });

  const decisionUsages = existing?.decisionUsages ?? [];
  const t1Samples = decisionUsages
    .map((u) => u.responseHoursT1)
    .filter((h): h is number => h !== null);
  const avgT1 = t1Samples.length > 0 ? t1Samples.reduce((a, b) => a + b, 0) / t1Samples.length : null;

  const assumptions: AssumptionHealth[] = [
    {
      id: "A1",
      label: "Pimpinan menerima lembar bahan di forum yang sudah ada",
      status: decisionUsages.some((u) => u.followUpRecorded) ? "lolos_sementara" : "belum_diuji",
      evidenceSummary: `${decisionUsages.length} catatan pemakaian forum tercatat.`,
    },
    {
      id: "A2",
      label: "Biaya pengisian dosier <= 4 jam & review OPD <= 1 jam",
      status: "belum_diuji",
      evidenceSummary: "Menunggu pengisian 6 dosier prioritas (PH-0019P) dan pencatatan jam kerja (PH-0019H).",
    },
    {
      id: "A3",
      label: "OPD berani merilis data setelah memakai gerbang kesiapan rilis",
      status: "belum_diuji",
      evidenceSummary: "Gerbang rilis siap (`bun run release:gate`); menunggu uji lapangan 2 OPD lokus.",
    },
    {
      id: "A4",
      label: "Jawaban T1 pimpinan selesai dalam <= 12 jam",
      status:
        avgT1 === null
          ? "belum_diuji"
          : avgT1 <= 12
            ? "lolos_sementara"
            : "perlu_kalibrasi",
      evidenceSummary:
        avgT1 === null
          ? "Belum ada simulasi latihan 12 jam (PH-0041D)."
          : `Rata-rata T1 tercatat ${avgT1.toFixed(1)} jam (${t1Samples.length} kasus).`,
    },
    {
      id: "A5",
      label: "Kenaikan IPS EPSS berasal dari perbaikan data & dosier",
      status: anomalyCohorts.some((c) => c.deltaRows < 0) ? "lolos_sementara" : "belum_diuji",
      evidenceSummary: `${anomalyCohorts.length} kohort anomali forensik terpantau secara longitudinal.`,
    },
  ];

  return {
    schemaVersion: "1.0.0",
    phaseId: "PH-0036D",
    updatedDate,
    anomalyCohorts,
    decisionUsages,
    assumptions,
  };
}
