import type { BpsSeries } from "../types.ts";

export interface FormalWorkforce {
  year: number;
  total: number;
  formal: number;
  share: number;
  definition: string;
}

const TOTAL_ROW = "8";
const FORMAL_ROWS = ["3", "4"];

/**
 * Share of employed people who are formal workers: employers with permanent workers plus employees.
 * Returns null when the table lacks the total row for the latest year it covers.
 */
export function formalWorkforce(series: BpsSeries | undefined): FormalWorkforce | null {
  const total = series?.values[TOTAL_ROW];
  if (!series || !total) return null;
  const year = Math.max(...Object.keys(total).map(Number));
  const y = String(year);
  const formal = FORMAL_ROWS.reduce((sum, r) => sum + (series.values[r]?.[y] ?? 0), 0);
  return {
    year,
    total: total[y]!,
    formal,
    share: formal / total[y]!,
    definition: "Pekerja formal di sini berarti berusaha dibantu buruh tetap ditambah buruh/karyawan/pegawai. Cek definisi resmi sebelum dipakai sebagai target.",
  };
}
