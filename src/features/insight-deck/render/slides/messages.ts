import { formatDirection, formatShare } from "../format.ts";
import { SANS, bpsSource, chromeMin, esc, evidenceTag, footerRow, heading, noData, standardSlide } from "../html.ts";
import { findIndicator, targetYearOf, targetedIndicators } from "../lookup.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

/** Each message is a sentence assembled from model values, so a changed model changes the text. */
function messages(ctx: SlideContext): { texts: string[]; title: string } {
  const out: string[] = [];
  const items = targetedIndicators(ctx.model);
  const year = targetYearOf(ctx.model);
  let title = "Pesan untuk forum disusun dari angka pada slide sebelumnya";
  if (year !== null) {
    const met = items.filter((i) => i.status === "tercapai").length;
    title = met === items.length ? `Seluruh target ${year} terpenuhi, sebabnya belum diketahui` : met > 0 ? `Target ${year} sebagian terpenuhi, sebabnya belum diketahui` : `Belum ada target ${year} yang terpenuhi, sebabnya belum diketahui`;
    const missing = items.filter((i) => i.status === "belum-ada-data-tahun-target").length;
    out.push(`${met} dari ${items.length} indikator RPJMD memenuhi target ${year}. ${missing} belum bisa dinilai karena data ${year} belum ada.`);
  }
  const tpt = findIndicator(ctx.model, "tpt");
  const tpak = findIndicator(ctx.model, "tpak");
  if (tpt?.change) {
    const tpakPart = tpak?.change ? `, sementara TPAK ${formatDirection(tpak.change.delta, tpak.decimals)}` : "";
    out.push(`TPT ${formatDirection(tpt.change.delta, tpt.decimals)} pada ${tpt.change.to.year}${tpakPart}. Sebabnya belum bisa dipilih dari data publik.`);
  }
  const w = ctx.model.workforce;
  if (w) out.push(`Pekerja formal baru punya data tahun ${w.year} (${formatShare(w.share)}). Seri yang lebih panjang dicari dulu sebelum dijadikan target.`);
  return { texts: out, title };
}

function banner(texts: string[]): string {
  const cells = texts
    .map((t, i) => `<div style="min-width:0"><div class="t-meta" style="color:rgba(var(--paper-rgb),.78)">Pesan ${i + 1}</div>
      <p style="${SANS};font-weight:400;font-size:max(min(22px,3vh),1.35vw);line-height:1.45;margin-top:1vh;color:var(--paper)">${esc(t)}</p></div>`)
    .join("");
  return `<div class="ink-block" data-anim="banner" style="margin:0 -5vw;padding:5vh 5vw;display:grid;grid-template-columns:repeat(${Math.max(texts.length, 1)},minmax(0,1fr));gap:2.4vw">${cells}</div>`;
}

function render(ctx: SlideContext): string {
  const { texts, title } = messages(ctx);
  if (texts.length === 0) {
    return standardSlide({ ctx, id: "messages", layout: "S12", animate: "manifesto", section: "Indikator RPJMD", kicker: "Pesan untuk forum", title: "Pesan untuk forum belum bisa disusun", body: noData("tidak ada indikator di model"), footer: [bpsSource(ctx.model)] });
  }
  const tpt = findIndicator(ctx.model, "tpt");
  const lead = tpt?.change ? `TPT ${formatDirection(tpt.change.delta, tpt.decimals)} pada ${tpt.change.to.year}, tetapi data publik belum menjelaskan sebabnya.` : "Pesan berikut disusun dari angka pada slide 2 sampai 6.";
  return `<section class="slide" data-layout="S12" data-animate="manifesto" data-slide-id="messages">
  <div class="canvas-card">
    ${chromeMin("Indikator RPJMD", ctx)}
    <div style="flex:1;min-height:0;display:grid;grid-template-rows:auto 1fr auto auto;gap:2.6vh;padding-bottom:3.2vh">
      <div style="display:grid;grid-template-columns:minmax(0,1.6fr) minmax(0,1fr);gap:3vw;align-items:start">
        ${heading("Pesan yang bisa dibawa ke forum", title).replace(/font-weight:300;font-size:[^;]+;/, "font-weight:200;font-size:min(5vw,9vh);")}
        <p class="lead" data-anim="lead" style="margin-top:2.4vh;color:var(--text-secondary);opacity:1;font-weight:400">${esc(lead)}</p>
      </div>
      <div></div>
      ${banner(texts)}
      ${footerRow([evidenceTag("publik"), evidenceTag("hipotesis"), bpsSource(ctx.model)])}
    </div>
  </div>
</section>`;
}

export const messagesSlide: SlideDefinition = { id: "messages", layout: "S12", render };
