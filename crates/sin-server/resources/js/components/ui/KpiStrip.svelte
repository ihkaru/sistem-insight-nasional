<script lang="ts">
  export interface KpiTileItem {
    label: string;
    value: string | number;
    note: string;
  }

  interface Props {
    items: KpiTileItem[];
    ariaLabel?: string;
  }

  let { items, ariaLabel = "Ringkasan Indikator Utama" }: Props = $props();
</script>

<div class="kpi-strip" aria-label={ariaLabel}>
  {#each items as item (item.label)}
    <div class="kpi-tile">
      <div class="kpi-label">{item.label}</div>
      <div class="kpi-value">{item.value}</div>
      <div class="kpi-note">{item.note}</div>
    </div>
  {/each}
</div>
