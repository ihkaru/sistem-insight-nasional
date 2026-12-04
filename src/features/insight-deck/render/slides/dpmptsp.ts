import { formatCount, formatNumber, formatShare, monthName } from "../format.ts";
import { SANS, esc, evidenceTag, noData, satuDataSource, standardSlide } from "../html.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

const FLAG_TEXT: Record<string, (unit: string) => string> = {
  "notasi-desimal-tidak-konsisten": () => "notasi desimal kolom target dan realisasi tidak sama",
  "satuan-tidak-sebanding": (unit) => `satuan ${unit} tidak sebanding dengan besar angkanya`,
};

const CARDS_PER_ROW = 3;

interface Card {
  label: string;
  value: string;
  note: string;
  accent?: boolean;
  hypothesis?: boolean;
}

function card(c: Card): string {
  const style = c.accent ? "card-accent" : "card-fill";
  const ink = c.accent ? "color:var(--ink);" : "";
  return `<article class="${style}" style="${ink}padding:2.2vh 1.3vw;display:flex;flex-direction:column;gap:.8vh;min-width:0">
    <div class="t-cat" style="${c.accent ? "color:var(--ink)" : "color:var(--text-secondary)"}">${esc(c.label)}</div>
    <div style="font-family:var(--sans);font-weight:300;font-size:min(4.2vw,7.4vh);line-height:1.02;letter-spacing:-.03em;font-feature-settings:'tnum'">${esc(c.value)}</div>
    <div style="margin-top:auto;text-align:right;${SANS};font-weight:400;font-size:max(min(16px,2.222vh),.9vw);line-height:1.45">${esc(c.note)}</div>
    ${c.hypothesis ? `<div style="text-align:right">${evidenceTag("hipotesis")}</div>` : ""}
  </article>`;
}

function shownYears(ctx: SlideContext) {
  return ctx.model.dpmptsp.nib.slice(-CARDS_PER_ROW);
}

function nibCards(ctx: SlideContext): Card[] {
  const years = shownYears(ctx);
  const cards: Card[] = [];
  years.forEach((y, i) => {
    const firstActive = y.monthly.findIndex((m) => m > 0);
    const previous = years[i - 1];
    const note = previous && previous.total > 0 ? `${formatNumber(y.total / previous.total, 2)} kali tahun ${previous.year}. Puncak ${monthName(y.peak.month)}.` : `Tercatat ${y.activeMonths} bulan, mulai ${monthName(firstActive)}. Puncak ${monthName(y.peak.month)}.`;
    cards.push({ label: `NIB terbit ${y.year}`, value: formatCount(y.total), note });
  });
  const spike = years.reduce((a, b) => (b.peak.share > a.peak.share ? b : a), years[0]!);
  cards.push({ label: `Puncak: ${monthName(spike.peak.month)} ${spike.year}`, value: formatCount(spike.peak.count), note: `${formatShare(spike.peak.share)} dari NIB tahun ${spike.year} terbit dalam satu bulan. Penyebabnya belum diketahui, dan setiap bacaan atas lonjakan ini masih berstatus hipotesis.`, accent: true, hypothesis: true });
  return cards;
}

function investmentCard(ctx: SlideContext): Card {
  const row = ctx.model.dpmptsp.investment.rows[0];
  if (!row) return { label: "Investasi", value: "belum ada data", note: "Tidak ada baris target dan capaian di model." };
  const flags = row.flags.map((f) => FLAG_TEXT[f]?.(row.unit) ?? f);
  const pct = row.recomputedPct === null ? row.reportedPct : `${formatNumber(row.recomputedPct, 2)}%`;
  return { label: `Investasi ${row.year}, berisiko salah baca`, value: pct, note: `Target ${formatNumber(row.target ?? 0, 2)} dan realisasi ${formatNumber(row.realized ?? 0, 2)} ${row.unit}. ${flags.length ? `Catatan: ${flags.join("; ")}.` : ""}` };
}

function freshnessCard(ctx: SlideContext): Card {
  const f = ctx.model.freshness.find((x) => x.organization === "DPMPTSP-UKM");
  if (!f) return { label: "Kemutakhiran dataset", value: "belum ada data", note: "Tidak ada ringkasan kemutakhiran di model." };
  return { label: "Dataset yang tertinggal", value: `${f.staleDatasets} dari ${f.datasets}`, note: `Terbaru bertahun ${f.newestYear ?? "belum diketahui"}. ${f.titleYearMismatch} judul memuat tahun yang berbeda dari tahun pada nama berkasnya.` };
}

function render(ctx: SlideContext): string {
  const years = shownYears(ctx);
  if (years.length === 0) {
    return standardSlide({ ctx, id: "dpmptsp", layout: "S16", animate: "field-notes", section: "Perizinan dan investasi", kicker: "DPMPTSP-UKM", title: "Data NIB belum bisa ditampilkan", body: noData("jumlah NIB per bulan tidak ada di model"), footer: [satuDataSource(ctx.model)] });
  }
  const cards = [...nibCards(ctx), investmentCard(ctx), freshnessCard(ctx)];
  const spike = years.reduce((a, b) => (b.peak.share > a.peak.share ? b : a), years[0]!);
  const body = `<div data-anim="cards" style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));grid-auto-rows:minmax(0,1fr);gap:1.4vh 1.2vw;flex:1;min-height:0">${cards.map(card).join("")}</div>`;
  return standardSlide({
    ctx, id: "dpmptsp", layout: "S16", animate: "field-notes", section: "Perizinan dan investasi", kicker: "DPMPTSP-UKM, NIB per tahun dan investasi",
    title: `Satu bulan (${monthName(spike.peak.month)} ${spike.year}) memuat ${formatShare(spike.peak.share)} dari ${formatCount(spike.total)} NIB tahun itu, dan data investasi berisiko salah baca`,
    body, footer: [evidenceTag("publik"), satuDataSource(ctx.model)],
  });
}

export const dpmptsp: SlideDefinition = { id: "dpmptsp", layout: "S16", render };
