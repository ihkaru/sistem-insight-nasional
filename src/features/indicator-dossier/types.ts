export type IndicatorLevel = "tujuan" | "sasaran";

export interface Indicator {
  nomor: number;
  misi: string;
  tujuan: string;
  sasaran: string;
  level: IndicatorLevel;
  nama: string;
  satuan: string;
  targets: Record<string, string>;
  pengampu: string;
  /** True when the pengampu column names BPS. A hint only: it does not prove who measures the indicator. */
  bps: boolean;
}

export interface Candidate {
  kind: "variabel" | "tabel-statis";
  id: string;
  title: string;
  unit: string | null;
  score: number;
}

export type DossierStatus = "kerangka" | "terisi";
