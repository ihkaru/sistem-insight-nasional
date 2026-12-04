import type { Indicator } from "../../../shared/rpjmd.ts";
import { BPS_SPECS } from "../sources.ts";
import type { Snapshot } from "../types.ts";
import { MEMPAWAH } from "../sources.ts";
import { fiscalYears, ownRevenueRealisation, ownRevenueShare, ratio, surplusCheck, totalRevenue, totalSpending, realisationColumn } from "./fiscal.ts";
import { opdFreshness, modifiedIsBatch } from "./freshness.ts";
import { buildIndicatorView, type IndicatorView } from "./indicators.ts";
import { investmentRows, recomputedPct } from "./investment.ts";
import { nibYears } from "./licensing.ts";
import { formalWorkforce } from "./workforce.ts";

export interface EpssFacts {
  verification: "praktisi";
  source: string;
  assessments: { evidenceYear: number; ips: number; rankKalbar: number }[];
  archiveStageIps: number;
  targetIps2028: number;
}

export interface DeckModel {
  meta: { retrieved: string; referenceYear: number; indicatorsFromRpjmd: number };
  indicators: IndicatorView[];
  workforce: ReturnType<typeof formalWorkforce>;
  bpkad: BpkadModel;
  dpmptsp: DpmptspModel;
  freshness: ReturnType<typeof opdFreshness>[];
  freshnessBatchWarning: boolean;
  epss: EpssFacts;
  microSlot: { status: "terkunci"; reason: string; questions: string[] };
}

interface BpkadModel {
  years: {
    year: number;
    revenue: number;
    spending: number;
    ownRevenueShare: number | null;
    ownRevenueRealisation: number | null;
    capexRealisation: number | null;
    contingencyRealisation: number | null;
    surplusCheck: ReturnType<typeof surplusCheck>;
  }[];
  crossCheck: { year: number; opd: number; bps: number; difference: number } | null;
  headerTypo: boolean;
}

interface DpmptspModel {
  nib: ReturnType<typeof nibYears>;
  investment: { rows: (ReturnType<typeof investmentRows>[number] & { recomputedPct: number | null })[] };
}

const OWN_REVENUE_BPS_ROW = "2";
const MICRO_QUESTIONS = [
  "Klaster usaha mana yang menyumbang tenaga kerja terbanyak di tiap kecamatan, dan apakah sudah ber-NIB?",
  "Desa mana yang memiliki usaha berizin sangat sedikit padahal jumlah usahanya besar?",
  "Berapa perkiraan rumah tangga pada desil sasaran program per desa, dengan batas sel minimum?",
];

export function buildDeckModel(snapshot: Snapshot, indicators: Indicator[], epss: EpssFacts): DeckModel {
  const byName = new Map(indicators.map((i) => [i.nama, i]));
  const views = BPS_SPECS.filter((s) => s.indicator || s.id === "tpak").flatMap((spec) => {
    const series = snapshot.bps.find((b) => b.id === spec.id);
    return series ? [buildIndicatorView(spec, series, spec.indicator ? byName.get(spec.indicator) : undefined)] : [];
  });
  const find = (slug: string) => snapshot.ckan.find((d) => d.slug === slug);
  const years = fiscalYears(find("jumlah-pendapatan-daerah-kabupaten-mempawah-tahun-2020"), find("jumlah-belanja-daerah-kabupaten-mempawah-tahun-2020"));
  const bpsPad = snapshot.bps.find((b) => b.id === "pendapatan-daerah-bps")?.values[OWN_REVENUE_BPS_ROW] ?? {};
  const opdPad = years.find((y) => bpsPad[String(y.year)] !== undefined);
  const ownLine = opdPad && Object.entries(opdPad.revenue).find(([k]) => k.startsWith("Pendapatan Asli Daerah"))?.[1].realized;
  const firstRow = find("jumlah-pendapatan-daerah-kabupaten-mempawah-tahun-2020")?.resources.find((r) => r.rows?.length)?.rows?.[0];
  const rpjmdInvestment = byName.get("Realisasi investasi PMA/PMDN");
  const organizations = [...new Set(snapshot.ckan.map((d) => d.organization))].sort();
  const freshness = organizations.map((o) => opdFreshness(snapshot.ckan, o, snapshot.reference_year));
  return {
    meta: { retrieved: snapshot.retrieved, referenceYear: snapshot.reference_year, indicatorsFromRpjmd: indicators.length },
    indicators: views,
    workforce: formalWorkforce(snapshot.bps.find((b) => b.id === "status-pekerjaan")),
    bpkad: {
      years: years.map((y) => ({
        year: y.year,
        revenue: totalRevenue(y),
        spending: totalSpending(y),
        ownRevenueShare: ownRevenueShare(y),
        ownRevenueRealisation: ownRevenueRealisation(y),
        capexRealisation: ratio(y.spending["Belanja Modal"]),
        contingencyRealisation: ratio(y.spending["Belanja Tak Terduga"]),
        surplusCheck: surplusCheck(y),
      })),
      crossCheck: opdPad && ownLine !== null && ownLine !== undefined ? { year: opdPad.year, opd: ownLine, bps: bpsPad[String(opdPad.year)]!, difference: ownLine - bpsPad[String(opdPad.year)]! } : null,
      headerTypo: !!firstRow && realisationColumn(firstRow) === "relisasi",
    },
    dpmptsp: {
      nib: nibYears(find("jumlah-nib-terbit-tahun-2021")),
      investment: {
        rows: investmentRows(find("target-dan-capaian-nilai-investasi-2019"), rpjmdInvestment?.satuan ?? "").map((r) => ({ ...r, recomputedPct: recomputedPct(r) })),
      },
    },
    freshness,
    freshnessBatchWarning: freshness.length > 0 && freshness.every(modifiedIsBatch),
    epss,
    microSlot: {
      status: "terkunci",
      reason: "Mikrodata SE2026 dan DTSEN hanya diolah di zona internal BPS (UU 16/1997, UU 27/2022). Deck hanya akan memuat agregat berbatas sel minimum yang sudah disetujui.",
      questions: MICRO_QUESTIONS,
    },
  };
}

export { MEMPAWAH };
