<script lang="ts">
  import Badge from "@/components/ui/Badge.svelte";

  export interface LineSeries {
    name: string;
    color: string;
    dashed?: boolean;
    values: (number | null)[];
  }

  interface Props {
    title: string;
    subtitle: string;
    scope: string;
    source: string;
    unit?: string;
    labels: string[];
    series: LineSeries[];
    decimals?: number;
  }

  let { title, subtitle, scope, source, unit = "", labels, series, decimals = 2 }: Props = $props();

  let hoverIdx = $state<number | null>(null);

  const W = 520;
  const H = 210;
  const PAD_L = 44;
  const PAD_R = 20;
  const PAD_T = 22;
  const PAD_B = 30;
  const innerW = W - PAD_L - PAD_R;
  const innerH = H - PAD_T - PAD_B;

  const bounds = $derived.by(() => {
    const nums: number[] = [];
    for (const s of series) {
      for (const v of s.values) {
        if (v !== null && Number.isFinite(v)) nums.push(v);
      }
    }
    if (nums.length === 0) return { min: 0, max: 10 };
    const rawMin = Math.min(...nums);
    const rawMax = Math.max(...nums);
    const span = Math.max(0.5, rawMax - rawMin);
    return {
      min: Math.floor((rawMin - span * 0.14) * 10) / 10,
      max: Math.ceil((rawMax + span * 0.16) * 10) / 10,
    };
  });

  function xAt(idx: number): number {
    if (labels.length <= 1) return PAD_L + innerW / 2;
    return PAD_L + (idx / (labels.length - 1)) * innerW;
  }

  function yAt(val: number): number {
    const span = Math.max(0.001, bounds.max - bounds.min);
    return PAD_T + innerH - ((val - bounds.min) / span) * innerH;
  }

  function pathFor(values: (number | null)[]): string {
    let d = "";
    let started = false;
    values.forEach((v, i) => {
      if (v === null || !Number.isFinite(v)) {
        started = false;
        return;
      }
      const cmd = started ? "L" : "M";
      d += `${cmd}${xAt(i).toFixed(1)},${yAt(v).toFixed(1)} `;
      started = true;
    });
    return d.trim();
  }

  function fmt(v: number): string {
    return `${v.toFixed(decimals).replace(".", ",")}${unit}`;
  }

  function compactLabel(raw: string): string {
    if (labels.length <= 9) return raw;
    if (raw.includes(" Q")) return raw.replace(/^20/, "").replace(" ", "");
    return raw;
  }

  const xTickStep = $derived(labels.length <= 9 ? 1 : Math.ceil(labels.length / 7));

  function showXTick(idx: number): boolean {
    if (labels.length <= 9) return true;
    if (idx === 0 || idx === labels.length - 1) return true;
    if (labels.length - 1 - idx < Math.max(1, Math.floor(xTickStep * 0.6))) return false;
    return idx % xTickStep === 0;
  }

  function pivotLabelIndices(values: (number | null)[]): Set<number> {
    const valid = values
      .map((v, idx) => ({ v, idx }))
      .filter((x): x is { v: number; idx: number } => x.v !== null && Number.isFinite(x.v));
    if (valid.length <= 8) return new Set(valid.map((x) => x.idx));
    const first = valid[0];
    const last = valid[valid.length - 1];
    let minPt = valid[0];
    let maxPt = valid[0];
    for (const pt of valid) {
      if (pt.v < minPt.v) minPt = pt;
      if (pt.v > maxPt.v) maxPt = pt;
    }
    const kept = new Set<number>([first.idx, last.idx]);
    if (Math.abs(maxPt.idx - first.idx) > 1 && Math.abs(maxPt.idx - last.idx) > 1) kept.add(maxPt.idx);
    if (Math.abs(minPt.idx - first.idx) > 1 && Math.abs(minPt.idx - last.idx) > 1 && Math.abs(minPt.idx - maxPt.idx) > 1) {
      kept.add(minPt.idx);
    }
    return kept;
  }

  const showAllPointLabels = $derived(labels.length <= 8);

  const ticks = $derived([
    bounds.min,
    bounds.min + (bounds.max - bounds.min) * 0.5,
    bounds.max,
  ]);
</script>

<figure class="welfare-chart-card">
  <figcaption class="welfare-chart-head">
    <div>
      <h3 style="margin: 0; font-size: 0.98rem">{title}</h3>
      <p style="margin: 0.2rem 0 0; font-size: 0.79rem; color: var(--ink-muted)">{subtitle}</p>
    </div>
    <Badge tone={scope.includes("Provinsi") ? "warn" : "neutral"}>{scope}</Badge>
  </figcaption>

  <div class="welfare-chart-legend">
    {#each series as s (s.name)}
      <span class="welfare-legend-item">
        <span class="welfare-legend-dot" style={`background:${s.color}`}></span>
        <span>{s.name}</span>
      </span>
    {/each}
  </div>

  <svg viewBox={`0 0 ${W} ${H}`} class="welfare-svg" role="img" aria-label={title}>
    {#each ticks as t (t)}
      <line x1={PAD_L} x2={W - PAD_R} y1={yAt(t)} y2={yAt(t)} class="welfare-grid-line" />
      <text x={PAD_L - 6} y={yAt(t) + 3} text-anchor="end" class="welfare-axis-txt">
        {t.toFixed(decimals > 1 ? 1 : decimals).replace(".", ",")}
      </text>
    {/each}

    {#each labels as lbl, i (lbl)}
      {#if showXTick(i)}
        <text x={xAt(i)} y={H - 8} text-anchor="middle" class="welfare-axis-txt">{compactLabel(lbl)}</text>
      {/if}
    {/each}

    {#each series as s, sIdx (s.name)}
      {@const pivots = pivotLabelIndices(s.values)}
      <path
        d={pathFor(s.values)}
        fill="none"
        stroke={s.color}
        stroke-width={labels.length > 10 ? "2.2" : "2.6"}
        stroke-dasharray={s.dashed ? "5 4" : undefined}
        stroke-linecap="round"
        stroke-linejoin="round"
      />
      {#each s.values as val, i (i)}
        {#if val !== null}
          <circle
            cx={xAt(i)}
            cy={yAt(val)}
            r={hoverIdx === i ? "5.2" : labels.length > 10 ? "3.2" : "4"}
            fill={s.color}
            stroke="var(--bg-sheet)"
            stroke-width="1.5"
            role="img"
            aria-label={`${labels[i]} · ${s.name}: ${fmt(val)}`}
            onmouseenter={() => (hoverIdx = i)}
            onmouseleave={() => (hoverIdx = null)}
          >
            <title>{labels[i]} · {s.name}: {fmt(val)}</title>
          </circle>
          {#if showAllPointLabels || hoverIdx === i || (hoverIdx === null && pivots.has(i))}
            <text
              x={xAt(i)}
              y={yAt(val) + (sIdx % 2 === 0 ? -8 : 14)}
              text-anchor={i === 0 ? "start" : i === labels.length - 1 ? "end" : "middle"}
              class="welfare-val-txt"
              fill={s.color}
            >
              {hoverIdx === i ? `${labels[i]}: ${fmt(val)}` : fmt(val)}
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
