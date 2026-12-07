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
