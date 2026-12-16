<script lang="ts">
  import WelfareLineChart from "@/components/welfare/WelfareLineChart.svelte";
  import { findProvisionalIndices } from "@/lib/line-chart-geometry";
  import type {
    IndonesiaGrowthQuality,
    MempawahGrowthQuality,
  } from "@/lib/growth-quality-types";

  interface Props {
    scope: "indonesia" | "mempawah";
    indonesia: IndonesiaGrowthQuality;
    mempawah: MempawahGrowthQuality;
  }

  let { scope, indonesia, mempawah }: Props = $props();

  const idGdpLabels = $derived(indonesia.growth_vs_consumption.map((p) => p.period));
  const idGdpVals = $derived(indonesia.growth_vs_consumption.map((p) => p.gdp_growth_pct));
  const idPkrtVals = $derived(indonesia.growth_vs_consumption.map((p) => p.pkrt_growth_pct));

  const idFiscLabels = $derived(indonesia.fiscal_space_series.map((p) => p.year));
  const idTaxVals = $derived(indonesia.fiscal_space_series.map((p) => p.tax_ratio_pct));
  const idDeficitVals = $derived(indonesia.fiscal_space_series.map((p) => p.deficit_pct_gdp));

  const idLeakLabels = $derived(indonesia.fiscal_leakage_triliun.map((p) => p.year));
  const idTaxExpVals = $derived(indonesia.fiscal_leakage_triliun.map((p) => p.tax_expenditure_t));
  const idDebtIntVals = $derived(indonesia.fiscal_leakage_triliun.map((p) => p.debt_interest_t));

  const idLaborLabels = $derived(indonesia.labor_welfare_series.map((p) => p.year));
  const idInformalVals = $derived(indonesia.labor_welfare_series.map((p) => p.informal_pct));
  const idPovVals = $derived(indonesia.labor_welfare_series.map((p) => p.poverty_p0_pct));

  const mpGdpLabels = $derived(mempawah.growth_vs_consumption.map((p) => p.period));
  const mpGdpVals = $derived(mempawah.growth_vs_consumption.map((p) => p.gdp_growth_pct));
  const mpPkrtVals = $derived(mempawah.growth_vs_consumption.map((p) => p.pkrt_growth_pct));

  const mpApbdLabels = $derived(mempawah.apbd_structure_series.map((p) => p.year));
  const mpTkddVals = $derived(mempawah.apbd_structure_series.map((p) => p.tkdd_share_pct));
  const mpPadVals = $derived(mempawah.apbd_structure_series.map((p) => p.pad_share_pct));
  const mpPegawaiVals = $derived(mempawah.apbd_structure_series.map((p) => p.pegawai_share_pct));
  const mpModalVals = $derived(mempawah.apbd_structure_series.map((p) => p.modal_share_pct));

  const mpLaborLabels = $derived(mempawah.labor_welfare_series.map((p) => p.year));
  const mpInformalVals = $derived(mempawah.labor_welfare_series.map((p) => p.informal_pct));
  const mpPovVals = $derived(mempawah.labor_welfare_series.map((p) => p.poverty_p0_pct));
  const mpGdpSpan = $derived(
    mpGdpLabels.length > 1 ? `${mpGdpLabels[0]}–${mpGdpLabels.at(-1)}` : "2011–2026 Q3"
  );
  const mpApbdSpan = $derived(
    mpApbdLabels.length > 1 ? `${mpApbdLabels[0]}–${mpApbdLabels.at(-1)}` : "2020–2026*"
  );
  const mpLaborSpan = $derived(
    mpLaborLabels.length > 1 ? `${mpLaborLabels[0]}–${mpLaborLabels.at(-1)}` : "2015–2026"
  );
</script>

