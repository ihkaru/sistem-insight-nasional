<script lang="ts">
  import Info from "lucide-svelte/icons/info";
  import Layers from "lucide-svelte/icons/layers";
  import MapIcon from "lucide-svelte/icons/map";
  import RotateCcw from "lucide-svelte/icons/rotate-ccw";
  import Badge from "@/components/ui/Badge.svelte";
  import DtsenMapCanvas from "@/components/welfare/DtsenMapCanvas.svelte";
  import type { DtsenMempawahLive } from "@/lib/welfare-live-types";
  import {
    DTSEN_MAP_METRICS,
    computeColorScale,
    formatMetricValue,
    getMetricValue,
    type DtsenMapMetricId,
    type SlsFeatureInfo,
  } from "@/lib/dtsen-map-helpers";

  interface Props {
    dtsen: DtsenMempawahLive;
  }

  let { dtsen }: Props = $props();

  let activeMetric = $state<DtsenMapMetricId>("rate_pct");
  let selectedDesaCode = $state<string | null>(null);
  let showSlsLayer = $state<boolean>(true);
  let resetTrigger = $state<number>(0);
  let selectedSls = $state<SlsFeatureInfo | null>(null);
  let slsSummary = $state<{ count: number; kk: number; usaha: number } | null>(null);

  const villages = $derived(
    dtsen.all_villages && dtsen.all_villages.length > 0
      ? dtsen.all_villages
      : dtsen.priority_villages
  );
  const sortedVillageOpts = $derived(
    [...villages].sort((a, b) => a.kecamatan.localeCompare(b.kecamatan) || a.desa.localeCompare(b.desa))
  );
  const activeMeta = $derived(
    DTSEN_MAP_METRICS.find((m) => m.id === activeMetric) ?? DTSEN_MAP_METRICS[0]
  );
  const scale = $derived(computeColorScale(villages, activeMetric));
  const selectedVillage = $derived(
    selectedDesaCode ? villages.find((v) => v.bps_code === selectedDesaCode) ?? null : null
  );
  const fmtInt = (n: number): string => n.toLocaleString("id-ID");

  function handleReset() {
    selectedDesaCode = null;
    selectedSls = null;
    slsSummary = null;
    resetTrigger += 1;
  }
</script>

