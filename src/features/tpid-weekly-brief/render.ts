import type { Status, VariantResult } from "./types";

const STATUS_LABEL: Record<Status, string> = {
  DI_ATAS: "di atas acuan",
  DALAM_RENTANG: "dalam rentang",
  DI_BAWAH: "di bawah acuan",
  TANPA_ACUAN: "tanpa acuan",
};

export function rupiah(n: number): string {
  return `Rp ${Math.round(n).toString().replace(/\B(?=(\d{3})+(?!\d))/g, ".")}`;
}

export function persen(n: number | null): string {
  if (n === null) return "-";
  const s = n.toFixed(1).replace(".", ",");
  return `${n > 0 ? "+" : ""}${s}%`;
}

function acuanText(r: VariantResult): string {
  if (!r.acuan) return "-";
  const { min, max, jenis, verification } = r.acuan;
  const range = min === max ? rupiah(max) : `${rupiah(min)} sampai ${rupiah(max)}`;
  return `${jenis} ${range} (${verification === "teks-diarsipkan" ? "terarsip" : "sekunder"})`;
}

function row(r: VariantResult): string {
  const gap = r.status === "DI_ATAS" || r.status === "DI_BAWAH" ? ` (${r.gap > 0 ? "+" : ""}${rupiah(r.gap).replace("Rp -", "-Rp ")})` : "";
  return `| ${r.nama} | ${rupiah(r.latest)}/${r.satuan} (${r.latestDate}) | ${persen(r.dayChangePct)} | ${persen(r.weekChangePct)} | ${acuanText(r)} | ${STATUS_LABEL[r.status]}${gap} | ${r.recentBigChange ? `ya: ${r.recentBigChange.date} ${persen(r.recentBigChange.pct)}` : "-"} |`;
}

const HEAD = ["| Komoditas | Harga terakhir | Harian | 7 hari | Acuan | Status | Wajib penjelasan |", "|---|---|---:|---:|---|---|:-:|"];

export interface BriefMeta {
  asOf: string;
  windowDays: number;
  pasarId: number;
  pasarNama: string;
}

export function renderBrief(results: VariantResult[], meta: BriefMeta): string {
  const attention = results.filter((r) => r.needsExplanation || r.status === "DI_ATAS");
  const above = results.filter((r) => r.status === "DI_ATAS").length;
  const explain = results.filter((r) => r.needsExplanation).length;
  const noRef = results.filter((r) => r.status === "TANPA_ACUAN").length;
  const used = [...new Map(results.filter((r) => r.acuan).map((r) => [r.acuan!.id, r.acuan!])).values()];
  const lines = [
    `# Lembar Bahan TPID: Harga ${meta.pasarNama} (per ${meta.asOf})`,
    "",
    `Dibuat otomatis dari data publik SP2KP (\`pasar_id=${meta.pasarId}\`, ${meta.windowDays} hari terakhir). **Belum divalidasi petugas atau TPID.** Bahan ini disiapkan untuk rapat TPID yang sudah terjadwal, bukan untuk rapat baru (prinsip *Sekali Dayung*).`,
    "",
    "## Ringkasan",
    "",
    `- ${results.length} varian komoditas memiliki data. ${above} di atas acuan, ${explain} berubah 5% atau lebih dari hari sebelumnya dalam 7 hari terakhir, ${noRef} tanpa acuan.`,
    "- Perubahan harian 5% atau lebih mewajibkan keterangan penyebab dari dinas (Permendag 3/2023). Harga SP2KP bergerak bertahap, sehingga lembar ini memindai 7 hari terakhir, bukan hanya hari terakhir.",
    "",
    "## Perlu Perhatian",
    "",
    ...(attention.length ? [...HEAD, ...attention.map(row)] : ["Tidak ada varian di atas acuan atau berubah 5% atau lebih."]),
    "",
    "## Seluruh Varian",
    "",
    ...HEAD,
    ...results.map(row),
    "",
    "## Acuan yang Dipakai",
    "",
    ...used.map((a) => `- \`${a.id}\`: ${a.komoditas}, ${a.jenis}, ${a.basis} (${a.verification})`),
    "",
    "## Batasan",
    "",
    "- **Satu pasar.** Data berasal dari satu titik pantau, sehingga tidak mewakili kecamatan pedalaman dan pesisir. Pasar ini belum berstatus acuan IHK 2024 pada data master SP2KP.",
    "- **HAP bukan batas hukum bagi pedagang.** HAP memicu koordinasi atau penugasan BUMN Pangan (Perbadan 12/2024 Pasal 3). HET beras dan Minyakita masih bersumber sekunder dan belum diarsipkan, sehingga baris tersebut tidak boleh dikutip sebagai dasar hukum.",
    "- **Beberapa baris per tanggal** dirata-rata. Tanggal data terakhir bisa lebih tua dari tanggal laporan.",
    "- **Identitas petugas dibuang.** Field akun pemverifikasi yang dikembalikan API publik tidak dibawa ke lembar ini.",
    "- Pola kenaikan bukan bukti sebab. Klaim penyebab memerlukan data pasokan dan distribusi yang belum tersambung.",
    "",
  ];
  return lines.join("\n");
}
