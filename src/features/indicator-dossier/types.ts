export type { Indicator, IndicatorLevel } from "../../shared/rpjmd.ts";
import type { Indicator } from "../../shared/rpjmd.ts";

export interface Candidate {
  kind: "variabel" | "tabel-statis";
  id: string;
  title: string;
  unit: string | null;
  score: number;
}

export type DossierStatus = "kerangka" | "terisi";
