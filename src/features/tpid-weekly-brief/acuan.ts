import type { Acuan } from "./types";

interface RawEntry {
  id: string;
  jenis: "HAP" | "HET";
  komoditas: string;
  sp2kp_variants: string[];
  unit: string;
  min: number;
  max: number;
  verification: string;
  basis: string;
}

export const DEFAULT_ACUAN_PATH = "docs/references/05-standar-teknis-interoperabilitas/het-hap-acuan.json";

/** Load reference prices from the evidence-checked JSON, which stays the single source of truth. */
export async function loadAcuan(path: string = DEFAULT_ACUAN_PATH): Promise<Acuan[]> {
  const doc = (await Bun.file(path).json()) as { entries: RawEntry[] };
  return doc.entries.map((e) => ({
    id: e.id,
    jenis: e.jenis,
    komoditas: e.komoditas,
    variants: e.sp2kp_variants,
    unit: e.unit,
    min: e.min,
    max: e.max,
    verification: e.verification,
    basis: e.basis,
  }));
}
