export interface BpsSpec {
  id: string;
  varId: number;
  /** Row selector inside the table, for example the kab/kota code or the employment-status category. */
  turvar: string;
  /** RPJMD indicator name this series is compared with, when one exists. */
  indicator?: string;
  higherIsBetter: boolean | null;
}

export const BPS_DOMAIN = "6104";
export const MEMPAWAH = "6104";
export const KALBAR = "6100";
export const FIRST_YEAR = 2015;
export const LAST_YEAR = 2025;

export const BPS_SPECS: BpsSpec[] = [
  { id: "miskin", varId: 39, turvar: "0", indicator: "Tingkat Kemiskinan", higherIsBetter: false },
  { id: "tpt", varId: 43, turvar: "0", indicator: "Tingkat Pengangguran Terbuka", higherIsBetter: false },
  { id: "ipm", varId: 30, turvar: "0", indicator: "Indeks Pembangunan Manusia", higherIsBetter: true },
  { id: "gini", varId: 288, turvar: "0", indicator: "Rasio Gini", higherIsBetter: false },
  { id: "lpe", varId: 595, turvar: "0", indicator: "Pertumbuhan Ekonomi", higherIsBetter: true },
  { id: "tpak", varId: 78, turvar: "0", higherIsBetter: null },
  { id: "status-pekerjaan", varId: 362, turvar: "172", higherIsBetter: null },
  { id: "pendapatan-daerah-bps", varId: 467, turvar: "0", higherIsBetter: null },
];

export const CKAN_BASE = "https://satudata.mempawahkab.go.id/api/3/action";

export const LOKUS_ORGS = [
  { slug: "badan-pengelola-keuangan-dan-aset-daerah", short: "BPKAD" },
  { slug: "dinas-penanaman-modal-koperasi-ukm-dan-pelayanan-terpadu-satu-pintu", short: "DPMPTSP-UKM" },
] as const;

/** Datasets whose resource rows are downloaded and analysed. Every other dataset only contributes metadata. */
export const ANALYSED_DATASETS = [
  "jumlah-pendapatan-daerah-kabupaten-mempawah-tahun-2020",
  "jumlah-belanja-daerah-kabupaten-mempawah-tahun-2020",
  "jumlah-nib-terbit-tahun-2021",
  "target-dan-capaian-nilai-investasi-2019",
];
