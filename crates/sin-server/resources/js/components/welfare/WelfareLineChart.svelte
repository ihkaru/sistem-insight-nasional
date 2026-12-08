<script lang="ts">
  import Badge from "@/components/ui/Badge.svelte";
  import {
    buildLinePath,
    buildRangePolygon,
    compactChartLabel,
    computeChartBounds,
    computePivotIndices,
    computeXTickIndices,
    formatAxisNum,
    formatChartNum,
    type ChartRangeBand,
    type ChartReferenceLine,
    type LineSeries,
  } from "@/lib/line-chart-geometry";

  export type { ChartRangeBand, ChartReferenceLine, LineSeries };

  interface Props {
    title: string;
    subtitle: string;
    scope: string;
    source: string;
    unit?: string;
    prefix?: string;
    labels: string[];
    series: LineSeries[];
    decimals?: number;
    referenceLines?: ChartReferenceLine[];
    band?: ChartRangeBand;
  }

  let {
    title,
    subtitle,
    scope,
    source,
    unit = "",
    prefix = "",
    labels,
    series,
    decimals = 2,
    referenceLines = [],
    band,
  }: Props = $props();

  let hoverIdx = $state<number | null>(null);

  const W = 520;
  const H = 216;
  const PAD_L = 50;
  const PAD_R = 20;
  const PAD_T = 22;
  const PAD_B = 30;
  const innerW = W - PAD_L - PAD_R;
  const innerH = H - PAD_T - PAD_B;

  const isDense = $derived(labels.length > 24);
  const bounds = $derived(computeChartBounds(series, referenceLines, band));
  const xTickIndices = $derived(computeXTickIndices(labels.length));
  const showAllPointLabels = $derived(labels.length <= 8 && series.length <= 2);
  const ticks = $derived([bounds.min, (bounds.min + bounds.max) * 0.5, bounds.max]);

  function xAt(idx: number): number {
    return labels.length <= 1 ? PAD_L + innerW / 2 : PAD_L + (idx / (labels.length - 1)) * innerW;
  }

  function yAt(val: number): number {
    const span = Math.max(0.0001, bounds.max - bounds.min);
    return PAD_T + innerH - ((val - bounds.min) / span) * innerH;
  }

  const bandPolygon = $derived(buildRangePolygon(labels.length, band, xAt, yAt));

  function fmt(v: number): string {
    return `${prefix}${formatChartNum(v, decimals)}${unit}`;
  }

  function handlePointerMove(e: PointerEvent): void {
    if (labels.length <= 1) return;
    const rect = (e.currentTarget as SVGSVGElement).getBoundingClientRect();
    if (rect.width <= 0) return;
    const relX = ((e.clientX - rect.left) / rect.width) * W;
    const ratio = Math.max(0, Math.min(1, (relX - PAD_L) / innerW));
    hoverIdx = Math.round(ratio * (labels.length - 1));
  }
</script>

