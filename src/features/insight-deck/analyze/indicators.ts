import type { Indicator } from "../../../shared/rpjmd.ts";
import { median } from "../numbers.ts";
import { KALBAR, MEMPAWAH, type BpsSpec } from "../sources.ts";
import type { BpsSeries } from "../types.ts";

export interface Point {
  year: number;
  value: number;
}

export type TargetStatus = "tercapai" | "belum-tercapai" | "belum-ada-data-tahun-target" | "tanpa-target";

export interface IndicatorView {
  id: string;
  name: string;
  unit: string;
  decimals: number;
  higherIsBetter: boolean | null;
  series: Point[];
  kalbar: Point[];
  latest: Point | null;
  target: { year: number; label: string; low: number } | null;
  status: TargetStatus;
  /** Latest value minus target, positive means above the target. */
  gap: number | null;
  change: { from: Point; to: Point; delta: number; biggestRank: number; of: number } | null;
  rank: { year: number; position: number; of: number; previousPosition: number | null } | null;
  peerMedian: number | null;
  caveats: string[];
}

export const TARGET_YEAR = 2025;

export function toPoints(byYear: Record<string, number> | undefined): Point[] {
  return Object.entries(byYear ?? {})
    .map(([y, v]) => ({ year: Number(y), value: v }))
    .sort((a, b) => a.year - b.year);
}

/** Last change between consecutive years and how large it is compared with every earlier consecutive change (1 = largest). */
export function lastChange(points: Point[]): IndicatorView["change"] {
  const deltas: { to: Point; from: Point; delta: number }[] = [];
  for (let i = 1; i < points.length; i++) {
    const from = points[i - 1]!;
    const to = points[i]!;
    if (to.year - from.year === 1) deltas.push({ from, to, delta: to.value - from.value });
  }
  const last = deltas[deltas.length - 1];
  if (!last || last.to !== points[points.length - 1]) return null;
  const biggestRank = 1 + deltas.filter((d) => Math.abs(d.delta) > Math.abs(last.delta)).length;
  return { ...last, biggestRank, of: deltas.length };
}

/** Parse a RPJMD target cell such as "4.80" or the range "6.65–6.87". The lower bound is the pass mark. */
export function parseTarget(cell: string | undefined): { label: string; low: number } | null {
  if (!cell) return null;
  const parts = cell.split(/[–-]/).map((p) => Number(p.trim()));
  if (!parts.length || parts.some((n) => Number.isNaN(n))) return null;
  return { label: cell, low: Math.min(...parts) };
}

function positionOf(values: Record<string, number>, selfValue: number, higherIsBetter: boolean): number {
  return 1 + Object.values(values).filter((v) => (higherIsBetter ? v > selfValue : v < selfValue)).length;
}

/** Position among kab/kota (the province row is excluded) for one year. 1 = best. */
export function rankAmongPeers(series: BpsSeries, year: number, higherIsBetter: boolean): { position: number; of: number } | null {
  const peers: Record<string, number> = {};
  for (const [row, byYear] of Object.entries(series.values)) {
    if (row !== KALBAR && byYear[String(year)] !== undefined) peers[row] = byYear[String(year)]!;
  }
  const self = peers[MEMPAWAH];
  if (self === undefined) return null;
  return { position: positionOf(peers, self, higherIsBetter), of: Object.keys(peers).length };
}

function peerMedian(series: BpsSeries, year: number): number | null {
  const values = Object.entries(series.values)
    .filter(([row]) => row !== KALBAR)
    .map(([, byYear]) => byYear[String(year)])
    .filter((v): v is number => v !== undefined);
  return values.length ? median(values) : null;
}

function statusOf(latest: Point | null, target: { low: number } | null, higherIsBetter: boolean | null): TargetStatus {
  if (!target || higherIsBetter === null) return "tanpa-target";
  if (!latest || latest.year < TARGET_YEAR) return "belum-ada-data-tahun-target";
  return (higherIsBetter ? latest.value >= target.low : latest.value <= target.low) ? "tercapai" : "belum-tercapai";
}

export function buildIndicatorView(spec: BpsSpec, series: BpsSeries, indicator: Indicator | undefined): IndicatorView {
  const points = toPoints(series.values[MEMPAWAH]);
  const latest = points[points.length - 1] ?? null;
  const target = parseTarget(indicator?.targets[String(TARGET_YEAR)]);
  const status = statusOf(latest, target, spec.higherIsBetter);
  const rank = latest && spec.higherIsBetter !== null ? rankAmongPeers(series, latest.year, spec.higherIsBetter) : null;
  const previous = latest && spec.higherIsBetter !== null ? rankAmongPeers(series, latest.year - 1, spec.higherIsBetter) : null;
  const caveats: string[] = [];
  if (latest && latest.year < TARGET_YEAR) caveats.push(`Data terbaru tahun ${latest.year}. Belum ada angka ${TARGET_YEAR} pada tabel ini, jadi belum bisa dibandingkan dengan target ${TARGET_YEAR}.`);
  const gaps = points.slice(1).filter((p, i) => p.year - points[i]!.year > 1);
  if (gaps.length) caveats.push(`Ada tahun yang kosong pada seri (mulai ${gaps[0]!.year}).`);
  return {
    id: spec.id,
    name: indicator?.nama ?? series.title,
    unit: series.unit ?? indicator?.satuan ?? "",
    decimals: series.decimals,
    higherIsBetter: spec.higherIsBetter,
    series: points,
    kalbar: toPoints(series.values[KALBAR]),
    latest,
    target: target ? { year: TARGET_YEAR, label: target.label, low: target.low } : null,
    status,
    gap: latest && target ? latest.value - target.low : null,
    change: lastChange(points),
    rank: rank && latest ? { year: latest.year, position: rank.position, of: rank.of, previousPosition: previous?.position ?? null } : null,
    peerMedian: latest ? peerMedian(series, latest.year) : null,
    caveats,
  };
}
