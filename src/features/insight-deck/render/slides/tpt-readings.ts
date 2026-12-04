import { formatDirection, formatNumber } from "../format.ts";
import { bpsSource, esc, evidenceTag, noData, standardSlide } from "../html.ts";
import { findIndicator } from "../lookup.ts";
import type { SlideContext, SlideDefinition } from "../types.ts";

interface Reading {
  tag: string;
  title: string;
  claim: string;
  needs: string[];
}

function column(r: Reading, accent: boolean): string {
  return `<div class="col${accent ? " accent" : ""}" style="min-width:0">
    <div class="col-tag"><span class="num">${esc(r.tag)}</span>${evidenceTag("hipotesis")}</div>
    <div class="col-ttl" style="font-weight:300;font-size:min(2.8vw,5vh)">${esc(r.title)}</div>
    <p class="col-desc" style="opacity:1;color:var(--text-secondary);max-width:none">${esc(r.claim)}</p>
    <div class="t-cat" style="color:var(--accent-ink);margin-top:auto">Bukti yang diperlukan untuk memilih</div>
    <ul class="col-list" style="margin-top:0">${r.needs.map((n) => `<li>${esc(n)}</li>`).join("")}</ul>
  </div>`;
}

function render(ctx: SlideContext): string {
  const tpt = findIndicator(ctx.model, "tpt");
  const tpak = findIndicator(ctx.model, "tpak");
  const c = tpt?.change;
  if (!tpt || !c) {
    return standardSlide({ ctx, id: "tpt-readings", layout: "S08", animate: "duo-mirror", section: "Indikator RPJMD", kicker: "Dua bacaan", title: "Bacaan penurunan TPT belum bisa disusun", body: noData("perubahan TPT tidak ada di model"), footer: [bpsSource(ctx.model)] });
  }
  const years = `${c.from.year} dan ${c.to.year}`;
  const tpakText = tpak?.change ? `TPAK ${formatDirection(tpak.change.delta, tpak.decimals)} pada tahun yang sama.` : "Perubahan TPAK belum ada di model.";
  const formalYear = ctx.model.workforce?.year;
  const readings: Reading[] = [
    {
      tag: "A",
      title: "Lebih banyak orang bekerja",
      claim: "Jika benar, jumlah penduduk bekerja naik atau jumlah penganggur turun dalam angka absolut, bukan hanya dalam persen.",
      needs: [`Jumlah penduduk bekerja dan penganggur ${years}`, formalYear ? `Seri pekerja formal setelah ${formalYear}` : "Seri pekerja formal", "RSE TPT kabupaten (belum ada di data yang diambil)"],
    },
    {
      tag: "B",
      title: "Angkatan kerja menyusut atau sampel bergeser",
      claim: `${tpakText} Orang yang keluar dari angkatan kerja tidak dihitung menganggur, dan estimasi tingkat kabupaten memuat galat sampel.`,
      needs: [`Jumlah angkatan kerja absolut ${years}`, "RSE TPT dan TPAK kabupaten", `Catatan metode, penimbang, atau jumlah sampel survei pada ${c.to.year}`],
    },
  ];
  const body = `<div class="duo-compare" data-anim="duo" style="margin-top:1vh;gap:0 3vw">${column(readings[0]!, false)}<span class="vrule"></span>${column(readings[1]!, false)}</div>
    <p class="body-sm" style="margin-top:2vh;color:var(--text-secondary);opacity:1;max-width:110ch">Dua bacaan ini tidak menutup kemungkinan bacaan lain. Data publik yang sudah diambil belum bisa memilih di antara keduanya.</p>`;
  return standardSlide({
    ctx, id: "tpt-readings", layout: "S08", animate: "duo-mirror", section: "Indikator RPJMD", kicker: "Perubahan TPT tidak menunjuk satu sebab",
    title: `${c.delta < 0 ? "Penurunan" : "Kenaikan"} TPT ${formatNumber(Math.abs(c.delta), tpt.decimals)} poin punya setidaknya dua bacaan, dan data publik belum bisa memilih`,
    body, footer: [evidenceTag("hipotesis"), evidenceTag("publik"), bpsSource(ctx.model)],
  });
}

export const tptReadings: SlideDefinition = { id: "tpt-readings", layout: "S08", render };
