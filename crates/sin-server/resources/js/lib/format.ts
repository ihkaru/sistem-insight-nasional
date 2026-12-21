/**
 * Atomic, null-safe formatting utilities for Indonesian statistical UI.
 * Prevents NaN, undefined, raw floating-point noise, and orphaned punctuation
 * under worst-case data payloads (break-ui hardening).
 */

const ID_INT_FMT = new Intl.NumberFormat("id-ID", { maximumFractionDigits: 0 });
const ID_PLURAL = new Intl.PluralRules("id-ID");

export function safeInt(value: number | null | undefined, fallback = "-"): string {
  if (typeof value !== "number" || !Number.isFinite(value)) return fallback;
  return ID_INT_FMT.format(Math.round(value));
}

export function safeDec(
  value: number | null | undefined,
  decimals = 2,
  fallback = "-",
): string {
  if (typeof value !== "number" || !Number.isFinite(value)) return fallback;
  return value.toLocaleString("id-ID", {
    minimumFractionDigits: decimals,
    maximumFractionDigits: decimals,
  });
}

export function safePct(
  value: number | null | undefined,
  decimals = 1,
  fallback = "-",
): string {
  if (typeof value !== "number" || !Number.isFinite(value)) return fallback;
  return `${safeDec(value, decimals, fallback)}%`;
}

export function safeText(
  value: string | null | undefined,
  fallback = "-",
): string {
  if (typeof value !== "string") return fallback;
  const trimmed = value.trim();
  return trimmed.length > 0 ? trimmed : fallback;
}

export function formatCountLabel(
  count: number | null | undefined,
  singular: string,
  plural = singular,
): string {
  const safe = typeof count === "number" && Number.isFinite(count) ? Math.max(0, Math.round(count)) : 0;
  const rule = ID_PLURAL.select(safe);
  const unit = rule === "one" ? singular : plural;
  return `${ID_INT_FMT.format(safe)} ${unit}`;
}

export function safeJoin(
  items: Array<string | null | undefined> | null | undefined,
  sep = " · ",
  fallback = "-",
): string {
  if (!Array.isArray(items)) return fallback;
  const clean = items.map((s) => (typeof s === "string" ? s.trim() : "")).filter(Boolean);
  return clean.length > 0 ? clean.join(sep) : fallback;
}
