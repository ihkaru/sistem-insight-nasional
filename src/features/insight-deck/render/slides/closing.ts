import { SANS, esc } from "../html.ts";
import { epssLabel } from "../lookup.ts";
import { reactionCard } from "../reaction.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

function render(ctx: SlideContext): string {
  const label = epssLabel(ctx.calendar);
  return `<section class="slide split" data-layout="S10" data-animate="split-statement" data-slide-id="closing">
  <div class="canvas-card">
    <div class="split-half">
      <div class="half b-ink" style="padding:5.6vh 3.6vw 4.4vh;justify-content:space-between">
        <div class="chrome-min tight" style="color:rgba(var(--paper-rgb),.7)"><div class="l">Insight Mempawah · Penutup</div></div>
        <div data-anim="manifesto" style="display:flex;flex-direction:column;gap:2.4vh">
          <div class="t-meta">Tiga pertanyaan uji</div>
          <h2 style="${SANS};font-weight:200;font-size:min(5vw,9vh);line-height:.98;letter-spacing:-.03em;color:var(--paper)">Masuk akal?<br/>Bermanfaat?<br/>Apa yang kurang?</h2>
          <p class="lead" style="max-width:34ch;color:rgba(var(--paper-rgb),.88);opacity:1;font-weight:400">${esc(`Jawaban Anda menentukan apakah bukti dukung ${label} dikerjakan lebih agresif dari hulu, dan bagian mana dari deck ini yang diperkuat.`)}</p>
        </div>
        <div class="t-meta" style="color:rgba(var(--paper-rgb),.7)">Prototipe untuk uji masukan</div>
      </div>
      <div class="half" style="padding:5.6vh 3.6vw 4.4vh;overflow:auto">
        <div class="chrome-min tight"><div class="l">Kartu reaksi lokal</div><div class="r">${String(ctx.position).padStart(2, "0")} / ${String(ctx.total).padStart(2, "0")}</div></div>
        <div data-anim="rules" style="flex:1;display:flex;flex-direction:column;justify-content:center;padding-bottom:6vh">${reactionCard(ctx.model.meta.retrieved)}</div>
      </div>
    </div>
  </div>
</section>`;
}

export const closing: SlideDefinition = { id: "closing", layout: "S10", render };
