import type { Candidate, DossierStatus, Indicator } from "./types.ts";

export const AUTO_BEGIN = "<!-- auto:begin -->";
export const AUTO_END = "<!-- auto:end -->";
export const PLACEHOLDER = "_(belum diisi)_";

const EXPERT_SECTIONS: [string, string][] = [
  ["Definisi operasional", "Rumus dan batasan indikator menurut penerbitnya."],
  ["Sumber data dan metode pengumpulan", "Survei/administrasi, tahun dasar, cakupan wilayah, ukuran sampel kabupaten."],
  ["Periodisitas dan jadwal rilis", "Seberapa sering terbit dan kapan angka terbaru keluar."],
  ["Keandalan di tingkat kabupaten", "Galat relatif (RSE) atau selang kepercayaan. Isi label keandalan A/B/C bila sudah ada aturannya."],
  ["Faktor yang memengaruhi", "Pisahkan fakta (terdokumentasi) dari hipotesis."],
  ["Intervensi OPD terkait", "Program yang diklaim memengaruhi indikator, beserta pemiliknya."],
  ["Catatan perubahan metodologi", "Perubahan tahun dasar, definisi, atau metode yang memutus runtun waktu."],
  ["Penjelasan satu kalimat", "Kalimat yang bisa diucapkan dari hafalan di depan pimpinan."],
];

const QUESTIONS = [
  "Berapa nilai terbaru, dan bagaimana posisinya terhadap target tahun berjalan?",
  "Apakah selisih terhadap target berada di dalam ketidakpastian pengukuran?",
  "Bagaimana indikator ini dihitung dan data apa yang dikumpulkan untuknya?",
  "Apa saja yang memengaruhi nilainya, dan mana yang bisa diintervensi pemerintah daerah?",
  "Apa yang sudah dilakukan, dan apa 1 sampai 3 rekomendasi berikutnya?",
];

export function slugify(name: string): string {
  return name
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
}

export const fileName = (i: Indicator): string => `${String(i.nomor).padStart(2, "0")}-${slugify(i.nama)}.md`;

const cell = (s: string): string => s.replace(/\|/g, "/");

function renderCandidates(candidates: Candidate[]): string {
  if (!candidates.length) {
    return "Tidak ada kandidat dari pencocokan judul. Indikator ini kemungkinan tidak diterbitkan lewat WebAPI BPS, atau namanya berbeda dari judul variabel. Konfirmasi di bagian pakar.";
  }
  const rows = candidates.map((c) => `| ${c.kind} | ${c.id} | ${cell(c.title)} | ${c.unit ? cell(c.unit) : ""} | ${c.score} |`);
  return [
    "Hasil pencocokan judul. **Ini petunjuk untuk divalidasi, bukan pemetaan terkonfirmasi.** Cakupan wilayah tiap variabel wajib dicek.",
    "",
    "| Jenis | ID | Judul | Satuan | Skor |",
    "|---|---|---|---|---|",
    ...rows,
  ].join("\n");
}

export function renderAutoBlock(i: Indicator, candidates: Candidate[], priority = false): string {
  const years = Object.keys(i.targets);
  const lines = [
    AUTO_BEGIN,
    `**Misi:** ${i.misi}`,
    `**Tujuan:** ${i.tujuan}`,
    `**Sasaran:** ${i.level === "tujuan" ? "(indikator tingkat tujuan)" : i.sasaran}`,
    `**Satuan:** ${i.satuan || "-"}`,
    `**Prioritas pengisian:** ${priority ? "ya (gelombang pertama)" : "belum"}`,
    `**Pengampu data (RPJMD Tabel 3.3):** ${i.pengampu}`,
    `**Kolom pengampu menyebut BPS:** ${i.bps ? "ya" : "tidak"} (petunjuk saja. Siapa yang mengukur wajib dikonfirmasi di bagian pakar)`,
    "",
    "### Target RPJMD",
    "",
    `| ${years.join(" | ")} |`,
    `|${years.map(() => ":---:").join("|")}|`,
    `| ${years.map((y) => i.targets[y]).join(" | ")} |`,
    "",
    "### Kandidat Variabel WebAPI BPS (domain 6104)",
    "",
    renderCandidates(candidates),
    "",
    "### Pertanyaan yang Lazim Diajukan",
    "",
    ...QUESTIONS.map((q, n) => `${n + 1}. ${q}`),
    AUTO_END,
  ];
  return lines.join("\n");
}

export function renderExpertZone(): string {
  const parts = ["## Bagian Pakar", "", "Diisi BPS Mempawah. Generator tidak menimpa bagian ini. Ubah `status` di atas menjadi `terisi` setelah semua bagian terisi.", ""];
  for (const [title, hint] of EXPERT_SECTIONS) parts.push(`### ${title}`, "", `_${hint}_`, "", PLACEHOLDER, "");
  return parts.join("\n");
}

export function renderDossier(i: Indicator, candidates: Candidate[], status: DossierStatus = "kerangka", priority = false): string {
  return [
    "---",
    `nomor: ${i.nomor}`,
    `indikator: ${i.nama}`,
    `status: ${status}`,
    "---",
    "",
    `# ${String(i.nomor).padStart(2, "0")}. ${i.nama}`,
    "",
    renderAutoBlock(i, candidates, priority),
    "",
    renderExpertZone(),
  ].join("\n");
}
