<script lang="ts">
  import WelfareLineChart from "@/components/welfare/WelfareLineChart.svelte";
  import { findProvisionalIndices } from "@/lib/line-chart-geometry";
  import type { WelfareDashboardReport } from "@/lib/welfare-types";

  interface Props {
    report: WelfareDashboardReport;
    topic?: string;
  }

  let { report, topic = "semua" }: Props = $props();
  const show = (t: string) => topic === "semua" || topic === t;

  const giniPoints = $derived(
    report.wallet_series.filter(
      (p): p is typeof p & { gini_ratio: number } => p.gini_ratio !== null
    )
  );
  const giniLabels = $derived(giniPoints.map((p) => p.year));
  const giniValues = $derived(giniPoints.map((p) => p.gini_ratio));

  const nutritionLabels = $derived(report.nutrition_series.map((n) => n.year));
  const kaloriValues = $derived(report.nutrition_series.map((n) => n.kalori_kkal));

  const umkHistLabels = $derived(report.umk_history.map((u) => u.year));
  const umkHistValues = $derived(
    report.umk_history.map((u) => Number((u.value / 1_000_000).toFixed(2)))
  );

  const apbdesLabels = $derived(
    report.apbdes_history.map((a) => `${a.year}${a.status === "Anggaran" ? "*" : ""}`)
  );
  const apbdesPendapatan = $derived(
    report.apbdes_history.map((a) => Number((a.pendapatan_rp / 1_000_000_000).toFixed(2)))
  );
  const apbdesBelanja = $derived(
    report.apbdes_history.map((a) => Number((a.belanja_rp / 1_000_000_000).toFixed(2)))
  );

  const sp2kpLabels = $derived(
    (report.sp2kp_monthly_series ?? []).map((p) => {
      const [y, m] = p.month.split("-");
      return `${y.slice(2)}-${m}`;
    })
  );
  const sp2kpBerasMed = $derived((report.sp2kp_monthly_series ?? []).map((p) => p.beras_medium_ribu));
  const sp2kpBerasPrem = $derived((report.sp2kp_monthly_series ?? []).map((p) => p.beras_premium_ribu));
  const sp2kpCabaiKeriting = $derived((report.sp2kp_monthly_series ?? []).map((p) => p.cabai_merah_keriting_ribu));
  const sp2kpCabaiRawit = $derived((report.sp2kp_monthly_series ?? []).map((p) => p.cabai_rawit_merah_ribu));
</script>

