import type { ReleaseGateReport } from "./types.ts";

export function renderReleaseGateMarkdown(report: ReleaseGateReport): string {
  const decisionBadge =
    report.decision === "SIAP_RILIS"
      ? "SIAP RILIS"
      : report.decision === "RILIS_DENGAN_CATATAN"
        ? "RILIS DENGAN CATATAN"
        : "TUNDA — PERBAIKI DULU";

  const lines: string[] = [
    `# Kartu Kesiapan Rilis Data OPD — ${report.opdName}`,
    "",
    `> **Keputusan Gerbang:** **${decisionBadge}** | **Label Keandalan:** **Grade ${report.reliabilityGrade}** | **Status Rilis:** \`${report.revisionPolicy.releaseStatus}\`  `,
    `> **Dataset:** ${report.datasetTitle} (\`${report.sourceFileName}\`) | **Wilayah:** ${report.refArea} | **Tahun Data:** ${report.dataYear ?? "tidak tercatat"}  `,
    `> **Bukti Dukung EPSS Terkait:** ${report.epssEvidenceCodes.map((c) => `\`${c}\``).join(", ")}`,
    "",
    report.gradeExplanation,
    "",
    "---",
    "",
    "## 1. Ringkasan Kartu Data & Hasil Pemeriksaan Mutu (GSBPM)",
    "",
    `- **Baris data valid:** ${report.rowStats.validDataRows} (baris kosong hantu tersaring: ${report.rowStats.ghostEmptyRows})`,
    `- **Kolom aktif:** ${report.rowStats.headerColumns.length} kolom (kolom hantu kanan: ${report.rowStats.phantomTrailingColumns}; pemisah CSV: \`${report.rowStats.delimiter}\`)`,
  ];

  if (report.surveyReliability) {
    const s = report.surveyReliability;
    lines.push(
      `- **Keandalan Survei (RSE/CI):** Grade **${s.grade}** | RSE: \`${s.rsePct ?? "(-)"}\`% | CI: \`[${s.ciLowerDisplay ?? "-"}, ${s.ciUpperDisplay ?? "-"}]\` | Aturan tayang: ${s.estimateDisplayRule}`
    );
  }

  lines.push(
    "",
    "| Kode | Pemeriksaan | Fase GSBPM | EPSS | Status | Catatan Operasional |",
    "|---|---|---|---|---|---|"
  );

  for (const c of report.checks) {
    const st = c.passed ? "LULUS" : c.severity === "blocker" ? "**BLOKIR**" : "CATATAN";
    lines.push(`| \`${c.id}\` | \`${c.rule}\` | ${c.gsbpmPhase} | \`${c.epssCode}\` | ${st} | ${c.message} |`);
  }

  lines.push(
    "",
    "---",
    "",
    "## 2. Daftar Pertanyaan Sulit & Jawaban Jujur (Mitigasi Kecemasan Rilis)",
    ""
  );

  report.difficultQuestions.forEach((q, idx) => {
    lines.push(`${idx + 1}. **${q.question}**`);
    lines.push(`   - *Jawaban:* ${q.defensibleAnswer}`);
    lines.push(`   - *Dasar:* ${q.evidenceBasis}`);
  });

  lines.push(
    "",
    "---",
    "",
    "## 3. Kebijakan Revisi & Pemutakhiran",
    "",
    `- **Status Angka:** \`${report.revisionPolicy.releaseStatus}\``,
    `- **Pencatatan Versi:** ${report.revisionPolicy.versioningRule}`,
    `- **Jendela Koreksi:** ${report.revisionPolicy.correctionWindow}`,
    `- **Aturan Keterbukaan:** ${report.revisionPolicy.disclosureRule}`,
    ""
  );

  return lines.join("\n");
}
