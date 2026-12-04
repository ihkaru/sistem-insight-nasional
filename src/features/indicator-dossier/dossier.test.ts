import { describe, expect, test } from "bun:test";
import { findCandidates, loadEntries, tokenize } from "./match.ts";
import { buildPlan, mergeDossier, readStatus, validateFilled } from "./plan.ts";
import { PLACEHOLDER, fileName, slugify } from "./render.ts";
import { parseRpjmd, splitNameUnit } from "../../shared/rpjmd.ts";

const MD = `# Judul

## 1. Misi 1: Tata Kelola

- **Tujuan:** Tata kelola berkualitas

| Sasaran | Indikator | 2025 | 2026 | 2027 | 2028 | 2029 | 2030 | Wali / Pengampu Data Utama |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| *(Indikator Tujuan)* | Indeks Reformasi Birokrasi (Indeks) | 71.70 | 71.80 | 71.90 | 72.00 | 73.00 | 75.08 | \`sekretariat-daerah\` |
| Akuntabel | Nilai Sakip (Nilai) | 67.85 | 70.90 | 73.45 | 76.00 | 78.55 | 81.10 | \`inspektorat-daerah\` |

## 2. Misi 2: Kualitas Hidup

- **Tujuan:** SDM unggul

| Sasaran | Indikator | 2025 | 2026 | 2027 | 2028 | 2029 | 2030 | Wali / Pengampu Data Utama |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| Kesehatan | Prevalensi Stunting (pendek dan sangat pendek) (%) | 18.8 | 17.5 | 16.3 | 15.2 | 14.2 | 14.0 | **\`dinkes\`** |
| Ekonomi | Tingkat Pengangguran Terbuka (%) *(disorot kuning pada dokumen asli)* | 6.57 | 6.42 | 6.40 | 6.37 | 6.26 | 6.16 | **BPS** (\`Sakernas\`) + \`disperindagnaker\` |
| Ekonomi | Pertumbuhan Ekonomi (%) | 6.65–6.87 | 6.70–7.08 | 6.80–7.20 | 6.90–7.50 | 7.10–8.00 | 7.25–8.25 | **BPS** |
`;

const CATALOG = {
  var: [
    { var_id: 43, title: "Tingkat Pengangguran Terbuka (TPT)", unit: "Persen" },
    { var_id: 9, title: "Laju Pertumbuhan PDRB Menurut Lapangan Usaha", unit: null },
    { var_id: 1, title: "Jumlah Penduduk Menurut Kelompok Umur", unit: "Jiwa" },
  ],
  statictable: [{ table_id: 77, title: "Tingkat Pengangguran Terbuka Menurut Kabupaten" }],
};

describe("parseRpjmd", () => {
  const rows = parseRpjmd(MD);
  test("keeps order, numbering, and misi/tujuan context", () => {
    expect(rows.map((r) => r.nomor)).toEqual([1, 2, 3, 4, 5]);
    expect(rows[0].misi).toBe("Misi 1: Tata Kelola");
    expect(rows[2].tujuan).toBe("SDM unggul");
  });
  test("separates goal-level from target-level indicators", () => {
    expect(rows[0].level).toBe("tujuan");
    expect(rows[0].sasaran).toBe("");
    expect(rows[1].level).toBe("sasaran");
    expect(rows[1].sasaran).toBe("Akuntabel");
  });
  test("keeps range targets as strings and all six years", () => {
    expect(Object.keys(rows[4].targets)).toEqual(["2025", "2026", "2027", "2028", "2029", "2030"]);
    expect(rows[4].targets["2025"]).toBe("6.65–6.87");
  });
  test("flags BPS in the pengampu column only", () => {
    expect(rows.map((r) => r.bps)).toEqual([false, false, false, true, true]);
  });
});

describe("splitNameUnit", () => {
  test("takes the last parenthesis as unit and keeps clarifications in the name", () => {
    expect(splitNameUnit("Prevalensi Stunting (pendek dan sangat pendek) (%)")).toEqual({ nama: "Prevalensi Stunting (pendek dan sangat pendek)", satuan: "%" });
  });
  test("drops italic notes", () => {
    expect(splitNameUnit("Tingkat Pengangguran Terbuka (%) *(disorot kuning pada dokumen asli)*")).toEqual({ nama: "Tingkat Pengangguran Terbuka", satuan: "%" });
  });
  test("handles a name without unit", () => {
    expect(splitNameUnit("Nilai Sakip")).toEqual({ nama: "Nilai Sakip", satuan: "" });
  });
});

