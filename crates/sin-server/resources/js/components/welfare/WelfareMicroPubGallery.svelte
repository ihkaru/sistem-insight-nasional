<script lang="ts">
  import WelfareLineChart from "@/components/welfare/WelfareLineChart.svelte";
  import WelfareBarChart from "@/components/welfare/WelfareBarChart.svelte";
  import DataTableFigure from "@/components/ui/DataTableFigure.svelte";
  import Layers from "lucide-svelte/icons/layers";
  import type { NamedMetricBar, WelfareDashboardReport } from "@/lib/welfare-types";

  interface Props {
    report: WelfareDashboardReport;
  }

  let { report }: Props = $props();

  const engelLabels = $derived(report.wallet_series.map((p) => p.year));
  const engelValues = $derived(report.wallet_series.map((p) => p.engel_share_pct));

  const distBars = $derived<NamedMetricBar[]>(
    report.distribusi_2026.map((d) => ({
      label: `${d.kelompok} (Engel ${d.engel_pct.toFixed(2).replace(".", ",")}% · Protein ${d.protein_gram.toFixed(2).replace(".", ",")}g · RSE ${d.rse_total_pct.toFixed(2).replace(".", ",")}%)`,
      value: d.total_rp / 1000,
      display_value: `Rp${(d.total_rp / 1000).toFixed(0)} rb`,
      highlight: d.kelompok.includes("Terbawah"),
      group: "Susenas 2026",
    }))
  );

  const sakTrendLabels = $derived(report.sakernas_trend.map((s) => s.year));
  const sakFormalVals = $derived(report.sakernas_trend.map((s) => s.formal_pct));
  const sakInformalVals = $derived(report.sakernas_trend.map((s) => s.informal_pct));

  const podesBars = $derived<NamedMetricBar[]>(
    report.podes_2025
      ? [
          {
            label: "Desa/Kel tanpa Keberadaan Bank (dari 67)",
            value: report.podes_2025.tanpa_bank_desa,
            display_value: `${report.podes_2025.tanpa_bank_desa}/67`,
            highlight: true,
            group: "Podes 2025",
          },
          {
            label: "Desa/Kel tanpa Pasar/Pertokoan (dari 67)",
            value: report.podes_2025.tanpa_pasar_desa,
            display_value: `${report.podes_2025.tanpa_pasar_desa}/67`,
            highlight: false,
            group: "Podes 2025",
          },
          {
            label: "Desa SID Tidak Diperbarui / Nihil (dari 60)",
            value:
              report.podes_2025.sid_tidak_diperbarui_desa + report.podes_2025.sid_tidak_ada_desa,
            display_value: `${report.podes_2025.sid_tidak_diperbarui_desa + report.podes_2025.sid_tidak_ada_desa}/60`,
            highlight: false,
            group: "Podes 2025",
          },
          {
            label: "Desa Tanpa Sinyal Internet (Kec. Sadaniang)",
            value: report.podes_2025.internet_blankspot_sadaniang_desa,
            display_value: `${report.podes_2025.internet_blankspot_sadaniang_desa}/67`,
            highlight: true,
            group: "Podes 2025",
          },
          {
            label: "Desa Jalan Terluas Diperkeras Non-Aspal (Sadaniang)",
            value: report.podes_2025.jalan_diperkeras_sadaniang_desa,
            display_value: `${report.podes_2025.jalan_diperkeras_sadaniang_desa}/67`,
            highlight: true,
            group: "Podes 2025",
          },
        ]
      : []
  );

  const apbdesBars = $derived<NamedMetricBar[]>(
    report.apbdes_mempawah
      ? [
          {
            label: "Total Belanja APBDesa 2025 (RSE 2,01%)",
            value: report.apbdes_mempawah.belanja_anggaran_2025_rp / 1_000_000_000,
            display_value: `Rp${(report.apbdes_mempawah.belanja_anggaran_2025_rp / 1_000_000_000).toFixed(2).replace(".", ",")} M`,
            highlight: true,
            group: "APBDesa",
          },
          {
            label: "Total Pendapatan APBDesa 2025 (RSE 1,41%)",
            value: report.apbdes_mempawah.pendapatan_anggaran_2025_rp / 1_000_000_000,
            display_value: `Rp${(report.apbdes_mempawah.pendapatan_anggaran_2025_rp / 1_000_000_000).toFixed(2).replace(".", ",")} M`,
            highlight: false,
            group: "APBDesa",
          },
          {
            label: "Penyelenggaraan Pemdes 2025",
            value: report.apbdes_mempawah.penyelenggaraan_pemdes_2025_rp / 1_000_000_000,
            display_value: `Rp${(report.apbdes_mempawah.penyelenggaraan_pemdes_2025_rp / 1_000_000_000).toFixed(2).replace(".", ",")} M`,
            highlight: false,
            group: "APBDesa",
          },
          {
            label: "Alokasi Dana Desa (ADD) 2025",
            value: report.apbdes_mempawah.add_2025_rp / 1_000_000_000,
            display_value: `Rp${(report.apbdes_mempawah.add_2025_rp / 1_000_000_000).toFixed(2).replace(".", ",")} M`,
            highlight: false,
            group: "APBDesa",
          },
          {
            label: "Dana Desa (APBN) 2025",
            value: report.apbdes_mempawah.dana_desa_2025_rp / 1_000_000_000,
            display_value: `Rp${(report.apbdes_mempawah.dana_desa_2025_rp / 1_000_000_000).toFixed(2).replace(".", ",")} M`,
            highlight: false,
            group: "APBDesa",
          },
          {
            label: "Pelaksanaan Pembangunan Desa 2025",
            value: report.apbdes_mempawah.pembangunan_desa_2025_rp / 1_000_000_000,
            display_value: `Rp${(report.apbdes_mempawah.pembangunan_desa_2025_rp / 1_000_000_000).toFixed(2).replace(".", ",")} M`,
            highlight: true,
            group: "APBDesa",
          },
          {
            label: "Pemberdayaan Masyarakat Desa 2025",
            value: report.apbdes_mempawah.pemberdayaan_2025_rp / 1_000_000_000,
            display_value: `Rp${(report.apbdes_mempawah.pemberdayaan_2025_rp / 1_000_000_000).toFixed(2).replace(".", ",")} M`,
            highlight: false,
            group: "APBDesa",
          },
        ]
      : []
  );

  const provLabels = $derived(report.kalbar_naker_upah_context.map((p) => p.year));
  const provInformal = $derived(report.kalbar_naker_upah_context.map((p) => p.informal_pct));
  const provUnder = $derived(
    report.kalbar_naker_upah_context.map((p) => p.setengah_pengangguran_pct)
  );

  function fmtRp(v: number): string {
    return `Rp${Math.round(v).toLocaleString("id-ID")}`;
  }
