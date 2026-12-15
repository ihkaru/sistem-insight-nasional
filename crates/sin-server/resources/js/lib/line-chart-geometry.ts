export interface LineSeries {
  name: string;
  color: string;
  dashed?: boolean;
  provisional?: boolean;
  values: (number | null)[];
}

export interface SplitLinePaths {
  solidPath: string;
  provisionalPath: string;
}

export interface ChartReferenceLine {
  value: number;
  label: string;
  color?: string;
}

export interface ChartRangeBand {
  low: (number | null)[];
  high: (number | null)[];
  color?: string;
  label?: string;
}

export interface ChartBounds {
  min: number;
  max: number;
}

export function computeChartBounds(
  series: LineSeries[],
  referenceLines: ChartReferenceLine[],
  band?: ChartRangeBand,
): ChartBounds {
  const nums: number[] = [];
  for (const s of series) {
    for (const v of s.values) {
      if (v !== null && Number.isFinite(v)) nums.push(v);
    }
  }
  if (band) {
    for (const v of [...band.low, ...band.high]) {
      if (v !== null && Number.isFinite(v)) nums.push(v);
    }
  }
  for (const r of referenceLines) {
    if (Number.isFinite(r.value)) nums.push(r.value);
  }
  if (nums.length === 0) return { min: 0, max: 10 };
  const rawMin = Math.min(...nums);
  const rawMax = Math.max(...nums);
  const span = Math.max(0.02, rawMax - rawMin);
  return { min: rawMin - span * 0.14, max: rawMax + span * 0.16 };
}

export function buildLinePath(
  values: (number | null)[],
  xAt: (i: number) => number,
  yAt: (v: number) => number,
): string {
  let d = "";
  let started = false;
  values.forEach((v, i) => {
    if (v === null || !Number.isFinite(v)) {
      started = false;
      return;
    }
    d += `${started ? "L" : "M"}${xAt(i).toFixed(1)},${yAt(v).toFixed(1)} `;
    started = true;
  });
  return d.trim();
}

export function splitLinePathByProvisional(
  values: (number | null)[],
  provisionalIndices: number[] | ReadonlySet<number> | undefined,
  xAt: (i: number) => number,
  yAt: (v: number) => number,
): SplitLinePaths {
  const provSet = provisionalIndices instanceof Set ? provisionalIndices : new Set(provisionalIndices ?? []);
  if (provSet.size === 0) return { solidPath: buildLinePath(values, xAt, yAt), provisionalPath: "" };

  let solid = "";
  let prov = "";
  let prev: { idx: number; val: number } | null = null;
  let lastSolidIdx = -1;
  let lastProvIdx = -1;

  for (let i = 0; i < values.length; i += 1) {
    const v = values[i];
    if (v === null || !Number.isFinite(v)) {
      prev = null;
      continue;
    }
    if (prev !== null) {
      const seg = `M${xAt(prev.idx).toFixed(1)},${yAt(prev.val).toFixed(1)} L${xAt(i).toFixed(1)},${yAt(v).toFixed(1)}`;
      if (provSet.has(i) || provSet.has(prev.idx)) {
        prov += (lastProvIdx === prev.idx ? `L${xAt(i).toFixed(1)},${yAt(v).toFixed(1)} ` : `${seg} `);
        lastProvIdx = i;
      } else {
        solid += (lastSolidIdx === prev.idx ? `L${xAt(i).toFixed(1)},${yAt(v).toFixed(1)} ` : `${seg} `);
        lastSolidIdx = i;
      }
    }
    prev = { idx: i, val: v };
  }
  return { solidPath: solid.trim(), provisionalPath: prov.trim() };
}

export function findProvisionalIndices(labels: string[]): number[] {
  const isPureQuarterly = labels.length >= 2 && labels.slice(0, -1).every((l) => / Q[1-4]/.test(l));
  const indices: number[] = [];
  labels.forEach((lbl, idx) => {
    if (lbl.endsWith("*")) {
      indices.push(idx);
    } else if (!isPureQuarterly && / Q[1-4]/.test(lbl) && idx === labels.length - 1) {
      indices.push(idx);
    }
  });
  return indices;
}

export function buildRangePolygon(
  count: number,
  band: ChartRangeBand | undefined,
  xAt: (i: number) => number,
  yAt: (v: number) => number,
): string {
  if (!band) return "";
  const topPts: string[] = [];
  const botPts: string[] = [];
  for (let i = 0; i < count; i += 1) {
    const lo = band.low[i];
    const hi = band.high[i];
    if (lo !== null && hi !== null && Number.isFinite(lo) && Number.isFinite(hi)) {
      topPts.push(`${xAt(i).toFixed(1)},${yAt(hi).toFixed(1)}`);
      botPts.unshift(`${xAt(i).toFixed(1)},${yAt(lo).toFixed(1)}`);
    }
  }
  return topPts.length >= 2 ? [...topPts, ...botPts].join(" ") : "";
}

export function computeXTickIndices(count: number): Set<number> {
  if (count <= 9) return new Set(Array.from({ length: count }, (_, i) => i));
  const kept = new Set<number>([0, count - 1]);
  const step = Math.max(1, Math.round((count - 1) / 6));
  for (let i = step; i < count - Math.ceil(step * 0.55); i += step) kept.add(i);
  return kept;
}

export function computePivotIndices(values: (number | null)[], totalLen: number): Set<number> {
  const valid = values
    .map((v, idx) => ({ v, idx }))
    .filter((x): x is { v: number; idx: number } => x.v !== null && Number.isFinite(x.v));
  if (valid.length === 0) return new Set();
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
  const gap = Math.max(1, Math.floor(totalLen * 0.12));
  if (Math.abs(maxPt.idx - first.idx) > gap && Math.abs(maxPt.idx - last.idx) > gap) kept.add(maxPt.idx);
  if (Math.abs(minPt.idx - first.idx) > gap && Math.abs(minPt.idx - last.idx) > gap && Math.abs(minPt.idx - maxPt.idx) > gap) {
    kept.add(minPt.idx);
  }
  return kept;
}

export function formatChartNum(v: number, decimals: number): string {
  return v.toLocaleString("id-ID", {
    minimumFractionDigits: decimals,
    maximumFractionDigits: decimals,
  });
}

export function formatAxisNum(v: number, bounds: ChartBounds, decimals: number): string {
  const absMax = Math.max(Math.abs(bounds.min), Math.abs(bounds.max));
  if (absMax >= 1000) return Math.round(v).toLocaleString("id-ID");
  const dec = decimals >= 3 ? 2 : decimals > 1 ? 1 : decimals;
  return formatChartNum(v, dec);
}

export function compactChartLabel(raw: string, totalLen: number, isDense: boolean): string {
  if (/^\d{4}-\d{2}$/.test(raw)) return isDense ? raw.slice(0, 4) : raw;
  if (totalLen <= 9) return raw;
  if (raw.includes(" Q")) return raw.replace(/^20/, "").replace(" ", "");
  return raw;
}
