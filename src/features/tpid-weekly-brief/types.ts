/** Whitelisted projection of one SP2KP price row. Staff identity fields are never carried here. */
export interface PriceRow {
  tanggal: string; // YYYY-MM-DD
  variantId: number;
  variantNama: string;
  harga: number;
  satuan: string;
  jumlahPedagang: number | null;
}

export interface Acuan {
  id: string;
  jenis: "HAP" | "HET";
  komoditas: string;
  variants: string[];
  unit: string;
  min: number;
  max: number;
  verification: string;
  basis: string;
}

export type Status = "DI_ATAS" | "DALAM_RENTANG" | "DI_BAWAH" | "TANPA_ACUAN";

export interface VariantResult {
  variantId: number;
  nama: string;
  satuan: string;
  latestDate: string;
  latest: number;
  nRowsLatest: number;
  previousDate: string | null;
  dayChangePct: number | null;
  weekDate: string | null;
  weekChangePct: number | null;
  /** Largest-recent day-over-day move of 5% or more inside the look-back window, if any. */
  recentBigChange: { date: string; pct: number } | null;
  /** Permendag 3/2023: a change of 5% or more versus the previous day requires a stated cause. */
  needsExplanation: boolean;
  acuan: Acuan | null;
  status: Status;
  gap: number;
}
