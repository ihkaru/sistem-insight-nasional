/**
 * Vertical Slice: srn-release-watcher (PH-0107)
 * SRN (Sistem Rujukan Nasional) metadata readiness & release-lag watcher aligned with
 * RUU Statistik 2-month post-collection release mandate and EPSS 20301/20302.
 */

export interface OpdReleaseEntry {
  short_name: string;
  official_ckan_title: string;
  pembinaan_role?: string;
  lk01_kamus_sds_filled: boolean;
  ckan_datasets: number;
  year_range_profiled?: number[];
}

export interface SrnOpdWatchItem {
  shortName: string;
  officialTitle: string;
  pembinaanRole: string;
  latestDataYear: number | null;
  lagYears: number | null;
  metadataReady: boolean;
  srnStatus: "PATUH_SIAP_SRN" | "PERINGATAN_METADATA_ATAU_JEDA" | "KRITIS_TERTINGGAL_GT12BLN";
  actionRequired: string;
}

export interface SrnReleaseWatchReport {
  schemaVersion: "1.0.0";
  phaseId: "PH-0107";
  referenceYear: number;
  mandateNote: string;
  counts: {
    totalOpds: number;
    patuhSiapSrn: number;
    peringatan: number;
    kritisTertinggal: number;
  };
  items: SrnOpdWatchItem[];
}

export function evaluateSrnCompliance(
  opds: OpdReleaseEntry[],
  referenceYear = 2026,
): SrnReleaseWatchReport {
  const items: SrnOpdWatchItem[] = opds.map((o) => {
    const latestDataYear =
      o.year_range_profiled && o.year_range_profiled.length >= 2
        ? o.year_range_profiled[1]
        : null;
    const lagYears = latestDataYear !== null ? referenceYear - latestDataYear : null;
    const metadataReady = o.lk01_kamus_sds_filled;

    let srnStatus: SrnOpdWatchItem["srnStatus"];
    let actionRequired: string;

    if (lagYears === null || lagYears >= 3) {
      srnStatus = "KRITIS_TERTINGGAL_GT12BLN";
      actionRequired = `Tertinggal ${lagYears ?? ">3"} tahun (terakhir ${latestDataYear ?? "-"}); wajib unggah rilis 2024-2025 & tetapkan target rilis <=2 bulan pasca pengumpulan.`;
    } else if (!metadataReady || lagYears >= 2) {
      srnStatus = "PERINGATAN_METADATA_ATAU_JEDA";
      actionRequired = !metadataReady
        ? "Lengkapi sinopsis metadata LK-01 SDS / INDAH sebelum pendaftaran SRN."
        : `Jeda rilis ${lagYears} tahun; aktifkan Advance Release Calendar (ARC) 2027.`;
    } else {
      srnStatus = "PATUH_SIAP_SRN";
      actionRequired = "Siap registrasi SRN; jaga disiplin rilis maksimal 2 bulan pasca pengumpulan data.";
    }

    return {
      shortName: o.short_name,
      officialTitle: o.official_ckan_title,
      pembinaanRole: o.pembinaan_role ?? "OPD Binaan",
      latestDataYear,
      lagYears,
      metadataReady,
      srnStatus,
      actionRequired,
    };
  });

  const order = { KRITIS_TERTINGGAL_GT12BLN: 0, PERINGATAN_METADATA_ATAU_JEDA: 1, PATUH_SIAP_SRN: 2 };
  items.sort((a, b) => order[a.srnStatus] - order[b.srnStatus] || a.shortName.localeCompare(b.shortName));

  return {
    schemaVersion: "1.0.0",
    phaseId: "PH-0107",
    referenceYear,
    mandateNote:
      "Pemantauan proaktif kesiapan metadata/sinopsis SRN dan batas jeda rilis (amanat RUU Statistik 2 bulan pasca pengumpulan & EPSS 20301/20302).",
    counts: {
      totalOpds: items.length,
      patuhSiapSrn: items.filter((i) => i.srnStatus === "PATUH_SIAP_SRN").length,
      peringatan: items.filter((i) => i.srnStatus === "PERINGATAN_METADATA_ATAU_JEDA").length,
      kritisTertinggal: items.filter((i) => i.srnStatus === "KRITIS_TERTINGGAL_GT12BLN").length,
    },
    items,
  };
}

export function renderSrnWatchMarkdown(r: SrnReleaseWatchReport): string {
  const lines = [
    `# Pantauan Kepatuhan SRN & Jeda Rilis 23 OPD Kabupaten Mempawah (Tahun Acuan ${r.referenceYear}, \`PH-0107\`)`,
    "",
    `> ${r.mandateNote} Ringkasan: **${r.counts.patuhSiapSrn}** Patuh/Siap SRN, **${r.counts.peringatan}** Peringatan, **${r.counts.kritisTertinggal}** Kritis Tertinggal (>12 bulan).`,
    "",
    "| OPD | Peran | Rilis Terakhir | Jeda (Thn) | Metadata LK-01 | Status SRN | Tindak Lanjut |",
    "|---|---|---:|---:|:---:|---|---|",
  ];
  for (const it of r.items) {
    lines.push(
      `| ${it.shortName} | ${it.pembinaanRole} | ${it.latestDataYear ?? "-"} | ${it.lagYears ?? "-"} | ${it.metadataReady ? "Siap" : "Belum"} | \`${it.srnStatus}\` | ${it.actionRequired} |`,
    );
  }
  lines.push("");
  return lines.join("\n");
}
