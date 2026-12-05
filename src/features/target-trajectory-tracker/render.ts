import type { TrajectoryReport } from "./types.ts";

function fmtIdNum(val: number | null, decimals = 2): string {
  if (val === null) return "belum ada data";
  return val.toFixed(decimals).replace(".", ",");
}

function fmtSigned(val: number | null, decimals = 2): string {
  if (val === null) return "-";
  if (val === 0) return "0 (sudah memenuhi)";
  const sign = val > 0 ? "+" : "";
  return `${sign}${val.toFixed(decimals).replace(".", ",")}/thn`;
}

export function renderTrajectoryMarkdown(report: TrajectoryReport): string {
  const f = report.fiscalContext;
  const macroIds = new Set([
    "rpjmd.21",
    "rpjmd.25",
    "rpjmd.26",
    "rpjmd.22",
    "rpjmd.08",
    "rpjmd.23",
  ]);
  const macroList = report.indicators.filter((i) => macroIds.has(i.rpjmdId));

  const lines: string[] = [
    "<!-- DIHASILKAN OTOMATIS oleh slice target-trajectory-tracker (`bun run trajectory:report`). Jangan edit tangan. -->",
    "",
    "# Pelacak Lintasan 26 Target RPJMD 2025–2029 & Konteks Kapasitas Fiskal Mempawah",
    "",
    `> **Fase Roadmap:** \`${report.phaseId}\` | **Tahun Acuan:** \`${report.referenceYear}\` | **Terisi Data Publik:** \`${report.counts.withVerifiedLatestData}/${report.counts.totalIndicators}\` indikator (\`${report.counts.tercapai}\` tercapai, \`${report.counts.mendekati}\` mendekati, \`${report.counts.perluPercepatan}\` perlu percepatan, \`${report.counts.belumAdaData}\` belum ada data di snapshot)  `,
    "> **Tunggangan Kegiatan Rutin:** Form 3 RKPD 2027 (`Permendagri 14/2026` hal. 104, SE Awal <= 14 Feb 2027), Bab Makro LPPD & LKPJ (`PP 13/2019` Ps. 6 & 16, <= 31 Mar 2027).",
    "",
    "---",
    "",
    "## 1. Konteks Kapasitas Fiskal Deskriptif (`SIKD DJPK Kemenkeu`, Tanpa Klaim Sebab)",
    "",
    `- **Identitas SIKD:** Kode \`14/05\` (label historis \`${f.djpkHistoricalLabel}\`), sumber [\`konteks-fiskal-djpk-apbd-mempawah-2020-2026.md\`](../opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.md).`,
    `- **Ruang Belanja Modal:** \`${fmtIdNum(f.belanjaModal2024Pct)}%\` (realisasi 2024) -> \`${fmtIdNum(f.belanjaModal2025Pct)}%\` (realisasi 2025) -> \`${fmtIdNum(f.belanjaModal2026PaguPct)}%\` (pagu APBD 2026), sementara pagu **Belanja Pegawai 2026** mencapai \`${fmtIdNum(f.belanjaPegawai2026PaguPct)}%\`.`,
    `- **Kontraksi Transfer Pusat (TKDD 2025 -> 2026):** \`Rp ${fmtIdNum(f.tkdd2025PaguMiliar)} M\` -> \`Rp ${fmtIdNum(f.tkdd2026PaguMiliar)} M\` (\`${fmtIdNum(f.tkddChangePct, 1)}%\`); **Dana Desa** \`Rp ${fmtIdNum(f.danaDesa2025PaguMiliar)} M\` -> \`Rp ${fmtIdNum(f.danaDesa2026PaguMiliar)} M\` (\`${fmtIdNum(f.danaDesaChangePct, 1)}%\`).`,
    `- **Tren PAD:** Realisasi PAD naik dari \`Rp ${fmtIdNum(f.pad2020RealisasiMiliar)} M\` (2020) menjadi \`Rp ${fmtIdNum(f.pad2025RealisasiMiliar)} M\` (2025).`,
    "",
    "> [!NOTE]",
    `> ${f.antiCausalGuardrailNote}`,
    "",
    "---",
    "",
    "## 2. Draf Siap Isi — Form 3 RKPD 2027 & Bab Makro LPPD (`PP 13/2019` Ps. 6)",
    "",
    "| ID | Indikator Makro (Satuan) | Realisasi Terakhir (Thn) | Target RPJMD 2027 | Target RPJMD 2029 | Laju/Thn ke 2027 | Laju/Thn ke 2029 | Status & Catatan Kejujuran |",
    "|---|---|---:|---:|---:|---:|---:|---|",
  ];

  for (const ind of macroList) {
    const dec = ind.rpjmdId === "rpjmd.22" ? 3 : 2;
    const latestStr =
      ind.latestValue !== null ? `${fmtIdNum(ind.latestValue, dec)} (${ind.latestYear})` : "belum ada data";
    lines.push(
      `| \`${ind.rpjmdId}\` | **${ind.indicatorName}** (${ind.unit}) | ${latestStr} | \`${ind.target2027.raw}\` | \`${ind.target2029.raw}\` | ${fmtSigned(ind.requiredAnnualPaceTo2027, dec)} | ${fmtSigned(ind.requiredAnnualPaceTo2029, dec)} | \`${ind.status}\` — ${ind.caveat} |`
    );
  }

  lines.push(
    "",
    "---",
    "",
    "## 3. Matriks Lengkap 26 Target Indikator RPJMD 2025–2029",
    "",
    "| ID | Misi | Indikator (Satuan) | Realisasi Terakhir | Target 2027 | Target 2029 | Laju/Thn ke 2029 | Status | Sumber Utama |",
    "|---|---:|---|---:|---:|---:|---:|---|---|"
  );

  for (const ind of report.indicators) {
    const dec = ind.rpjmdId === "rpjmd.22" ? 3 : 2;
    const latestStr =
      ind.latestValue !== null ? `${fmtIdNum(ind.latestValue, dec)} (${ind.latestYear})` : "belum ada data";
    lines.push(
      `| \`${ind.rpjmdId}\` | ${ind.misi} | ${ind.indicatorName} (${ind.unit}) | ${latestStr} | \`${ind.target2027.raw}\` | \`${ind.target2029.raw}\` | ${fmtSigned(ind.requiredAnnualPaceTo2029, dec)} | \`${ind.status}\` | ${ind.primarySource} |`
    );
  }

  lines.push("");
  return lines.join("\n");
}
