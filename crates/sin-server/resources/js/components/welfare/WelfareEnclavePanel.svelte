<script lang="ts">
  import TrendingUp from "lucide-svelte/icons/trending-up";
  import MapPin from "lucide-svelte/icons/map-pin";
  import Receipt from "lucide-svelte/icons/receipt";
  import type { EnclaveYearPoint, KecamatanIdmPoint, PbjtCompareRow } from "@/lib/welfare-types";

  interface Props {
    enclaveSeries: EnclaveYearPoint[];
    villageDisparity: KecamatanIdmPoint[];
    pbjtComparison: PbjtCompareRow[];
  }

  let { enclaveSeries, villageDisparity, pbjtComparison }: Props = $props();

  const maxGrowth = $derived(
    Math.max(10, ...enclaveSeries.map((p) => Math.max(Math.abs(p.pdrb_lpe_pct), Math.abs(p.pkrt_lpe_pct))))
  );

  function fmtNum(v: number, digits = 2): string {
    return v.toFixed(digits).replace(".", ",");
  }

  function fmtMiliar(rp: number): string {
    if (rp >= 1_000_000_000) return `Rp${(rp / 1_000_000_000).toFixed(2).replace(".", ",")} M`;
    return `Rp${(rp / 1_000_000).toFixed(1).replace(".", ",")} Jt`;
  }
</script>

<section class="welfare-split" aria-label="Grafik Enklave, Spasial Kecamatan, dan PBJT">
  <div class="welfare-panel">
    <div style="display: flex; align-items: center; gap: 0.45rem; margin-bottom: 0.35rem">
      <TrendingUp size={17} />
      <h2 style="margin: 0; font-size: 1.05rem">PDRB vs Belanja Warga (PK-RT), 2020–2025</h2>
    </div>
    <p style="margin: 0 0 0.7rem; font-size: 0.82rem; color: var(--ink-muted)">
      Menguji apakah laju output ekonomi (LPE) langsung menggerakkan konsumsi rumah tangga atau terserap ke proyek modal (PMTB) &amp; sektor ekspor.
    </p>

    <table class="welfare-table">
      <thead>
        <tr>
          <th>Tahun</th>
          <th>LPE PDRB</th>
          <th>PK-RT Riil</th>
          <th>Porsi PK-RT</th>
          <th>PMTB Share</th>
          <th>Miskin (P0)</th>
        </tr>
      </thead>
      <tbody>
        {#each enclaveSeries as pt (pt.year)}
          <tr>
            <td><strong>{pt.year}</strong></td>
            <td>
              <span>+{fmtNum(pt.pdrb_lpe_pct)}%</span>
              <div class="welfare-bar-track" style="margin-top: 3px">
                <div
                  class="welfare-bar-fill"
                  style={`width: ${Math.min(100, (Math.max(0, pt.pdrb_lpe_pct) / maxGrowth) * 100)}%`}
                ></div>
              </div>
            </td>
            <td>+{fmtNum(pt.pkrt_lpe_pct)}%</td>
            <td>{fmtNum(pt.pkrt_share_pct)}%</td>
            <td>{fmtNum(pt.pmtb_share_pct)}%</td>
            <td>{fmtNum(pt.poverty_p0_pct)}%</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>

  <div class="welfare-panel">
    <div style="display: flex; align-items: center; gap: 0.45rem; margin-bottom: 0.35rem">
      <MapPin size={17} />
      <h2 style="margin: 0; font-size: 1.05rem">Kesenjangan IDM 60 Desa per Kecamatan (2023)</h2>
    </div>
    <p style="margin: 0 0 0.65rem; font-size: 0.82rem; color: var(--ink-muted)">
      Baseline sebelum transisi ke Indeks Desa 6 dimensi. Terlihat jarak tajam koridor pesisir/kota dengan pedalaman.
    </p>
    {#each villageDisparity as row (row.kecamatan)}
      <div class="welfare-bar-row">
        <span style="font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap">
          {row.kecamatan}
        </span>
        <div class="welfare-bar-track" title={`Min ${row.min_idm.toFixed(4)} – Maks ${row.max_idm.toFixed(4)} (${row.desa_count} desa)`}>
          <div
            class="welfare-bar-fill"
            class:is-low={row.avg_idm < 0.8}
            style={`width: ${Math.max(5, Math.min(100, row.avg_idm * 100))}%`}
          ></div>
        </div>
        <span style="font-family: var(--font-mono); text-align: right">{row.avg_idm.toFixed(4)}</span>
      </div>
    {/each}
  </div>
</section>

<section class="welfare-panel" style="margin-top: 1rem" aria-label="Denyut Pajak Konsumsi Lokal PBJT">
  <div style="display: flex; align-items: center; gap: 0.45rem; margin-bottom: 0.35rem">
    <Receipt size={17} />
    <h2 style="margin: 0; font-size: 1.05rem">Denyut Ekonomi Lokal via Realisasi PBJT Bapenda (2024 vs 2025)</h2>
  </div>
  <p style="margin: 0 0 0.6rem; font-size: 0.82rem; color: var(--ink-muted)">
    Rekap 12 bulan realisasi Pajak Barang &amp; Jasa Tertentu sebagai proksi perputaran uang riil UMKM kuliner, hotel, listrik, &amp; jasa lokal.
  </p>
  <table class="welfare-table">
    <thead>
      <tr>
        <th>Jenis PBJT</th>
        <th>Realisasi 2024</th>
        <th>Realisasi 2025</th>
        <th>Pertumbuhan YoY</th>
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
  </table>
</section>