<article class="card dtsen-map-card" aria-label="Peta Sebaran Interaktif Desil 1 dan Batas SLS Mempawah">
  <div class="dm-head">
    <div>
      <div class="dm-title-row">
        <MapIcon size={17} />
        <h3>Peta Sebaran Desil 1 (67 Desa) &amp; Drill-Down Batas RT/SLS Wilkerstat 2026</h3>
      </div>
      <p class="dm-sub">{activeMeta.description} Ketuk atau klik salah satu desa untuk zoom dan melihat batas RT/SLS di dalamnya.</p>
    </div>
    <div class="dm-actions">
      <select
        aria-label="Pilih desa pada peta"
        class="dm-select"
        value={selectedDesaCode ?? ""}
        onchange={(e) => {
          const v = (e.currentTarget as HTMLSelectElement).value;
          selectedDesaCode = v || null;
          selectedSls = null;
        }}
      >
        <option value="">Langsung ke Desa/Kelurahan...</option>
        {#each sortedVillageOpts as v (v.bps_code)}
          <option value={v.bps_code}>{v.kecamatan} · {v.desa} ({fmtInt(v.keluarga)} KK)</option>
        {/each}
      </select>
      {#if selectedDesaCode}
        <button
          type="button"
          class="dm-btn"
          class:is-on={showSlsLayer}
          onclick={() => (showSlsLayer = !showSlsLayer)}
        >
          <Layers size={14} />
          <span>{showSlsLayer ? "Sembunyikan RT/SLS" : "Tampilkan RT/SLS"}</span>
        </button>
        <button type="button" class="dm-btn" onclick={handleReset}>
          <RotateCcw size={14} />
          <span>Reset Mempawah</span>
        </button>
      {/if}
    </div>
  </div>

  <div class="dm-metrics" role="tablist" aria-label="Pilih indikator warna peta">
    {#each DTSEN_MAP_METRICS as m (m.id)}
      <button
        type="button"
        role="tab"
        aria-selected={activeMetric === m.id}
        class="dm-pill"
        class:is-active={activeMetric === m.id}
        onclick={() => (activeMetric = m.id)}
      >
        {m.shortLabel}
      </button>
    {/each}
  </div>

  <DtsenMapCanvas
    {villages}
    {activeMetric}
    {selectedDesaCode}
    selectedSlsId={selectedSls?.idsubsls ?? null}
    {showSlsLayer}
    {resetTrigger}
    onPickFeature={(code, sls) => {
      if (code !== selectedDesaCode) {
        selectedDesaCode = code;
      }
      selectedSls = sls;
    }}
    onSlsSummary={(sum) => (slsSummary = sum)}
  />

  {#if scale.legend.length > 0}
    <div class="dm-legend" aria-label="Legenda warna peta">
      <span class="dm-legend-title">{activeMeta.label}:</span>
      <div class="dm-legend-items">
        {#each scale.legend as bin (bin.label)}
          <span class="dm-legend-bin">
            <i class="dm-swatch" style={`background:${bin.color}`}></i>
            <span>{bin.label}</span>
          </span>
        {/each}
        {#if selectedDesaCode && showSlsLayer}
          <span class="dm-legend-bin">
            <i class="dm-swatch is-sls"></i>
            <span>Batas RT/SLS Wilkerstat</span>
          </span>
        {/if}
      </div>
    </div>
  {/if}

  {#if selectedVillage}
    <div class="dm-inspector">
      <div class="dm-insp-head">
        <div>
          <strong>{selectedVillage.desa}</strong>
          <span class="dm-insp-kec"> · Kec. {selectedVillage.kecamatan} ({selectedVillage.bps_code})</span>
        </div>
        <div class="dm-insp-badges">
          <Badge tone={selectedVillage.prioritas.includes("1") || selectedVillage.prioritas.includes("2") ? "warn" : "neutral"}>
            {selectedVillage.prioritas}
          </Badge>
          <Badge tone="ok">{formatMetricValue(getMetricValue(selectedVillage, activeMetric), activeMetric)}</Badge>
        </div>
      </div>

      <div class="dm-insp-grid">
        <div><span>Desil 1 (DTSEN)</span><strong>{fmtInt(selectedVillage.keluarga)} KK · {fmtInt(selectedVillage.penduduk)} jiwa</strong></div>
        <div>
          <span>Konsentrasi vs KK Wilkerstat</span>
          <strong>
            {selectedVillage.desil1_rate_pct != null ? `${selectedVillage.desil1_rate_pct.toFixed(1).replace(".", ",")}%` : "-"}
            {#if selectedVillage.wilkerstat_kk} ({fmtInt(selectedVillage.wilkerstat_kk)} KK total){/if}
          </strong>
        </div>
        <div><span>0 Program / RTLH</span><strong>{fmtInt(selectedVillage.belum_program)} KK / {fmtInt(selectedVillage.rtlh)} RTLH</strong></div>
        <div><span>Belum Pangan / Usaha</span><strong>{fmtInt(selectedVillage.belum_pangan ?? 0)} KK / {fmtInt(selectedVillage.memiliki_usaha ?? 0)} usaha</strong></div>
        {#if slsSummary}
          <div><span>Cakupan SLS Wilkerstat 2026</span><strong>{fmtInt(slsSummary.count)} RT/SLS · {fmtInt(slsSummary.usaha)} usaha</strong></div>
        {/if}
        {#if selectedSls}
          <div class="is-sls-box">
            <span>SLS Dipilih: {selectedSls.nmsls}</span>
            <strong>{fmtInt(selectedSls.kk)} KK · {fmtInt(selectedSls.btt)} BTT · {fmtInt(selectedSls.usaha)} usaha</strong>
          </div>
        {/if}
      </div>

      <p class="dm-method-note">
        <Info size={14} style="flex-shrink: 0; margin-top: 2px" />
        <span>
          <strong>Batas Metodologi:</strong> Warna desa adalah agregat resmi Desil 1 tingkat <em>Desa/Kelurahan</em> (DTSEN). Garis putus biru di dalam desa menampilkan batas RT/SLS &amp; jumlah KK/usaha Wilkerstat BPS 2026 sebagai panduan lokasi permukiman lapangan · angka Desil 1 tidak dibagi rata ke tingkat RT.
        </span>
      </p>
    </div>
  {/if}

  <p class="dm-source">
    Sumber: Kemenko Pemberdayaan Masyarakat · Dashboard DTSEN Desil 1 (Versi {dtsen.versi_data}, {dtsen.updated_date}) &amp; BPS Kab. Mempawah · Peta Wilkerstat 2026_1 (67 Desa, 9 Kec, 1.333 SLS) · Basemap OpenFreeMap (BSD)
  </p>
</article>

<style>
  .dtsen-map-card { padding: 1rem 1.05rem; margin: 0.95rem 0 1.05rem; display: flex; flex-direction: column; gap: 0.72rem; min-width: 0; overflow-x: clip; }
  .dm-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 0.75rem; flex-wrap: wrap; min-width: 0; }
  .dm-head > div { min-width: 0; max-width: 100%; }
  .dm-title-row { display: flex; align-items: flex-start; gap: 0.45rem; }
  .dm-title-row :global(svg) { flex-shrink: 0; margin-top: 2px; }
  .dm-title-row h3 { margin: 0; font-size: 1.04rem; min-width: 0; overflow-wrap: anywhere; }
  .dm-sub { margin: 0.22rem 0 0; font-size: 0.82rem; color: var(--ink-muted); max-width: 72ch; }
  .dm-actions { display: flex; gap: 0.45rem; flex-wrap: wrap; align-items: center; min-width: 0; max-width: 100%; }
  .dm-select {
    min-height: 44px; padding: 0.4rem 0.65rem; border-radius: var(--radius-sm); font-size: 0.82rem;
    border: 1px solid var(--border-control); min-width: 0; width: min(100%, 320px); max-width: 100%;
    text-overflow: ellipsis; overflow: hidden;
    background: var(--bg-sheet); color: var(--ink-primary);
  }
  .dm-btn {
    min-height: 44px; padding: 0.42rem 0.75rem; border-radius: var(--radius-sm); font-size: 0.8rem; font-weight: 600;
    display: inline-flex; align-items: center; gap: 0.35rem; cursor: pointer;
    border: 1px solid var(--border-control);
    background: var(--bg-sheet); color: var(--ink-primary);
  }
  .dm-btn.is-on { border-color: var(--brand-teal); background: var(--bg-teal-soft); color: var(--brand-teal); }
  .dm-metrics { display: flex; gap: 0.4rem; flex-wrap: wrap; }
  .dm-pill {
    min-height: 44px; padding: 0.38rem 0.72rem; border-radius: var(--radius-sm); font-size: 0.8rem; font-weight: 600;
    cursor: pointer; border: 1px solid var(--border-control);
    background: var(--bg-subtle); color: var(--ink-primary);
  }
  .dm-pill.is-active { background: var(--brand-fill); color: var(--on-brand-fill); border-color: var(--brand-fill); }
  .dm-legend { display: flex; align-items: center; gap: 0.55rem; flex-wrap: wrap; font-size: 0.78rem; color: var(--ink-muted); }
  .dm-legend-title { font-weight: 700; color: var(--ink-primary); }
  .dm-legend-items { display: flex; align-items: center; gap: 0.65rem; flex-wrap: wrap; }
  .dm-legend-bin { display: inline-flex; align-items: center; gap: 0.3rem; }
  .dm-swatch { width: 13px; height: 13px; border-radius: 3px; border: 1px solid rgba(15, 23, 42, 0.18); display: inline-block; }
  .dm-swatch.is-sls { background: rgba(2, 132, 199, 0.18); border: 1.5px dashed #0369a1; }
  .dm-inspector {
    padding: 0.85rem 0.95rem; border-radius: 10px;
    background: var(--bg-subtle);
    border: 1px solid var(--border-rule);
    display: flex; flex-direction: column; gap: 0.65rem;
  }
  .dm-insp-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 0.5rem; flex-wrap: wrap; }
  .dm-insp-head > div { min-width: 0; overflow-wrap: anywhere; }
  .dm-insp-kec { font-size: 0.83rem; color: var(--ink-muted); }
  .dm-insp-badges { display: flex; gap: 0.4rem; flex-wrap: wrap; }
  .dm-insp-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 185px), 1fr)); gap: 0.55rem; }
  .dm-insp-grid > div { display: flex; flex-direction: column; gap: 0.1rem; font-size: 0.8rem; }
  .dm-insp-grid span { color: var(--ink-muted); font-size: 0.74rem; }
  .dm-insp-grid .is-sls-box { padding: 0.35rem 0.55rem; border-radius: 7px; background: rgba(2, 132, 199, 0.1); }
  .dm-method-note { margin: 0; display: flex; gap: 0.4rem; align-items: flex-start; font-size: 0.76rem; line-height: 1.45; color: var(--ink-secondary); }
  .dm-source { margin: 0; font-size: 0.74rem; color: var(--ink-muted); }
</style>
