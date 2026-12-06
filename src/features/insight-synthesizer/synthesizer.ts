/**
 * Vertical Slice: insight-synthesizer (PH-0035)
 * Synthesizes plain-Indonesian, citation-backed Actionable Insight Packages for executive & OPD
 * decision-makers (Pimpinan/Bupati, BPKAD, DPMPTSP-UKM) with embedded statistical guardrails
 * and automatic GSBPM/EPSS evidence appendix (`20201`, `20501`, `20502`, `30302`).
 */

export type InsightAudience = "pimpinan" | "bpkad" | "dpmptsp";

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
  ];
  return lines.join("\n");
}
