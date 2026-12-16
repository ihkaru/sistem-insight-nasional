<script lang="ts">
  import type { GrowthQualityKpi } from "@/lib/growth-quality-types";

  interface Props {
    kpis: GrowthQualityKpi[];
    compact?: boolean;
  }

  let { kpis, compact = false }: Props = $props();
</script>

<section class="gq-kpi-grid" class:is-compact={compact} aria-label="Empat Sinyal Utama Kualitas Pertumbuhan">
  {#each kpis as kpi (kpi.label)}
    <article class="card gq-kpi-card">
      <div style="display: flex; justify-content: space-between; gap: 0.4rem; align-items: center; flex-wrap: wrap">
        <span class="gq-kpi-label">{kpi.label}</span>
        <span class="mono" style="font-size: 0.72rem; color: {kpi.tone === 'alert' ? 'var(--accent-clay)' : 'var(--ink-muted)'}; font-weight: 600">
          {kpi.period}
        </span>
      </div>
      <strong class="gq-kpi-val">{kpi.value}</strong>
      <p class="gq-kpi-note">{kpi.note}</p>
      <span class="gq-kpi-src">Sumber: {kpi.source}</span>
    </article>
  {/each}
</section>

<style>
  .gq-kpi-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 255px), 1fr));
    gap: 0.85rem;
    margin: 1rem 0 1.25rem;
  }
  .gq-kpi-grid.is-compact {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 230px), 1fr));
    margin: 0;
  }
  .gq-kpi-card {
    padding: 0.9rem 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    min-width: 0;
  }
  .gq-kpi-label {
    font-size: 0.78rem;
    font-weight: 700;
    color: var(--ink-secondary);
  }
  .gq-kpi-val {
    font-family: var(--font-mono);
    font-size: 1.22rem;
    font-variant-numeric: tabular-nums;
    color: var(--ink-primary);
  }
  .gq-kpi-note {
    margin: 0;
    font-size: 0.84rem;
    line-height: 1.45;
    color: var(--ink-secondary);
  }
  .gq-kpi-src {
    margin-top: auto;
    font-size: 0.74rem;
    color: var(--ink-muted);
  }
</style>
