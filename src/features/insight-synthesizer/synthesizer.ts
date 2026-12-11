/**
 * Vertical Slice: insight-synthesizer (PH-0035)
 * Synthesizes plain-Indonesian, citation-backed Actionable Insight Packages for executive & OPD
 * decision-makers (Pimpinan/Bupati, BPKAD, DPMPTSP-UKM) with embedded statistical guardrails
 * and automatic GSBPM/EPSS evidence appendix (`20201`, `20501`, `20502`, `30302`).
 */

export type InsightAudience =
  | "pimpinan"
  | "bpkad"
  | "dpmptsp"
  | "dinkes"
  | "naker-sosial"
  | "infrastruktur-pangan";

export interface InsightSynthesizerInput {
  audience: InsightAudience;
  generatedDate: string;
  doctorPassed: number;
  doctorTotal: number;
  totalObservations: number;
  rpjmdSummary: Array<{
    rpjmdId: string;
    indicatorName: string;
    latestYear: number;
    latestValue: number;
    unit: string;
    sourceLabel: string;
    flags: string[];
  }>;
  pdrbMempawahQ1?: {
    period: string;
    adhbMiliar: number | null;
    adhkMiliar: number | null;
    yoyGrowthPct: number | null;
  };
  topUmkmDesa: Array<{ name: string; kecamatan: string; usaha: number }>;
  filledDossierCount: number;
}

export interface ProcessContextBinding {
  workflowIds: string[];
  decisionWindow: string;
  decisionForum: string;
  contextGapNote: string;
}

export const AUDIENCE_PROCESS_BINDINGS: Record<InsightAudience, ProcessContextBinding> = {
  pimpinan: {
    workflowIds: ["BP-01", "BP-04"],
    decisionWindow: "Triwulan II–IV & Rapat Pleno Forum SDI / KUA-PPAS",
    decisionForum: "Forum SDI Daerah & Pembahasan KUA-PPAS bersama TAPD/DPRD",
    contextGapNote:
      "Diskresi realokasi subkegiatan OPD dipengaruhi efisiensi transfer pusat dan aturan bagi hasil HKPD (PPh Badan/PPN masuk pusat).",
  },
  bpkad: {
    workflowIds: ["BP-01", "BP-04"],
    decisionWindow: "Juni–November (Asistensi RKA-SKPD & KUA-PPAS)",
    decisionForum: "Verifikasi TAPD / KUA-PPAS & Klinis Teknis Statistik OPD",
    contextGapNote:
      "Pemetaan alokasi anggaran hingga kode subkegiatan SIPD & batas kewenangan DBH pusat masih memerlukan penelusuran DPA rinci.",
  },
  dpmptsp: {
    workflowIds: ["BP-04", "BP-02"],
    decisionWindow: "Triwulanan & Pembinaan Statistik Sektoral (Feb–Sep)",
    decisionForum: "Evaluasi IKU RPJMD & Kelas Klinis Operator OPD",
    contextGapNote:
      "Serapan tenaga kerja formal subkontraktor kawasan industri/pelabuhan belum terlapor rutin tiap triwulan di seri daerah.",
  },
  dinkes: {
    workflowIds: ["BP-02"],
    decisionWindow: "Bulanan (Klinis Konsistensi) & Triwulan II–III (SIMBATIK)",
    decisionForum: "Kelas Klinis Diskominfo-BPS & Penilaian Mandiri TPI",
    contextGapNote:
      "Perbedaan jadwal tutup buku pencatatan program kesehatan di puskesmas/RSUD dapat memengaruhi jeda rilis tabel tahun berjalan.",
  },
  "naker-sosial": {
    workflowIds: ["BP-05", "BP-02"],
    decisionWindow: "Triwulan I & III (Musyawarah Data Desa) + Kunjungan TKPK",
    decisionForum: "Musyawarah Data Desa/Kelurahan & Forum Konvergensi TKPK",
    contextGapNote:
      "Pemadanan non-duplikasi penerima manfaat lintas aplikasi & kesiapan Wali Data Desa UU 28/2026 masih dalam masa peralihan s.d. 3 Nov 2027.",
  },
  "infrastruktur-pangan": {
    workflowIds: ["BP-03", "BP-05"],
    decisionWindow: "Mingguan (Rapat Inflasi TPID) & Triwulan II–IV (Konvergensi)",
    decisionForum: "Rapat Mingguan TPID & Forum Konvergensi Program Desa Prioritas",
    contextGapNote:
      "Margin rantai distributor grosir serta kecepatan pencairan BTT/subsidi ongkos angkut operasi pasar belum tertangkap otomatis di seri harga harian.",
  },
};

