import { formatDate, formatRupiah, formatShare } from "../format.ts";
import { SANS, esc, evidenceTag, noData, satuDataSource, sourceChip, standardSlide } from "../html.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

function specKpi(label: string, value: string, note: string, missing = false): string {
  return `<div style="border-top:1px solid var(--ink);padding:1.2vh 0 1.4vh;min-width:0;display:grid;grid-template-columns:minmax(0,.95fr) minmax(0,1.05fr);gap:1.6vw;align-items:center">
    <div>
      <div class="t-meta" style="color:var(--text-secondary)">${esc(label)}</div>
      <div style="font-family:var(--sans);font-weight:200;font-size:min(4vw,7vh);line-height:1.04;letter-spacing:-.03em;font-feature-settings:'tnum';${missing ? "color:var(--accent-ink)" : ""}">${esc(value)}</div>
    </div>
    <p class="body-sm" style="color:var(--text-secondary);opacity:1">${esc(note)}</p>
  </div>`;
}

function bars(latestYears: (number | null)[], referenceYear: number): string {
  const lags = latestYears.map((y) => (y === null ? null : referenceYear - y));
  const maxLag = Math.max(...lags.map((l) => l ?? 0), 1);
  const cols = latestYears
    .map((y, i) => {
      const lag = lags[i];
      const pct = lag === null ? 6 : Math.max(8, (lag / maxLag) * 100);
      return `<div class="col" style="justify-content:flex-end;gap:.8vh"><div class="col-bar${i === lags.indexOf(Math.max(...lags.map((l) => l ?? 0))) ? " accent" : ""}" style="flex:0 0 calc((100% - 4.6vh) * ${(pct / 100).toFixed(3)});${lag === null ? "" : "color:var(--ink)"}"><span class="v" style="font-weight:400">${lag === null ? "?" : lag}</span></div><div class="col-lbl" style="opacity:1;color:var(--text-secondary)">${y ?? "tanpa tahun"}</div></div>`;
    })
    .join("");
  return `<div class="v-bar-chart" style="--cols:${Math.max(latestYears.length, 1)};height:32vh;margin-top:1.4vh">${cols}</div>`;
}

function render(ctx: SlideContext): string {
  const m = ctx.model;
  const fresh = m.freshness.find((f) => f.organization === "BPKAD");
  if (!fresh) {
    return standardSlide({ ctx, id: "bpkad-quality", layout: "S21", animate: "tech-spec", section: "Keuangan daerah", kicker: "Mutu data BPKAD", title: "Mutu data BPKAD belum bisa dinilai", body: noData("kemutakhiran dataset BPKAD tidak ada di model"), footer: [satuDataSource(m)] });
  }
  const tested = m.bpkad.years.filter((y) => y.surplusCheck !== null);
  const consistent = tested.filter((y) => y.surplusCheck?.consistent).length;
  const cc = m.bpkad.crossCheck;
  const kpis = [
    specKpi("Ketertinggalan data", fresh.lagYears === null ? "belum ada data" : `${fresh.lagYears} tahun`, fresh.newestYear === null ? "Tahun terbaru pada nama berkas tidak terbaca." : `Berkas terbaru bertahun ${fresh.newestYear}, dibanding ${m.meta.referenceYear}. ${fresh.staleDatasets} dari ${fresh.datasets} dataset tergolong tertinggal (batas dua tahun).`, fresh.lagYears === null),
    specKpi("Uji konsistensi surplus dan defisit", `${consistent} dari ${m.bpkad.years.length} tahun`, `Pendapatan dikurangi belanja sama dengan baris surplus pada berkas. ${m.bpkad.years.length - tested.length} tahun belum bisa diuji karena berkasnya tidak memuat baris itu.`, consistent === 0),
    cc ? specKpi(`Selisih dengan BPS, ${cc.year}`, formatRupiah(cc.difference), `PAD menurut OPD ${formatRupiah(cc.opd)}, menurut BPS ${formatRupiah(cc.bps)}. Selisihnya ${formatShare(cc.difference / cc.opd, 2)} dari angka OPD.`) : specKpi("Selisih dengan BPS", "belum ada data", "Tidak ada tahun yang bisa dibandingkan di model.", true),
  ];
  const flags: string[] = [];
  if (m.bpkad.headerTypo) flags.push("Judul kolom realisasi pada berkas OPD tertulis relisasi.");
  if (fresh.titleYearMismatch > 0) flags.push(`${fresh.titleYearMismatch} dari ${fresh.datasets} dataset memuat tahun di judul yang berbeda dari tahun pada nama berkasnya.`);
  if (m.freshnessBatchWarning && fresh.modifiedRange) flags.push(`Tanggal ubah di portal (${formatDate(fresh.modifiedRange.from)} sampai ${formatDate(fresh.modifiedRange.to)}) tampak seragam, jadi bukan bukti data baru.`);
  const body = `<div style="display:grid;grid-template-columns:minmax(0,1.7fr) minmax(0,1fr);gap:3vw;align-items:start;min-height:0">
      <div data-anim="kpis" style="display:flex;flex-direction:column;gap:.6vh">${kpis.join("")}</div>
      <div data-anim="bars"><div class="t-cat" style="color:var(--text-secondary)">Ketertinggalan tiap dataset BPKAD, tahun dibanding ${m.meta.referenceYear}</div>${bars(fresh.latestYears, m.meta.referenceYear)}</div>
    </div>
    <ul data-anim="flags" style="list-style:none;display:flex;flex-direction:column;gap:.6vh;margin-top:2.4vh">${flags.map((f) => `<li class="body-sm" style="${SANS};opacity:1;color:var(--text-primary);padding-left:1.2em;position:relative"><span aria-hidden="true" style="position:absolute;left:0;top:.5em;width:.5em;height:.5em;background:var(--accent)"></span>${esc(f)}</li>`).join("")}</ul>`;
  const title = fresh.lagYears === null ? "Mutu data BPKAD punya beberapa catatan" : `Data BPKAD tertinggal ${fresh.lagYears} tahun dari ${m.meta.referenceYear}, dan hanya ${tested.length} dari ${m.bpkad.years.length} tahun yang bisa diuji konsistensinya`;
  return standardSlide({
    ctx, id: "bpkad-quality", layout: "S21", animate: "tech-spec", section: "Keuangan daerah", kicker: "BPKAD, mutu dan kemutakhiran data",
    title, body, footer: [evidenceTag("publik"), satuDataSource(m), sourceChip(`BPS WebAPI untuk pembanding, diambil ${formatDate(m.meta.retrieved)}`)],
  });
}

export const bpkadQuality: SlideDefinition = { id: "bpkad-quality", layout: "S21", render };