<figure class="welfare-chart-card">
  <figcaption class="welfare-chart-head">
    <div class="welfare-chart-eyebrow">
      <Badge tone={scope.includes("Provinsi") ? "warn" : "neutral"}>{scope}</Badge>
    </div>
    <div class="welfare-chart-title-wrap">
      <h3 style="margin: 0; font-size: 0.98rem; line-height: 1.32">{title}</h3>
      <p style="margin: 0.2rem 0 0; font-size: 0.79rem; line-height: 1.42; color: var(--ink-muted)">{subtitle}</p>
    </div>
  </figcaption>

  <div class="welfare-chart-legend">
    {#each series as s (s.name)}
      <span class="welfare-legend-item">
        <span class="welfare-legend-dot" style={`background:${s.color}`}></span>
        <span>{s.name}</span>
      </span>
    {/each}
    {#if band?.label}
      <span class="welfare-legend-item">
        <span class="welfare-legend-dot" style={`background:${band.color ?? "var(--accent-clay)"}; opacity: 0.35`}></span>
        <span>{band.label}</span>
      </span>
    {/if}
  </div>

  {#if hoverIdx !== null && labels[hoverIdx]}
    <div style="display:flex; flex-wrap:wrap; gap:0.5rem; font-size:0.75rem; font-family:var(--font-mono); color:var(--ink-secondary); padding:0.1rem 0">
      <strong>{labels[hoverIdx]}</strong>
      {#each series as s (s.name)}
        {#if s.values[hoverIdx] !== null && s.values[hoverIdx] !== undefined}
          <span style={`color:${s.color}`}>{s.name}: {fmt(s.values[hoverIdx] as number)}</span>
        {/if}
      {/each}
    </div>
  {/if}

  <svg
    viewBox={`0 0 ${W} ${H}`}
    class="welfare-svg"
    role="img"
    aria-label={title}
    onpointermove={handlePointerMove}
    onpointerleave={() => (hoverIdx = null)}
  >
    {#each ticks as t (t)}
      <line x1={PAD_L} x2={W - PAD_R} y1={yAt(t)} y2={yAt(t)} class="welfare-grid-line" />
      <text x={PAD_L - 6} y={yAt(t) + 3} text-anchor="end" class="welfare-axis-txt">
        {formatAxisNum(t, bounds, decimals)}
      </text>
    {/each}

    {#each referenceLines as rl (rl.label)}
      <line x1={PAD_L} x2={W - PAD_R} y1={yAt(rl.value)} y2={yAt(rl.value)} stroke={rl.color ?? "var(--accent-clay)"} stroke-width="1.1" stroke-dasharray="4 3" opacity="0.7" />
      <text x={W - PAD_R} y={yAt(rl.value) - 3} text-anchor="end" class="welfare-axis-txt" fill={rl.color ?? "var(--accent-clay)"}>{rl.label}</text>
    {/each}

    {#if bandPolygon}
      <polygon points={bandPolygon} fill={band?.color ?? "var(--accent-clay)"} opacity="0.16" />
    {/if}

    {#each labels as lbl, i (`${i}-${lbl}`)}
      {#if xTickIndices.has(i)}
        <text x={xAt(i)} y={H - 8} text-anchor={i === 0 ? "start" : i === labels.length - 1 ? "end" : "middle"} class="welfare-axis-txt">
          {compactChartLabel(lbl, labels.length, isDense)}
        </text>
      {/if}
    {/each}

    {#if hoverIdx !== null}
      <line x1={xAt(hoverIdx)} x2={xAt(hoverIdx)} y1={PAD_T} y2={H - PAD_B} stroke="var(--ink-muted)" stroke-width="1" stroke-dasharray="2 2" opacity="0.6" />
    {/if}

    {#each series as s, sIdx (s.name)}
      {@const pivots = computePivotIndices(s.values, labels.length)}
      <path
        d={buildLinePath(s.values, xAt, yAt)}
        fill="none"
        stroke={s.color}
        stroke-width={isDense ? "1.9" : labels.length > 10 ? "2.2" : "2.6"}
        stroke-dasharray={s.dashed ? "5 4" : undefined}
        stroke-linecap="round"
        stroke-linejoin="round"
      />
      {#each s.values as val, i (i)}
        {#if val !== null && (!isDense || hoverIdx === i || pivots.has(i))}
          <circle
            cx={xAt(i)}
            cy={yAt(val)}
            r={hoverIdx === i ? "4.8" : isDense ? "2.8" : labels.length > 10 ? "3.2" : "4"}
            fill={s.color}
            stroke="var(--bg-sheet)"
            stroke-width="1.4"
          >
            <title>{labels[i]} · {s.name}: {fmt(val)}</title>
          </circle>
          {#if showAllPointLabels || (hoverIdx === null && pivots.has(i) && series.length <= 2)}
            <text
              x={xAt(i)}
              y={yAt(val) + (sIdx % 2 === 0 ? -8 : 14)}
              text-anchor={i === 0 ? "start" : i === labels.length - 1 ? "end" : "middle"}
              class="welfare-val-txt"
              fill={s.color}
            >
              {fmt(val)}
            </text>
          {/if}
        {/if}
      {/each}
    {/each}
  </svg>

  <footer class="data-source-footer">
    <strong>Sumber:</strong> {source}
  </footer>
</figure>