describe("findCandidates", () => {
  const entries = loadEntries(CATALOG);
  const rows = parseRpjmd(MD);
  test("matches by token coverage and lists variables and static tables", () => {
    const tpt = findCandidates(rows[3], entries);
    expect(tpt.map((c) => c.id)).toEqual(["43", "77"]);
    expect(tpt[0].kind).toBe("variabel");
  });
  test("returns nothing when the indicator is not in the catalog", () => {
    expect(findCandidates(rows[2], entries)).toEqual([]);
  });
  test("uses aliases to bridge naming differences", () => {
    expect(findCandidates(rows[4], entries)).toEqual([]);
    const withAlias = findCandidates(rows[4], entries, { "Pertumbuhan Ekonomi": ["Laju Pertumbuhan PDRB"] });
    expect(withAlias.map((c) => c.id)).toEqual(["9"]);
  });
  test("tokenize drops stopwords and single characters", () => {
    expect([...tokenize("Rata-Rata Lama Sekolah di a Kota")]).toEqual(["lama", "sekolah", "kota"]);
  });
});

describe("buildPlan", () => {
  const input = { rpjmdMarkdown: MD, catalog: CATALOG, aliases: {}, existing: {} as Record<string, string> };

  test("creates one dossier per indicator plus an index, deterministically", () => {
    const a = buildPlan(input);
    const b = buildPlan(input);
    expect(Object.keys(a.files)).toHaveLength(6);
    expect(a.files).toEqual(b.files);
    expect(a.files["README.md"]).toContain("Total **5** indikator");
    expect(a.files["README.md"]).toContain("pada **2** indikator");
  });

  test("contains no clock or machine paths", () => {
    const all = Object.values(buildPlan(input).files).join("\n");
    expect(all).not.toMatch(/\b20\d\d-\d\d-\d\d\b/);
    expect(all).not.toMatch(/\/root|\/tmp|file:\/\//);
  });

  test("marks first-wave dossiers in the index and the auto block", () => {
    const plan = buildPlan({ ...input, prioritas: ["Tingkat Pengangguran Terbuka"] });
    const tpt = plan.files[fileName(parseRpjmd(MD)[3])];
    expect(tpt).toContain("**Prioritas pengisian:** ya");
    expect(plan.files[fileName(parseRpjmd(MD)[0])]).toContain("**Prioritas pengisian:** belum");
    expect(plan.files["README.md"]).toContain("**1** masuk gelombang pertama");
  });

  test("rejects a priority name that is not in the RPJMD table", () => {
    expect(() => buildPlan({ ...input, prioritas: ["Indikator Fiktif"] })).toThrow("Indikator Fiktif");
  });

  test("regeneration preserves the expert zone and status", () => {
    const first = buildPlan(input);
    const name = fileName(parseRpjmd(MD)[3]);
    const edited = first.files[name].replace("status: kerangka", "status: terisi").replaceAll(PLACEHOLDER, "diisi oleh BPS");
    const second = buildPlan({ ...input, existing: { ...first.files, [name]: edited } });
    expect(second.files[name]).toBe(edited);
    expect(readStatus(second.files[name])).toBe("terisi");
  });

  test("regeneration refreshes a stale auto block", () => {
    const first = buildPlan(input);
    const name = fileName(parseRpjmd(MD)[0]);
    const stale = first.files[name].replace("71.70", "99.99");
    const merged = mergeDossier(stale, parseRpjmd(MD)[0], []);
    expect(merged).toContain("71.70");
    expect(merged).not.toContain("99.99");
  });

  test("reports dossiers whose indicator left the RPJMD as orphans", () => {
    const plan = buildPlan({ ...input, existing: { "99-hilang.md": "x", "notes.txt": "y" } });
    expect(plan.orphans).toEqual(["99-hilang.md"]);
  });
});

describe("validateFilled", () => {
  test("rejects terisi with placeholders and missing status", () => {
    const files = {
      "01-a.md": `---\nstatus: terisi\n---\n${PLACEHOLDER}`,
      "02-b.md": "tanpa front matter",
      "03-c.md": "---\nstatus: kerangka\n---\n" + PLACEHOLDER,
      "README.md": "bukan dosier",
    };
    const problems = validateFilled(files);
    expect(problems).toHaveLength(2);
    expect(problems.join("\n")).toContain("01-a.md");
    expect(problems.join("\n")).toContain("02-b.md");
  });
});

describe("slugify", () => {
  test("is filesystem-safe", () => {
    expect(slugify("Realisasi investasi PMA/PMDN")).toBe("realisasi-investasi-pma-pmdn");
  });
});
