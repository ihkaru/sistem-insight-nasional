import { parseRupiah } from "../numbers.ts";
import type { CkanDataset } from "../types.ts";

export interface BudgetLine {
  budget: number | null;
  realized: number | null;
}

export interface FiscalYear {
  year: number;
  revenue: Record<string, BudgetLine>;
  spending: Record<string, BudgetLine>;
  recordedSurplus: number | null;
}

const REVENUE_KEY = "pendapatan_daerah";
const SPENDING_KEY = "belanja_daerah";
const SURPLUS_LABEL = "Surplus/Defisit";

/** The OPD files spell the realisation column `relisasi`. Accept both spellings and report which one is used. */
export function realisationColumn(row: Record<string, string>): "relisasi" | "realisasi" | null {
  if ("relisasi" in row) return "relisasi";
  return "realisasi" in row ? "realisasi" : null;
}

function readLines(ds: CkanDataset | undefined, labelKey: string): Map<number, Record<string, BudgetLine>> {
  const out = new Map<number, Record<string, BudgetLine>>();
  for (const res of ds?.resources ?? []) {
    for (const row of res.rows ?? []) {
      const col = realisationColumn(row);
      const year = Number(row.tahun);
      const label = row[labelKey];
      if (!col || !year || !label) continue;
      const lines = out.get(year) ?? {};
      lines[label] = { budget: parseRupiah(row.anggaran ?? ""), realized: parseRupiah(row[col] ?? "") };
      out.set(year, lines);
    }
  }
  return out;
}

export function fiscalYears(revenueDs: CkanDataset | undefined, spendingDs: CkanDataset | undefined): FiscalYear[] {
  const revenue = readLines(revenueDs, REVENUE_KEY);
  const spending = readLines(spendingDs, SPENDING_KEY);
  const years = [...new Set([...revenue.keys(), ...spending.keys()])].sort((a, b) => a - b);
  return years.map((year) => {
    const lines = spending.get(year) ?? {};
    const { [SURPLUS_LABEL]: surplus, ...rest } = lines;
    return { year, revenue: revenue.get(year) ?? {}, spending: rest, recordedSurplus: surplus?.realized ?? null };
  });
}

const sum = (lines: Record<string, BudgetLine>): number => Object.values(lines).reduce((a, l) => a + (l.realized ?? 0), 0);

export const totalRevenue = (y: FiscalYear): number => sum(y.revenue);
export const totalSpending = (y: FiscalYear): number => sum(y.spending);

/** Revenue minus spending must equal the surplus line recorded in the OPD file. Null when the file has no surplus line. */
export function surplusCheck(y: FiscalYear): { computed: number; recorded: number; consistent: boolean } | null {
  if (y.recordedSurplus === null || !Object.keys(y.revenue).length || !Object.keys(y.spending).length) return null;
  const computed = totalRevenue(y) - totalSpending(y);
  return { computed, recorded: y.recordedSurplus, consistent: computed === y.recordedSurplus };
}

export const ratio = (l: BudgetLine | undefined): number | null => (l && l.budget && l.realized !== null ? l.realized / l.budget : null);

export function ownRevenueShare(y: FiscalYear): number | null {
  const own = Object.entries(y.revenue).find(([k]) => k.startsWith("Pendapatan Asli Daerah"));
  const total = totalRevenue(y);
  return own && own[1].realized !== null && total > 0 ? own[1].realized / total : null;
}

export function ownRevenueRealisation(y: FiscalYear): number | null {
  const own = Object.entries(y.revenue).find(([k]) => k.startsWith("Pendapatan Asli Daerah"));
  return ratio(own?.[1]);
}
