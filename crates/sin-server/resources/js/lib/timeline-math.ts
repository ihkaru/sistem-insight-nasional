import type { TimelineItem } from "./types";

export type ZoomPreset = "90d" | "months" | "quarters";

export interface TimelineColumn {
  key: string;
  label: string;
  startMs: number;
  endMs: number;
}

export interface TimelineScale {
  startMs: number;
  endMs: number;
  minWidthPx: number;
  columns: TimelineColumn[];
  todayPct: number | null;
}

const DAY_MS = 86_400_000;
const MONTH_SHORT = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];

export function parseIsoMs(iso: string | null | undefined): number | null {
  if (!iso) return null;
  const parts = iso.split("-").map(Number);
  if (parts.length !== 3 || parts.some(Number.isNaN)) return null;
  return Date.UTC(parts[0], parts[1] - 1, parts[2]);
}

export function formatShortIdDate(iso: string | null | undefined): string {
  if (!iso) return "Belum pasti";
  const parts = iso.split("-").map(Number);
  if (parts.length !== 3 || parts.some(Number.isNaN)) return iso;
  return `${parts[2]} ${MONTH_SHORT[parts[1] - 1]} ${parts[0]}`;
}

export function formatCountdown(days: number | null): string {
  if (days === null) return "Pending";
  if (days === 0) return "Hari ini";
  if (days > 0) return `H-${days}`;
  return `H+${Math.abs(days)}`;
}

export function buildTimelineScale(preset: ZoomPreset, asOfIso: string): TimelineScale {
  const columns: TimelineColumn[] = [];
  const todayMs = parseIsoMs(asOfIso) ?? Date.UTC(2026, 11, 6);
  const anchor = new Date(todayMs);
  const anchorYear = anchor.getUTCFullYear();
  const anchorMonth = anchor.getUTCMonth();

  let startMs: number;
  let endMs: number;
  let minWidthPx = 1120;

  if (preset === "90d") {
    startMs = Date.UTC(anchorYear, anchorMonth, 1);
    endMs = Date.UTC(anchorYear, anchorMonth + 4, 1);
    minWidthPx = 1280;
    let cur = startMs;
    while (cur < endMs) {
      const next = Math.min(cur + 7 * DAY_MS, endMs);
      const d = new Date(cur);
      columns.push({
        key: `${d.getUTCFullYear()}-${d.getUTCMonth()}-${d.getUTCDate()}`,
        label: `${d.getUTCDate()} ${MONTH_SHORT[d.getUTCMonth()]}`,
        startMs: cur,
        endMs: next,
      });
      cur = next;
    }
  } else if (preset === "months") {
    startMs = Date.UTC(anchorYear, anchorMonth, 1);
    endMs = Date.UTC(anchorYear, anchorMonth + 13, 1);
    minWidthPx = 1240;
    for (let i = 0; i < 13; i++) {
      const year = anchorYear + Math.floor((anchorMonth + i) / 12);
      const month = (anchorMonth + i) % 12;
      const cStart = Date.UTC(year, month, 1);
      const cEnd = Date.UTC(year, month + 1, 1);
      columns.push({
        key: `${year}-${month + 1}`,
        label: `${MONTH_SHORT[month]} ${String(year).slice(2)}`,
        startMs: cStart,
        endMs: cEnd,
      });
    }
  } else {
    const startQuarter = Math.floor(anchorMonth / 3) * 3;
    startMs = Date.UTC(anchorYear, startQuarter, 1);
    endMs = Date.UTC(anchorYear, startQuarter + 27, 1);
    minWidthPx = 1160;
    for (let i = 0; i < 9; i++) {
      const totalM = startQuarter + i * 3;
      const y = anchorYear + Math.floor(totalM / 12);
      const m = totalM % 12;
      const q = Math.floor(m / 3) + 1;
      const label = `Q${q} ${String(y).slice(2)}`;
      columns.push({
        key: label,
        label,
        startMs: Date.UTC(y, m, 1),
        endMs: Date.UTC(y, m + 3, 1),
      });
    }
  }

  const span = Math.max(1, endMs - startMs);
  const todayPct = todayMs >= startMs && todayMs <= endMs ? ((todayMs - startMs) / span) * 100 : null;

  return { startMs, endMs, minWidthPx, columns, todayPct };
}

export function computeBarGeometry(
  item: TimelineItem,
  scale: TimelineScale
): { leftPct: number; widthPct: number; visible: boolean } {
  const sMs = parseIsoMs(item.start_date);
  const eMs = parseIsoMs(item.end_date);
  if (sMs === null || eMs === null) return { leftPct: 0, widthPct: 0, visible: false };
  if (eMs < scale.startMs || sMs > scale.endMs) return { leftPct: 0, widthPct: 0, visible: false };

  const span = Math.max(1, scale.endMs - scale.startMs);
  const clampedStart = Math.max(sMs, scale.startMs);
  const clampedEnd = Math.min(Math.max(eMs, clampedStart + DAY_MS), scale.endMs);
  const leftPct = ((clampedStart - scale.startMs) / span) * 100;
  const rawWidth = ((clampedEnd - clampedStart) / span) * 100;
  const widthPct = Math.min(100 - leftPct, Math.max(rawWidth, 2.4));

  return { leftPct, widthPct, visible: true };
}

/** Deterministic Jira-style comparator: end_date ASC, then start_date ASC, then id ASC */
export function sortTimelineEarliestDeadline(items: TimelineItem[]): TimelineItem[] {
  return [...items].sort((a, b) => {
    const aUn = a.end_date === null ? 1 : 0;
    const bUn = b.end_date === null ? 1 : 0;
    if (aUn !== bUn) return aUn - bUn;
    const endCmp = (a.end_date ?? "").localeCompare(b.end_date ?? "");
    if (endCmp !== 0) return endCmp;
    const startCmp = (a.start_date ?? "").localeCompare(b.start_date ?? "");
    if (startCmp !== 0) return startCmp;
    return a.id.localeCompare(b.id);
  });
}
