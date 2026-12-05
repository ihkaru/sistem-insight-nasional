import type {
  DifficultQuestion,
  ReleaseCheckFinding,
  ReleaseDecision,
  ReleaseGateInput,
  ReleaseGateReport,
  ReliabilityGrade,
  RevisionPolicy,
  SurveyReliabilityAssessment,
} from "./types.ts";

const PII_HEADER_RE =
  /\b(nik|no_kk|nomor_kk|nama_lengkap|nama_pasien|nama_kk|nama_penduduk|alamat_rumah|no_hp|telepon|email|creator|created_by_user|verifikasi_by_user)\b/i;

const KNOWN_TYPO_HEADERS = new Set(["relisasi", "realiasis", "jumah", "kecamtan"]);

const DIVERGENT_GEO_HEADERS = new Set([
  "kode_wilayah_kerja_statistik",
  "kode_wilayah_administrasi",
  "kode_wilayah_kerja_statistik_kecamatan",
  "kode_wilayah_administrasi_kecamatan",
]);

const CURRENCY_PREFIX_RE = /^(Rp\.?|IDR)\s*-?[\d.,]+$/i;
const ID_THOUSAND_DOT_DEC_COMMA = /^\d{1,3}(\.\d{3})+,\d+$/;
const EN_THOUSAND_COMMA_DEC_DOT = /^\d{1,3}(,\d{3})+\.\d+$/;
const PLAIN_COMMA_DECIMAL = /^-?\d+,\d+$/;
const PLAIN_DOT_DECIMAL = /^-?\d+\.\d+$/;
const LEGACY_GEO_VALUE_RE = /\b(siantan|sei\.?\s+(pinyuh|kunyit|bakau|purun|duri))\b/i;

/**
 * Evaluasi keandalan estimasi survei berdasarkan aturan resmi Tim Sosial BPS Mempawah
 * (`docs/references/05-standar-teknis-interoperabilitas/alur-pemeriksaan-estimasi-dan-rse.md`).
 */
export function assessSurveyReliability(
  rsePct: number | null | undefined,
  estimateValue: number | null | undefined,
  ciLower: number | null | undefined,
  ciUpper: number | null | undefined
): SurveyReliabilityAssessment {
  const est = estimateValue ?? null;
  const rse = rsePct ?? null;
  const rawLow = ciLower ?? null;
  const rawHigh = ciUpper ?? null;

  const formatCiLow = (v: number | null): string | null => {
    if (v === null) return null;
    if (v < 0 || v === 0) return "~0";
    return String(v);
  };
  const formatCiHigh = (v: number | null): string | null => {
    if (v === null) return null;
    if (v > 100) return "100";
    return String(v);
  };

  if (est === null && rse === null) {
    return {
      rsePct: null,
      estimateValue: null,
      ciLowerRaw: rawLow,
      ciUpperRaw: rawHigh,
      ciLowerDisplay: "(-)",
      ciUpperDisplay: "(-)",
      estimateDisplayRule: "EST = (-), RSE = (-), SE/CI = (-)",
      grade: "C",
      note: "Nilai estimasi dan RSE belum tersedia; tunda publikasi angka hingga hasil sampling terverifikasi.",
    };
  }

  if (rse === null) {
    return {
      rsePct: null,
      estimateValue: est,
      ciLowerRaw: rawLow,
      ciUpperRaw: rawHigh,
      ciLowerDisplay: formatCiLow(rawLow),
      ciUpperDisplay: formatCiHigh(rawHigh),
      estimateDisplayRule: "EST perlu verifikasi RSE sebelum rilis resmi",
      grade: "B",
      note: "Data survei belum menyertakan nilai RSE; minta verifikasi RSE ke ahli sampling BPS sebelum menetapkan Grade A.",
    };
  }

  if (rse <= 25) {
    const specialEst100 =
      est === 100 && rse === 0
        ? " (Catatan khusus EST=100: RSE ~0 atau (-) sesuai nol mutlak)"
        : "";
    return {
      rsePct: rse,
      estimateValue: est,
      ciLowerRaw: rawLow,
      ciUpperRaw: rawHigh,
      ciLowerDisplay: formatCiLow(rawLow),
      ciUpperDisplay: formatCiHigh(rawHigh),
      estimateDisplayRule: "EST tampil apa adanya, RSE tampil apa adanya, SE/CI tampil apa adanya",
      grade: "A",
      note: `RSE ${rse}% <= 25%: estimasi akurat dan layak dirilis langsung.${specialEst100}`,
    };
  }

  if (rse <= 50) {
    return {
      rsePct: rse,
      estimateValue: est,
      ciLowerRaw: rawLow,
      ciUpperRaw: rawHigh,
      ciLowerDisplay: formatCiLow(rawLow),
      ciUpperDisplay: formatCiHigh(rawHigh),
      estimateDisplayRule: "EST tampil apa adanya, RSE wajib superscript/catatan peringatan, SE/CI tampil",
      grade: "B",
      note: `RSE ${rse}% (25% < RSE <= 50%): cukup akurat tetapi wajib disertai tanda peringatan (superscript) agar pembaca berhati-hati dalam perbandingan antarwilayah/antartahun.`,
    };
  }

  return {
    rsePct: rse,
    estimateValue: est,
    ciLowerRaw: rawLow,
    ciUpperRaw: rawHigh,
    ciLowerDisplay: "(-)",
    ciUpperDisplay: "(-)",
    estimateDisplayRule: "EST = NA (tidak ditampilkan), RSE tampil dengan superscript, SE/CI = (-)",
    grade: "C",
    note: `RSE ${rse}% > 50%: tidak reliabel untuk dirilis sebagai angka estimasi (tampilkan 'NA' dan pertimbangkan penggabungan kategori/wilayah).`,
  };
}

