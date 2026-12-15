<script lang="ts">
  import { onMount } from "svelte";
  import X from "lucide-svelte/icons/x";
  import Badge from "@/components/ui/Badge.svelte";
  import { createChartScrubber, type ChartScrubberController } from "@/lib/chart-scrubber";
  import {
    buildLinePath,
    buildRangePolygon,
    compactChartLabel,
    computeChartBounds,
    computePivotIndices,
    computeXTickIndices,
    formatAxisNum,
    formatChartNum,
    splitLinePathByProvisional,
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
    provisionalIndices?: number[];
    provisionalNote?: string;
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
    provisionalIndices = [],
    provisionalNote,
  }: Props = $props();

  let activeIdx = $state<number | null>(null);
  let isPinned = $state(false);
  let isScrubbing = $state(false);
  let svgEl = $state<SVGSVGElement | null>(null);

  const W = 520;
  const H = 224;
  const PAD_L = 50;
  const PAD_R = 20;
  const PAD_T = 28;
  const PAD_B = 30;
  const innerW = W - PAD_L - PAD_R;
  const innerH = H - PAD_T - PAD_B;

  const isDense = $derived(labels.length > 24);
  const bounds = $derived(computeChartBounds(series, referenceLines, band));
  const xTickIndices = $derived(computeXTickIndices(labels.length));
  const showAllPointLabels = $derived(labels.length <= 8 && series.length <= 2);
  const ticks = $derived([bounds.min, (bounds.min + bounds.max) * 0.5, bounds.max]);
  const latestValidIdx = $derived.by(() => {
    for (let i = labels.length - 1; i >= 0; i -= 1) {
      if (series.some((s) => s.values[i] !== null && s.values[i] !== undefined)) return i;
    }
    return labels.length > 0 ? labels.length - 1 : null;
  });
  const displayIdx = $derived(activeIdx ?? latestValidIdx);
  const provSet = $derived(new Set(provisionalIndices));
  const displayIsProv = $derived(
    displayIdx !== null &&
      provSet.has(displayIdx) &&
      series.some((s) => s.provisional !== false && s.values[displayIdx] !== null),
  );

  const scrubber: ChartScrubberController = createChartScrubber(
    () => ({ viewWidth: W, padLeft: PAD_L, innerWidth: innerW, count: labels.length }),
    {
      onActiveChange: (idx) => (activeIdx = idx),
      onPinnedChange: (pin) => (isPinned = pin),
      onScrubLockChange: (locked) => (isScrubbing = locked),
    },
  );

  onMount(() => {
    const el = svgEl;
    if (!el) return;
    const onTouchMove = (ev: TouchEvent) => scrubber.handleTouchMove(ev);
    el.addEventListener("touchmove", onTouchMove, { passive: false });
    return () => {
      el.removeEventListener("touchmove", onTouchMove);
      scrubber.destroy();
    };
  });

  function xAt(idx: number): number {
    return labels.length <= 1 ? PAD_L + innerW / 2 : PAD_L + (idx / (labels.length - 1)) * innerW;
  }

  function yAt(val: number): number {
    const span = Math.max(0.0001, bounds.max - bounds.min);
    return PAD_T + innerH - ((val - bounds.min) / span) * innerH;
  }

  function pillWidth(label: string): number {
    return Math.max(54, Math.min(120, label.length * 6.4 + 14));
  }

  function clampedPillX(idx: number, width: number): number {
    const half = width / 2;
    return Math.max(PAD_L + half, Math.min(W - PAD_R - half, xAt(idx)));
  }

  const bandPolygon = $derived(buildRangePolygon(labels.length, band, xAt, yAt));

  function fmt(v: number): string {
    return `${prefix}${formatChartNum(v, decimals)}${unit}`;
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
    {#if provSet.size > 0}
      <span class="welfare-legend-item">
        <span class="welfare-legend-ring"></span>
        <span>Titik/garis putus = Sementara</span>
      </span>
    {/if}
  </div>

  <!-- Zero-CLS fixed readout strip: shows active crosshair values or latest snapshot -->
  <div class="welfare-readout-bar" class:is-active={activeIdx !== null} aria-live="polite">
    {#if displayIdx !== null && labels[displayIdx]}
      <div class="welfare-readout-values">
        <span class="welfare-readout-period">
          {activeIdx !== null ? labels[displayIdx] : `Terkini · ${labels[displayIdx]}`}
        </span>
        {#if displayIsProv}<span class="welfare-readout-tag">Sementara</span>{/if}
        {#each series as s (s.name)}
          {#if s.values[displayIdx] !== null && s.values[displayIdx] !== undefined}
            <span class="welfare-readout-item">
              <span class="welfare-legend-dot" style={`background:${s.color}`}></span>
              <span>{s.name}: <strong>{fmt(s.values[displayIdx] as number)}</strong></span>
            </span>
          {/if}
        {/each}
      </div>
    {/if}
    <div class="welfare-readout-hint">
      {#if isPinned && activeIdx !== null}
        <button type="button" class="welfare-readout-clear" onclick={() => scrubber.clear()} aria-label="Tutup garis bantu grafik">
          <X size={12} /><span>Tutup</span>
        </button>
      {:else}
        <span>Tahan/geser grafik</span>
      {/if}
    </div>
  </div>

  <div class="welfare-svg-wrap" class:is-scrubbing={isScrubbing} data-interactive-chart="true">
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <svg
      bind:this={svgEl}
      viewBox={`0 0 ${W} ${H}`}
      class="welfare-svg is-interactive"
      role="img"
      tabindex="0"
      aria-label={`${title}. Tahan, ketuk, atau gunakan tombol panah kiri/kanan untuk memeriksa nilai tiap periode.`}
      onpointerdown={(e) => svgEl && scrubber.handlePointerDown(e, svgEl)}
      onpointermove={(e) => svgEl && scrubber.handlePointerMove(e, svgEl)}
      onpointerup={(e) => svgEl && scrubber.handlePointerUp(e, svgEl)}
      onpointercancel={(e) => svgEl && scrubber.handlePointerCancel(e, svgEl)}
      onpointerleave={(e) => scrubber.handlePointerLeave(e)}
      oncontextmenu={(e) => scrubber.handleContextMenu(e)}
      onkeydown={(e) => scrubber.handleKeyDown(e)}
    >
      {#each ticks as t (t)}
        <line x1={PAD_L} x2={W - PAD_R} y1={yAt(t)} y2={yAt(t)} class="welfare-grid-line" />
        <text x={PAD_L - 6} y={yAt(t) + 3} text-anchor="end" class="welfare-axis-txt">
          {formatAxisNum(t, bounds, decimals)}
        </text>
      {/each}

      {#each referenceLines as rl (rl.label)}
        <line x1={PAD_L} x2={W - PAD_R} y1={yAt(rl.value)} y2={yAt(rl.value)} stroke={rl.color ?? "var(--accent-clay)"} stroke-width="1.1" stroke-dasharray="4 3" opacity="0.72" />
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

      {#if activeIdx !== null && labels[activeIdx]}
        {@const cx = xAt(activeIdx)}
        {@const pw = pillWidth(labels[activeIdx])}
        {@const pillX = clampedPillX(activeIdx, pw)}
        <line x1={cx} x2={cx} y1={PAD_T - 4} y2={H - PAD_B} class="welfare-crosshair-line" />
        <rect x={pillX - pw / 2} y={4} width={pw} height="17" rx="4" class="welfare-crosshair-pill" />
        <text x={pillX} y={15.5} text-anchor="middle" class="welfare-crosshair-txt">{labels[activeIdx]}</text>
      {/if}

      {#each series as s, sIdx (s.name)}
        {@const pivots = computePivotIndices(s.values, labels.length)}
        {@const strokeW = isDense ? "1.9" : labels.length > 10 ? "2.2" : "2.6"}
        {@const paths =
          !s.dashed && s.provisional !== false && provSet.size > 0
            ? splitLinePathByProvisional(s.values, provSet, xAt, yAt)
            : { solidPath: buildLinePath(s.values, xAt, yAt), provisionalPath: "" }}
        {#if paths.solidPath}
          <path d={paths.solidPath} fill="none" stroke={s.color} stroke-width={strokeW}
            stroke-dasharray={s.dashed ? "5 4" : undefined} stroke-linecap="round" stroke-linejoin="round" />
        {/if}
        {#if paths.provisionalPath}
          <path d={paths.provisionalPath} fill="none" stroke={s.color} stroke-width={strokeW}
            stroke-dasharray="4 3" opacity="0.88" stroke-linecap="round" stroke-linejoin="round" />
        {/if}
        {#each s.values as val, i (i)}
          {#if val !== null && (!isDense || activeIdx === i || pivots.has(i))}
            {@const isProvPt = s.provisional !== false && provSet.has(i)}
            {#if activeIdx === i}
              <circle cx={xAt(i)} cy={yAt(val)} r="8.5" fill={s.color} opacity="0.2" />
            {/if}
            <circle
              cx={xAt(i)} cy={yAt(val)}
              r={activeIdx === i ? "5" : isProvPt ? "4.2" : isDense ? "2.8" : labels.length > 10 ? "3.2" : "4"}
              fill={isProvPt ? "var(--bg-sheet)" : s.color}
              stroke={isProvPt ? s.color : "var(--bg-sheet)"}
              stroke-width={isProvPt ? "2.2" : activeIdx === i ? "2" : "1.4"}
            >
              <title>{labels[i]}{isProvPt ? " (Sementara)" : ""} · {s.name}: {fmt(val)}</title>
            </circle>
            {#if showAllPointLabels || (activeIdx === null && pivots.has(i) && series.length <= 2)}
              <text x={xAt(i)} y={yAt(val) + (sIdx % 2 === 0 ? -8 : 14)}
                text-anchor={i === 0 ? "start" : i === labels.length - 1 ? "end" : "middle"}
                class="welfare-val-txt" fill={s.color}>
                {fmt(val)}
              </text>
            {/if}
          {/if}
        {/each}
      {/each}
    </svg>
  </div>

  {#if provisionalNote}
    <p class="welfare-provisional-note"><strong>Catatan sementara:</strong> {provisionalNote}</p>
  {/if}

  <footer class="data-source-footer">
    <strong>Sumber:</strong> {source}
  </footer>
</figure>
