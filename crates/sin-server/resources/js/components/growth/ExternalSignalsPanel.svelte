<script lang="ts">
  import CloudRain from "lucide-svelte/icons/cloud-rain";
  import Coins from "lucide-svelte/icons/coins";
  import Globe2 from "lucide-svelte/icons/globe-2";
  import Package from "lucide-svelte/icons/package";
  import ExternalSignalsCharts from "@/components/growth/ExternalSignalsCharts.svelte";
  import type { ExternalSignalsLive } from "@/lib/growth-quality-types";

  interface Props {
    signals: ExternalSignalsLive;
  }

  let { signals }: Props = $props();

  const maxTax = $derived(
    Math.max(18, ...signals.asean_tax_peers.map((p) => p.tax_ratio_pct))
  );
</script>

<section class="ext-section" aria-label="Sinyal Cepat Eksternal, Komoditas, Iklim, dan Pembanding ASEAN">
  <div class="ext-header">
    <div>
      <span class="kicker">PostgreSQL Live · Auto-Sync Terjadwal</span>
      <h2 style="margin: 0.2rem 0 0.25rem; font-size: 1.18rem">
        Sinyal Cepat Eksternal: Kurs, Suku Bunga, Komoditas Global, Iklim, &amp; Pembanding ASEAN
      </h2>
      <p style="margin: 0; font-size: 0.86rem; color: var(--ink-muted)">
        Seluruh angka di bawah dibaca langsung dari {signals.total_external_rows.toLocaleString("id-ID")} baris data resmi di PostgreSQL (ECB/Frankfurter, BIS SDMX, World Bank, NOAA, Open-Meteo, &amp; BMKG) tanpa angka tempelan.
      </p>
    </div>
  </div>

  {#if signals.fx_monetary_cards.length > 0}
    <div class="ext-group-title"><Coins size={15} /> <span>Moneter &amp; Nilai Tukar Rupiah</span></div>
    <div class="ext-grid">
      {#each signals.fx_monetary_cards as c (c.id)}
        <article class="card ext-card">
          <div class="ext-top">
            <span class="ext-lbl">{c.label}</span>
            <span class="mono" style="font-size: 0.72rem; color: {c.tone === 'alert' || c.tone === 'warn' ? 'var(--accent-clay)' : 'var(--ink-muted)'}; font-weight: 600">{c.period}</span>
          </div>
          <strong class="ext-val">{c.value}</strong>
          <p class="ext-rel">{c.relevance}</p>
          <span class="ext-src">Sumber: {c.source}</span>
        </article>
      {/each}
    </div>
  {/if}

  {#if signals.commodity_cards.length > 0}
    <div class="ext-group-title"><Package size={15} /> <span>Komoditas Global Penggerak Ekonomi Indonesia &amp; Mempawah</span></div>
    <div class="ext-grid">
      {#each signals.commodity_cards as c (c.id)}
        <article class="card ext-card">
          <div class="ext-top">
            <span class="ext-lbl">{c.label}</span>
            <span class="mono" style="font-size: 0.72rem; color: {c.tone === 'alert' ? 'var(--accent-clay)' : 'var(--ink-muted)'}; font-weight: 600">{c.period}</span>
          </div>
          <strong class="ext-val">{c.value}</strong>
          <p class="ext-rel">{c.relevance}</p>
          <span class="ext-src">Sumber: {c.source}</span>
        </article>
      {/each}
    </div>
  {/if}

  {#if signals.climate_cards.length > 0}
    <div class="ext-group-title"><CloudRain size={15} /> <span>Iklim Global &amp; Cuaca 9 Kecamatan Mempawah</span></div>
    <div class="ext-grid">
      {#each signals.climate_cards as c (c.id)}
        <article class="card ext-card">
          <div class="ext-top">
            <span class="ext-lbl">{c.label}</span>
            <span class="mono" style="font-size: 0.72rem; color: {c.tone === 'alert' || c.tone === 'warn' ? 'var(--accent-clay)' : 'var(--ink-muted)'}; font-weight: 600">{c.period}</span>
          </div>
          <strong class="ext-val">{c.value}</strong>
          <p class="ext-rel">{c.relevance}</p>
          <span class="ext-src">Sumber: {c.source}</span>
        </article>
      {/each}
    </div>
  {/if}

  {#if signals.asean_tax_peers.length > 0}
    <div class="ext-group-title"><Globe2 size={15} /> <span>Pembanding Rasio Pajak terhadap PDB (ASEAN-5)</span></div>
    <div class="card ext-asean-card">
      <div class="ext-asean-bars">
        {#each signals.asean_tax_peers as row (row.country_iso3)}
          <div class="ext-peer-row" class:is-idn={row.highlight}>
            <div class="ext-peer-meta">
              <strong>
                {row.country_name} ({row.year})
                {#if row.source_note}
                  <span style="font-weight: 400; font-size: 0.74rem; color: var(--ink-muted)"> · {row.source_note}</span>
                {/if}
              </strong>
              <span class="ext-peer-num">
                {row.tax_ratio_pct.toFixed(2).replace(".", ",")}% PDB
                {#if row.gdp_growth_pct !== null}
                  · PDB {row.gdp_growth_pct >= 0 ? "+" : ""}{row.gdp_growth_pct.toFixed(2).replace(".", ",")}%
                {/if}
              </span>
            </div>
            <div class="ext-bar-track">
              <div
                class="ext-bar-fill"
                class:is-idn={row.highlight}
                style={`width: ${Math.min(100, (row.tax_ratio_pct / maxTax) * 100)}%`}
              ></div>
            </div>
          </div>
        {/each}
      </div>
      <span class="ext-src" style="margin-top: 0.65rem; display: block">
        Sumber: World Bank Open Data WDI (GC.TAX.TOTL.GD.ZS &amp; NY.GDP.MKTP.KD.ZG) &amp; Kemenkeu RI LKPP (Indonesia) · PostgreSQL Live
      </span>
    </div>
  {/if}

  {#if signals.history}
    <ExternalSignalsCharts history={signals.history} />
  {/if}
</section>

<style>
  .ext-section { margin: 1.5rem 0 1.25rem; }
  .ext-header { margin-bottom: 0.85rem; }
  .ext-group-title {
    display: flex; align-items: center; gap: 0.45rem;
    font-size: 0.92rem; font-weight: 700; color: var(--ink-primary);
    margin: 1rem 0 0.55rem;
  }
  .ext-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 245px), 1fr));
    gap: 0.75rem;
  }
  .ext-card {
    padding: 0.85rem 0.95rem;
    display: flex; flex-direction: column; gap: 0.3rem; min-width: 0;
  }
  .ext-top { display: flex; justify-content: space-between; align-items: center; gap: 0.4rem; flex-wrap: wrap; }
  .ext-lbl { font-size: 0.78rem; font-weight: 700; color: var(--ink-muted); }
  .ext-val { font-size: 1.12rem; color: var(--ink-primary); }
  .ext-rel { margin: 0; font-size: 0.82rem; line-height: 1.42; color: var(--ink-secondary); }
  .ext-src { margin-top: auto; font-size: 0.72rem; color: var(--ink-muted); }
  .ext-asean-card { padding: 0.95rem 1.05rem; min-width: 0; }
  .ext-asean-bars { display: flex; flex-direction: column; gap: 0.6rem; }
  .ext-peer-meta { display: flex; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap; font-size: 0.84rem; margin-bottom: 0.2rem; }
  .ext-peer-row.is-idn strong { color: var(--accent-clay); }
  .ext-peer-num { font-family: var(--font-mono); font-size: 0.8rem; color: var(--ink-secondary); }
  .ext-bar-track { height: 8px; background: var(--bg-subtle); border-radius: 3px; overflow: hidden; }
  .ext-bar-fill { height: 100%; background: var(--brand-teal); border-radius: 3px; }
  .ext-bar-fill.is-idn { background: var(--accent-clay); }
</style>
