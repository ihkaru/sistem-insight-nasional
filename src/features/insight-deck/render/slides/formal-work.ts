import { formatCount, formatShare } from "../format.ts";
import { SANS, bpsSource, esc, evidenceTag, noData, standardSlide } from "../html.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

function ledgerRow(value: string, label: string, note: string, missing = false): string {
  const color = missing ? "color:var(--accent-ink)" : "";
  return `<div class="ledger-row" style="display:grid;grid-template-columns:minmax(0,34%) minmax(0,1fr);gap:2vw;align-items:center;border-top:1px solid var(--line-strong);padding:1.2vh 0">
    <span style="font-family:var(--sans);font-weight:${missing ? 300 : 200};font-size:${missing ? "min(3.4vw,6vh)" : "min(6.4vw,11vh)"};line-height:1;letter-spacing:-.04em;font-feature-settings:'tnum';${color}">${esc(value)}</span>
    <div><div style="${SANS};font-weight:400;font-size:max(min(18px,2.5vh),1.1vw);line-height:1.3;${color}">${esc(label)}</div>
    <div class="body-sm" style="margin-top:.3vh;color:var(--text-secondary);opacity:1">${esc(note)}</div></div>
  </div>`;
}

function render(ctx: SlideContext): string {
  const w = ctx.model.workforce;
  if (!w) {
    return standardSlide({ ctx, id: "formal-work", layout: "S20", animate: "stacked-ledger", section: "Indikator RPJMD", kicker: "Usulan fokus pekerja formal", title: "Data pekerja formal belum bisa ditampilkan", body: noData("rincian status pekerjaan tidak ada di model"), footer: [bpsSource(ctx.model)] });
  }
  const rows = [
    ledgerRow(formatCount(w.formal), `pekerja formal, ${w.year}`, "Berusaha dibantu buruh tetap ditambah buruh, karyawan, atau pegawai."),
    ledgerRow(formatCount(w.total), `penduduk bekerja, ${w.year}`, "Seluruh status pekerjaan pada tabel yang sama."),
    ledgerRow(formatShare(w.share), "pangsa pekerja formal", "Pekerja formal dibagi seluruh penduduk bekerja."),
    ledgerRow("belum ada", "seri tahun lain dan RSE kabupaten", "Yang harus dicari sebelum pekerja formal dijadikan target.", true),
  ];
  const body = `<div data-anim="ledger" style="display:flex;flex-direction:column;margin-top:.6vh">${rows.join("")}</div>
    <p class="body-sm" style="margin-top:auto;padding-top:1.2vh;max-width:110ch;color:var(--text-secondary);opacity:1">${esc(w.definition)} Usulan memindahkan fokus target ke pekerja formal masih berupa gagasan yang belum diuji.</p>`;
  return standardSlide({
    ctx, id: "formal-work", layout: "S20", animate: "stacked-ledger", section: "Indikator RPJMD", kicker: "Usulan memindahkan fokus target ke pekerja formal",
    title: `Pekerja formal ${formatShare(w.share)} dari penduduk bekerja pada ${w.year}, tetapi seri tahun lain belum ada`,
    body, footer: [evidenceTag("publik"), bpsSource(ctx.model), evidenceTag("hipotesis")],
  });
}

export const formalWork: SlideDefinition = { id: "formal-work", layout: "S20", render };
