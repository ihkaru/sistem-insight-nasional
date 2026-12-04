const MONTHS = ["Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September", "Oktober", "November", "Desember"];

const TRILLION = 1e12;
const BILLION = 1e9;
const MILLION = 1e6;

function groupThousands(digits: string): string {
  return digits.replace(/\B(?=(\d{3})+(?!\d))/g, ".");
}

/** Indonesian notation (comma decimal, dot thousands). Independent of the machine locale. */
export function formatNumber(value: number, decimals = 2): string {
  const fixed = Math.abs(value).toFixed(decimals);
  const [whole = "0", fraction] = fixed.split(".");
  const isZero = /^0+(\.0+)?$/.test(fixed);
  const sign = value < 0 && !isZero ? "-" : "";
  return `${sign}${groupThousands(whole)}${fraction ? `,${fraction}` : ""}`;
}

export function formatCount(value: number): string {
  return formatNumber(value, 0);
}

export function formatPercent(value: number, decimals = 1): string {
  return `${formatNumber(value, decimals)}%`;
}

/** A share between 0 and 1 shown as a percent. */
export function formatShare(fraction: number, decimals = 1): string {
  return formatPercent(fraction * 100, decimals);
}

export function formatRupiah(value: number): string {
  const abs = Math.abs(value);
  const sign = value < 0 ? "-" : "";
  if (abs >= TRILLION) return `${sign}Rp${formatNumber(abs / TRILLION, 2)} triliun`;
  if (abs >= BILLION) return `${sign}Rp${formatNumber(abs / BILLION, 2)} miliar`;
  if (abs >= MILLION) return `${sign}Rp${formatNumber(abs / MILLION, 1)} juta`;
  return `${sign}Rp${formatNumber(abs, 0)}`;
}

function parseIsoDate(iso: string): { year: number; month: number; day: number } | null {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso);
  if (!match) return null;
  return { year: Number(match[1]), month: Number(match[2]), day: Number(match[3]) };
}

/** "2026-12-05" becomes "5 Desember 2026". Unparseable input is returned as is. */
export function formatDate(iso: string): string {
  const parts = parseIsoDate(iso);
  if (!parts || parts.month < 1 || parts.month > 12) return iso;
  return `${parts.day} ${MONTHS[parts.month - 1]} ${parts.year}`;
}

export function monthName(zeroBasedMonth: number): string {
  return MONTHS[zeroBasedMonth] ?? "bulan tidak dikenal";
}

export function padTwo(value: number): string {
  return String(value).padStart(2, "0");
}

/** Absolute change phrased for titles, for example "turun 2,04 poin". */
export function formatDirection(delta: number, decimals: number, unit = "poin"): string {
  const word = delta < 0 ? "turun" : delta > 0 ? "naik" : "tetap";
  return delta === 0 ? word : `${word} ${formatNumber(Math.abs(delta), decimals)} ${unit}`;
}
