<script lang="ts">
  import TrendingUp from "lucide-svelte/icons/trending-up";
  import Receipt from "lucide-svelte/icons/receipt";
  import DataTableFigure from "@/components/ui/DataTableFigure.svelte";
  import WelfareBarChart from "@/components/welfare/WelfareBarChart.svelte";
  import type {
    EnclaveYearPoint,
    KecamatanIdmPoint,
    NamedMetricBar,
    PbjtCompareRow,
  } from "@/lib/welfare-types";

  interface Props {
    enclaveSeries: EnclaveYearPoint[];
    villageDisparity: KecamatanIdmPoint[];
    pbjtComparison: PbjtCompareRow[];
  }

  let { enclaveSeries, villageDisparity, pbjtComparison }: Props = $props();

  const maxGrowth = $derived(
    Math.max(
      10,
      ...enclaveSeries.map((p) => Math.max(Math.abs(p.pdrb_lpe_pct), Math.abs(p.pkrt_lpe_pct)))
    )
  );

  const idmBars = $derived<NamedMetricBar[]>(
    villageDisparity.map((row) => ({
      label: `${row.kecamatan} (${row.desa_count} desa · min ${row.min_idm.toFixed(2)}–${row.max_idm.toFixed(2)})`,
      value: row.avg_idm,
      display_value: row.avg_idm.toFixed(4).replace(".", ","),
      highlight: row.avg_idm < 0.8,
      group: "IDM",
    }))
  );

  function fmtNum(v: number, digits = 2): string {
    return v.toFixed(digits).replace(".", ",");
  }

  function fmtMiliar(rp: number): string {
    if (rp >= 1_000_000_000) return `Rp${(rp / 1_000_000_000).toFixed(2).replace(".", ",")} M`;
    return `Rp${(rp / 1_000_000).toFixed(1).replace(".", ",")} Jt`;
  }
</script>

<section class="welfare-split" aria-label="Perbandingan PDRB vs Belanja Warga, Spasial Kecamatan, dan PBJT">
  <DataTableFigure
    title="PDRB vs Belanja Warga (PK-RT), 2011–2025"
    subtitle="Menguji apakah laju output ekonomi (LPE) langsung menggerakkan konsumsi rumah tangga atau terserap ke proyek modal (PMTB) & sektor ekspor."
    scope="Kab. Mempawah"
    caption="Perbandingan laju PDRB, PK-RT riil, porsi PK-RT, porsi PMTB, dan kemiskinan P0 tahun 2011–2025"
    source="BPS Kab. Mempawah — WebAPI PDRB Pengeluaran (Seri 2010) & Susenas Kemiskinan (2011–2025)"
  >
    {#snippet icon()}
      <TrendingUp size={17} />
    {/snippet}
    <thead>
      <tr>
        <th scope="col">Tahun</th>
        <th scope="col">LPE PDRB</th>
        <th scope="col">PK-RT Riil</th>
        <th scope="col">Porsi PK-RT</th>
        <th scope="col">PMTB Share</th>
        <th scope="col">Miskin (P0)</th>
      </tr>
    </thead>
    <tbody>
      {#each enclaveSeries as pt (pt.year)}
        <tr>
          <td><strong>{pt.year}</strong></td>
          <td>
            <span>{pt.pdrb_lpe_pct >= 0 ? "+" : ""}{fmtNum(pt.pdrb_lpe_pct)}%</span>
            <div class="welfare-bar-track" style="margin-top: 3px">
              <div
                class="welfare-bar-fill"
                style={`width: ${Math.min(100, (Math.max(0, pt.pdrb_lpe_pct) / maxGrowth) * 100)}%`}
              ></div>
            </div>
          </td>
          <td>{pt.pkrt_lpe_pct >= 0 ? "+" : ""}{fmtNum(pt.pkrt_lpe_pct)}%</td>
          <td>{fmtNum(pt.pkrt_share_pct)}%</td>
          <td>{fmtNum(pt.pmtb_share_pct)}%</td>
          <td>{fmtNum(pt.poverty_p0_pct)}%</td>
        </tr>
      {/each}
    </tbody>
  </DataTableFigure>

  <WelfareBarChart
    title="Kesenjangan IDM 60 Desa per Kecamatan (2023)"
    subtitle="Baseline sebelum transisi ke Indeks Desa 6 dimensi. Terlihat jarak tajam koridor pesisir/kota dengan pedalaman."
    scope="Kecamatan / Desa Mempawah"
    source="Kemendesa PDTT — Indeks Desa Membangun (IDM) 2023 · 60 Desa Kab. Mempawah"
    items={idmBars}
    maxOverride={1}
  />
</section>

<div style="margin-top: 1rem">
  <DataTableFigure
    title="Denyut Ekonomi Lokal via Realisasi PBJT Bapenda (2024 vs 2025)"
    subtitle="Rekap 12 bulan realisasi Pajak Barang & Jasa Tertentu sebagai gambaran terdekat perputaran uang riil UMKM kuliner, hotel, listrik, & jasa lokal."
    scope="Kab. Mempawah · 2024–2025"
    caption="Perbandingan realisasi PBJT per jenis tahun anggaran 2024 dan 2025 beserta pertumbuhan YoY"
    source="Bapenda Kab. Mempawah & Portal Satu Data Mempawah — Realisasi PBJT Bulanan 2024–2025"
  >
    {#snippet icon()}
      <Receipt size={17} />
    {/snippet}
    <thead>
      <tr>
        <th scope="col">Jenis PBJT</th>
        <th scope="col">Realisasi 2024</th>
        <th scope="col">Realisasi 2025</th>
        <th scope="col">Pertumbuhan YoY</th>
      </tr>
    </thead>
    <tbody>
      {#each pbjtComparison as row (row.label)}
        <tr>
          <td><strong>{row.label}</strong></td>
          <td style="font-family: var(--font-mono)">{fmtMiliar(row.value_2024_rp)}</td>
          <td style="font-family: var(--font-mono)">{fmtMiliar(row.value_2025_rp)}</td>
          <td style="font-family: var(--font-mono); font-weight: 700; color: var(--status-ok)">
            +{fmtNum(row.yoy_pct)}%
          </td>
        </tr>
      {/each}
    </tbody>
  </DataTableFigure>
</div>
