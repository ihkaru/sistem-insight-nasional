import type { IndicatorView } from "../../analyze/indicators.ts";
import { formatCount } from "../format.ts";
import { bpsSource, esc, evidenceTag, noData, standardSlide } from "../html.ts";
import { ranked } from "../lookup.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

type RankedIndicator = IndicatorView & { rank: NonNullable<IndicatorView["rank"]> };

function row(i: RankedIndicator, worstPosition: number): string {
  const { position, of, previousPosition, year } = i.rank;
  const width = Math.max(4, ((of - position + 1) / of) * 100);
  const isWorst = position === worstPosition;
  const history = previousPosition === null ? `${year}` : `${year}, sebelumnya peringkat ${previousPosition}`;
  return `<div><div class="row-lbl">${esc(i.name)}</div><div class="t-helper" style="color:var(--text-secondary)">${esc(history)}</div></div>
    <div class="row-track" style="height:4.4vh"><div class="row-fill${isWorst ? " accent" : ""}" style="width:${width.toFixed(1)}%"></div></div>
    <div class="row-val">${position}<span class="unit">dari ${of}</span></div>`;
}

function lowerIsBetterNames(items: IndicatorView[]): string {
  const names = items.filter((i) => i.higherIsBetter === false).map((i) => i.name);
  return names.length ? names.join(", ") : "";
}

function render(ctx: SlideContext): string {
  const items = ranked(ctx.model) as RankedIndicator[];
  if (items.length === 0) {
    return standardSlide({ ctx, id: "ranking", layout: "S07", animate: "bar-grow", section: "Indikator RPJMD", kicker: "Peringkat kab/kota", title: "Peringkat Mempawah belum bisa disusun", body: noData("tidak ada seri kab/kota di model"), footer: [bpsSource(ctx.model)] });
  }
  const positions = items.map((i) => i.rank.position);
  const best = Math.min(...positions);
  const worst = Math.max(...positions);
  const of = items[0]!.rank.of;
  const lower = lowerIsBetterNames(items);
  const title = `Peringkat Mempawah berkisar dari ${best} sampai ${worst} dari ${of} kab/kota, tergantung indikator`;
  const body = `<div class="h-bar-chart" data-anim="bars" style="grid-template-columns:minmax(14em,22vw) minmax(0,1fr) 8em;margin-top:2vh;row-gap:3.8vh">${items.map((i) => row(i, worst)).join("")}</div>
    <p class="body-sm" style="margin-top:auto;padding-top:1.6vh;max-width:100ch;color:var(--text-secondary);opacity:1">Peringkat 1 berarti terbaik menurut arah indikator${lower ? ` (nilai lebih rendah lebih baik untuk ${esc(lower)})` : ""}. Panjang batang menunjukkan kedudukan di antara ${formatCount(of)} kab/kota, bukan nilai indikator. Tahun data berbeda antar indikator. Batang beraksen menandai peringkat paling jauh dari yang terbaik.</p>`;
  return standardSlide({
    ctx, id: "ranking", layout: "S07", animate: "bar-grow", section: "Indikator RPJMD", kicker: "Peringkat di antara kab/kota Kalimantan Barat",
    title, body, footer: [evidenceTag("publik"), bpsSource(ctx.model)],
  });
}

export const ranking: SlideDefinition = { id: "ranking", layout: "S07", render };
