<script lang="ts">
  import WelfareLineChart from "@/components/welfare/WelfareLineChart.svelte";
  import WelfareBarChart from "@/components/welfare/WelfareBarChart.svelte";
  import type { NamedMetricBar, WelfareDashboardReport } from "@/lib/welfare-types";

  interface Props {
    report: WelfareDashboardReport;
  }

  let { report }: Props = $props();

  const enclaveYears = $derived(report.enclave_series.map((p) => p.year));
  const q26Labels = $derived(report.quarterly_2026.map((q) => q.period));
  const walletYears = $derived(report.wallet_series.map((w) => w.year));
  const povertyYears = $derived(report.poverty_series.map((p) => p.year));
  const lakuYears = $derived(report.laku_pandai_series.map((p) => p.year));
  const guardYears = $derived(report.guardrail_series.map((g) => g.year));

  const idmBars = $derived<NamedMetricBar[]>(
    report.village_disparity.map((k) => ({
      label: `${k.kecamatan} (${k.desa_count} desa)`,
      value: k.avg_idm,
      display_value: k.avg_idm.toFixed(4).replace(".", ","),
      highlight: k.avg_idm < 0.8,
      group: "IDM",
    }))
  );

  const id25KalbarBars = $derived<NamedMetricBar[]>(
    report.indeks_desa_2025_kalbar.slice(0, 10).map((k) => ({
      label: `${k.kab} (${k.mandiri}/${k.total_desa} Mandiri)`,
      value: k.mandiri_pct,
      display_value: `${k.mandiri_pct.toFixed(1).replace(".", ",")}%`,
      highlight: k.kab === "MEMPAWAH",
      group: "Kalbar",
    }))
  );

  const financingBars = $derived<NamedMetricBar[]>([
    {
      label: "Debitur KUR 2023",
      value: report.financing_summary.kur_2023_debitur,
      display_value: `${report.financing_summary.kur_2023_debitur.toLocaleString("id-ID")} deb`,
      highlight: false,
      group: "KUR",
    },
    {
      label: "Debitur KUR 2024",
      value: report.financing_summary.kur_2024_debitur,
      display_value: `${report.financing_summary.kur_2024_debitur.toLocaleString("id-ID")} deb`,
      highlight: false,
      group: "KUR",
    },
    {
      label: "Debitur KUR 2025",
      value: report.financing_summary.kur_2025_debitur,
      display_value: `${report.financing_summary.kur_2025_debitur.toLocaleString("id-ID")} deb`,
      highlight: true,
      group: "KUR",
    },
    {
      label: "Debitur UMi (Ultra Mikro) 2024",
      value: report.financing_summary.umi_2024_debitur,
      display_value: `${report.financing_summary.umi_2024_debitur.toLocaleString("id-ID")} deb`,
      highlight: false,
      group: "UMi",
    },
    {
      label: "Debitur UMi (Ultra Mikro) 2025",
      value: report.financing_summary.umi_2025_debitur,
      display_value: `${report.financing_summary.umi_2025_debitur.toLocaleString("id-ID")} deb`,
      highlight: true,
      group: "UMi",
    },
  ]);

  const umkTopBars = $derived(report.umk_benchmark.slice(0, 10));
</script>

