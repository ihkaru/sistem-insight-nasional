/** "Rp126.087.706.872" -> 126087706872. Returns null when no digits are present. */
export function parseRupiah(text: string): number | null {
  const digits = text.replace(/[^0-9-]/g, "");
  return digits && digits !== "-" ? Number(digits) : null;
}

export interface FlexNumber {
  value: number | null;
  /** True when the notation could be read two ways (for example "1.234"). */
  ambiguous: boolean;
}

/**
 * Read a number written with Indonesian ("431,78"), English ("4,250.85"), or thousands-only ("1.234") notation.
 * When both separators appear, the last one is the decimal separator.
 */
export function parseFlexibleNumber(raw: string): FlexNumber {
  const t = raw.trim().replace(/%$/, "").trim();
  if (!/^-?[\d.,]+$/.test(t)) return { value: null, ambiguous: false };
  const lastDot = t.lastIndexOf(".");
  const lastComma = t.lastIndexOf(",");
  if (lastDot >= 0 && lastComma >= 0) {
    const decimal = lastDot > lastComma ? "." : ",";
    const thousands = decimal === "." ? "," : ".";
    return { value: Number(t.split(thousands).join("").replace(decimal, ".")), ambiguous: false };
  }
  const sep = lastComma >= 0 ? "," : lastDot >= 0 ? "." : "";
  if (!sep) return { value: Number(t), ambiguous: false };
  const parts = t.split(sep);
  const tail = parts[parts.length - 1];
  const multiple = parts.length > 2;
  if (tail.length === 3 && !t.startsWith(`0${sep}`) && !t.startsWith(`-0${sep}`)) {
    return { value: Number(parts.join("")), ambiguous: !multiple };
  }
  return { value: Number(multiple ? parts.join("") : `${parts[0]}.${tail}`), ambiguous: false };
}

/** Median of a non-empty list. */
export function median(values: number[]): number {
  const s = [...values].sort((a, b) => a - b);
  const mid = Math.floor(s.length / 2);
  return s.length % 2 ? s[mid]! : (s[mid - 1]! + s[mid]!) / 2;
}
