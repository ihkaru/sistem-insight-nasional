import { parseFlexibleNumber } from "../numbers.ts";
import type { CkanDataset } from "../types.ts";

export interface InvestmentRow {
  year: number;
  target: number | null;
  realized: number | null;
  reportedPct: string;
  unit: string;
  flags: string[];
}

const UNIT_MAGNITUDE_LIMIT = 100;

/**
 * Read the "target and realisation of investment" file and flag notation problems that make the numbers unsafe to quote.
 * `rpjmdUnit` is the unit the RPJMD uses for the same indicator, used to sanity-check the magnitude.
 */
export function investmentRows(ds: CkanDataset | undefined, rpjmdUnit: string): InvestmentRow[] {
  const out: InvestmentRow[] = [];
  for (const res of ds?.resources ?? []) {
    for (const row of res.rows ?? []) {
      const year = Number(row.tahun);
      if (!year) continue;
      const target = parseFlexibleNumber(row.target ?? "");
      const realized = parseFlexibleNumber(row.realisasi ?? "");
      const unit = (row.satuan ?? "").trim();
      const flags: string[] = [];
      const targetUsesDot = (row.target ?? "").includes(".");
      const realizedUsesComma = (row.realisasi ?? "").includes(",");
      if (targetUsesDot && realizedUsesComma) flags.push("notasi-desimal-tidak-konsisten");
      if (unit && rpjmdUnit.toLowerCase().includes(unit.toLowerCase()) && (target.value ?? 0) > UNIT_MAGNITUDE_LIMIT) flags.push("satuan-tidak-sebanding");
      if (target.ambiguous || realized.ambiguous) flags.push("angka-bermakna-ganda");
      out.push({ year, target: target.value, realized: realized.value, reportedPct: row.capaian ?? "", unit, flags });
    }
  }
  return out.sort((a, b) => a.year - b.year);
}

export function recomputedPct(r: InvestmentRow): number | null {
  return r.target && r.realized !== null ? (r.realized / r.target) * 100 : null;
}
