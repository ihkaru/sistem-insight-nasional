import type { CkanDataset } from "../types.ts";

const MONTHS = ["januari", "febuari", "maret", "april", "mei", "juni", "juli", "agustus", "september", "oktober", "november", "desember"] as const;
export const MONTH_LABELS = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];

export interface NibYear {
  year: number;
  monthly: number[];
  total: number;
  /** Month index (0-11) with the highest count and its share of the year. */
  peak: { month: number; count: number; share: number };
  activeMonths: number;
  totalMatchesMonths: boolean;
}

const NIB_ROW = "Nomor Induk Berusaha (NIB)";

export function nibYears(ds: CkanDataset | undefined): NibYear[] {
  const out: NibYear[] = [];
  for (const res of ds?.resources ?? []) {
    for (const row of res.rows ?? []) {
      if (row.jenis_perizinan !== NIB_ROW) continue;
      const monthly = MONTHS.map((m) => Number(row[m] ?? 0));
      const total = Number(row.total ?? 0);
      const sum = monthly.reduce((a, b) => a + b, 0);
      const count = Math.max(...monthly);
      out.push({
        year: Number(row.tahun),
        monthly,
        total,
        peak: { month: monthly.indexOf(count), count, share: sum ? count / sum : 0 },
        activeMonths: monthly.filter((m) => m > 0).length,
        totalMatchesMonths: sum === total,
      });
    }
  }
  return out.sort((a, b) => a.year - b.year);
}
