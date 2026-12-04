import { formatDate } from "./format.ts";
import type { CalendarEvent, CalendarFile } from "./types.ts";

export type MilestoneKind = "target" | "recurring" | "year";

export interface Milestone {
  id: string;
  label: string;
  kind: MilestoneKind;
  /** ISO date used for ordering. Year-only events sort to the end of their year. */
  sortKey: string;
  /** Text for the date line on the slide. */
  display: string;
  verification: string;
}

/** Short slide labels per verified event. The date always comes from the calendar file. */
const PICKS: { id: string; label: string }[] = [
  { id: "CAL-RENCANA-AKSI-SDI-MEMPAWAH", label: "Rencana Aksi SDI Mempawah berakhir, penerusnya belum ada" },
  { id: "CAL-RENJA-SURAT-EDARAN", label: "Surat edaran kepala daerah untuk Renja dan RKPD" },
  { id: "CAL-SAKIP-LAKIP-SKPD", label: "Laporan kinerja SKPD disampaikan kepada bupati" },
  { id: "CAL-MUSRENBANG-KAB", label: "Musrenbang RKPD kabupaten" },
  { id: "CAL-LKPJ", label: "LKPJ disampaikan kepada DPRD" },
  { id: "CAL-EPSS-2028", label: "Siklus EPSS dengan target IPS baru" },
];

const VERIFIED = new Set(["teks-diarsipkan", "dokumen-lokal"]);

export const VERIFICATION_LABEL: Record<string, string> = {
  "teks-diarsipkan": "Teks diarsipkan",
  "dokumen-lokal": "Dokumen lokal",
};

function daysInMonth(year: number, month: number): number {
  return new Date(Date.UTC(year, month, 0)).getUTCDate();
}

function iso(year: number, month: number, day: number): string {
  return `${year}-${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
}

/** Latest day of the rule inside a month. Week N ends on day 7N, the repo convention for the latest allowed date. */
function deadlineDay(rule: NonNullable<CalendarEvent["rule"]>, year: number): number {
  const last = daysInMonth(year, rule.month);
  if (rule.end_of_month) return last;
  return Math.min(7 * (rule.week ?? 1), last);
}

/** First yearly occurrence strictly after the anchor date. */
function nextOccurrence(rule: NonNullable<CalendarEvent["rule"]>, anchor: string): string {
  const anchorYear = Number(anchor.slice(0, 4));
  const thisYear = iso(anchorYear, rule.month, deadlineDay(rule, anchorYear));
  if (thisYear > anchor) return thisYear;
  return iso(anchorYear + 1, rule.month, deadlineDay(rule, anchorYear + 1));
}

function anchorOf(events: CalendarEvent[], fallback: string): string {
  const dates = events.flatMap((e) => (e.kind === "target" && e.date ? [e.date] : [])).sort();
  return dates[0] ?? fallback;
}

function toMilestone(event: CalendarEvent, label: string, anchor: string): Milestone | null {
  const common = { id: event.id, label, verification: event.verification };
  if (event.date) return { ...common, kind: "target", sortKey: event.date, display: formatDate(event.date) };
  if (event.rule?.freq === "yearly") {
    const date = nextOccurrence(event.rule, anchor);
    return { ...common, kind: "recurring", sortKey: date, display: `paling lambat ${formatDate(date)}` };
  }
  if (event.year !== undefined) return { ...common, kind: "year", sortKey: iso(event.year, 12, 31), display: `Tahun ${event.year}, tanggal belum diketahui` };
  return null;
}

/** Only events whose evidence is archived text or a local document are quoted. Others are skipped. */
export function buildMilestones(calendar: CalendarFile | null): Milestone[] {
  if (!calendar) return [];
  const verified = calendar.events.filter((e) => VERIFIED.has(e.verification));
  const anchor = anchorOf(verified, calendar.last_verified);
  const out: Milestone[] = [];
  for (const pick of PICKS) {
    const event = verified.find((e) => e.id === pick.id);
    const milestone = event ? toMilestone(event, pick.label, anchor) : null;
    if (milestone) out.push(milestone);
  }
  return out.sort((a, b) => a.sortKey.localeCompare(b.sortKey) || a.id.localeCompare(b.id));
}
