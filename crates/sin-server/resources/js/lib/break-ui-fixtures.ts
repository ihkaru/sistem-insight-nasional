/**
 * Worst-case realistic Indonesian / Mempawah fixtures modeled after the
 * /break-ui stress-testing methodology (schema-backed extremes, never nonsense).
 * Used by tests and local/dev verification to prevent production overflow & null crashes.
 */

export interface BreakUiCase {
  id: string;
  label: string;
  value: string | number | null | undefined;
}

export const BREAK_UI_TEXT_CASES: BreakUiCase[] = [
  {
    id: "long_opd",
    label: "Nama OPD Panjang (SK Bupati Mempawah)",
    value: "Dinas Sosial, Pemberdayaan Perempuan dan Perlindungan Anak, Pemberdayaan Masyarakat dan Pemerintahan Desa Kabupaten Mempawah",
  },
  {
    id: "long_unbreakable_path",
    label: "URL/Path API Panjang Tanpa Spasi",
    value: "/api/v1/observations?ref_area=6104&domain=statistik_sektoral&indicator=persentase_penduduk_miskin_susenas_maret&format=csv&limit=10000",
  },
  {
    id: "long_unbreakable_email",
    label: "Email Panjang Tanpa Pemisah",
    value: "koordinator.walidata.statistik.sektoral@diskominfo-mempawah-kalimantanbarat.go.id",
  },
  {
    id: "one_char",
    label: "Label Satu Huruf",
    value: "A",
  },
  {
    id: "unicode_diacritics",
    label: "Teks Diakritik & Non-Latin",
    value: "Aleksandra Wiśniewska-Kowalczyk · Nguyễn Thị Minh · 統計データ",
  },
  {
    id: "missing",
    label: "Field Opsional Kosong",
    value: null,
  },
];

export const BREAK_UI_NUMBER_CASES: Array<{ id: string; value: number | null | undefined }> = [
  { id: "zero", value: 0 },
  { id: "one", value: 1 },
  { id: "huge", value: 284_912_345 },
  { id: "tiny_frac", value: 0.00012345 },
  { id: "negative", value: -39.6 },
  { id: "nan", value: Number.NaN },
  { id: "null", value: null },
];
