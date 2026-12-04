import type { IndicatorView } from "../analyze/indicators.ts";
import type { DeckModel } from "../analyze/model.ts";
import type { CalendarEvent, CalendarFile } from "./types.ts";

export function findIndicator(model: DeckModel, id: string): IndicatorView | undefined {
  return model.indicators.find((i) => i.id === id);
}

/** Indicators that have a RPJMD target, in model order. */
export function targetedIndicators(model: DeckModel): IndicatorView[] {
  return model.indicators.filter((i) => i.target !== null);
}

export function targetYearOf(model: DeckModel): number | null {
  return targetedIndicators(model)[0]?.target?.year ?? null;
}

export function ranked(model: DeckModel): IndicatorView[] {
  return model.indicators.filter((i) => i.rank !== null);
}

export function findEvent(calendar: CalendarFile | null, id: string): CalendarEvent | undefined {
  return calendar?.events.find((e) => e.id === id);
}

/** The EPSS target cycle year comes from the verified calendar, not from the slide text. */
export function epssCycleYear(calendar: CalendarFile | null): number | null {
  return findEvent(calendar, "CAL-EPSS-2028")?.year ?? null;
}

export function epssLabel(calendar: CalendarFile | null): string {
  const year = epssCycleYear(calendar);
  return year === null ? "EPSS siklus berikutnya" : `EPSS ${year}`;
}

export function lastOf<T>(items: readonly T[]): T | undefined {
  return items[items.length - 1];
}

/** Rows of 3 or fewer items rendered as inline CSS grid columns. */
export function gridColumns(count: number): string {
  return `grid-template-columns:repeat(${count},minmax(0,1fr))`;
}

/** Target cells use a dot decimal in the RPJMD table. The deck writes comma decimals. */
export function formatTargetLabel(label: string): string {
  return label.replace(/\./g, ",");
}
