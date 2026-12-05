import { formatNumber } from "../format.ts";
import { SANS, bigNumber, esc, evidenceTag, noData, sourceChip, standardSlide, type EvidenceKind } from "../html.ts";
import { epssCycleYear, epssLabel } from "../lookup.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

interface Column {
  label: string;
  tag: EvidenceKind;
  title: string;
  text: string;
  number: string;
  accent?: boolean;
}

function column(c: Column): string {
  return `<div style="display:flex;flex-direction:column;gap:1.2vh;border-top:3px solid ${c.accent ? "var(--accent)" : "var(--ink)"};padding-top:1.6vh;min-width:0">
    <div style="display:flex;gap:.8vw;align-items:center;flex-wrap:wrap"><span class="t-cat" style="color:var(--text-secondary)">${esc(c.label)}</span>${evidenceTag(c.tag)}</div>
    <div style="${SANS};font-weight:300;font-size:min(2.4vw,4.2vh);line-height:1.15;letter-spacing:-.015em">${esc(c.title)}</div>
    <p class="body" style="color:var(--text-secondary);opacity:1">${esc(c.text)}</p>
    <div style="margin-top:auto;${c.accent ? "color:var(--accent-ink)" : ""}">${bigNumber(c.number, "min(8.4vw,14.5vh)")}</div>
  </div>`;
}

function render(ctx: SlideContext): string {
  const { epss } = ctx.model;
  const sorted = [...epss.assessments].sort((a, b) => a.cycleYear - b.cycleYear);
  const first = sorted[0];
  const latest = sorted[sorted.length - 1];
  const cycle = epssLabel(ctx.calendar);
  if (!first || !latest) {
    return standardSlide({ ctx, id: "epss", layout: "S18", animate: "why-now", section: "EPSS", kicker: cycle, title: "Hasil EPSS belum bisa ditampilkan", body: noData("tidak ada hasil penilaian di model"), footer: [sourceChip(epss.source)] });
  }
  const scoreDelta = latest.ips - first.ips;
  const rankDelta = latest.rankKalbar - first.rankKalbar;
  const toTarget = epss.targetIps2028 - latest.ips;
  const toTargetArchive = epss.targetIps2028 - epss.archiveStageIps;
  const rankText = rankDelta > 0 ? `peringkat turun dari ${first.rankKalbar} ke ${latest.rankKalbar}` : rankDelta < 0 ? `peringkat naik dari ${first.rankKalbar} ke ${latest.rankKalbar}` : `peringkat tetap ${latest.rankKalbar}`;
  const scoreText = scoreDelta > 0 ? `Skor naik ${formatNumber(scoreDelta, 2)}` : scoreDelta < 0 ? `Skor turun ${formatNumber(Math.abs(scoreDelta), 2)}` : "Skor tetap";
  const columns: Column[] = [
    {
      label: `Hasil final EPSS ${latest.cycleYear}`, tag: "praktisi", title: `${scoreText}, ${rankText}`,
      text: `EPSS ${first.cycleYear}: IPS ${formatNumber(first.ips, 2)}, peringkat ${first.rankKalbar} se-Kalbar. EPSS ${latest.cycleYear}: IPS ${formatNumber(latest.ips, 2)}, peringkat ${latest.rankKalbar}. Sebab penurunan peringkat belum diketahui dan perlu skor kab/kota lain untuk dibaca.`,
      number: formatNumber(latest.ips, 2),
    },
    {
      label: "Skor arsip tahap pleno", tag: "dokumen-lokal", title: "Terpisah, belum direkonsiliasi",
      text: `Skor ${formatNumber(epss.archiveStageIps, 3)} berasal dari arsip tahap pleno provinsi EPSS ${latest.cycleYear} sebelum hasil final ${formatNumber(latest.ips, 2)} keluar. Perubahan per indikator belum direkonsiliasi, jadi keduanya tidak boleh dicampur langsung.`,
      number: formatNumber(epss.archiveStageIps, 3),
    },
    {
      label: `Target ${cycle}`, tag: "dokumen-lokal", title: `Selisih ${formatNumber(toTarget, 2)} dari hasil final`,
      text: `Target IPS ${formatNumber(epss.targetIps2028, 2)}. Selisihnya ${formatNumber(toTargetArchive, 2)} bila dihitung dari skor pleno. Bukti dukung yang dibuat tahun ${ctx.model.meta.referenceYear} dan ${ctx.model.meta.referenceYear + 1} adalah bahan hulu menuju ${cycle}.`,
      number: formatNumber(epss.targetIps2028, 2), accent: true,
    },
  ];
  const body = `<div data-anim="columns" style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:2vw;flex:1;min-height:0">${columns.map(column).join("")}</div>`;
  const cycleYear = epssCycleYear(ctx.calendar);
  return standardSlide({
    ctx, id: "epss", layout: "S18", animate: "why-now", section: "EPSS", kicker: `Hasil terbaru dan ${cycleYear === null ? "target siklus berikutnya" : `target ${cycleYear}`}`,
    title: `Target IPS ${formatNumber(epss.targetIps2028, 2)} berjarak ${formatNumber(toTarget, 2)} dari hasil terbaru menurut praktisi`,
    body, footer: [evidenceTag("praktisi"), sourceChip(epss.source), evidenceTag("dokumen-lokal")],
  });
}

export const epss: SlideDefinition = { id: "epss", layout: "S18", render };
