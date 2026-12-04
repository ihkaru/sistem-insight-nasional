import type { TargetStatus } from "../analyze/indicators.ts";
import type { DeckModel } from "../analyze/model.ts";
import { formatDate, padTwo } from "./format.ts";
import type { SlideContext } from "./types.ts";

export const SANS = "font-family:var(--sans),var(--sans-zh)";

const ESCAPES: Record<string, string> = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" };

export function esc(text: string): string {
  return text.replace(/[&<>"']/g, (c) => ESCAPES[c] ?? c);
}

/** Long Indonesian words wrap early, so the title size steps down with the sentence length. */
export function titleFontSize(title: string): string {
  const length = [...title].length;
  if (length <= 48) return "min(4.4vw,7.8vh)";
  if (length <= 80) return "min(3.6vw,6.4vh)";
  return "min(3.1vw,5.5vh)";
}

export function heading(kicker: string, title: string): string {
  return `<div data-anim="head" style="display:flex;flex-direction:column;gap:1.2vh">
  <div class="t-meta" style="color:var(--text-secondary)">${esc(kicker)}</div>
  <h2 style="${SANS};font-weight:300;font-size:${titleFontSize(title)};line-height:1.04;letter-spacing:-.025em;max-width:92vw;text-wrap:balance">${esc(title)}</h2>
</div>`;
}

export type EvidenceKind = "publik" | "praktisi" | "hipotesis" | "dokumen-lokal";

/** The evidence label always carries its meaning in words. Shape and fill differ as well, so color is never the only cue. */
export function evidenceTag(kind: EvidenceKind): string {
  switch (kind) {
    case "publik":
      return `<span class="tag" style="opacity:1">Data publik</span>`;
    case "praktisi":
      return `<span class="tag" style="opacity:1;background:var(--ink);color:var(--paper);border-color:var(--ink)">Praktisi</span>`;
    case "hipotesis":
      return `<span class="tag" style="opacity:1;border-style:dashed">Hipotesis</span>`;
    case "dokumen-lokal":
      return `<span class="tag" style="opacity:1;border-width:3px">Dokumen lokal</span>`;
  }
}

export function sourceChip(text: string): string {
  return `<span class="tag" style="opacity:1;text-transform:none;letter-spacing:.03em;border-color:var(--line-strong);color:var(--text-secondary)">${esc(text)}</span>`;
}

export function bpsSource(model: DeckModel): string {
  return sourceChip(`BPS WebAPI, diambil ${formatDate(model.meta.retrieved)}`);
}

export function satuDataSource(model: DeckModel): string {
  return sourceChip(`Satu Data Mempawah, diambil ${formatDate(model.meta.retrieved)}`);
}

export function footerRow(chips: string[]): string {
  return `<div data-anim="foot" style="display:flex;flex-wrap:wrap;gap:1vh .8vw;align-items:center">${chips.join("")}</div>`;
}

export function chromeMin(section: string, ctx: SlideContext): string {
  return `<div class="chrome-min tight"><div class="l">Insight Mempawah · ${esc(section)}</div><div class="r">${padTwo(ctx.position)} / ${padTwo(ctx.total)}</div></div>`;
}

export interface StandardSlide {
  ctx: SlideContext;
  id: string;
  layout: string;
  animate: string;
  section: string;
  kicker: string;
  title: string;
  body: string;
  footer: string[];
  /** Extra classes on the section, for example "dark". */
  sectionClass?: string;
}

/** Head, free body, and an evidence footer inside the canvas card. Content stays above the navigation dots. */
export function standardSlide(o: StandardSlide): string {
  const cls = o.sectionClass ? `slide ${o.sectionClass}` : "slide";
  return `<section class="${cls}" data-layout="${o.layout}" data-animate="${o.animate}" data-slide-id="${o.id}">
  <div class="canvas-card">
    ${chromeMin(o.section, o.ctx)}
    <div style="flex:1;min-height:0;display:grid;grid-template-rows:auto minmax(0,1fr) auto;gap:2.6vh;padding:0 0 3.2vh">
      ${heading(o.kicker, o.title)}
      <div style="min-height:0;display:flex;flex-direction:column">${o.body}</div>
      ${footerRow(o.footer)}
    </div>
  </div>
</section>`;
}

const STATUS_TEXT: Record<TargetStatus, (year: number) => string> = {
  tercapai: (y) => `Memenuhi target ${y}`,
  "belum-tercapai": (y) => `Belum memenuhi target ${y}`,
  "belum-ada-data-tahun-target": (y) => `Belum ada data ${y}`,
  "tanpa-target": () => "Tanpa target RPJMD",
};

const STATUS_SHAPE: Record<TargetStatus, string> = {
  tercapai: "background:var(--ink)",
  "belum-tercapai": "border:2px solid var(--ink)",
  "belum-ada-data-tahun-target": "border:2px dashed var(--accent-ink)",
  "tanpa-target": "border:2px dotted var(--text-secondary)",
};

/** Status written out in words and marked with a distinct shape. The words carry the meaning. */
export function statusMark(status: TargetStatus, year: number): string {
  const color = status === "belum-ada-data-tahun-target" ? "var(--accent-ink)" : "var(--text-primary)";
  return `<span style="display:inline-flex;align-items:center;gap:.6em;${SANS};font-weight:500;font-size:max(min(16px,2.222vh),.9vw);color:${color}"><span aria-hidden="true" style="display:inline-block;width:14px;height:14px;flex:none;${STATUS_SHAPE[status]}"></span>${esc(STATUS_TEXT[status](year))}</span>`;
}

/** Honest placeholder when the model has no value. Never an invented number. */
export function noData(what: string): string {
  return `<p class="lead" style="margin:0;font-weight:500;color:var(--accent-ink);opacity:1">Belum ada data: ${esc(what)}.</p>`;
}

export function unitSuffix(unit: string): string {
  return unit === "Persen" ? "%" : "";
}

export function bigNumber(text: string, size = "min(8vw,14vh)", extra = ""): string {
  return `<span style="font-family:var(--sans);font-weight:200;font-size:${size};line-height:.95;letter-spacing:-.04em;font-feature-settings:'tnum';${extra}">${esc(text)}</span>`;
}

export function hairline(): string {
  return `<div style="height:1px;background:var(--ink);opacity:.85"></div>`;
}
