import type { IndicatorView } from "../../analyze/indicators.ts";
import { formatNumber } from "../format.ts";
import { SANS, bpsSource, esc, evidenceTag, noData, standardSlide, statusMark, unitSuffix } from "../html.ts";
import { formatTargetLabel, targetYearOf, targetedIndicators } from "../lookup.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

function gapPhrase(i: IndicatorView): string {
  if (i.gap === null) return "Belum bisa dibandingkan dengan target";
  const amount = formatNumber(Math.abs(i.gap), i.decimals);
  if (i.gap === 0) return "Tepat pada target";
  return `${amount} ${i.gap < 0 ? "di bawah" : "di atas"} target`;
}

function card(i: IndicatorView, year: number): string {
  const value = i.latest ? `${formatNumber(i.latest.value, i.decimals)}${unitSuffix(i.unit)}` : null;
  const target = i.target ? `${formatTargetLabel(i.target.label)}${unitSuffix(i.unit)}` : null;
  return `<article class="card-fill" style="padding:3vh 1.3vw;display:flex;flex-direction:column;gap:1.4vh;min-width:0">
    <div class="t-cat" style="color:var(--text-secondary)">${esc(i.name)}</div>
    <div style="display:flex;align-items:baseline;gap:.6vw;flex-wrap:wrap">
      <span style="font-family:var(--sans);font-weight:300;font-size:min(3.6vw,6.4vh);line-height:1;letter-spacing:-.03em;font-feature-settings:'tnum'">${value ? esc(value) : "belum ada data"}</span>
      <span class="t-meta" style="color:var(--text-secondary)">${i.latest ? i.latest.year : ""}</span>
    </div>
    <div class="body-sm" style="opacity:1;color:var(--text-secondary)">Target ${year}: ${target ? esc(target) : "belum ada data"}</div>
    <div class="body-sm" style="opacity:1;color:var(--text-secondary)">${esc(gapPhrase(i))}</div>
    <div style="margin-top:auto;padding-top:.8vh">${statusMark(i.status, year)}</div>
  </article>`;
}

function heroStat(met: number, total: number, year: number, noDataCount: number, notMet: number): string {
  const rest: string[] = [];
  if (notMet > 0) rest.push(`${notMet} belum memenuhi`);
  if (noDataCount > 0) rest.push(`${noDataCount} belum ada data ${year}, jadi belum bisa dinilai`);
  return `<div style="display:flex;align-items:center;gap:2.4vw">
    <span style="font-family:var(--sans);font-weight:200;font-size:min(11vw,19vh);line-height:.9;letter-spacing:-.05em;font-feature-settings:'tnum'">${met}</span>
    <div><div style="${SANS};font-weight:300;font-size:min(2.4vw,4.2vh);line-height:1.15">memenuhi target ${year} dari ${total} indikator RPJMD yang punya data publik</div>
    <div class="body" style="margin-top:.8vh;color:var(--accent-ink);opacity:1;font-weight:500">${esc(rest.join("; ") || "Seluruh indikator sudah dinilai.")}</div></div>
  </div>`;
}

function render(ctx: SlideContext): string {
  const items = targetedIndicators(ctx.model);
  const year = targetYearOf(ctx.model);
  if (year === null || items.length === 0) {
    return standardSlide({ ctx, id: "status-board", layout: "S15", animate: "matrix-fill", section: "Indikator RPJMD", kicker: "Status target 2025", title: "Papan status target belum bisa disusun", body: noData("tidak ada indikator RPJMD dengan target di model"), footer: [bpsSource(ctx.model)] });
  }
  const met = items.filter((i) => i.status === "tercapai").length;
  const notMet = items.filter((i) => i.status === "belum-tercapai").length;
  const missing = items.filter((i) => i.status === "belum-ada-data-tahun-target").length;
  const parts = [`${met} dari ${items.length} indikator RPJMD memenuhi target ${year}`];
  if (notMet > 0) parts.push(`${notMet} belum memenuhi`);
  if (missing > 0) parts.push(`${missing} belum ada data ${year}`);
  const body = `<div data-anim="matrix" style="display:grid;grid-template-columns:repeat(${items.length},minmax(0,1fr));gap:1.2vw;align-items:stretch">${items.map((i) => card(i, year)).join("")}</div>
    <div data-anim="stat" style="margin-top:auto;padding-top:2vh">${heroStat(met, items.length, year, missing, notMet)}</div>`;
  return standardSlide({
    ctx, id: "status-board", layout: "S15", animate: "matrix-fill", section: "Indikator RPJMD", kicker: `Status terhadap target RPJMD ${year}`,
    title: parts.join(", "), body, footer: [evidenceTag("publik"), bpsSource(ctx.model)],
  });
}

export const statusBoard: SlideDefinition = { id: "status-board", layout: "S15", render };