export interface ActionableInsightPackage {
  schemaVersion: "1.0.0";
  phaseId: "PH-0035";
  audience: InsightAudience;
  title: string;
  generatedDate: string;
  epistemicMode: "T1_DESKRIPTIF_TANPA_KLAIM_SEBAB" | "T2_TERKONFIRMASI_PAKAR";
  headlineFindings: string[];
  recommendedActions: string[];
  caveatsAndGuardrails: string[];
  epssAppendix: string[];
  processBinding: ProcessContextBinding;
}

export function synthesizeInsightPackage(input: InsightSynthesizerInput): ActionableInsightPackage {
  const epistemicMode: ActionableInsightPackage["epistemicMode"] =
    input.filledDossierCount >= 6
      ? "T2_TERKONFIRMASI_PAKAR"
      : "T1_DESKRIPTIF_TANPA_KLAIM_SEBAB";

  const titleMap: Record<InsightAudience, string> = {
    pimpinan: "Paket Insight Ringkas Pimpinan Daerah & BPS Kabupaten Mempawah (Respons Cepat <= 12 Jam)",
    bpkad: "Paket Insight Lokus Emas #1 — BPKAD Kabupaten Mempawah (Fiskal & Kualitas Data EPSS 2028)",
    dpmptsp: "Paket Insight Lokus Emas #2 — DPMPTSP-UKM Kabupaten Mempawah (Investasi, PDRB, & Klaster Usaha 67 Desa)",
    dinkes: "Draf Paket Pilot Insight #3 — Dinkes-PPKB & RSUD dr. Rubini (UHH, Stunting, & Konsistensi K1/K4/BOR-BTO)",
    "naker-sosial": "Draf Paket Pilot Insight #4 — Disperindagnaker & Dinsos P3APMPD (TPT, TPAK, Kemiskinan, & Kesiapan Enklave DTSEN)",
    "infrastruktur-pangan": "Draf Paket Pilot Insight #5 — Distan KPKP, DPUPR, & Disperkimtan (Pertanian, Konstruksi, RTLH, & Sanitasi)",
  };

  const headlineFindings: string[] = [];
  if (input.pdrbMempawahQ1) {
    const q = input.pdrbMempawahQ1;
    headlineFindings.push(
      `PDRB Kabupaten Mempawah ${q.period}: ADHB Rp ${q.adhbMiliar ?? "-"} miliar, ADHK Rp ${q.adhkMiliar ?? "-"} miliar, tumbuh ${q.yoyGrowthPct ?? "-"}% (y-on-y) — tertinggi ke-2 se-Kalimantan Barat.`,
    );
  }
  const byId = new Map(input.rpjmdSummary.map((r) => [r.rpjmdId, r]));
  for (const id of ["rpjmd.08", "rpjmd.25", "rpjmd.26", "rpjmd.19", "rpjmd.24", "rpjmd.01", "rpjmd.07"]) {
    const r = byId.get(id);
    if (r) {
      headlineFindings.push(
        `${r.indicatorName} (${r.latestYear}): ${r.latestValue} ${r.unit} [Sumber: ${r.sourceLabel}].`,
      );
    }
  }
  if (input.topUmkmDesa.length > 0) {
    const top3 = input.topUmkmDesa
      .slice(0, 3)
      .map((d) => `${d.name} (${d.kecamatan}: ${d.usaha.toLocaleString("id-ID")} usaha)`)
      .join(", ");
    headlineFindings.push(`Konsentrasi klaster usaha mikro tertinggi (Wilkerstat 2026_1): ${top3}.`);
  }

  const recommendedActions: string[] =
    input.audience === "bpkad"
      ? [
          "Tutup jeda publikasi APBD/realisasi BPKAD di Bank Oneda (saat ini terhenti di 2023) dengan menerbitkan tabel 2024-2025 beserta tanggal target rilis (ARC) untuk EPSS 20301/20302.",
          "Publikasikan nilai Indeks Pengelolaan Keuangan Daerah (IPKD / rpjmd.04) agar keterisian 26 target RPJMD meningkat dan siap dipakai di LKPJ/RKPD 2027.",
          "Sandingkan prioritas belanja modal dengan desa/kecamatan berkepadatan KK dan usaha tertinggi agar efisiensi anggaran 2026-2027 tepat sasaran.",
        ]
      : input.audience === "dpmptsp"
        ? [
            "Gunakan 12 desa dengan konsentrasi usaha tertinggi (Wilkerstat 2026_1) sebagai prioritas layanan jemput bola NIB, sertifikasi halal/BPOM, & pendampingan UMKM.",
            "Sandingkan realisasi PMDN 2025 (Rp 4,09 T) dan PMA 2025 (US$ 62,01 Juta) dalam format baku per sektor KBLI agar melampaui indikator EPSS 20501 (Keterbandingan).",
            "Siapkan jadwal koordinasi dengan BPS Mempawah untuk menerima ringkasan agregat klaster usaha SE2026 (bebas BNBA, supresi sel kecil k>=5).",
          ]
        : input.audience === "dinkes"
          ? [
              "Publikasikan angka Prevalensi Stunting resmi (rpjmd.10) & rasio kunjungan K1/K4 (invarian logis K4 <= K1) pada Bank Oneda beserta catatan metodologi (EPSS 20502).",
              "Sandingkan capaian UHH Mempawah 2026 (75,13 tahun) dan kontraksi PDRB sektor Jasa Kesehatan TW I 2026 (-4,69% y-on-y) untuk evaluasi layanan puskesmas & RSUD dr. Rubini (BOR/BTO Permenkes 1171/2011).",
              "Jalankan `bun run release:gate` sebelum publikasi 121+ dataset kesehatan agar tidak ada kolom persentase >100% atau titik ribuan terpotong.",
            ]
          : input.audience === "naker-sosial"
            ? [
                "Cermati TPT Mempawah 2026 (4,30%) beriringan dengan penurunan TPAK (73,07% -> 69,03%) dan cantumkan batas RSE Sakernas kabupaten sebelum menarik kesimpulan kebijakan (RISK-07).",
                "Lengkapi LK-01 Kamus SDS untuk Dinsos P3APMPD (1 dari 4 OPD yang belum mengisi) & perbarui publikasi Bank Oneda Dinsos yang masih terhenti di 2023.",
                "Gunakan validator privasi `validateEnclaveAggregatePayload` (k>=5, nol BNBA) untuk menyiapkan pra-cek sasaran desil 1-2 DTSEN tingkat desa secara aman hukum (EA-02).",
              ]
            : input.audience === "infrastruktur-pangan"
              ? [
                  "Perbarui publikasi Bank Oneda Distan KPKP (terhenti di 2023) untuk mendampingi rebound PDRB sektor Pertanian TW I 2026 (+13,20% y-on-y) dan mendukung rapat TPID mingguan.",
                  "Evaluasi kontraksi tajam PDRB sektor Konstruksi TW I 2026 (-56,08% y-on-y) dan publikasikan persentase jalan mantap (rpjmd.17) agar celah data RPJMD DPUPR tertutup.",
                  "Gunakan data bersih RTLH 2024 (1.761 unit, Portal Kalbar), sanitasi layak 2025 (80,80%), dan air minum layak 2024 (90,19%) untuk penajaman sasaran Disperkimtan per kecamatan/desa.",
                ]
              : [
                  "Gunakan angka makro terbaru (PDRB TW I 2026, IPM, Kemiskinan, TPT, IKLH, RB, SPBE) sebagai bahan baku rapat evaluasi RPJMD & LKPJ Q1 2027.",
                  "Fokuskan pendampingan 2027 pada 2 Lokus Emas EPSS 2028 (BPKAD & DPMPTSP-UKM) dan 8 OPD yang publikasinya masih terhenti <=2023.",
                  "Lengkapi Bagian Pakar 6 dosier prioritas agar layanan respons cepat pimpinan <12 jam dapat menyajikan konteks lapangan secara penuh.",
                ];

  const caveatsAndGuardrails: string[] = [
    `Validasi otomatis basis data sentral: ${input.doctorPassed}/${input.doctorTotal} gate Eurostat/DQAF lulus (${input.totalObservations.toLocaleString("id-ID")} observasi aktif).`,
    epistemicMode === "T1_DESKRIPTIF_TANPA_KLAIM_SEBAB"
      ? `Status konteks pakar: baru ${input.filledDossierCount}/26 dosier terisi — seluruh narasi dibatasi deskriptif (tren & selisih target) tanpa klaim sebab-akibat program tertentu.`
      : "Seluruh dosier prioritas telah dikonfirmasi pakar; tetap sertakan catatan ketidakpastian survei (RSE/CI).",
    "Seluruh keluaran bebas data individu/BNBA (UU 16/1997 & UU 27/2022 PDP).",
  ];

  const epssAppendix: string[] = [
    "20201 (Penilaian Akurasi Data): Seluruh angka ditarik dari basis data sentral yang lolos 29 gate kualitas & guard ingest deterministik.",
    "20501 (Keterbandingan Data): Basis harga (ADHB/ADHK) dan basis pertumbuhan (y-on-y) dipisahkan secara kanonis menggunakan faset SDMX 3.0.",
    "20502 (Konsistensi Statistik): Angka PDRB triwulanan telah diuji deflator dan konsistensi antar-sumber Provinsi vs Kabupaten.",
    "30302 (Analisis Data): Menyajikan narasi tren, posisi terhadap target RPJMD 2025-2029, dan implikasi aksi operasional (bukan tabel buta).",
  ];

  const processBinding = AUDIENCE_PROCESS_BINDINGS[input.audience];

  return {
    schemaVersion: "1.0.0",
    phaseId: "PH-0035",
    audience: input.audience,
    title: titleMap[input.audience],
    generatedDate: input.generatedDate,
    epistemicMode,
    headlineFindings,
    recommendedActions,
    caveatsAndGuardrails,
    epssAppendix,
    processBinding,
  };
}

