import { formatRupiah, formatShare } from "../format.ts";
import { esc, evidenceTag, noData, satuDataSource, standardSlide } from "../html.ts";
import { lastOf } from "../lookup.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

interface Tower {
  label: string;
  value: number | null;
  previous: number | null;
  attention?: boolean;
}

const MIN_HEIGHT_VH = 16;
const SPAN_VH = 22;

function tower(t: Tower, maxValue: number, prevYear: number | undefined): string {
  const value = t.value;
  const height = value === null ? MIN_HEIGHT_VH : MIN_HEIGHT_VH + (value / maxValue) * SPAN_VH;
  const accent = t.attention ? " b-accent" : "";
  const color = t.attention ? "color:var(--ink);" : "";
  const previous = t.previous !== null && prevYear !== undefined ? `Tahun ${prevYear}: ${formatShare(t.previous)}` : "Tahun sebelumnya: belum ada data";
  return `<div class="bar-tower"><div class="body-block${accent}" style="${color}min-height:${height.toFixed(1)}vh">
    <div class="lbl" style="opacity:1">${esc(t.label)}</div>
    <div class="nb">${value === null ? "belum ada data" : esc(formatShare(value))}</div>
    <div class="sub" style="opacity:1">${esc(previous)}</div>
  </div></div>`;
}

function render(ctx: SlideContext): string {
  const years = ctx.model.bpkad.years;
  const last = lastOf(years);
  const prev = years.length > 1 ? years[years.length - 2] : undefined;
  if (!last) {
    return standardSlide({ ctx, id: "bpkad-kpi", layout: "S06", animate: "measure-up", section: "Keuangan daerah", kicker: "BPKAD", title: "Data keuangan daerah belum bisa ditampilkan", body: noData("tidak ada tahun anggaran di model"), footer: [satuDataSource(ctx.model)] });
  }
  const towers: Tower[] = [
    { label: "Pangsa PAD", value: last.ownRevenueShare, previous: prev?.ownRevenueShare ?? null },
    { label: "Realisasi PAD", value: last.ownRevenueRealisation, previous: prev?.ownRevenueRealisation ?? null },
    { label: "Realisasi belanja modal", value: last.capexRealisation, previous: prev?.capexRealisation ?? null, attention: true },
    { label: "Realisasi belanja tak terduga", value: last.contingencyRealisation, previous: prev?.contingencyRealisation ?? null },
  ];
  const maxValue = Math.max(...towers.map((t) => t.value ?? 0), 0.0001);
  const capex = last.capexRealisation;
  const capexPrev = prev?.capexRealisation ?? null;
  const title =
    capex !== null && capexPrev !== null && prev
      ? `Belanja modal terealisasi ${formatShare(capex)} pada ${last.year}, ${capex < capexPrev ? "turun" : "naik"} dari ${formatShare(capexPrev)} pada ${prev.year}`
      : `Pendapatan dan belanja daerah tahun ${last.year}: sebagian rasio belum bisa dibandingkan`;
  const body = `<div class="bar-towers" data-anim="towers" style="margin-top:0">${towers.map((t) => tower(t, maxValue, prev?.year)).join("")}</div>
    <p class="body-sm" style="margin-top:2.6vh;color:var(--text-secondary);opacity:1;max-width:120ch">Total pendapatan ${esc(formatRupiah(last.revenue))} dan total belanja ${esc(formatRupiah(last.spending))} pada ${last.year}. Pangsa PAD adalah PAD dibagi total pendapatan. Realisasi di atas 100% berarti melampaui anggaran. Tahun anggaran yang tersedia di portal: ${years[0]!.year} sampai ${last.year}. Menara beraksen menandai rasio yang menjadi sorotan judul.</p>`;
  return standardSlide({
    ctx, id: "bpkad-kpi", layout: "S06", animate: "measure-up", section: "Keuangan daerah", kicker: `BPKAD, tahun anggaran ${last.year}`,
    title, body, footer: [evidenceTag("publik"), satuDataSource(ctx.model)],
  });
}

export const bpkadKpi: SlideDefinition = { id: "bpkad-kpi", layout: "S06", render };
