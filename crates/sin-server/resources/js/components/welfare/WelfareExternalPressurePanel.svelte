<script lang="ts">
  import CloudRain from "lucide-svelte/icons/cloud-rain";
  import Coins from "lucide-svelte/icons/coins";
  import Sprout from "lucide-svelte/icons/sprout";
  import Wind from "lucide-svelte/icons/wind";
  import Badge from "@/components/ui/Badge.svelte";
  import DataTableFigure from "@/components/ui/DataTableFigure.svelte";
  import type { WelfareExternalPressureLive } from "@/lib/welfare-types";

  interface Props {
    pressure: WelfareExternalPressureLive;
  }

  let { pressure }: Props = $props();

  const fmtDec = (v: number, digits = 1): string => v.toFixed(digits).replace(".", ",");
</script>

<section class="wp-section" aria-label="Tekanan Biaya Hidup Eksternal, Pendapatan Pekebun, dan Cuaca 9 Kecamatan Mempawah">
  <div class="wp-head">
    <div>
      <span class="kicker">PostgreSQL Live · Auto-Sync Terjadwal · Koneksi Global ke Dompet Warga Mempawah</span>
      <h2 style="margin: 0.2rem 0 0.25rem; font-size: 1.2rem">
        Tekanan Biaya Hidup, Komoditas Pekebun Rakyat, &amp; Prakiraan Cuaca 9 Kecamatan
      </h2>
      <p style="margin: 0; font-size: 0.86rem; color: var(--ink-muted)">
        Membaca {pressure.total_rows_analyzed.toLocaleString("id-ID")} baris data resmi di PostgreSQL (ECB, BIS, World Bank, NOAA, Open-Meteo, &amp; BMKG) yang langsung memengaruhi harga pangan, biaya pupuk, pendapatan pekebun sawit/karet, dan keselamatan nelayan Mempawah.
      </p>
    </div>
  </div>

  {#if pressure.cost_of_living_cards.length > 0}
    <div class="wp-subhead"><Coins size={15} /> <span>Tekanan Biaya Hidup, Pangan Impor, &amp; Bunga Kredit Warga</span></div>
    <div class="wp-grid">
      {#each pressure.cost_of_living_cards as c (c.id)}
        <article class="card wp-card">
          <div class="wp-top">
            <span class="wp-cat">{c.category}</span>
            <Badge tone={c.tone === "warn" || c.tone === "alert" ? "warn" : "neutral"}>{c.period}</Badge>
          </div>
          <strong class="wp-val">{c.value}</strong>
          <span class="wp-lbl">{c.label}</span>
          <p class="wp-desc">{c.impact_on_warga}</p>
          <span class="wp-src">Sumber: {c.source}</span>
        </article>
      {/each}
    </div>
  {/if}

  {#if pressure.farmer_income_cards.length > 0 || pressure.climate_warning_cards.length > 0}
    <div class="wp-subhead"><Sprout size={15} /> <span>Pendapatan Pekebun Rakyat (Sawit &amp; Karet) &amp; Peringatan Dini Iklim</span></div>
    <div class="wp-grid">
      {#each [...pressure.farmer_income_cards, ...pressure.climate_warning_cards] as c (c.id)}
        <article class="card wp-card">
          <div class="wp-top">
            <span class="wp-cat">{c.category}</span>
            <Badge tone={c.tone === "alert" || c.tone === "warn" ? "warn" : c.tone === "ok" ? "ok" : "neutral"}>
              {c.period}
            </Badge>
          </div>
          <strong class="wp-val">{c.value}</strong>
          <span class="wp-lbl">{c.label}</span>
          <p class="wp-desc">{c.impact_on_warga}</p>
          <span class="wp-src">Sumber: {c.source}</span>
        </article>
      {/each}
    </div>
  {/if}

  {#if pressure.bmkg_kecamatan_forecasts.length > 0}
    <div style="margin-top: 1rem">
      <DataTableFigure
        title={`Prakiraan Cuaca BMKG 3 Hari ke Depan (${pressure.bmkg_kecamatan_forecasts.length} Kecamatan Mempawah)`}
        subtitle="Ringkasan puncak curah hujan, suhu maksimum, dan kecepatan angin 3 hari ke depan untuk acuan harian petani padi, pekebun, dan nelayan pesisir."
        scope="9 Kecamatan · Auto-Sync 07:15 WIB"
        caption="Prakiraan cuaca BMKG 3 hari per kecamatan di Kabupaten Mempawah (hujan maksimum, suhu maksimum, dan angin maksimum)"
        source="BMKG Open Data Prakiraan Cuaca Desa (api.bmkg.go.id) · PostgreSQL Live"
      >
        {#snippet icon()}
          <CloudRain size={17} />
        {/snippet}
        <thead>
          <tr>
            <th scope="col">Kecamatan</th>
            <th scope="col">Titik Pantau</th>
            <th scope="col">Rentang Hari</th>
            <th scope="col">Hujan Maks</th>
            <th scope="col">Suhu Maks</th>
            <th scope="col">Angin Maks</th>
            <th scope="col">Status Cuaca</th>
          </tr>
        </thead>
        <tbody>
          {#each pressure.bmkg_kecamatan_forecasts as row (row.adm4_code)}
            <tr>
              <td><strong>{row.kecamatan}</strong></td>
              <td>{row.desa_sampel}</td>
              <td class="mono">{row.forecast_period}</td>
              <td class="mono">{fmtDec(row.rain_max_mm, 1)} mm</td>
              <td class="mono">{fmtDec(row.temp_max_c, 0)} °C</td>
              <td class="mono"><Wind size={12} style="vertical-align: -2px" /> {fmtDec(row.wind_max_kmh, 1)} km/jam</td>
              <td>
                <Badge tone={row.status_label.includes("Waspada") || row.status_label.includes("Panas") ? "warn" : "ok"}>
                  {row.status_label}
                </Badge>
              </td>
            </tr>
          {/each}
        </tbody>
      </DataTableFigure>
    </div>
  {/if}
</section>

<style>
  .wp-section { margin: 1.35rem 0 1.25rem; }
  .wp-head { margin-bottom: 0.75rem; }
  .wp-subhead {
    display: flex; align-items: center; gap: 0.45rem;
    font-size: 0.92rem; font-weight: 700; color: var(--ink-primary); margin: 0.9rem 0 0.55rem;
  }
  .wp-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 230px), 1fr)); gap: 0.75rem; }
  .wp-card { padding: 0.85rem 0.95rem; display: flex; flex-direction: column; gap: 0.26rem; min-width: 0; }
  .wp-top { display: flex; justify-content: space-between; align-items: center; gap: 0.4rem; flex-wrap: wrap; }
  .wp-cat { font-size: 0.75rem; font-weight: 600; color: var(--ink-muted); }
  .wp-val { font-size: 1.15rem; font-family: var(--font-mono); font-variant-numeric: tabular-nums; color: var(--ink-primary); overflow-wrap: anywhere; }
  .wp-lbl { font-size: 0.82rem; font-weight: 700; color: var(--ink-primary); overflow-wrap: anywhere; }
  .wp-desc { margin: 0; font-size: 0.8rem; line-height: 1.42; color: var(--ink-secondary); overflow-wrap: anywhere; }
  .wp-src { margin-top: auto; padding-top: 0.25rem; font-size: 0.72rem; color: var(--ink-muted); }
  .mono { font-family: var(--font-mono); }
</style>
