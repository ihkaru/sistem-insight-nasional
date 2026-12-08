import { existsSync } from "node:fs";
import { resolve } from "node:path";
import type { SinAnomalySummary } from "../../shared/sin-client.ts";

/**
 * Vertical Slice: epss-opd-scorecard (PH-0036 + PH-0051 + PH-0052)
 * Harvests live 29-gate Eurostat/DQAF anomalies (`sin anomalies`), 23-OPD Bank Oneda profiling,
 * LK-01 Kamus SDS, and DSSD SIPD completeness into:
 *   1. Deterministic 0-100 OPD Data Quality & IPS/TPSS Scorecard (`PH-0052`)
 *   2. GSBPM & EPSS Auto-Feedback per OPD (`PH-0036`: 20201, 20301, 20302, 20501, 20502, 30302)
 *   3. 38-Indicator EPSS Readiness & Evidence Mapper (`PH-0051`)
 */

export interface OpdProfileInput {
  ckan_slug: string;
  short_name: string;
  official_ckan_title: string;
  pembinaan_role?: string;
  lk01_kamus_sds_filled: boolean;
  ckan_datasets: number;
  ckan_resources: number;
  ckan_xls_legacy_count: number;
  dssd_urusan_codes: string[];
  dssd_indicators_total: number;
  dssd_indicators_non_zero: number;
  rpjmd_links: string[];
  year_range_profiled?: [number, number] | number[];
}

export interface GsbpmEpssFeedbackItem {
  epssCode: string;
  gsbpmPhase: string;
  severity: "tinggi" | "sedang" | "rendah";
  finding: string;
  concreteAction: string;
}

export interface OpdScorecardRow {
  shortName: string;
  officialTitle: string;
  ckanSlug: string;
  pembinaanRole: string;
  latestYear: number | null;
  lk01Filled: boolean;
  dssdFillPct: number;
  liveFlaggedRows: number;
  liveFlagTypes: string[];
  scoreTotal: number;
  grade: "A_SIAP_EPSS" | "B_PERLU_PENGUATAN" | "C_PRIORITAS_PEMBINAAN";
  feedback: GsbpmEpssFeedbackItem[];
}

export interface OpdScorecardReport {
  schemaVersion: "1.0.0";
  phaseIds: ["PH-0036", "PH-0052"];
  totalOpds: number;
  averageScore: number;
  lokusEmasOpds: OpdScorecardRow[];
  rows: OpdScorecardRow[];
}

export interface EpssEvidenceItem {
  code: string;
  domain: string;
  indicatorName: string;
  isWeakBaseline2026: boolean;
  evidencePaths: string[];
  existingEvidenceCount: number;
  status: "siap" | "parsial" | "belum";
  nextAction: string;
}

export interface EpssEvidenceMapReport {
  schemaVersion: "1.0.0";
  phaseId: "PH-0051";
  totalIndicatorsMapped: number;
  siapCount: number;
  parsialCount: number;
  belumCount: number;
  items: EpssEvidenceItem[];
}

