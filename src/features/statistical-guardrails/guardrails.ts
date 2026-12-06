/**
 * Vertical Slice: statistical-guardrails (PH-0034)
 * Deterministic statistical validity, RSE/CI compliance, cross-definition aggregation protection
 * (powered by SDMX 3.0 canonical facets), break-in-series / forensic caveat enforcement, and
 * anti-causal-overclaim guard (EA-04, EA-10, RISK-07).
 */

export type RseGrade = "A_ANDAL" | "B_HATI_HATI" | "C_SUPPRESSED_NA";

export interface RseDecision {
  rsePct: number | null;
  grade: RseGrade;
  publishable: boolean;
  label: string;
}

export interface GuardrailObservation {
  indicatorId: string;
  refAreaCode: string;
  timePeriod: string;
  obsValue: number | null;
  unit: string;
  rsePct?: number | null;
  ciLower?: number | null;
  ciUpper?: number | null;
  facets?: Record<string, string>;
  dataQualityFlags?: string[];
}

export interface GuardrailViolation {
  code: string;
  severity: "block" | "warn";
  message: string;
}

export interface GuardrailVerdict {
  passed: boolean;
  blocked: boolean;
  rseDecisions: RseDecision[];
  violations: GuardrailViolation[];
  mandatoryDisclaimers: string[];
}

/** Official BPS Kabupaten Mempawah RSE threshold contract (<=25% A, 25-50% B, >50% C/NA). */
export function classifyRseReliability(rsePct: number | null | undefined): RseDecision {
  if (rsePct === null || rsePct === undefined || !Number.isFinite(rsePct)) {
    return {
      rsePct: null,
      grade: "A_ANDAL",
      publishable: true,
      label: "Non-survei / RSE tidak tersedia (wajib konfirmasi apakah sensus/registrasi atau survei sampel).",
    };
  }
  if (rsePct <= 25.0) {
    return {
      rsePct,
      grade: "A_ANDAL",
      publishable: true,
      label: `Grade A (RSE ${rsePct.toFixed(1)}% <= 25%): estimasi andal untuk penyajian kabupaten.`,
    };
  }
  if (rsePct <= 50.0) {
    return {
      rsePct,
      grade: "B_HATI_HATI",
      publishable: true,
      label: `Grade B (RSE ${rsePct.toFixed(1)}% pada 25-50%): gunakan dengan kehati-hatian & tampilkan selang kepercayaan.`,
    };
  }
  return {
    rsePct,
    grade: "C_SUPPRESSED_NA",
    publishable: false,
    label: `Grade C (RSE ${rsePct.toFixed(1)}% > 50%): WAJIB disupresi (NA) sesuai kaidah BPS Mempawah.`,
  };
}

const CAUSAL_VERBS_RE =
  /\b(disebabkan oleh|mengakibatkan|membuktikan bahwa program|berdampak langsung pada|berkat keberhasilan program|karena program tersebut berhasil)\b/i;

const CRITICAL_BLOCKING_FLAGS = new Set([
  "sentinel_magic_value",
  "year_as_value_leak",
  "upstream_pct_bounds_exceeded",
  "upstream_negative_physical_count",
  "parent_convex_hull_violation",
  "child_exceeds_parent_additive",
]);

const CAUTION_WARNING_FLAGS = new Set([
  "revision_vintage_asymmetry",
  "panel_attrition_partial_release",
  "cross_source_concept_discrepancy",
  "hidiroglou_berthelot_ratio_outlier",
  "upstream_temporal_outlier_mad",
  "upstream_spatial_peer_outlier",
  "suspected_carry_forward_flatline",
  "intra_indicator_scale_spread",
]);

