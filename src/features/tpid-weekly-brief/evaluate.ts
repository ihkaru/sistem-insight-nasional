import type { Acuan, PriceRow, Status, VariantResult } from "./types";

export const EXPLANATION_THRESHOLD_PCT = 5;
/** Prices in SP2KP move in steps, so a daily check on the last day alone would miss a jump from earlier in the week. */
export const LOOKBACK_DAYS = 7;

const DAY_MS = 86_400_000;

function daysBetween(a: string, b: string): number {
  return Math.round((Date.parse(b) - Date.parse(a)) / DAY_MS);
}

function pct(from: number, to: number): number {
  return ((to - from) / from) * 100;
}

export function classify(price: number, acuan: Acuan | null): { status: Status; gap: number } {
  if (!acuan) return { status: "TANPA_ACUAN", gap: 0 };
  if (price > acuan.max) return { status: "DI_ATAS", gap: price - acuan.max };
  if (price < acuan.min) return { status: "DI_BAWAH", gap: price - acuan.min };
  return { status: "DALAM_RENTANG", gap: 0 };
}

/** One value per date: the mean of that day's rows (SP2KP can return several rows for one variant and date). */
function dailySeries(rows: PriceRow[]): { date: string; price: number; n: number }[] {
  const byDate = new Map<string, number[]>();
  for (const r of rows) byDate.set(r.tanggal, [...(byDate.get(r.tanggal) ?? []), r.harga]);
  return [...byDate.entries()]
    .map(([date, prices]) => ({ date, price: prices.reduce((s, p) => s + p, 0) / prices.length, n: prices.length }))
    .sort((a, b) => a.date.localeCompare(b.date));
}

/** Most recent day-over-day move of at least the threshold within LOOKBACK_DAYS of the latest date. */
export function bigChangeWithin(series: { date: string; price: number }[], latestDate: string): { date: string; pct: number } | null {
  for (let i = series.length - 1; i > 0; i--) {
    const cur = series[i]!;
    if (daysBetween(cur.date, latestDate) >= LOOKBACK_DAYS) break;
    const change = pct(series[i - 1]!.price, cur.price);
    if (Math.abs(change) >= EXPLANATION_THRESHOLD_PCT) return { date: cur.date, pct: change };
  }
  return null;
}

export function evaluate(rows: PriceRow[], acuan: Acuan[], asOf: string): VariantResult[] {
  const byVariant = new Map<number, PriceRow[]>();
  for (const r of rows) if (r.tanggal <= asOf) byVariant.set(r.variantId, [...(byVariant.get(r.variantId) ?? []), r]);

  const results: VariantResult[] = [];
  for (const [variantId, variantRows] of byVariant) {
    const series = dailySeries(variantRows);
    const latest = series[series.length - 1]!;
    const previous = series.length > 1 ? series[series.length - 2]! : null;
    const weekRef = [...series].reverse().find((p) => daysBetween(p.date, latest.date) >= 7) ?? null;
    const first = variantRows[0]!;
    const match = acuan.find((a) => a.variants.includes(first.variantNama)) ?? null;
    const dayChangePct = previous ? pct(previous.price, latest.price) : null;
    const recentBigChange = bigChangeWithin(series, latest.date);
    results.push({
      variantId,
      nama: first.variantNama,
      satuan: first.satuan,
      latestDate: latest.date,
      latest: latest.price,
      nRowsLatest: latest.n,
      previousDate: previous?.date ?? null,
      dayChangePct,
      weekDate: weekRef?.date ?? null,
      weekChangePct: weekRef ? pct(weekRef.price, latest.price) : null,
      recentBigChange,
      needsExplanation: recentBigChange !== null,
      acuan: match,
      ...classify(latest.price, match),
    });
  }
  return results.sort(
    (a, b) =>
      Number(b.needsExplanation) - Number(a.needsExplanation) ||
      Number(b.status === "DI_ATAS") - Number(a.status === "DI_ATAS") ||
      a.nama.localeCompare(b.nama),
  );
}
