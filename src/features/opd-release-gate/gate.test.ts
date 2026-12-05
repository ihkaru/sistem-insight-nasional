import { describe, expect, test } from "bun:test";
import { assessSurveyReliability, evaluateReleaseGate } from "./evaluate.ts";
import { renderReleaseGateMarkdown } from "./render.ts";

describe("opd-release-gate (PH-0036C)", () => {
  test("survey RSE thresholds follow official BPS Mempawah rules (<=25% A, 25-50% B, >50% C/NA) and CI bounds", () => {
    const a = assessSurveyReliability(14.5, 4.74, 3.4, 6.1);
    expect(a.grade).toBe("A");
    expect(a.ciLowerDisplay).toBe("3.4");
    expect(a.ciUpperDisplay).toBe("6.1");

    const b = assessSurveyReliability(32.0, 4.74, -0.5, 102.3);
    expect(b.grade).toBe("B");
    expect(b.ciLowerDisplay).toBe("~0");
    expect(b.ciUpperDisplay).toBe("100");

    const c = assessSurveyReliability(54.8, 1.2, 0.1, 2.5);
    expect(c.grade).toBe("C");
    expect(c.estimateDisplayRule).toContain("NA");
    expect(c.ciLowerDisplay).toBe("(-)");
  });

  test("blocks release immediately (Grade C / TUNDA_PERBAIKI) when PII/BNBA columns appear", () => {
    const csv = "tahun,nik,nama_kk,desa,bantuan\n2026,6102010101010001,Warga A,Sejegi,1\n";
    const rep = evaluateReleaseGate({
      opdName: "Dinsos P3APMPD",
      datasetTitle: "Daftar Bantuan Sosial",
      sourceFileName: "bansos.csv",
      refArea: "6104",
      dataYear: 2026,
      referenceYear: 2026,
      releaseStatus: "final",
      isSurveyData: false,
      csvText: csv,
    });
    expect(rep.decision).toBe("TUNDA_PERBAIKI");
    expect(rep.reliabilityGrade).toBe("C");
    expect(rep.checks.find((c) => c.id === "QG-01")?.passed).toBe(false);
  });

  test("catches actual PH-0013C BPKAD anomalies (relisasi typo, Rp currency strings, ghost rows, lag) as Grade B", () => {
    const csv = [
      "kode_provinsi;kode_bps_kabupaten;tahun;pendapatan_daerah;anggaran;relisasi;satuan",
      "61;6104;2022;PAD;Rp126.087.706.872;Rp154.472.790.336;rupiah",
      ";;;;;;",
      ";;;;;;",
    ].join("\n");
    const rep = evaluateReleaseGate({
      opdName: "BPKAD",
      datasetTitle: "Realisasi Pendapatan Daerah 2022",
      sourceFileName: "Jumlah-Pendapatan-2022.csv",
      refArea: "6104",
      dataYear: 2022,
      referenceYear: 2026,
      releaseStatus: "final",
      isSurveyData: false,
      csvText: csv,
    });
    expect(rep.decision).toBe("RILIS_DENGAN_CATATAN");
    expect(rep.reliabilityGrade).toBe("B");
    expect(rep.rowStats.validDataRows).toBe(1);
    expect(rep.rowStats.ghostEmptyRows).toBe(2);
    expect(rep.checks.find((c) => c.id === "QG-03")?.passed).toBe(false);
    expect(rep.checks.find((c) => c.id === "QG-04")?.passed).toBe(false);
    expect(rep.checks.find((c) => c.id === "QG-05")?.passed).toBe(false);
    expect(rep.checks.find((c) => c.id === "QG-07")?.passed).toBe(false);
  });

  test("catches actual Dinkes double-underscore header & Disperindagnaker divergent geo naming", () => {
    const csv =
      "kode_wilayah_kerja_statistik;nama__kecamatan;tahun;jumlah_bayi_usia_0_sampai_11_bulan_yang_meninggal_di_suatu_wilayah_pada_kurun_waktu_tertentu\n6104;Siantan;2025;12\n";
    const rep = evaluateReleaseGate({
      opdName: "Dinkes-PPKB",
      datasetTitle: "AKB 2025",
      sourceFileName: "akb-2025.csv",
      refArea: "6104",
      dataYear: 2025,
      referenceYear: 2026,
      releaseStatus: "final",
      isSurveyData: false,
      csvText: csv,
    });
    expect(rep.checks.find((c) => c.id === "QG-03")?.passed).toBe(false);
    expect(rep.checks.find((c) => c.id === "QG-06")?.passed).toBe(false);
  });

  test("grants Grade A (SIAP_RILIS) to a clean tidy dataset and renders complete Markdown card", () => {
    const csv =
      "kode_provinsi,kode_bps_kabupaten,nama_kabupaten_kota,tahun,jumlah,satuan\n61,6104,KABUPATEN MEMPAWAH,2026,1420,unit\n";
    const rep = evaluateReleaseGate({
      opdName: "RSUD dr. Rubini",
      datasetTitle: "Kunjungan Poliklinik 2026",
      sourceFileName: "poli-2026.csv",
      refArea: "Kabupaten Mempawah (6104)",
      dataYear: 2026,
      referenceYear: 2026,
      releaseStatus: "final",
      isSurveyData: false,
      csvText: csv,
    });
    expect(rep.decision).toBe("SIAP_RILIS");
    expect(rep.reliabilityGrade).toBe("A");
    expect(rep.difficultQuestions.length).toBeGreaterThanOrEqual(4);

    const md = renderReleaseGateMarkdown(rep);
    expect(md).toContain("SIAP RILIS");
    expect(md).toContain("Grade A");
    expect(md).toContain("Daftar Pertanyaan Sulit");
    expect(md).toContain("Kebijakan Revisi");
    expect(md).not.toContain("/home/");
  });
});
