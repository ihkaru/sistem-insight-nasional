<script lang="ts">
  import type { ChartFigureData } from "@/lib/types";

  interface Props {
    chart: ChartFigureData;
    idPrefix?: string;
  }

  let { chart, idPrefix = "" }: Props = $props();
</script>

<figure class="chart-figure" id="{idPrefix}{chart.id}">
  <figcaption class="chart-caption">
    <h3>{chart.title}</h3>
    <p class="chart-sub">{chart.subtitle}</p>
  </figcaption>
  <div class="chart-svg-wrap">{@html chart.svg_html}</div>
  {#if chart.caveat}
    <p class="chart-caveat">{chart.caveat}</p>
  {/if}
  <p class="chart-source">{chart.source_citation}</p>
</figure>