<section class="welfare-gallery" aria-label="Galeri Grafik Visual Kesejahteraan 5+1">
  <div class="welfare-gallery-grid">
    <WelfareLineChart
      title="1. Divergensi Pertumbuhan PDRB vs Belanja Warga (PK-RT)"
      subtitle="Laju tahunan 2020–2025 (%). Jarak makin lebar pada 2025 (+8,24% vs +4,84%)."
      scope="Kab. Mempawah"
      source="BPS Kab. Mempawah — WebAPI Tabel 2418 & PDRB Pengeluaran ADHK 2010 (2020–2025)"
      unit="%"
      labels={enclaveYears}
      series={[
        { name: "LPE PDRB", color: "var(--accent-clay)", values: report.enclave_series.map((p) => p.pdrb_lpe_pct) },
        { name: "PK-RT Riil", color: "var(--brand-teal)", values: report.enclave_series.map((p) => p.pkrt_lpe_pct) },
      ]}
    />

    <WelfareLineChart
      title="2. Sinyal Terkini 2026 Q1–Q3: PDRB vs PK-RT & Porsi Konsumsi"
      subtitle="Data baru BPS 2026 Q1–Q3: saat PDRB >7,6%, porsi PK-RT turun ke 52,74%."
      scope="Kab. Mempawah · 2026"
      source="BPS Kab. Mempawah — WebAPI PDRB Pengeluaran Triwulanan Seri 2010 (Q1–Q3 2026)"
      unit="%"
      labels={q26Labels}
      series={[
        { name: "PDRB y-on-y", color: "var(--accent-clay)", values: report.quarterly_2026.map((q) => q.pdrb_yoy_pct) },
        { name: "PK-RT y-on-y", color: "var(--brand-teal)", values: report.quarterly_2026.map((q) => q.pkrt_yoy_pct) },
      ]}
    />

    <WelfareLineChart
      title="3. Penyusutan Porsi Belanja Warga vs Lonjakan Investasi (PMTB)"
      subtitle="Distribusi PDRB pengeluaran 2020–2025 (%): porsi PK-RT menyusut 58,96% ke 53,73%."
      scope="Kab. Mempawah"
      source="BPS Kab. Mempawah — WebAPI Distribusi PDRB Menurut Pengeluaran ADHB (2020–2025)"
      unit="%"
      labels={enclaveYears}
      series={[
        { name: "Porsi PK-RT", color: "var(--brand-teal)", values: report.enclave_series.map((p) => p.pkrt_share_pct) },
        { name: "Porsi PMTB", color: "var(--status-warn)", dashed: true, values: report.enclave_series.map((p) => p.pmtb_share_pct) },
      ]}
    />

    <WelfareLineChart
      title="4. Daya Beli Riil per Kapita (2020–2026)"
      subtitle="Pengeluaran riil per kapita disesuaikan (juta Rp/tahun, naik dari Rp7,80 jt ke Rp9,90 jt)."
      scope="Kab. Mempawah"
      source="BPS Kab. Mempawah — WebAPI Tabel Pengeluaran Riil per Kapita Disesuaikan IPM (2020–2026)"
      unit=" jt"
      labels={walletYears}
      series={[
        {
          name: "Pengeluaran Riil",
          color: "var(--status-ok)",
          values: report.wallet_series.map((w) => Number((w.real_exp_ribu / 1000).toFixed(2))),
        },
      ]}
    />

    <WelfareLineChart
      title="5. Kemiskinan (P0) & Pengangguran Terbuka (TPT), 2020–2026"
      subtitle="Persentase penduduk miskin turun ke 4,01% dan TPT ke 4,30% (perlu dikawal kualitas kerja)."
      scope="Kab. Mempawah"
      source="BPS Kab. Mempawah — Susenas (Kemiskinan P0) & Sakernas (TPT) 2020–2026"
      unit="%"
      labels={povertyYears}
      series={[
        { name: "Kemiskinan P0", color: "var(--accent-clay)", values: report.poverty_series.map((p) => p.p0_pct) },
        { name: "TPT", color: "var(--bar-agent)", dashed: true, values: report.poverty_series.map((p) => p.tpt_pct) },
      ]}
    />

    <WelfareLineChart
      title="6. Kedalaman (P1) & Garis Kemiskinan (Ribu Rp/bln)"
      subtitle="P1 membaik ke 0,36 (2026) sementara Garis Kemiskinan naik menjadi Rp522 rb/kap/bln."
      scope="Kab. Mempawah"
      source="BPS Kab. Mempawah — Susenas Makro Indeks Kedalaman (P1) & Keparahan Kemiskinan (P2) 2020–2026"
      decimals={2}
      labels={povertyYears}
      series={[
        { name: "Indeks P1", color: "var(--brand-teal)", values: report.poverty_series.map((p) => p.p1_index) },
        { name: "Indeks P2", color: "var(--status-warn)", dashed: true, values: report.poverty_series.map((p) => p.p2_index) },
      ]}
    />

    <WelfareBarChart
      title="7. Struktur Pekerja Formal vs Informal (Sakernas Agustus 2025)"
      subtitle="Warna terakota = Formal (42,61% / 70.170 org); warna teal = Informal (57,39% / 94.496 org)."
      scope="Kab. Mempawah"
      source="BPS Prov. Kalbar — Keadaan Angkatan Kerja Agustus 2025 Tabel 3.18.1 (Kab. Mempawah)"
      items={report.employment_breakdown}
    />

    <WelfareBarChart
      title="8. Posisi UMK 2025 Mempawah terhadap 14 Kab/Kota Kalbar"
      subtitle="UMK Mempawah Rp2,88 jt setara UMP Kalbar (sorotan terakota) — di bawah koridor industri lain."
      scope="Pembanding Kalbar (Prov. 61)"
      source="Disnakertrans Prov. Kalbar / BPS Kalbar WebAPI 6100 — Penetapan UMK Kab/Kota 2025"
      items={umkTopBars}
    />

    <WelfareBarChart
      title="9. Peringkat Desa Mandiri Indeks Desa 2025 se-Kalbar"
      subtitle="Mempawah #2 se-Kalbar (53/60 desa = 88,33% Mandiri, 5 Maju, 2 Berkembang, 0 Tertinggal)."
      scope="Pembanding Kalbar (Prov. 61)"
      source="Portal Indeks Desa Kemendesa PDTT & BPS Prov. Kalbar WebAPI 6100 (Rekap 2025)"
      items={id25KalbarBars}
      maxOverride={100}
    />

    <WelfareBarChart
      title="10. Kesenjangan IDM 60 Desa per Kecamatan Mempawah (2023)"
      subtitle="Baseline sebelum 6 dimensi: Sadaniang (0,6710) tertinggal 0,2441 poin dari Jongkat (0,9151)."
      scope="Kecamatan / Desa Mempawah"
      source="Kemendesa PDTT — Indeks Desa Membangun (IDM) 2023 · 60 Desa Kab. Mempawah"
      items={idmBars}
      maxOverride={1}
    />

    <WelfareBarChart
      title="11. Struktur UMKM Mempawah Menurut KBLI 2020 (SIDT)"
      subtitle="Didominasi Perdagangan (6.932), Makan-Minum (3.172), & Industri Pengolahan (2.634)."
      scope="Kab. Mempawah · 2024"
      source="KemenkopUKM (SIDT) & Diskoperindag Kab. Mempawah — KBLI 2020 (2024)"
      items={report.umkm_sectors}
    />

    <WelfareBarChart
      title="12. Debitur Pembiayaan Mikro KUR & UMi Mempawah (2023–2025)"
      subtitle={`Penyaluran KUR 2023 Rp${report.financing_summary.kur_2023_miliar_rp.toFixed(2).replace(".", ",")} M; debitur UMi tumbuh ke 3.554 pada 2025.`}
      scope="Kab. Mempawah · 2023–2025"
      source="Ditjen Perbendaharaan (DJPb) Kemenkeu — SIKP Penyaluran KUR & UMi Mempawah 2023–2025"
      items={financingBars}
    />

    <WelfareLineChart
      title="13. Inklusi Keuangan: Pertumbuhan Agen Laku Pandai (2022–2025)"
      subtitle="Jumlah agen formal (individu + badan hukum) naik +44,0% dari 1.981 (2022) menjadi 2.853 (2025)."
      scope="Kab. Mempawah"
      source="Otoritas Jasa Keuangan (OJK) / BPS Kab. Mempawah — Agen Laku Pandai (2022–2025)"
      decimals={0}
      labels={lakuYears}
      series={[
        { name: "Agen Laku Pandai", color: "var(--status-ok)", values: report.laku_pandai_series.map((p) => p.value) },
      ]}
    />

    <WelfareLineChart
      title="14. Rem Pengaman: IKLH (Poin) & Produksi Beras KSA (Ribu Ton)"
      subtitle="Sinyal waspada: IKLH melandai ke 67,30 (2025) & produksi beras turun -39,6% sejak 2024."
      scope="Kab. Mempawah · Guardrail"
      source="KLHK / DLH (IKLH) & BPS Kerangka Sampel Area (KSA Produksi Beras) Mempawah"
      decimals={1}
      labels={guardYears}
      series={[
        { name: "IKLH (poin)", color: "var(--brand-teal)", values: report.guardrail_series.map((g) => g.iklh_poin) },
        { name: "Beras (ribu ton)", color: "var(--accent-clay)", dashed: true, values: report.guardrail_series.map((g) => g.beras_ribu_ton) },
      ]}
    />
  </div>
</section>