const FLAG_TO_GSBPM_EPSS: Record<string, { epss: string; gsbpm: string; advice: string }> = {
  year_as_value_leak: {
    epss: "20201",
    gsbpm: "Process 5.3 (Review & Validate)",
    advice: "Perbaiki pergeseran kolom tahun ke kolom nilai angka pada file CSV/XLSX sebelum unggah ke Bank Oneda.",
  },
  upstream_percentage_out_of_bounds: {
    epss: "20201",
    gsbpm: "Process 5.3 (Review & Validate)",
    advice: "Pastikan kolom persentase dibatasi [0..100%] dan tidak tertukar dengan kolom jumlah absolut.",
  },
  child_exceeds_parent_additive: {
    epss: "20502",
    gsbpm: "Analyse 6.2 (Validate Outputs)",
    advice: "Lakukan rekonsiliasi vertikal agar tidak ada angka kecamatan/sub-unit yang melebihi total kabupaten.",
  },
  parent_convex_hull_violation: {
    epss: "20502",
    gsbpm: "Analyse 6.2 (Validate Outputs)",
    advice: "Uji konsistensi rata-rata tertimbang induk terhadap rentang minimum-maksimum wilayah anak.",
  },
  hidiroglou_berthelot_ratio_outlier: {
    epss: "20201",
    gsbpm: "Process 5.3 (Review & Validate)",
    advice: "Verifikasi lonjakan/penurunan tajam antar-tahun pada unit bernilai besar dan sertakan catatan metodologi.",
  },
  upstream_temporal_outlier_mad: {
    epss: "20201",
    gsbpm: "Process 5.3 (Review & Validate)",
    advice: "Konfirmasi apakah lonjakan seri tahunan merupakan kejadian riil lapangan atau salah satuan/entri.",
  },
  upstream_sudden_zero_collapse: {
    epss: "20201",
    gsbpm: "Process 5.1 (Integrate Data)",
    advice: "Bedakan nilai nol sejati (0) dari data belum tersedia (NULL/kosong) agar tren tidak jatuh ke nol.",
  },
  suspected_carry_forward_flatline: {
    epss: "20301",
    gsbpm: "Collect 4.3 (Run Collection)",
    advice: "Pastikan angka tahun terbaru diperbarui dari sumber primer dan bukan salin-tempel tahun sebelumnya.",
  },
  cross_source_concept_discrepancy: {
    epss: "20502",
    gsbpm: "Analyse 6.2 (Validate Outputs)",
    advice: "Buat berita acara rekonsiliasi singkat jika angka OPD berbeda dengan rilis BPS/DSSD untuk konsep yang sama.",
  },
};

export function matchOpdSlugPrefix(indicatorId: string, ckanSlug: string): boolean {
  if (!indicatorId.startsWith("ckan.")) return false;
  const parts = indicatorId.split(".");
  if (parts.length < 3) return false;
  const orgPrefix = parts[1].toLowerCase();
  const slugLow = ckanSlug.toLowerCase();
  return slugLow.startsWith(orgPrefix) || orgPrefix.startsWith(slugLow.slice(0, 20));
}