function splitCsvLine(line: string, delimiter: string): string[] {
  const cells: string[] = [];
  let cur = "";
  let inQuotes = false;
  for (let i = 0; i < line.length; i++) {
    const ch = line[i];
    if (ch === '"') {
      if (inQuotes && line[i + 1] === '"') {
        cur += '"';
        i++;
      } else {
        inQuotes = !inQuotes;
      }
    } else if (ch === delimiter && !inQuotes) {
      cells.push(cur);
      cur = "";
    } else {
      cur += ch;
    }
  }
  cells.push(cur);
  return cells;
}

export function evaluateReleaseGate(input: ReleaseGateInput): ReleaseGateReport {
  const cleanText = input.csvText.replace(/^\uFEFF/, "");
  const rawLines = cleanText.split(/\r?\n/).filter((l) => l.length > 0);
  const firstLine = rawLines[0] ?? "";
  const semiCount = (firstLine.match(/;/g) ?? []).length;
  const commaCount = (firstLine.match(/,/g) ?? []).length;
  const tabCount = (firstLine.match(/\t/g) ?? []).length;
  const delimiter =
    semiCount > commaCount && semiCount >= tabCount
      ? ";"
      : tabCount > commaCount
        ? "\t"
        : ",";

  const rawHeaderCells = rawLines.length > 0 ? splitCsvLine(rawLines[0], delimiter) : [];
  const trimmedHeaders = rawHeaderCells.map((h) => h.trim());
  const nonEmptyHeaders = trimmedHeaders.filter((h) => h.length > 0);
  const phantomTrailingColumns = Math.max(0, rawHeaderCells.length - nonEmptyHeaders.length);

  let ghostEmptyRows = 0;
  let validDataRows = 0;
  let currencyPrefixedCells = 0;
  let idDecimalCount = 0;
  let enDecimalCount = 0;
  let legacyGeoHits = 0;

  for (const line of rawLines.slice(1)) {
    const cells = splitCsvLine(line, delimiter);
    const allEmpty = cells.every((c) => c.trim().length === 0);
    if (allEmpty) {
      ghostEmptyRows++;
      continue;
    }
    validDataRows++;
    for (const rawCell of cells) {
      const cell = rawCell.trim();
      if (!cell) continue;
      if (CURRENCY_PREFIX_RE.test(cell)) currencyPrefixedCells++;
      if (ID_THOUSAND_DOT_DEC_COMMA.test(cell) || PLAIN_COMMA_DECIMAL.test(cell)) idDecimalCount++;
      if (EN_THOUSAND_COMMA_DEC_DOT.test(cell) || PLAIN_DOT_DECIMAL.test(cell)) enDecimalCount++;
      if (LEGACY_GEO_VALUE_RE.test(cell)) legacyGeoHits++;
    }
  }

  const piiHeaders = nonEmptyHeaders.filter((h) => PII_HEADER_RE.test(h));
  const typoHeaders = nonEmptyHeaders.filter(
    (h) => h.includes("__") || KNOWN_TYPO_HEADERS.has(h.toLowerCase())
  );
  const overlongHeaders = nonEmptyHeaders.filter((h) => h.length > 45);
  const divergentGeoHeaders = nonEmptyHeaders.filter((h) =>
    DIVERGENT_GEO_HEADERS.has(h.toLowerCase())
  );
  const mixedLocale = idDecimalCount > 0 && enDecimalCount > 0;
  const lagYears =
    input.dataYear !== null ? Math.max(0, input.referenceYear - input.dataYear) : null;

  const checks: ReleaseCheckFinding[] = [
    {
      id: "QG-01",
      rule: "pii_bnba_zero_leak_gate",
      gsbpmPhase: "6.4 Apply Disclosure Control",
      epssCode: "40103",
      passed: piiHeaders.length === 0,
      severity: "blocker",
      message:
        piiHeaders.length === 0
          ? "Bebas kolom PII/BNBA dan identitas akun petugas (aman untuk Zona 2)."
          : `TERBLOKIR (EA-02 / UU PDP): ditemukan kolom sensitif/PII: ${piiHeaders.join(", ")}. Hapus atau agregasikan sebelum rilis.`,
      affectedCount: piiHeaders.length,
    },
    {
      id: "QG-02",
      rule: "non_empty_structured_table",
      gsbpmPhase: "5.3 Review and Validate",
      epssCode: "20201",
      passed: nonEmptyHeaders.length >= 2 && validDataRows > 0,
      severity: "blocker",
      message:
        nonEmptyHeaders.length >= 2 && validDataRows > 0
          ? `Tabel memiliki ${nonEmptyHeaders.length} kolom aktif dan ${validDataRows} baris data valid.`
          : "Tabel kosong atau header tidak terbaca; periksa struktur berkas sebelum rilis.",
      affectedCount: validDataRows === 0 ? 1 : 0,
    },
    {
      id: "QG-03",
      rule: "header_spelling_and_double_underscore",
      gsbpmPhase: "5.3 Review and Validate",
      epssCode: "20201",
      passed: typoHeaders.length === 0 && overlongHeaders.length === 0,
      severity: "warning",
      message:
        typoHeaders.length === 0 && overlongHeaders.length === 0
          ? "Penamaan kolom bersih (tanpa typo 'relisasi', garis bawah ganda '__', maupun header > 45 karakter)."
          : `Perlu perapian header: typo/double-underscore=${typoHeaders.join(", ") || "-"}; header terlalu panjang=${overlongHeaders.length}.`,
      affectedCount: typoHeaders.length + overlongHeaders.length,
    },
    {
      id: "QG-04",
      rule: "ghost_rows_and_phantom_columns",
      gsbpmPhase: "5.3 Review and Validate",
      epssCode: "40103",
      passed: ghostEmptyRows === 0 && phantomTrailingColumns === 0,
      severity: "warning",
      message:
        ghostEmptyRows === 0 && phantomTrailingColumns === 0
          ? "Nol baris kosong hantu dan nol kolom kosong di kanan tabel."
          : `Ditemukan ${ghostEmptyRows} baris kosong hantu dan ${phantomTrailingColumns} kolom kosong di tepi kanan.`,
      affectedCount: ghostEmptyRows + phantomTrailingColumns,
    },
    {
      id: "QG-05",
      rule: "numeric_format_and_delimiter_hygiene",
      gsbpmPhase: "5.1 Integrate Data",
      epssCode: "20201",
      passed: currencyPrefixedCells === 0 && !mixedLocale,
      severity: "warning",
      message:
        currencyPrefixedCells === 0 && !mixedLocale
          ? `Format angka bersih (pemisah CSV '${delimiter}').`
          : `Ditemukan ${currencyPrefixedCells} sel angka berawalan 'Rp'/mata uang${mixedLocale ? " dan campuran desimal koma/titik" : ""}; simpan angka murni tanpa 'Rp' dan letakkan satuan di kolom 'satuan'.`,
      affectedCount: currencyPrefixedCells + (mixedLocale ? 1 : 0),
    },
    {
      id: "QG-06",
      rule: "geo_code_and_nomenclature_standard",
      gsbpmPhase: "5.2 Classify and Code",
      epssCode: "20501",
      passed: divergentGeoHeaders.length === 0 && legacyGeoHits === 0,
      severity: "warning",
      message:
        divergentGeoHeaders.length === 0 && legacyGeoHits === 0
          ? "Penamaan kolom dan nilai wilayah selaras dengan konvensi Bank Oneda & Wilkerstat 2026_1."
          : `Perbedaan skema wilayah: kolom non-standar=${divergentGeoHeaders.join(", ") || "-"}; nama historis/singkatan wilayah (Siantan/SEI)=${legacyGeoHits} sel.`,
      affectedCount: divergentGeoHeaders.length + legacyGeoHits,
    },
    {
      id: "QG-07",
      rule: "timeliness_freshness_against_arc",
      gsbpmPhase: "7.2 Produce Dissemination Products",
      epssCode: "20302",
      passed: lagYears === null || lagYears <= 1,
      severity: "warning",
      message:
        lagYears === null
          ? "Tahun data belum dinyatakan secara eksplisit; pastikan kolom tahun terisi."
          : lagYears <= 1
            ? `Aktualitas baik: data tahun ${input.dataYear} (jeda ${lagYears} tahun dari ${input.referenceYear}).`
            : `Jeda keterbaruan ${lagYears} tahun (data terbaru ${input.dataYear} pada tahun acuan ${input.referenceYear}); jadwalkan pemutakhiran di Advance Release Calendar (EPSS 20302).`,
      affectedCount: lagYears !== null && lagYears > 1 ? lagYears : 0,
    },
  ];

  const surveyReliability = input.isSurveyData
    ? assessSurveyReliability(
        input.rsePct,
        input.estimateValue,
        input.ciLower,
        input.ciUpper
      )
    : null;

  if (surveyReliability) {
    checks.push({
      id: "QG-08",
      rule: "survey_rse_reliability_threshold",
      gsbpmPhase: "6.2 Validate Outputs",
      epssCode: "20201",
      passed: surveyReliability.grade !== "C",
      severity: surveyReliability.grade === "C" ? "blocker" : "warning",
      message: surveyReliability.note,
      affectedCount: surveyReliability.grade === "C" ? 1 : 0,
    });
  }

  const hasBlocker = checks.some((c) => !c.passed && c.severity === "blocker");
  const warningCount = checks.filter((c) => !c.passed && c.severity === "warning").length;

  let reliabilityGrade: ReliabilityGrade;
  let decision: ReleaseDecision;
  let gradeExplanation: string;

  if (hasBlocker) {
    reliabilityGrade = "C";
    decision = "TUNDA_PERBAIKI";
    gradeExplanation =
      "Grade C (Tunda Rilis): terdapat pelanggaran gerbang wajib (kebocoran PII/BNBA, tabel kosong, atau RSE > 50%). Wajib diperbaiki sebelum dipublikasikan.";
  } else if (
    warningCount > 0 ||
    surveyReliability?.grade === "B" ||
    input.releaseStatus === "provisional"
  ) {
    reliabilityGrade = "B";
    decision = "RILIS_DENGAN_CATATAN";
    gradeExplanation =
      `Grade B (Rilis dengan Catatan): aman secara privasi dan struktur inti, namun terdapat ${warningCount} catatan perbaikan mutu hulu${input.releaseStatus === "provisional" ? " serta status angka sementara (provisional)" : ""} yang wajib dicantumkan di catatan kaki.`;
  } else {
    reliabilityGrade = "A";
    decision = "SIAP_RILIS";
    gradeExplanation =
      "Grade A (Siap Rilis): lolos seluruh pemeriksaan privasi, skema, aktualitas, dan keandalan statistik; layak dipublikasikan ke Bank Oneda dan dijadikan dasar rujukan pimpinan.";
  }

  const epssEvidenceCodes = Array.from(new Set(checks.map((c) => c.epssCode))).sort();

  const difficultQuestions: DifficultQuestion[] = [
    {
      question: "Mengapa angka ini berbeda atau lebih mutakhir/terlambat dibanding laporan portal pusat atau OPD lain?",
      defensibleAnswer: `Data ini bersumber dari ${input.opdName} (${input.sourceFileName}) dengan status '${input.releaseStatus}' untuk tahun ${input.dataYear ?? "tidak tercatat"}. Perbedaan antar-portal lazim terjadi karena perbedaan cut-off waktu pelaporan (mis. SIKD DJPK vs LRA teraudit) atau definisi operasional; wajib bandingkan pada periode dan definisi yang sama.`,
      evidenceBasis: "EPSS 20501 (Keterbandingan) & 20502 (Konsistensi)",
    },
    {
      question: "Apakah data ini boleh dipakai langsung untuk menentukan daftar nama penerima bantuan atau sasaran individu?",
      defensibleAnswer:
        "TIDAK. Data yang lolos gerbang ini adalah data agregat Zona 2 (bebas NIK/nama individu). Penetapan sasaran individu wajib diverifikasi lapangan atau melalui enklave tertutup DTSEN sesuai Inpres 4/2025 dan UU No. 27/2022 tentang PDP.",
      evidenceBasis: "EA-02 (Pemisahan Enklave Privasi) & UU PDP",
    },
    {
      question: "Seberapa yakin kita bahwa perubahan angka dari tahun lalu bukan sekadar kesalahan pencatatan atau galat sampel?",
      defensibleAnswer: surveyReliability
        ? `Keandalan estimasi berlabel Grade ${surveyReliability.grade} (${surveyReliability.note}). Perubahan yang lebih kecil dari rentang galat sampel (CI) tidak boleh diklaim sebagai dampak langsung satu program.`
        : `Berkas telah melewati ${checks.length} cek otomatis GSBPM (${checks.filter((c) => c.passed).length}/${checks.length} lulus). Perubahan angka sektoral wajib dibaca bersama konteks pakar OPD sebelum menyimpulkan sebab-akibat.`,
      evidenceBasis: "RISK-07 (Larangan Klaim Kausal) & Alur RSE BPS Mempawah",
    },
    {
      question: "Bagaimana jika ditemukan kekeliruan setelah data dirilis ke Bank Oneda atau dipaparkan ke DPRD?",
      defensibleAnswer:
        "Gunakan mekanisme revisi bitemporal: angka lama tidak dihapus diam-diam, melainkan ditandai 'revised' dan digantikan versi baru (revision_no + 1) disertai alasan revisi tertulis dan tanggal pembaruan.",
      evidenceBasis: "EPSS 20302 & Kebijakan Revisi Bitemporal PostgreSQL 16",
    },
  ];

  const revisionPolicy: RevisionPolicy = {
    releaseStatus: input.releaseStatus,
    versioningRule:
      "Setiap pembaruan menaikkan revision_no di database sentral PostgreSQL 16 tanpa menghapus riwayat lama (bitemporal AS OF).",
    correctionWindow:
      input.releaseStatus === "provisional"
        ? "Angka sementara (provisional) dijadwalkan diperbarui menjadi 'final' maksimal 30 hari setelah tutup buku/validasi Inspektorat atau rilis resmi BPS."
        : "Revisi pasca-final hanya dilakukan bila terdapat temuan audit BPK/Inspektorat atau koreksi metodologi resmi dengan catatan alasan terbuka.",
    disclosureRule:
      "Setiap perubahan > 5% atau perubahan definisi wajib diberi tanda 'break-in-series' pada metadata dan diberitahukan ke Walidata Diskominfo.",
  };

  return {
    schemaVersion: "1.0.0",
    phaseId: "PH-0036C",
    opdName: input.opdName,
    datasetTitle: input.datasetTitle,
    sourceFileName: input.sourceFileName,
    refArea: input.refArea,
    dataYear: input.dataYear,
    referenceYear: input.referenceYear,
    decision,
    reliabilityGrade,
    gradeExplanation,
    rowStats: {
      totalRawRows: Math.max(0, rawLines.length - 1),
      validDataRows,
      ghostEmptyRows,
      headerColumns: nonEmptyHeaders,
      delimiter,
      phantomTrailingColumns,
    },
    surveyReliability,
    checks,
    epssEvidenceCodes,
    difficultQuestions,
    revisionPolicy,
  };
}
