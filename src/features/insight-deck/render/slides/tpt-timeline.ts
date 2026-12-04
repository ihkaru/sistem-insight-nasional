import type { IndicatorView, Point } from "../../analyze/indicators.ts";
import { formatDirection, formatNumber } from "../format.ts";
import { bpsSource, esc, evidenceTag, noData, sourceChip, standardSlide, unitSuffix } from "../html.ts";
import { findIndicator, lastOf } from "../lookup.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

const WINDOW_YEARS = 7;

interface Node {
  point: Point;
  labels: string[];
}

/** First year of the window, its highest value, the year before the last change, and the latest year. */
function pickNodes(tpt: IndicatorView): Node[] {
  const latest = lastOf(tpt.series);
  if (!latest) return [];
  const window = tpt.series.filter((p) => p.year > latest.year - WINDOW_YEARS);
  const first = window[0]!;
  const highest = window.reduce((a, b) => (b.value > a.value ? b : a), first);
  const picks = new Map<number, Node>();
  const add = (point: Point | undefined, label: string) => {
    if (!point) return;
    const node = picks.get(point.year) ?? { point, labels: [] };
    node.labels.push(label);
    picks.set(point.year, node);
  };
  add(first, "Awal jendela");
  add(highest, "Tertinggi di jendela");
  add(tpt.change?.from, "Tahun sebelum perubahan terakhir");
  add(latest, "Terbaru");
  return [...picks.values()].sort((a, b) => a.point.year - b.point.year);
}

function node(n: Node, tpt: IndicatorView): string {
  const kalbar = tpt.kalbar.find((p) => p.year === n.point.year);
  const kalbarText = kalbar ? ` Kalbar: ${formatNumber(kalbar.value, tpt.decimals)}${unitSuffix(tpt.unit)}.` : "";
  return `<div class="tl-node" style="grid-template-columns:var(--tl-axis-w) 6.5em 9.5em minmax(0,1fr);padding:var(--sp-4) 0">
    <div class="tl-axis"><span class="dot"></span></div>
    <span class="yr">${n.point.year}</span>
    <span class="multi">${esc(formatNumber(n.point.value, tpt.decimals))}<span class="unit">${esc(unitSuffix(tpt.unit))}</span></span>
    <p class="desc" style="color:var(--text-secondary);opacity:1">${esc(n.labels.join(" dan ") + "." + kalbarText)}</p>
  </div>`;
}

function kpiCell(label: string, value: string, unit: string, note: string): string {
  return `<div class="kpi-cell"><div class="lbl" style="opacity:1;color:var(--text-secondary)">${esc(label)}</div><div class="nb">${esc(value)}<span class="unit">${esc(unit)}</span></div><div class="note" style="opacity:1;color:var(--text-secondary)">${esc(note)}</div></div>`;
}

function kpis(tpt: IndicatorView, tpak: IndicatorView | undefined): string {
  const c = tpt.change;
  const cells: string[] = [];
  if (c) {
    cells.push(kpiCell(`TPT ${c.from.year} ke ${c.to.year}`, formatNumber(Math.abs(c.delta), tpt.decimals), c.delta < 0 ? "poin turun" : "poin naik", `Dari ${formatNumber(c.from.value, tpt.decimals)}% menjadi ${formatNumber(c.to.value, tpt.decimals)}%.`));
    cells.push(kpiCell("Urutan perubahan terbesar", `${c.biggestRank}`, `dari ${c.of}`, `Terbesar ke-${c.biggestRank} dari ${c.of} perubahan. Heuristik, bukan uji signifikansi. Periksa RSE lebih dulu.`));
  }
  const tc = tpak?.change;
  if (tpak && tc) cells.push(kpiCell(`TPAK ${tc.to.year}`, formatNumber(tc.to.value, tpak.decimals), "%", `${formatDirection(tc.delta, tpak.decimals)} dari ${formatNumber(tc.from.value, tpak.decimals)}% pada ${tc.from.year}.`));
  const kal = lastOf(tpt.kalbar);
  if (kal && tpt.latest) {
    const diff = tpt.latest.value - kal.value;
    cells.push(kpiCell(`TPT Kalbar ${kal.year}`, formatNumber(kal.value, tpt.decimals), "%", diff === 0 ? "Sama dengan Mempawah." : `Mempawah ${formatNumber(Math.abs(diff), tpt.decimals)} poin ${diff < 0 ? "di bawah" : "di atas"} Kalbar.`));
  }
  return `<div class="kpi-row-4" data-anim="kpi" style="margin-top:auto;grid-template-columns:repeat(${Math.max(cells.length, 1)},minmax(0,1fr))">${cells.join("")}</div>`;
}

function render(ctx: SlideContext): string {
  const tpt = findIndicator(ctx.model, "tpt");
  const tpak = findIndicator(ctx.model, "tpak");
  if (!tpt || !tpt.change) {
    return standardSlide({ ctx, id: "tpt-timeline", layout: "S02", animate: "progression", section: "Indikator RPJMD", kicker: "Pengangguran terbuka", title: "Seri TPT belum bisa ditampilkan", body: noData("seri TPT kabupaten tidak ada di model"), footer: [bpsSource(ctx.model)] });
  }
  const c = tpt.change;
  const tpakChange = tpak?.change;
  const title = tpakChange
    ? `TPT ${formatDirection(c.delta, tpt.decimals)} pada ${c.to.year}, dan TPAK ikut ${formatDirection(tpakChange.delta, tpak!.decimals)}`
    : `TPT ${formatDirection(c.delta, tpt.decimals)} pada ${c.to.year}`;
  const nodes = pickNodes(tpt);
  const body = `<div class="timeline-v" data-anim="timeline" style="margin-top:0">${nodes.map((n) => node(n, tpt)).join("")}</div>${kpis(tpt, tpak)}`;
  const caveats = tpt.caveats.map((t) => sourceChip(`Catatan data: ${t}`));
  return standardSlide({
    ctx, id: "tpt-timeline", layout: "S02", animate: "progression", section: "Indikator RPJMD", kicker: `Tingkat pengangguran terbuka, jendela ${nodes[0]?.point.year ?? ""} sampai ${c.to.year}`,
    title, body, footer: [evidenceTag("publik"), bpsSource(ctx.model), ...caveats],
  });
}

export const tptTimeline: SlideDefinition = { id: "tpt-timeline", layout: "S02", render };
