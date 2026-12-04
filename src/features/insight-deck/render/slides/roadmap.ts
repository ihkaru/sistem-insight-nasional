import { VERIFICATION_LABEL, buildMilestones, type Milestone } from "../calendar.ts";
import { formatDate } from "../format.ts";
import { esc, evidenceTag, noData, sourceChip, standardSlide } from "../html.ts";
import { epssLabel } from "../lookup.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

function node(m: Milestone, index: number, isFirst: boolean): string {
  const side = index % 2 === 0 ? "up" : "down";
  const note = m.kind === "recurring" ? "Tenggat berulang, dihitung dengan konvensi minggu repo" : m.kind === "year" ? "Tanggal pleno belum diketahui" : "Tanggal dari dokumen lokal";
  return `<div class="th-node ${side}${isFirst ? " accent" : ""}">
    <span class="dot"></span>
    <div class="label" style="width:min(15vw,24em)">
      <span class="yr" style="color:${isFirst ? "var(--accent-ink)" : "var(--text-secondary)"};font-weight:600">${esc(m.display)}</span>
      <span class="name" style="font-weight:500">${esc(m.label)}</span>
      <span class="desc" style="color:var(--text-secondary)">${esc(VERIFICATION_LABEL[m.verification] ?? m.verification)}. ${esc(note)}.</span>
    </div>
  </div>`;
}

function render(ctx: SlideContext): string {
  const milestones = buildMilestones(ctx.calendar);
  const label = epssLabel(ctx.calendar);
  if (milestones.length === 0) {
    return standardSlide({ ctx, id: "roadmap", layout: "S11", animate: "timeline-walk", section: "EPSS", kicker: `Langkah menuju ${label}`, title: `Tenggat menuju ${label} belum bisa ditampilkan`, body: noData("tidak ada tenggat terverifikasi di kalender"), footer: [sourceChip("kalender-tenggat.json")] });
  }
  const first = milestones[0]!;
  const body = `<div class="timeline-h" data-anim="timeline" style="min-height:44vh"><div class="tl-row" style="grid-template-columns:repeat(${milestones.length},minmax(0,1fr))">${milestones.map((m, i) => node(m, i, i === 0)).join("")}</div></div>`;
  const dateText = first.kind === "year" ? first.display : formatDate(first.sortKey);
  return standardSlide({
    ctx, id: "roadmap", layout: "S11", animate: "timeline-walk", section: "EPSS", kicker: `Langkah menuju ${label}`,
    title: `${milestones.length} tenggat terverifikasi menuju ${label}, yang terdekat jatuh pada ${dateText}`,
    body, footer: [evidenceTag("dokumen-lokal"), sourceChip(`Kalender tenggat, diverifikasi ${formatDate(ctx.calendar!.last_verified)}`), sourceChip("Hanya peristiwa berbukti teks diarsipkan atau dokumen lokal")],
  });
}

export const roadmap: SlideDefinition = { id: "roadmap", layout: "S11", render };
