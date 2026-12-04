import { formatDate, padTwo } from "../format.ts";
import { SANS, bigNumber, chromeMin, esc } from "../html.ts";
import { epssLabel } from "../lookup.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

function maxDataYear(ctx: SlideContext): number | null {
  const years = ctx.model.indicators.flatMap((i) => (i.latest ? [i.latest.year] : []));
  return years.length ? Math.max(...years) : null;
}

function agendaRows(ctx: SlideContext): string {
  const rows = [
    ["Indikator RPJMD", "Status target, peringkat, pengangguran, pekerja formal"],
    ["Keuangan dan perizinan", "BPKAD dan DPMPTSP-UKM, mutu dan kemutakhiran data"],
    ["Menuju " + epssLabel(ctx.calendar), "Peta tiga lapis data dan tenggat terverifikasi"],
  ] as const;
  return rows
    .map(
      ([name, note], i) => `<div class="cover-row" style="display:grid;grid-template-columns:min(9vw,14vh) 1fr;align-items:baseline;gap:2vw;border-top:1px solid var(--line-strong);padding:1.4vh 0">
        ${bigNumber(padTwo(i + 1), "min(5.2vw,9vh)")}
        <div><div style="${SANS};font-weight:300;font-size:min(2.6vw,4.6vh);line-height:1.1;letter-spacing:-.015em">${esc(name)}</div>
        <div class="body-sm" style="color:var(--text-secondary);opacity:1;margin-top:.4vh">${esc(note)}</div></div>
      </div>`,
    )
    .join("");
}

function render(ctx: SlideContext): string {
  const year = maxDataYear(ctx);
  const dataLine = year === null ? "Belum ada data tahun terbaru." : `Data publik sampai ${year}, diambil ${formatDate(ctx.model.meta.retrieved)}.`;
  return `<section class="slide" data-layout="S01" data-animate="hero" data-slide-id="cover">
  <div class="canvas-card">
    ${chromeMin("Prototipe untuk uji masukan", ctx)}
    <div style="flex:1;min-height:0;display:grid;grid-template-rows:auto 1fr auto;gap:2.4vh;padding:0 0 3.2vh">
      <div data-anim="kicker"><span class="accent-block tight" style="display:inline-block;color:var(--ink);${SANS};font-weight:600;font-size:max(min(18px,2.5vh),1vw)">Prototipe untuk uji masukan, bukan laporan resmi</span></div>
      <div style="display:grid;grid-template-columns:minmax(0,1.2fr) minmax(0,1fr);gap:4vw;align-items:center;min-height:0">
        <div>
          <h1 data-anim="title" style="${SANS};font-weight:200;font-size:min(4.4vw,7.8vh);line-height:1;letter-spacing:-.03em">Indikator strategis<br/>Kabupaten Mempawah</h1>
          <p class="lead" data-anim="lead" style="margin-top:2.4vh;max-width:40ch;opacity:1;color:var(--text-secondary);font-weight:400">${esc(`${ctx.model.indicators.length} indikator dengan data publik pembanding, ditambah keuangan daerah dan perizinan. ${dataLine}`)}</p>
        </div>
        <div>${agendaRows(ctx)}</div>
      </div>
      <div data-anim="line" style="display:flex;flex-wrap:wrap;gap:1.4vh 1.6vw;align-items:center">
        <button type="button" data-deck-interactive data-deck-action="start-fullscreen" style="min-height:52px;padding:0 28px;background:var(--ink);color:var(--paper);border:0;cursor:pointer;${SANS};font-weight:600;font-size:max(min(18px,2.5vh),1vw)">Mulai presentasi (layar penuh)</button>
        <span data-deck-fullscreen-status role="status" aria-live="polite" class="body-sm" style="color:var(--text-secondary);opacity:1">Satu klik masuk layar penuh. Pindah slide dengan panah kiri dan kanan, mode penyaji dengan tombol P.</span>
      </div>
    </div>
  </div>
</section>`;
}

export const cover: SlideDefinition = { id: "cover", layout: "S01", render };
