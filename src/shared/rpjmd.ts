export type IndicatorLevel = "tujuan" | "sasaran";

export interface Indicator {
  nomor: number;
  misi: string;
  tujuan: string;
  sasaran: string;
  level: IndicatorLevel;
  nama: string;
  satuan: string;
  targets: Record<string, string>;
  pengampu: string;
  /** True when the pengampu column names BPS. A hint only: it does not prove who measures the indicator. */
  bps: boolean;
}

const MISI_RE = /^## \d+\. Misi (\d+): (.+)$/;
const TUJUAN_RE = /^- \*\*Tujuan:\*\* (.+)$/;
const TRAILING_UNIT_RE = /\s*\(([^()]*)\)\s*$/;
const NOTE_RE = /\s*\*\([^)]*\)\*\s*/g;

const splitRow = (line: string): string[] => line.trim().replace(/^\||\|$/g, "").split("|").map((c) => c.trim());
const stripMarkup = (s: string): string => s.replace(/\*\*/g, "").replace(/\*/g, "").trim();

/** Split "Nama (klarifikasi) (Satuan)" into name and trailing unit. Unit is the last parenthesis group. */
export function splitNameUnit(raw: string): { nama: string; satuan: string } {
  const cleaned = raw.replace(NOTE_RE, " ").trim();
  const m = cleaned.match(TRAILING_UNIT_RE);
  if (!m) return { nama: cleaned, satuan: "" };
  return { nama: cleaned.slice(0, m.index).trim(), satuan: m[1].trim() };
}

/** Parse every indicator row of the RPJMD target tables, keeping the misi/tujuan/sasaran context. */
export function parseRpjmd(markdown: string): Indicator[] {
  const out: Indicator[] = [];
  let misi = "";
  let tujuan = "";
  let years: string[] = [];
  for (const line of markdown.split(/\r?\n/)) {
    const mm = line.match(MISI_RE);
    if (mm) {
      misi = `Misi ${mm[1]}: ${mm[2].trim()}`;
      tujuan = "";
      continue;
    }
    const tm = line.match(TUJUAN_RE);
    if (tm) {
      tujuan = tm[1].trim();
      continue;
    }
    if (!line.trimStart().startsWith("|")) continue;
    const cells = splitRow(line);
    if (cells.length < 9) continue;
    if (cells[1] === "Indikator") {
      years = cells.slice(2, 8);
      continue;
    }
    if (cells[0].startsWith(":---") || !years.length) continue;
    const { nama, satuan } = splitNameUnit(cells[1]);
    const isTujuan = cells[0].includes("Indikator Tujuan");
    const pengampu = stripMarkup(cells[8]);
    out.push({
      nomor: out.length + 1,
      misi,
      tujuan,
      sasaran: isTujuan ? "" : stripMarkup(cells[0]),
      level: isTujuan ? "tujuan" : "sasaran",
      nama,
      satuan,
      targets: Object.fromEntries(years.map((y, i) => [y, cells[2 + i]])),
      pengampu,
      bps: /\bBPS\b/.test(pengampu),
    });
  }
  return out;
}