export function buildOpdScorecard(
  opds: OpdProfileInput[],
  anomalies?: SinAnomalySummary,
): OpdScorecardReport {
  const anomRows = anomalies?.rows ?? [];

  const rows: OpdScorecardRow[] = opds.map((opd) => {
    const latestYear =
      opd.year_range_profiled && opd.year_range_profiled.length >= 2
        ? opd.year_range_profiled[1]
        : null;
    const dssdFillPct =
      opd.dssd_indicators_total > 0
        ? Math.round((opd.dssd_indicators_non_zero / opd.dssd_indicators_total) * 1000) / 10
        : 0;

    // Match live forensic anomalies belonging to this OPD
    const matchedAnoms = anomRows.filter((r) => matchOpdSlugPrefix(r.indicator_id, opd.ckan_slug));
    const flagSet = new Set<string>();
    for (const a of matchedAnoms) {
      for (const f of a.flags) flagSet.add(f);
    }
    const liveFlagTypes = Array.from(flagSet).sort();

    // Deterministic 100-point rubric
    const freshnessScore = latestYear !== null && latestYear >= 2025 ? 25 : latestYear === 2024 ? 15 : 0;
    const lk01Score = opd.lk01_kamus_sds_filled ? 20 : 0;
    const dssdScore = Math.round((dssdFillPct / 100) * 25);
    const formatScore = opd.ckan_xls_legacy_count === 0 ? 10 : Math.max(0, 10 - opd.ckan_xls_legacy_count);
    const anomalyScore = Math.max(0, 20 - liveFlagTypes.length * 4);
    const scoreTotal = Math.min(100, freshnessScore + lk01Score + dssdScore + formatScore + anomalyScore);

    const grade: OpdScorecardRow["grade"] =
      scoreTotal >= 80
        ? "A_SIAP_EPSS"
        : scoreTotal >= 60
          ? "B_PERLU_PENGUATAN"
          : "C_PRIORITAS_PEMBINAAN";

    const feedback: GsbpmEpssFeedbackItem[] = [];
    if (latestYear === null || latestYear <= 2023) {
      feedback.push({
        epssCode: "20301 / 20302",
        gsbpmPhase: "Disseminate 7.2 (Manage Release)",
        severity: "tinggi",
        finding: `Dataset Bank Oneda terhenti pada tahun ${latestYear ?? "tidak diketahui"} (<=2023).`,
        concreteAction: "Unggah rilis 2024-2025 pada Bank Oneda dan tetapkan tanggal target rilis (ARC) minimal 1 siklus per tahun.",
      });
    }
    if (!opd.lk01_kamus_sds_filled) {
      feedback.push({
        epssCode: "20501",
        gsbpmPhase: "Specify Needs 1.4 (Identify Concepts)",
        severity: "tinggi",
        finding: "LK-01 Kamus Standar Data Statistik (SDS) belum terisi.",
        concreteAction: "Lengkapi 1 formulir LK-01 SDS untuk variabel unggulan OPD dengan pendampingan BPS Mempawah.",
      });
    }
    if (opd.dssd_indicators_total > 0 && dssdFillPct < 45) {
      feedback.push({
        epssCode: "20201",
        gsbpmPhase: "Collect 4.3 (Run Collection)",
        severity: "sedang",
        finding: `Keterisian DSSD SIPD e-Walidata masih ${dssdFillPct}% (${opd.dssd_indicators_non_zero}/${opd.dssd_indicators_total}).`,
        concreteAction: "Prioritaskan pengisian indikator DSSD yang terkait langsung dengan target RPJMD & LPPD sebelum batas RKPD.",
      });
    }
    if (opd.ckan_xls_legacy_count > 0) {
      feedback.push({
        epssCode: "10301",
        gsbpmPhase: "Process 5.1 (Integrate Data)",
        severity: "rendah",
        finding: `Masih terdapat ${opd.ckan_xls_legacy_count} berkas format lawas (.xls) pada Bank Oneda.`,
        concreteAction: "Simpan ulang ke format terbuka CSV (UTF-8, pemisah koma) atau XLSX rapi 1-baris header.",
      });
    }
    for (const flag of liveFlagTypes.slice(0, 3)) {
      const m = FLAG_TO_GSBPM_EPSS[flag];
      if (m) {
        feedback.push({
          epssCode: m.epss,
          gsbpmPhase: m.gsbpm,
          severity: "tinggi",
          finding: `Terdeteksi anomali forensik \`${flag}\` pada observasi live OPD.`,
          concreteAction: m.advice,
        });
      }
    }
    if (feedback.length === 0) {
      feedback.push({
        epssCode: "30302",
        gsbpmPhase: "Analyse 6.3 (Interpret Outputs)",
        severity: "rendah",
        finding: "Kualitas dasar & ketepatan waktu baik; siap naik ke publikasi bernarasi analisis (bukan tabel buta).",
        concreteAction: "Tambahkan 1 paragraf narasi tren 3-5 tahun & perbandingan antarkecamatan pada rilis berikutnya.",
      });
    }

    return {
      shortName: opd.short_name,
      officialTitle: opd.official_ckan_title,
      ckanSlug: opd.ckan_slug,
      pembinaanRole: opd.pembinaan_role ?? "OPD Binaan",
      latestYear,
      lk01Filled: opd.lk01_kamus_sds_filled,
      dssdFillPct,
      liveFlaggedRows: matchedAnoms.length,
      liveFlagTypes,
      scoreTotal,
      grade,
      feedback,
    };
  });

  rows.sort((a, b) => a.scoreTotal - b.scoreTotal || a.shortName.localeCompare(b.shortName));
  const avg = rows.length > 0 ? Math.round((rows.reduce((s, r) => s + r.scoreTotal, 0) / rows.length) * 10) / 10 : 0;
  const lokusEmasOpds = rows.filter(
    (r) => r.pembinaanRole.toLowerCase().includes("lokus emas") || r.shortName === "BPKAD" || r.shortName === "DPMPTSPKUKM",
  );

  return {
    schemaVersion: "1.0.0",
    phaseIds: ["PH-0036", "PH-0052"],
    totalOpds: rows.length,
    averageScore: avg,
    lokusEmasOpds,
    rows,
  };
}