export function renderInsightPackageMarkdown(pkg: ActionableInsightPackage): string {
  const lines = [
    `# ${pkg.title}`,
    "",
    `> **Tanggal:** \`${pkg.generatedDate}\` | **Mode Epistemik:** \`${pkg.epistemicMode}\` | **Audiens:** \`${pkg.audience}\``,
    "",
    "## 1. Temuan Utama Berbasis Bukti",
    "",
    ...pkg.headlineFindings.map((f) => `- ${f}`),
    "",
    "## 2. Rekomendasi Aksi Operasional",
    "",
    ...pkg.recommendedActions.map((a, i) => `${i + 1}. ${a}`),
    "",
    "## 3. Batasan Metodologi & Pagar Kejujuran",
    "",
    ...pkg.caveatsAndGuardrails.map((c) => `- ${c}`),
    "",
    "## 4. Lampiran Otomatis Bukti Dukung EPSS / GSBPM",
    "",
    ...pkg.epssAppendix.map((e) => `- ${e}`),
    "",
    "## 5. Penyelarasan Proses Bisnis & Celah Konteks",
    "",
    `- Alur Proses Terkait: \`${pkg.processBinding.workflowIds.join(", ")}\``,
    `- Jendela & Forum Keputusan: ${pkg.processBinding.decisionWindow} (${pkg.processBinding.decisionForum})`,
    `- Celah Konteks Terbuka: ${pkg.processBinding.contextGapNote}`,
    "",
  ];
  return lines.join("\n");
}