</script>

<section class="welfare-gallery" aria-label="Temuan Baru Publikasi Resmi BPS 2024–2026">
  <div class="welfare-gallery-grid">
    <WelfareLineChart
      title="15. Porsi Pengeluaran Pangan (Engel's Share 2020–2026)"
      subtitle="Melonjak ke 59,55% pada 2026 (tertinggi 8 tahun terakhir) — tanda daya beli mayoritas tertekan belanja pangan."
      scope="Kab. Mempawah"
      source="BPS Prov. Kalbar (Konsumsi 2020–2025) & BPS Kab. Mempawah (Statistik Kesra 2026 Tabel 7.1)"
      unit="%"
      labels={engelLabels}
      series={[
        { name: "Engel's Share (Porsi Makanan %)", color: "var(--accent-clay)", values: engelValues },
      ]}
    />

    <WelfareBarChart
      title="16. Distribusi Pengeluaran & Gizi 40%-40%-20% (2026)"
      subtitle="Rasio pengeluaran per kapita 20% Teratas (Rp2,23 jt) vs 40% Terbawah (Rp821 rb) = 2,72× (semua RSE <= 4,3%)."
      scope="Kab. Mempawah"
      source="BPS Kab. Mempawah — Statistik Kesra 2026 Tabel 7.1, 7.2, 7.3 & Lampiran 32–34 (RSE < 3%)"
      items={distBars}
    />

    <WelfareLineChart
      title="17. Dinamika Pekerja Formal vs Informal (Sakernas 2023–2025)"
      subtitle={report.jam_kerja_2024
        ? `Pekerja formal turun lagi ke 42,61% (2025); pada 2024 tercatat ${report.jam_kerja_2024.kurang_35_pct.toFixed(2).replace(".", ",")}% bekerja <35 jam/minggu.`
        : "Pekerja formal turun lagi ke 42,61% (2025) meski TPT menurun."}
      scope="Kab. Mempawah"
      source="BPS Mempawah (Ketenagakerjaan 2023 & 2024 Tabel 6 & 9) + BPS Kalbar (Sakernas Ags 2025 Tabel 3.18.1)"
      unit="%"
      labels={sakTrendLabels}
      series={[
        { name: "Pekerja Informal (%)", color: "var(--accent-clay)", values: sakInformalVals },
        { name: "Pekerja Formal (%)", color: "var(--brand-teal)", values: sakFormalVals },
      ]}
    />

    <WelfareBarChart
      title="18. Disparitas Infrastruktur & Keuangan Desa (Podes 2025)"
      subtitle="4/6 desa di Sadaniang masih blankspot internet & 3/6 jalan diperkeras non-aspal; 60/67 desa/kel tanpa bank fisik."
      scope="67 Desa/Kel Mempawah"
      source="BPS Kab. Mempawah — Statistik Potensi Desa (Podes) 2025 Tabel 4.4, 4.7, 5.2, 5.3, & 6.1"
      items={podesBars}
      maxOverride={67}
    />

    {#if provLabels.length > 0}
      <WelfareLineChart
        title="19. Konteks Provinsi: Informal & Setengah Pengangguran (2024–2026)"
        subtitle={report.upah_kalbar_gender_2026
          ? `BRS 5 Nov 2026: informal naik ke 58,19%; rata-rata upah Kalbar Rp3,05 jt (P Rp2,59 jt vs L Rp3,28 jt) di bawah Nas Rp3,42 jt.`
          : "BRS Sakernas Kalbar Agustus 2026."}
        scope="Konteks Provinsi (6100)"
        source="BPS Prov. Kalbar — BRS No. 71/11/61 (5 Nov 2026) & BRS Ketenagakerjaan RI Ags 2026 Lampiran 8–9"
        unit="%"
        labels={provLabels}
        series={[
          { name: "Pekerja Informal Kalbar (%)", color: "var(--accent-clay)", values: provInformal },
          { name: "Setengah Pengangguran Kalbar (%)", color: "var(--status-warn)", dashed: true, values: provUnder },
        ]}
      />
    {/if}

    {#if apbdesBars.length > 0}
      <WelfareBarChart
        title="20. Postur Keuangan Pemerintah Desa (APBDesa 2025 · 60 Desa)"
        subtitle="Rilis perdana 26 Nov 2026: PADes baru Rp130,6 jt vs transfer Rp136,03 M; belanja pemberdayaan Rp18,41 M (RSE <= 2,01%)."
        scope="60 Desa Kab. Mempawah"
        source="BPS Prov. Kalbar — Statistik Keuangan Pemerintah Desa 2024 & 2025 Tabel 12 & Tabel 21 (26 Nov 2026)"
        items={apbdesBars}
      />
    {/if}
  </div>

  {#if report.distribusi_2026.length > 0}
    <div style="margin-top: 1rem">
      <DataTableFigure
        title="Rincian Pengeluaran, Gizi (Kalori & Protein), & Uji RSE Susenas Maret 2026"
        subtitle="Seluruh estimasi kelompok pengeluaran memiliki RSE 1,14%–2,84% (jauh di bawah ambang 25% laik publikasi BPS)."
        scope="Kab. Mempawah · 2026"
        caption="Tabel distribusi pengeluaran 40%-40%-20%, konsumsi kalori/protein, dan Relative Standard Error (RSE) Susenas 2026"
        source="BPS Kab. Mempawah — Statistik Kesejahteraan Rakyat 2026 Tabel 7.1–7.3 & Lampiran 32–34"
      >
        {#snippet icon()}
          <Layers size={17} />
        {/snippet}
        <thead>
          <tr>
            <th scope="col">Kelompok Pengeluaran</th>
            <th scope="col">Makanan/Bln</th>
            <th scope="col">Total/Kap/Bln</th>
            <th scope="col">Engel</th>
            <th scope="col">Pangsa Total</th>
            <th scope="col">Kalori &amp; Protein/Hr</th>
            <th scope="col">RSE Total</th>
          </tr>
        </thead>
        <tbody>
          {#each report.distribusi_2026 as row (row.kelompok)}
            <tr>
              <td><strong>{row.kelompok}</strong></td>
              <td style="font-family: var(--font-mono)">{fmtRp(row.makanan_rp)}</td>
              <td style="font-family: var(--font-mono)"><strong>{fmtRp(row.total_rp)}</strong></td>
              <td>{row.engel_pct.toFixed(2).replace(".", ",")}%</td>
              <td>{row.pangsa_konsumsi_pct.toFixed(2).replace(".", ",")}%</td>
              <td>
                {row.kalori_kkal.toFixed(0)} kkal · {row.protein_gram.toFixed(2).replace(".", ",")} g
              </td>
              <td style="font-family: var(--font-mono); color: var(--status-ok)">
                {row.rse_total_pct.toFixed(2).replace(".", ",")}%
              </td>
            </tr>
          {/each}
        </tbody>
      </DataTableFigure>
    </div>
  {/if}
</section>