/** 38-Indicator EPSS Readiness & Evidence Mapper (`PH-0051`) spanning all 5 Perban BPS 3/2022 domains. */
const EPSS_38_CATALOG: Array<{
  code: string;
  domain: string;
  name: string;
  weak2026?: boolean;
  paths: string[];
  action: string;
}> = [
  // Domain 1: Prinsip Satu Data Indonesia (10xxx)
  { code: "10101", domain: "Prinsip SDI", name: "Penerapan Standar Data Statistik (SDS)", paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json"], action: "Lengkapi 4 OPD tersisa pada LK-01 SDS (Dinsos, Setda, Dispusip, Bapperida)." },
  { code: "10201", domain: "Prinsip SDI", name: "Penerapan Metadata Statistik (MS-Keg/Var/Ind)", paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/2026-profil-lokus-dan-perbaikan-epss-mempawah.md"], action: "Pastikan MS-Kegiatan BPKAD & DPMPTSP-UKM berstatus Disetujui di INDAH." },
  { code: "10301", domain: "Prinsip SDI", name: "Penerapan Interoperabilitas Data", paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-23-opd-mempawah.json", "crates/sin-core/src/store.rs"], action: "Migrasikan sisa berkas .xls & semicolon CSV ke CSV/XLSX standar terbuka." },
  { code: "10401", domain: "Prinsip SDI", name: "Penerapan Kode Referensi & Data Induk", paths: ["docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.json"], action: "Adopsi crosswalk 10-digit (Jongkat/Siantan) pada seluruh dataset Bank Oneda." },
  // Domain 2: Kualitas Data (20xxx)
  { code: "20101", domain: "Kualitas Data", name: "Relevansi Data terhadap Pengguna", paths: ["docs/architecture/05-peta-titik-nyeri-dan-arah-nilai.md"], action: "Dokumentasikan log konsultasi kebutuhan data dengan pengguna di Forum SDI." },
  { code: "20102", domain: "Kualitas Data", name: "Identifikasi Kebutuhan Data Prioritas", paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/peta-26-rpjmd-rkpd-renja-lppd-dssd.json"], action: "Tetapkan Daftar Data Prioritas Mempawah 2027-2029 lewat SK Bupati." },
  { code: "20201", domain: "Kualitas Data", name: "Penilaian Akurasi Data", weak2026: true, paths: ["crates/sin-core/src/forensics.rs", "crates/sin-core/src/eurostat_forensics.rs", "src/features/opd-release-gate/cli.ts"], action: "Lampirkan laporan `sin doctor` & kartu gerbang rilis pada tiap publikasi BPKAD/DPMPTSP-UKM." },
  { code: "20301", domain: "Kualitas Data", name: "Penjaminan Aktualitas Data", weak2026: true, paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/02-templat-klausul-aktualitas-kak-opd.md"], action: "Sematkan klausul batas jeda rilis (<=6 bulan) di KAK kegiatan 2027." },
  { code: "20302", domain: "Kualitas Data", name: "Pemantauan Ketepatan Waktu Diseminasi", weak2026: true, paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/03-templat-advance-release-calendar-opd-2027.md", "src/features/routine-cycle-calendar/planner.ts"], action: "Terbitkan Advance Release Calendar (ARC) 2027 dan catat tanggal rilis aktual." },
  { code: "20401", domain: "Kualitas Data", name: "Kemudahan Akses Data (Portal Terbuka)", paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/audit-ckan-mempawah-2026-12-04.json"], action: "Pastikan 23/23 OPD aktif merilis di Bank Oneda tanpa broken link." },
  { code: "20402", domain: "Kualitas Data", name: "Ketersediaan Media & Format Penyajian", paths: ["crates/sin-server/resources/js/pages/Article.svelte", "crates/sin-server/src/http/handlers/openapi.rs"], action: "Sediakan format machine-readable (CSV/JSON) berdampingan dengan infografis/narasi." },
  { code: "20403", domain: "Kualitas Data", name: "Kejelasan Metadata & Panduan Baca", paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/README.md"], action: "Isi Bagian Pakar 6 dosier prioritas agar catatan metodologi terbaca jelas." },
  { code: "20501", domain: "Kualitas Data", name: "Keterbandingan Data", weak2026: true, paths: ["crates/sin-core/src/facets.rs", "docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/rekonsiliasi-penamaan-5-indikator-epss.md"], action: "Sajikan seri minimal 3-5 tahun dan perbandingan antarkecamatan pada publikasi lokus." },
  { code: "20502", domain: "Kualitas Data", name: "Konsistensi Statistik", weak2026: true, paths: ["crates/sin-core/src/eurostat_forensics.rs", "src/features/statistical-guardrails/guardrails.ts"], action: "Lampirkan berita acara uji konsistensi (DOC-21, DOC-26, DOC-27) setiap rilis." },
  // Domain 3: Proses Bisnis Statistik (30xxx)
  { code: "30101", domain: "Proses Bisnis", name: "Pendefinisian Kebutuhan Statistik", paths: ["docs/architecture/05-peta-titik-nyeri-dan-arah-nilai.md"], action: "Dokumentasikan KAK kegiatan statistik sektoral BPKAD & DPMPTSP-UKM." },
  { code: "30102", domain: "Proses Bisnis", name: "Desain Pengumpulan & Instrumen", paths: ["docs/references/01-nasional/materi-pelatihan/2026-bps-ri-pss-kurasi-11-modul.md"], action: "Ajukan rekomendasi kegiatan statistik di ROMANTIK sebelum pengumpulan data." },
  { code: "30103", domain: "Proses Bisnis", name: "Desain Pengolahan & Validasi", paths: ["crates/sin-core/src/ingest_guard.rs"], action: "Dokumentasikan aturan validasi otomatis (shift-left ingest_guard) di SOP pengolahan." },
  { code: "30201", domain: "Proses Bisnis", name: "Pembangunan Instrumen & Alur Kerja", paths: ["architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json"], action: "Gunakan templat tidy-data baku agar tidak terjadi header ganda." },
  { code: "30202", domain: "Proses Bisnis", name: "Pengumpulan Data Lapangan / Kompilasi", paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/audit-dssd-sipd-ewalidata-6102.md"], action: "Catat tanggal terima & verifikasi data dari unit pelaksana (kecamatan/puskesmas)." },
  { code: "30301", domain: "Proses Bisnis", name: "Pengolahan & Integrasi Data", paths: ["crates/sin-core/src/ingest.rs"], action: "Simpan log pembersihan anomali (mis. perbaikan titik ribuan & deduplikasi)." },
  { code: "30302", domain: "Proses Bisnis", name: "Analisis Data", weak2026: true, paths: ["src/features/target-trajectory-tracker/cli.ts", "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/lintasan-26-target-rpjmd-dan-fiskal-mempawah.md"], action: "Lampirkan narasi tren, selisih RPJMD, & catatan ketidakpastian pada tiap rilis OPD." },
  { code: "30401", domain: "Proses Bisnis", name: "Diseminasi Produk Statistik", paths: ["crates/sin-server/resources/js/pages/Article.svelte", "crates/sin-server/resources/js/components/article/ArticlePresenterStage.svelte"], action: "Publikasikan ringkasan eksekutif bersamaan dengan tabel data mentah." },
  { code: "30402", domain: "Proses Bisnis", name: "Evaluasi Penyelenggaraan Kegiatan", paths: ["docs/architecture/10-kontrak-pengukuran-dampak-outcome-attribution.md"], action: "Lakukan evaluasi pasca-rilis menggunakan closed-loop-ledger (PH-0036D)." },
  // Domain 4: Kelembagaan (40xxx)
  { code: "40101", domain: "Kelembagaan", name: "Jaminan Transparansi Informasi Statistik", paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/respons-cepat/protokol-12-jam.md"], action: "Publikasikan metodologi dan kebijakan revisi di portal Bank Oneda." },
  { code: "40102", domain: "Kelembagaan", name: "Netralitas & Objektivitas Metodologi", weak2026: true, paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/04-templat-pakta-netralitas-dan-transparansi-metodologi.md"], action: "Tandatangani pakta netralitas metodologi di KAK OPD lokus." },
  { code: "40103", domain: "Kelembagaan", name: "Penjaminan Kualitas Data (Walidata)", weak2026: true, paths: ["src/features/opd-release-gate/cli.ts", "docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/05-draf-sop-quality-gate-walidata-diskominfo.md"], action: "Sahkan SOP Quality Gate Walidata Diskominfo & arsipkan log verifikasi." },
  { code: "40104", domain: "Kelembagaan", name: "Kerahasiaan Data Individu (UU 16/1997 & UU PDP)", paths: ["docs/architecture/01-enterprise-architecture-principles.md", "docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/aset-mikro-se2026-dan-dtsen-mempawah.md"], action: "Pertahankan blokir PII/BNBA otomatis (DOC-04) & uji small-cell suppression k>=5." },
  { code: "40201", domain: "Kelembagaan", name: "Pemenuhan SDM Fungsional Statistisi/Prakom", paths: ["docs/architecture/06-arah-tujuan-dan-penarikan-mundur.md"], action: "Operasionalkan pola Hub-and-Spoke BPS + Prakom/Statistisi Diskominfo (PH-0019Y)." },
  { code: "40202", domain: "Kelembagaan", name: "Peningkatan Kompetensi SDM OPD", paths: ["docs/references/01-nasional/materi-pelatihan/2026-bps-ri-pss-kurasi-11-modul.md"], action: "Arsipkan daftar hadir, materi, dan notula pembinaan statistik sektoral 2027." },
  { code: "40203", domain: "Kelembagaan", name: "Organisasi & Tata Kerja Walidata/Produsen", paths: ["docs/references/00-index/actor-registry.json"], action: "Perbarui SK Tim SDI / Walidata Pendukung bila ada mutasi pejabat." },
  { code: "40204", domain: "Kelembagaan", name: "Koordinasi Forum Satu Data Daerah", paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/peta-kegiatan-rutin-tunggangan.md"], action: "Sajikan scorecard OPD pada jadwal Forum SDI rutin." },
  // Domain 5: Sistem Statistik Nasional (50xxx)
  { code: "50101", domain: "SSN", name: "Pemanfaatan Data Statistik untuk Perencanaan (RPJMD/RKPD)", paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/lintasan-26-target-rpjmd-dan-fiskal-mempawah.md"], action: "Lampirkan lintasan 26 target RPJMD ke dokumen RKPD 2027 & LKPJ." },
  { code: "50102", domain: "SSN", name: "Pemanfaatan Data Statistik untuk Evaluasi Kebijakan", paths: ["docs/architecture/10-kontrak-pengukuran-dampak-outcome-attribution.md"], action: "Catat minimal 3 pemakaian nyata lembar bahan di rapat pimpinan/TPID." },
  { code: "50103", domain: "SSN", name: "Sosialisasi & Literasi Statistik", weak2026: true, paths: ["docs/architecture/07-prototipe-deck-insight.md"], action: "Gunakan deck 1-klik dalam sesi literasi statistik OPD & narasumber." },
  { code: "50201", domain: "SSN", name: "Penyelenggaraan Rekomendasi Statistik (ROMANTIK)", paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/2026-profil-lokus-dan-perbaikan-epss-mempawah.md"], action: "Daftarkan kegiatan statistik baru BPKAD & DPMPTSP-UKM di ROMANTIK." },
  { code: "50202", domain: "SSN", name: "Pembinaan Statistik Sektoral Berkelanjutan", paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/2026-epss-mempawah-baseline-dan-strategi-2028.md"], action: "Terbitkan Kalender Pembinaan PSS 2027 (PH-0053)." },
  { code: "50301", domain: "SSN", name: "Rencana Aksi Satu Data Indonesia Daerah", weak2026: true, paths: ["docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/draf-rencana-aksi-sdi-mempawah-2027-2029.md"], action: "Ajukan draf Rencana Aksi SDI 2027-2029 sebelum 31 Des 2026 (T-25)." },
  { code: "50302", domain: "SSN", name: "Kolaborasi Lintas Tingkat (Desa Cantik & Provinsi)", paths: ["docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.json"], action: "Perluas integrasi profil 67 desa & 4 Desa Cantik dalam siklus RKPD." },
];

export function buildEpssEvidenceMap(repoRoot: string): EpssEvidenceMapReport {
  const items: EpssEvidenceItem[] = EPSS_38_CATALOG.map((entry) => {
    const existing = entry.paths.filter((rel) => existsSync(resolve(repoRoot, rel)));
    const status: EpssEvidenceItem["status"] =
      existing.length === entry.paths.length && existing.length > 0
        ? "siap"
        : existing.length > 0
          ? "parsial"
          : "belum";
    return {
      code: entry.code,
      domain: entry.domain,
      indicatorName: entry.name,
      isWeakBaseline2026: Boolean(entry.weak2026),
      evidencePaths: entry.paths,
      existingEvidenceCount: existing.length,
      status,
      nextAction: entry.action,
    };
  });

  return {
    schemaVersion: "1.0.0",
    phaseId: "PH-0051",
    totalIndicatorsMapped: items.length,
    siapCount: items.filter((i) => i.status === "siap").length,
    parsialCount: items.filter((i) => i.status === "parsial").length,
    belumCount: items.filter((i) => i.status === "belum").length,
    items,
  };
}

export function renderOpdScorecardMarkdown(report: OpdScorecardReport): string {
  const lines = [
    "# Scorecard Mutu Data, Metadata, & Umpan Balik GSBPM/EPSS 23 OPD Kabupaten Mempawah",
    "",
    `> Dibangkitkan secara deterministik oleh \`epss-opd-scorecard\` (\`PH-0036\` + \`PH-0052\`). Rata-rata skor kesiapan 23 OPD: **${report.averageScore} / 100**.`,
    "",
    "## 1. Sorotan Lokus Emas EPSS 2028 (BPKAD & DPMPTSP-UKM)",
    "",
    "| OPD | Peran | Skor | Grade | Tahun Terbaru | LK-01 SDS | DSSD Terisi | Anomali Live | Aksi Utama GSBPM/EPSS |",
    "|---|---|---:|---|---:|---:|---:|---:|---|",
  ];
  for (const r of report.lokusEmasOpds) {
    lines.push(
      `| **${r.shortName}** | ${r.pembinaanRole} | **${r.scoreTotal}** | \`${r.grade}\` | ${r.latestYear ?? "-"} | ${r.lk01Filled ? "Ya" : "Belum"} | ${r.dssdFillPct}% | ${r.liveFlaggedRows} | [${r.feedback[0]?.epssCode}] ${r.feedback[0]?.concreteAction} |`,
    );
  }
  lines.push(
    "",
    "## 2. Peringkat Kesiapan Seluruh 23 OPD (Diurutkan dari Prioritas Pembinaan Teratas)",
    "",
    "| No | OPD | Skor | Grade | Terbaru | LK-01 | DSSD | Flag Live | Umpan Balik GSBPM/EPSS Teratas |",
    "|---:|---|---:|---|---:|:---:|---:|---:|---|",
  );
  report.rows.forEach((r, idx) => {
    lines.push(
      `| ${idx + 1} | ${r.shortName} | ${r.scoreTotal} | \`${r.grade}\` | ${r.latestYear ?? "-"} | ${r.lk01Filled ? "Ya" : "Belum"} | ${r.dssdFillPct}% | ${r.liveFlaggedRows} | [${r.feedback[0]?.epssCode} / ${r.feedback[0]?.gsbpmPhase}] ${r.feedback[0]?.finding} |`,
    );
  });
  lines.push("");
  return lines.join("\n");
}

export function renderEpssEvidenceMapMarkdown(report: EpssEvidenceMapReport): string {
  const lines = [
    "# Pemetaan Kesiapan Bukti Dukung 38 Indikator EPSS Kabupaten Mempawah (`PH-0051`)",
    "",
    `> Total indikator dipetakan: **${report.totalIndicatorsMapped}** (\`siap\`: **${report.siapCount}**, \`parsial\`: **${report.parsialCount}**, \`belum\`: **${report.belumCount}**). Status \`siap\` berarti artefak teknis/templat sudah ada di repositori; pengesahan formal oleh pimpinan OPD/Walidata tetap mengikuti jalur \`[HUMAN]\`.`,
    "",
    "| Kode | Domain | Indikator EPSS | Lemah 2026? | Status Artefak | Aksi Kunci Menuju EPSS 2028 |",
    "|---|---|---|:---:|:---:|---|",
  ];
  for (const it of report.items) {
    lines.push(
      `| \`${it.code}\` | ${it.domain} | ${it.indicatorName} | ${it.isWeakBaseline2026 ? "Ya" : "-"} | \`${it.status}\` | ${it.nextAction} |`,
    );
  }
  lines.push("");
  return lines.join("\n");
}