<section class="welfare-gallery" aria-label="Galeri Seri Historis Panjang Lintas Tahun">
  <div class="welfare-gallery-grid">
    {#if show("dompet") && giniLabels.length > 0}
      <WelfareLineChart
        title="21. Evolusi Ketimpangan Pengeluaran: Rasio Gini (2011–2025)"
        subtitle="Seri 15 tahun: memuncak ke 0,351 (2016) lalu melandai ke 0,257 (2025); konteks Kalbar Mar 2026 tercatat 0,311."
        scope="Kab. Mempawah"
        source="BPS Kab. Mempawah — WebAPI Tabel Rasio Gini (2011–2025) & BRS Kemiskinan Kalbar Mar 2026"
        decimals={3}
        labels={giniLabels}
        series={[
          { name: "Rasio Gini Mempawah", color: "var(--brand-teal)", values: giniValues },
        ]}
      />
    {/if}

    {#if show("dompet") && nutritionLabels.length > 0}
      <WelfareLineChart
        title="22. Kecukupan Gizi: Konsumsi Kalori Harian (2009–2026)"
        subtitle="Seri 17 titik (2021 tdk tersedia): seluruh tahun berada di bawah AKG 2.100 kkal/kap/hr (2026: 1.912 kkal; B40: 1.619 kkal)."
        scope="Kab. Mempawah"
        source="BPS Kab. Mempawah — WebAPI Var 364 (2009–2020), Konsumsi Kalbar (2022–2025), & Kesra Mempawah 2026 Tabel 7.2"
        decimals={0}
        unit=" kkal"
        labels={nutritionLabels}
        series={[
          { name: "Konsumsi Kalori (kkal/hr)", color: "var(--accent-clay)", values: kaloriValues },
        ]}
      />
    {/if}

    {#if show("kerja") && umkHistLabels.length > 0}
      <WelfareLineChart
        title="23. Trajektori UMK Kab. Mempawah (2019–2026)"
        subtitle="Naik dari Rp2,23 jt (2019) menjadi Rp3,22 jt (2026, SK Gub 1355/NAKERTRAN/2025); UMP Kalbar 2027 tercatat Rp3,32 jt."
        scope="Kab. Mempawah · 2019–2026"
        source="Disnakertrans Prov. Kalbar (sudahinakertrans.kalbarprov.go.id) — SK Gubernur Kalbar 2018–2025"
        decimals={2}
        unit=" jt"
        labels={umkHistLabels}
        series={[
          { name: "UMK Mempawah (Rp juta)", color: "var(--status-ok)", values: umkHistValues },
        ]}
      />
    {/if}

    {#if show("desa_umkm") && apbdesLabels.length > 0}
      <WelfareLineChart
        title="24. Tren Keuangan Pemerintah Desa (APBDesa 2022–2025*)"
        subtitle="60 desa Mempawah: realisasi pendapatan naik Rp127,20 M (2022) ke Rp137,83 M (2024); 2025* angka anggaran (Rp146,76 M belanja)."
        scope="60 Desa Kab. Mempawah"
        source="BPS Prov. Kalbar — Statistik Keuangan Pemerintah Desa 2022–2023 Tabel 14 & 2023–2025 Tabel 12"
        decimals={2}
        unit=" M"
        labels={apbdesLabels}
        provisionalIndices={findProvisionalIndices(apbdesLabels)}
        provisionalNote="Titik 2025* adalah angka APBDesa Anggaran (belum realisasi final seperti 2022–2024)."
        series={[
          { name: "Total Pendapatan (Rp M)", color: "var(--brand-teal)", values: apbdesPendapatan },
          { name: "Total Belanja (Rp M)", color: "var(--accent-clay)", dashed: true, values: apbdesBelanja },
        ]}
      />
    {/if}

    {#if show("dompet") && sp2kpLabels.length > 0}
      <WelfareLineChart
        title="25. Harga Beras Pasar Sebukit Rama (36 Bulan, 2024–2026)"
        subtitle="Rata-rata bulanan dari 32.983 catatan harian SP2KP (707 hari pasar): Medium Rp13,0–15,8 rb/kg & Premium Rp15,4–17,5 rb/kg (7 Des 2026 di atas HET)."
        scope="Pasar Sebukit Rama · 36 Bln"
        source="SP2KP Kemendag RI — API Publik /trx/harga-harian pasar_id=517 (2024-01-02 s.d. 2026-12-07)"
        decimals={2}
        unit=" rb"
        labels={sp2kpLabels}
        series={[
          { name: "Beras Premium (rb/kg)", color: "var(--accent-clay)", values: sp2kpBerasPrem },
          { name: "Beras Medium (rb/kg)", color: "var(--brand-teal)", values: sp2kpBerasMed },
        ]}
      />

      <WelfareLineChart
        title="26. Volatilitas Cabai Pasar Sebukit Rama (36 Bulan, 2024–2026)"
        subtitle="Lonjakan musiman ekstrem menjelang Ramadan & akhir tahun: Cabai Rawit memuncak Rp115,8 rb/kg (Mar 2025) & Rp95,5 rb/kg (Okt 2026)."
        scope="Pasar Sebukit Rama · 36 Bln"
        source="SP2KP Kemendag RI — API Publik /trx/harga-harian pasar_id=517 (2024-01-02 s.d. 2026-12-07)"
        decimals={1}
        unit=" rb"
        labels={sp2kpLabels}
        series={[
          { name: "Cabai Rawit Merah (rb/kg)", color: "var(--accent-clay)", values: sp2kpCabaiRawit },
          { name: "Cabai Merah Keriting (rb/kg)", color: "var(--brand-teal)", dashed: true, values: sp2kpCabaiKeriting },
        ]}
      />
    {/if}
  </div>
</section>