<section class="welfare-gallery" aria-label="Grafik Kualitas Pertumbuhan Ekonomi">
  <div class="welfare-gallery-grid">
    {#if scope === "indonesia"}
      <WelfareLineChart
        title="1. Pertumbuhan PDB vs Belanja Warga (PK-RT) Indonesia (2020–2026 Q3)"
        subtitle="PDB tahunan 2025 (+5,11%) & berjalan 2026 Q3 (+5,47% YoY), namun PK-RT tertinggal tipis (+4,98% / +5,04%) dengan porsi menyusut ke 51,97%."
        scope="Indonesia · Nasional"
        source="BPS RI · Pertumbuhan Ekonomi Indonesia Menurut Pengeluaran (2020–2026 Triwulan III)"
        decimals={2}
        unit="%"
        labels={idGdpLabels}
        provisionalIndices={findProvisionalIndices(idGdpLabels)}
        provisionalNote="Titik 2026 Q3 (+5,47% YoY) adalah pertumbuhan berjalan triwulan III; angka PDB tahunan 2026 penuh baru dirilis BPS pada Feb 2027."
        series={[
          { name: "Pertumbuhan PDB (%)", color: "var(--brand-teal)", values: idGdpVals },
          { name: "Konsumsi Rumah Tangga / PK-RT (%)", color: "var(--accent-clay)", dashed: true, values: idPkrtVals },
        ]}
      />

      <WelfareLineChart
        title="2. Ruang Fiskal Nasional: Tax Ratio vs Defisit APBN (% PDB)"
        subtitle="Aturan main UU 17/2003 mengunci defisit di bawah 3% PDB (sejak 2022), sementara tax ratio stagnan di ~10,0%–10,4% PDB."
        scope="Indonesia · APBN"
        source="Kemenkeu RI · LKPP & Nota Keuangan APBN (2020–2025)"
        decimals={2}
        unit="%"
        referenceLines={[{ value: 3, label: "Batas Defisit UU 3%", color: "var(--accent-clay)" }]}
        labels={idFiscLabels}
        series={[
          { name: "Tax Ratio (% PDB)", color: "var(--brand-teal)", values: idTaxVals },
          { name: "Defisit APBN (% PDB, nilai absolut)", color: "var(--accent-clay)", dashed: true, values: idDeficitVals },
        ]}
      />

      <WelfareLineChart
        title="3. Titik Bocor APBN: Belanja Perpajakan & Beban Bunga Utang (Rp Triliun)"
        subtitle="Belanja perpajakan (insentif/tax holiday/PPN) melonjak 2× ke Rp572,9 T (2026*), sementara bunga utang menyentuh Rp599,4 T."
        scope="Indonesia · BKF & DJPPR"
        source="Kemenkeu RI · Laporan Belanja Perpajakan BKF (2021–2026*) & Nota Keuangan RAPBN 2026"
        decimals={1}
        unit=" T"
        labels={idLeakLabels}
        provisionalIndices={findProvisionalIndices(idLeakLabels)}
        provisionalNote="Titik 2026* menggunakan proyeksi BKF & APBN KiTa 2026 (bukan LKPP final tahun penuh)."
        series={[
          { name: "Belanja Perpajakan (Rp T)", color: "var(--accent-clay)", values: idTaxExpVals },
          { name: "Pembayaran Bunga Utang (Rp T)", color: "var(--brand-teal)", dashed: true, values: idDebtIntVals },
        ]}
      />

      <WelfareLineChart
        title="4. Saluran Pasar Nasional: Pekerja Informal vs Kemiskinan P0 (2020–2026)"
        subtitle="Kemiskinan P0 turun konsisten ke 8,07% (Mar 2026), tetapi 57,93% pekerja Indonesia masih berada di sektor informal (Ags 2026)."
        scope="Indonesia · Sakernas & Susenas"
        source="BPS RI · Sakernas Agustus (2020–2026) & Susenas Maret Kemiskinan (2020–2026)"
        decimals={2}
        unit="%"
        labels={idLaborLabels}
        series={[
          { name: "Pekerja Informal (%)", color: "var(--accent-clay)", values: idInformalVals },
          { name: "Kemiskinan P0 (%)", color: "var(--brand-teal)", dashed: true, values: idPovVals },
        ]}
      />
    {:else}
      <WelfareLineChart
        title={`1. Ekonomi Mempawah vs Belanja Warga (${mpGdpSpan}, ${mpGdpLabels.length} Titik)`}
        subtitle="Seri panjang 16 tahun: PDRB tahunan 2024–2025 (+6,62% → +8,24%) & berjalan TW III 2026 (+7,67% YoY), tetapi belanja warga (PK-RT) tertahan di 4,65%–5,49% (porsi turun dari 62,2% ke 52,74%)."
        scope={`Kab. Mempawah · ${mpGdpSpan}`}
        source="BPS Kab. Mempawah · PDRB Pengeluaran ADHK 2010 Tahunan & Triwulanan (2011–2026 Q3, PostgreSQL Live)"
        decimals={2}
        unit="%"
        labels={mpGdpLabels}
        provisionalIndices={findProvisionalIndices(mpGdpLabels)}
        provisionalNote="PDRB tahunan 2026 Kab. Mempawah belum rilis (masih berjalan di TW IV 2026; terbit Feb–Mar 2027). Titik 2026 Q3 (+7,67% YoY; kumulatif TW I–III c-to-c +8,02%) bersifat sementara."
        series={[
          { name: "Pertumbuhan PDRB (%)", color: "var(--brand-teal)", values: mpGdpVals },
          { name: "Konsumsi Rumah Tangga / PK-RT (%)", color: "var(--accent-clay)", dashed: true, values: mpPkrtVals },
        ]}
      />

      <WelfareLineChart
        title={`2. Bukti Titik Bocor HKPD: Ketergantungan TKDD Pusat vs Kemandirian PAD (${mpApbdSpan})`}
        subtitle="PPh Badan & PPN masuk 100% APBN (UU 1/2022 HKPD); saat PDRB rekor 2025, TKDD tetap 77,04% dan PAD hanya 16,66% (2026* realisasi berjalan DJPK)."
        scope={`APBD Mempawah · ${mpApbdSpan}`}
        source="DJPK Kemenkeu SIKD · Realisasi APBD Kab. Mempawah (kode 14/05, 2020–2026* PostgreSQL Live)"
        decimals={2}
        unit="%"
        labels={mpApbdLabels}
        provisionalIndices={findProvisionalIndices(mpApbdLabels)}
        provisionalNote="Titik 2026* adalah realisasi berjalan APBD DJPK selama tahun anggaran 2026 (belum realisasi final tahun penuh)."
        series={[
          { name: "Ketergantungan TKDD (%)", color: "var(--accent-clay)", values: mpTkddVals },
          { name: "Kemandirian PAD (%)", color: "var(--brand-teal)", dashed: true, values: mpPadVals },
        ]}
      />

      <WelfareLineChart
        title={`3. Titik Bocor Belanja Daerah: Belanja Pegawai vs Belanja Modal Produktif (${mpApbdSpan})`}
        subtitle="Belanja Pegawai naik ke 46,82% (2025) & 55,52% (2026* berjalan), sedangkan Belanja Modal anjlok dari 23,05% (2024) ke 7,91% (2025) & 2,62% (2026*)."
        scope={`Belanja APBD · ${mpApbdSpan}`}
        source="DJPK Kemenkeu SIKD · Realisasi Belanja APBD Kab. Mempawah (2020–2026* PostgreSQL Live)"
        decimals={2}
        unit="%"
        labels={mpApbdLabels}
        provisionalIndices={findProvisionalIndices(mpApbdLabels)}
        provisionalNote="Titik 2026* adalah realisasi berjalan APBD DJPK selama tahun anggaran 2026 (belum realisasi final tahun penuh)."
        series={[
          { name: "Belanja Pegawai (%)", color: "var(--accent-clay)", values: mpPegawaiVals },
          { name: "Belanja Modal (%)", color: "var(--status-ok)", dashed: true, values: mpModalVals },
        ]}
      />

      <WelfareLineChart
        title={`4. Saluran Pasar Mempawah: Pekerja Informal vs Kemiskinan P0 (${mpLaborSpan})`}
        subtitle="Seri 12 tahun: Kemiskinan P0 turun dari 5,94% (2017) ke 4,01% (2026), tetapi pekerja informal kembali naik ke 57,39% (Ags 2025; 2016 tdk rilis Sakernas)."
        scope={`Kab. Mempawah · ${mpLaborSpan}`}
        source="BPS Kab. Mempawah & Prov. Kalbar · Sakernas (2015–2025) & Susenas (2015–2026, PostgreSQL Live)"
        decimals={2}
        unit="%"
        labels={mpLaborLabels}
        series={[
          { name: "Pekerja Informal (%)", color: "var(--accent-clay)", values: mpInformalVals },
          { name: "Kemiskinan P0 (%)", color: "var(--brand-teal)", dashed: true, values: mpPovVals },
        ]}
      />
    {/if}
  </div>
</section>
