import type { IndicatorView } from "../../analyze/indicators.ts";
import { SANS, bpsSource, esc, evidenceTag, satuDataSource, standardSlide } from "../html.ts";
import { lastOf, targetYearOf } from "../lookup.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

interface Layer {
  number: string;
  title: string;
  tag: string;
  tone: "b-grey" | "b-accent";
  lines: string[];
  absent: string[];
  questions?: string[];
}

function range(first: number, last: number): string {
  return first === last ? `${first}` : `${first} sampai ${last}`;
}

function missingYears(i: IndicatorView, target: number): string | null {
  if (!i.latest || i.latest.year >= target) return null;
  return `${i.name} (${range(i.latest.year + 1, target)})`;
}

function macroLayer(ctx: SlideContext): Layer {
  const m = ctx.model;
  const years = m.indicators.flatMap((i) => (i.latest ? [i.latest.year] : []));
  const target = targetYearOf(m);
  const missing = target === null ? [] : m.indicators.flatMap((i) => missingYears(i, target) ?? []);
  return {
    number: "Lapis 1",
    title: "Makro",
    tag: "BPS WebAPI, data publik",
    tone: "b-grey",
    lines: [`${m.indicators.length} seri untuk kabupaten dan provinsi, tahun terbaru ${years.length ? range(Math.min(...years), Math.max(...years)) : "belum ada data"} tergantung indikator.`, "Peringkat di antara kab/kota provinsi."],
    absent: missing.length ? missing : ["tidak ada selisih tahun terhadap target"],
  };
}

function sectoralLayer(ctx: SlideContext): Layer {
  const { bpkad, dpmptsp } = ctx.model;
  const fiscal = bpkad.years.length ? range(bpkad.years[0]!.year, lastOf(bpkad.years)!.year) : "belum ada data";
  const nib = dpmptsp.nib.length ? range(dpmptsp.nib[0]!.year, lastOf(dpmptsp.nib)!.year) : "belum ada data";
  const invest = dpmptsp.investment.rows.map((r) => r.year).join(", ") || "belum ada data";
  const after = (years: number[]) => (years.length ? `setelah ${Math.max(...years)}` : "seluruhnya");
  return {
    number: "Lapis 2",
    title: "Sektoral",
    tag: "Satu Data Mempawah, data publik",
    tone: "b-grey",
    lines: [`BPKAD: pendapatan dan belanja tahun ${fiscal}.`, `DPMPTSP-UKM: NIB tahun ${nib}, target dan capaian investasi tahun ${invest}.`],
    absent: [`realisasi keuangan ${after(bpkad.years.map((y) => y.year))}`, `NIB ${after(dpmptsp.nib.map((y) => y.year))}`, `investasi ${after(dpmptsp.investment.rows.map((r) => r.year))}`],
  };
}

function microLayer(ctx: SlideContext): Layer {
  const slot = ctx.model.microSlot;
  return {
    number: "Lapis 3",
    title: slot.status === "terkunci" ? "Mikro, terkunci" : "Mikro",
    tag: "Tanpa angka di deck",
    tone: "b-accent",
    lines: [slot.reason],
    absent: [],
    questions: slot.questions,
  };
}

function block(layer: Layer): string {
  const ink = layer.tone === "b-accent" ? "color:var(--ink);" : "";
  const absent = layer.absent.length ? `<div class="t-cat" style="margin-top:1.6vh;${layer.tone === "b-accent" ? "color:var(--ink)" : "color:var(--accent-ink)"}">Belum ada</div><div class="layer-desc" style="margin-top:.4vh;opacity:1">${esc(layer.absent.join("; "))}.</div>` : "";
  const questions = layer.questions ? `<div class="t-cat" style="margin-top:1.4vh;color:var(--ink)">Pertanyaan yang akan dijawab</div><ol class="layer-desc" style="margin:.4vh 0 0 1.2em;opacity:1">${layer.questions.map((q) => `<li>${esc(q)}</li>`).join("")}</ol>` : "";
  return `<div class="stack-block ${layer.tone}" style="${ink}">
    <div class="layer-nb" style="opacity:1;margin-bottom:2.4vh">${esc(layer.number)}</div>
    <div class="layer-ttl" style="${SANS};font-weight:300">${esc(layer.title)}</div>
    ${layer.lines.map((l) => `<p class="layer-desc" style="opacity:1">${esc(l)}</p>`).join("")}
    ${absent}${questions}
    <div class="layer-tag" style="opacity:1;margin-top:auto">${esc(layer.tag)}</div>
  </div>`;
}

function render(ctx: SlideContext): string {
  const layers = [macroLayer(ctx), sectoralLayer(ctx), microLayer(ctx)];
  const body = `<div class="stack-row" data-anim="stack" style="margin-top:0;gap:1.6vw">${layers.map(block).join("")}</div>`;
  const locked = ctx.model.microSlot.status === "terkunci";
  return standardSlide({
    ctx, id: "layers", layout: "S05", animate: "stack-build", section: "Peta data", kicker: "Tiga lapis data dan apa yang benar-benar ada",
    title: locked ? "Dua lapis data sudah terbuka, lapis mikro terkunci dan belum menyumbang angka" : "Tiga lapis data tersedia",
    body, footer: [evidenceTag("publik"), bpsSource(ctx.model), satuDataSource(ctx.model)],
  });
}

export const layers: SlideDefinition = { id: "layers", layout: "S05", render };
