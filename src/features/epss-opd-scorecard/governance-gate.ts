import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { OpdProfileInput } from "./scorecard.ts";

export interface OscalControlSummary {
  code: string;
  domainTitle: string;
  title: string;
  assessmentObject: "penyelenggara" | "kegiatan_statistik";
  ipsWeightPct: number;
  baselineScore2026: number;
  isGapBelowL3: boolean;
  uu28Articles: string;
  ewalidataCoverage: "tertutup_penuh" | "parsial" | "belum_tertutup";
  budgetGates: string[];
  leadRole: string;
  sharedEvidence: string;
}

export interface OpdGovernanceGateResult {
  shortName: string;
  lk01Filled: boolean;
  dssdFillPct: number;
  ckanDatasets: number;
  ckanXlsLegacyCount: number;
  renjaStatus: "Siap" | "Perlu Pendampingan";
  rkaStatus: "Selaras" | "Perlu Penajaman";
  lppdStatus: "Terpenuhi" | "Perlu Perapian";
  nextActions: string[];
}

export interface GovernancePolicyGateReport {
  oscalVersion: string;
  officialLetter: string;
  baselineIps2026: number;
  uu28TransitionDeadline: string;
  totalControls: number;
  penyelenggaraCount: number;
  kegiatanCount: number;
  gapCodes: string[];
  controls: OscalControlSummary[];
  opdGates: OpdGovernanceGateResult[];
}

interface RawOscalDoc {
  catalog: {
    metadata: {
      "oscal-version": string;
      props?: Array<{ name: string; value: string }>;
    };
    groups: Array<{
      title: string;
      controls: Array<{
        title: string;
        props?: Array<{ name: string; value: string }>;
        parts?: Array<{ name: string; prose: string }>;
      }>;
    }>;
  };
}

function propValue(props: Array<{ name: string; value: string }> | undefined, key: string): string {
  return props?.find((p) => p.name === key)?.value ?? "";
}

/** Deterministic Policy-as-Code evaluator linking NIST OSCAL 1.1.3 (EPSS x UU 28/2026) with 23 Mempawah OPDs. */
export function evaluateGovernancePolicyGates(repoRoot: string): GovernancePolicyGateReport {
  const oscalPath = resolve(repoRoot, "architecture/governance/epss-uu28-oscal-catalog.json");
  const rawOscal = JSON.parse(readFileSync(oscalPath, "utf-8")) as RawOscalDoc;
  const metaProps = rawOscal.catalog.metadata.props;

  const controls: OscalControlSummary[] = [];
  for (const grp of rawOscal.catalog.groups) {
    for (const ctrl of grp.controls) {
      const code = propValue(ctrl.props, "epss-code");
      const score = Number.parseInt(propValue(ctrl.props, "baseline-score-2026") || "3", 10);
      const ipsW = Math.round(Number.parseFloat(propValue(ctrl.props, "ips-weight") || "0") * 10000) / 100;
      const obj = (propValue(ctrl.props, "assessment-object") || "kegiatan_statistik") as
        | "penyelenggara"
        | "kegiatan_statistik";
      const ewCov = (propValue(ctrl.props, "ewalidata-coverage") || "belum_tertutup") as
        | "tertutup_penuh"
        | "parsial"
        | "belum_tertutup";
      const gates = propValue(ctrl.props, "budget-gates")
        .split(",")
        .filter(Boolean);
      const sharedEvidence = ctrl.parts?.find((p) => p.name === "shared-evidence")?.prose ?? "";

      controls.push({
        code,
        domainTitle: grp.title,
        title: ctrl.title,
        assessmentObject: obj,
        ipsWeightPct: ipsW,
        baselineScore2026: score,
        isGapBelowL3: score < 3,
        uu28Articles: propValue(ctrl.props, "uu28-2026-articles"),
        ewalidataCoverage: ewCov,
        budgetGates: gates,
        leadRole: propValue(ctrl.props, "lead-role"),
        sharedEvidence,
      });
    }
  }

  const opdPath = resolve(
    repoRoot,
    "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json",
  );
  const rawOpds = JSON.parse(readFileSync(opdPath, "utf-8")) as { opds: OpdProfileInput[] };

  const opdGates: OpdGovernanceGateResult[] = rawOpds.opds.map((opd) => {
    const dssdFillPct =
      opd.dssd_indicators_total > 0
        ? Math.round((opd.dssd_indicators_non_zero / opd.dssd_indicators_total) * 1000) / 10
        : 0;
    const nextActions: string[] = [];
    if (!opd.lk01_kamus_sds_filled) nextActions.push("Lengkapi LK-01 Kamus SDS pada Klinik Bulanan");
    if (opd.dssd_indicators_total > 0 && dssdFillPct < 50) {
      nextActions.push(`Tingkatkan keterisian DSSD e-Walidata (saat ini ${dssdFillPct}%)`);
    }
    if (opd.ckan_xls_legacy_count > 0) {
      nextActions.push(`Konversi ${opd.ckan_xls_legacy_count} berkas .xls lawas Bank Oneda`);
    }
    if (nextActions.length === 0) {
      nextActions.push("Pertahankan rilis tepat waktu & lengkapi analisis deskriptif");
    }

    return {
      shortName: opd.short_name,
      lk01Filled: opd.lk01_kamus_sds_filled,
      dssdFillPct,
      ckanDatasets: opd.ckan_datasets,
      ckanXlsLegacyCount: opd.ckan_xls_legacy_count,
      renjaStatus: opd.lk01_kamus_sds_filled && dssdFillPct >= 50 ? "Siap" : "Perlu Pendampingan",
      rkaStatus: opd.ckan_datasets > 3 && dssdFillPct >= 40 ? "Selaras" : "Perlu Penajaman",
      lppdStatus: opd.ckan_xls_legacy_count === 0 && dssdFillPct >= 50 ? "Terpenuhi" : "Perlu Perapian",
      nextActions,
    };
  });

  return {
    oscalVersion: rawOscal.catalog.metadata["oscal-version"],
    officialLetter: propValue(metaProps, "baseline-letter"),
    baselineIps2026: Number.parseFloat(propValue(metaProps, "baseline-ips-2026") || "2.90"),
    uu28TransitionDeadline: propValue(metaProps, "uu28-transition-deadline"),
    totalControls: controls.length,
    penyelenggaraCount: controls.filter((c) => c.assessmentObject === "penyelenggara").length,
    kegiatanCount: controls.filter((c) => c.assessmentObject === "kegiatan_statistik").length,
    gapCodes: controls.filter((c) => c.isGapBelowL3).map((c) => c.code),
    controls,
    opdGates,
  };
}