export function evaluateStatisticalGuardrails(params: {
  observations: GuardrailObservation[];
  narrative?: string;
  hasCausalDesign?: boolean;
  dossierStatus?: "terisi" | "kerangka" | "unknown";
  isCrossRegionRanking?: boolean;
}): GuardrailVerdict {
  const violations: GuardrailViolation[] = [];
  const disclaimers: string[] = [];
  const rseDecisions: RseDecision[] = [];

  // 1. RSE & Confidence Interval checks
  for (const obs of params.observations) {
    if (obs.rsePct !== undefined && obs.rsePct !== null) {
      const dec = classifyRseReliability(obs.rsePct);
      rseDecisions.push(dec);
      if (!dec.publishable) {
        violations.push({
          code: "RSE_EXCEEDS_50_SUPPRESS",
          severity: "block",
          message: `${obs.indicatorId}@${obs.refAreaCode} (${obs.timePeriod}): ${dec.label}`,
        });
      } else if (dec.grade === "B_HATI_HATI") {
        violations.push({
          code: "RSE_MODERATE_CAUTION",
          severity: "warn",
          message: `${obs.indicatorId}@${obs.refAreaCode} (${obs.timePeriod}): ${dec.label}`,
        });
        disclaimers.push(dec.label);
      }
    }
    if (
      obs.obsValue !== null &&
      obs.ciLower !== undefined &&
      obs.ciLower !== null &&
      obs.ciUpper !== undefined &&
      obs.ciUpper !== null &&
      (obs.obsValue < obs.ciLower || obs.obsValue > obs.ciUpper)
    ) {
      violations.push({
        code: "CI_BOUNDS_INCONSISTENT",
        severity: "block",
        message: `${obs.indicatorId}@${obs.refAreaCode}: nilai ${obs.obsValue} berada di luar selang kepercayaan [${obs.ciLower}, ${obs.ciUpper}].`,
      });
    }
  }

  // 2. Cross-definition aggregation guard via canonical SDMX 3.0 facets
  const priceBases = new Set(
    params.observations.map((o) => o.facets?.price_basis).filter(Boolean),
  );
  if (priceBases.size > 1) {
    violations.push({
      code: "MIXED_PRICE_BASIS_ADHB_ADHK",
      severity: "block",
      message: `Larangan agregasi/perbandingan lintas basis harga: tercampur ${Array.from(priceBases).join(" vs ")}. Pisahkan dengan --facet price_basis=ADHB|ADHK.`,
    });
  }

  const growthBases = new Set(
    params.observations.map((o) => o.facets?.growth_basis).filter(Boolean),
  );
  if (growthBases.size > 1) {
    violations.push({
      code: "MIXED_GROWTH_BASIS",
      severity: "block",
      message: `Larangan mencampur basis pertumbuhan berbeda: ${Array.from(growthBases).join(" vs ")}. Pisahkan dengan --facet growth_basis=yoy|qtq|ctc.`,
    });
  }

  const methSeries = new Set(
    params.observations.map((o) => o.facets?.methodology_series).filter(Boolean),
  );
  if (methSeries.size > 1) {
    violations.push({
      code: "BREAK_IN_SERIES_METHODOLOGY",
      severity: "warn",
      message: `Peringatan break-in-series: seri metodologi berbeda tercampur (${Array.from(methSeries).join(" vs ")}). Wajib beri garis putus seri dan tidak menghitung tren linear langsung.`,
    });
    disclaimers.push(
      `Perhatian break-in-series (${Array.from(methSeries).join(" vs ")}): jangan bandingkan langsung tanpa penyelarasan metodologi.`,
    );
  }

  // 3. Upstream Eurostat/DQAF forensic flags enforcement
  for (const obs of params.observations) {
    for (const flag of obs.dataQualityFlags ?? []) {
      if (CRITICAL_BLOCKING_FLAGS.has(flag)) {
        violations.push({
          code: `FORENSIC_BLOCK_${flag.toUpperCase()}`,
          severity: "block",
          message: `${obs.indicatorId}@${obs.refAreaCode} (${obs.timePeriod}) membawa flag anomali kritis \`${flag}\` — wajib verifikasi Walidata sebelum dipublikasikan.`,
        });
      } else if (CAUTION_WARNING_FLAGS.has(flag)) {
        const isAttritionRanking =
          flag === "panel_attrition_partial_release" && params.isCrossRegionRanking;
        violations.push({
          code: `FORENSIC_WARN_${flag.toUpperCase()}`,
          severity: isAttritionRanking ? "block" : "warn",
          message: `${obs.indicatorId}@${obs.refAreaCode} (${obs.timePeriod}) memiliki catatan forensik \`${flag}\`${isAttritionRanking ? " (ranking lintas-wilayah diblokir karena panel periode terbaru belum lengkap)" : ""}.`,
        });
        disclaimers.push(`Catatan forensik sumber (${obs.indicatorId} ${obs.timePeriod}): ${flag}.`);
      }
    }
  }

  // 4. Anti-causal overclaim guard (RISK-07 & EA-10)
  if (params.narrative && CAUSAL_VERBS_RE.test(params.narrative)) {
    const blockedCausal =
      params.hasCausalDesign !== true || params.dossierStatus !== "terisi";
    if (blockedCausal) {
      violations.push({
        code: "UNGROUNDED_CAUSAL_CLAIM",
        severity: "block",
        message:
          "Pelanggaran RISK-07 / EA-10: narasi mengandung klaim sebab-akibat tanpa desain kausal terverifikasi atau saat dosier pakar masih berstatus `kerangka`. Ubah menjadi pernyataan deskriptif.",
      });
    }
  }

  const blocked = violations.some((v) => v.severity === "block");
  return {
    passed: !blocked,
    blocked,
    rseDecisions,
    violations,
    mandatoryDisclaimers: Array.from(new Set(disclaimers)),
  };
}
