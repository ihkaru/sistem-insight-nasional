import { describe, expect, test } from "bun:test";
import { loadAcuan } from "./acuan";
import { classify, evaluate } from "./evaluate";
import { persen, renderBrief, rupiah } from "./render";
import { fetchHargaHarian, toPriceRow } from "./sp2kp";
import type { Acuan, PriceRow } from "./types";

const ACUAN: Acuan = {
  id: "hap-x", jenis: "HAP", komoditas: "Cabai", variants: ["Cabai Rawit Merah"], unit: "Rp/kg",
  min: 40000, max: 57000, verification: "teks-diarsipkan", basis: "Perbadan 12/2024",
};

function row(tanggal: string, harga: number, nama = "Cabai Rawit Merah", variantId = 10): PriceRow {
  return { tanggal, variantId, variantNama: nama, harga, satuan: "kg", jumlahPedagang: 3 };
}

describe("evaluate", () => {
  test("flags a day-over-day change of exactly 5% but not 4.9%", () => {
    const flagged = evaluate([row("2026-12-02", 50000), row("2026-12-03", 52500)], [ACUAN], "2026-12-03");
    const calm = evaluate([row("2026-12-02", 50000), row("2026-12-03", 52450)], [ACUAN], "2026-12-03");
    expect(flagged[0]!.needsExplanation).toBe(true);
    expect(calm[0]!.needsExplanation).toBe(false);
  });

  test("catches a jump earlier in the week even when the latest day is flat", () => {
    const rows = [row("2026-11-28", 80000), row("2026-12-01", 65000), row("2026-12-02", 65000), row("2026-12-03", 65000), row("2026-12-04", 65000)];
    const r = evaluate(rows, [ACUAN], "2026-12-04")[0]!;
    expect(r.dayChangePct).toBe(0);
    expect(r.needsExplanation).toBe(true);
    expect(r.recentBigChange?.date).toBe("2026-12-01");
    expect(r.recentBigChange?.pct).toBeCloseTo(-18.75, 2);
  });

  test("ignores a jump older than the 7 day look-back", () => {
    const rows = [row("2026-11-20", 80000), row("2026-11-21", 65000), row("2026-12-04", 65000)];
    expect(evaluate(rows, [ACUAN], "2026-12-04")[0]!.needsExplanation).toBe(false);
  });

  test("classifies against a range and respects the boundaries", () => {
    expect(classify(57000, ACUAN).status).toBe("DALAM_RENTANG");
    expect(classify(57001, ACUAN)).toEqual({ status: "DI_ATAS", gap: 1 });
    expect(classify(39000, ACUAN)).toEqual({ status: "DI_BAWAH", gap: -1000 });
    expect(classify(1, null).status).toBe("TANPA_ACUAN");
  });

  test("weekly change uses the most recent date at least 7 days earlier", () => {
    const rows = [row("2026-11-20", 40000), row("2026-11-26", 45000), row("2026-11-27", 46000), row("2026-12-04", 50000)];
    const r = evaluate(rows, [ACUAN], "2026-12-04")[0]!;
    expect(r.weekDate).toBe("2026-11-27");
    expect(r.weekChangePct).toBeCloseTo((4000 / 46000) * 100, 6);
  });

  test("averages several rows on the same date and ignores rows after the report date", () => {
    const rows = [row("2026-12-03", 50000), row("2026-12-03", 54000), row("2026-12-09", 99999)];
    const r = evaluate(rows, [ACUAN], "2026-12-04")[0]!;
    expect(r.latest).toBe(52000);
    expect(r.nRowsLatest).toBe(2);
    expect(r.dayChangePct).toBeNull();
  });

  test("orders explanation-required and above-reference variants first", () => {
    const rows = [row("2026-12-03", 10000, "Tomat", 56), row("2026-12-04", 10000, "Tomat", 56), row("2026-12-03", 60000), row("2026-12-04", 60500)];
    expect(evaluate(rows, [ACUAN], "2026-12-04").map((r) => r.nama)).toEqual(["Cabai Rawit Merah", "Tomat"]);
  });
});

describe("projection", () => {
  const raw = {
    tanggal: "2026-12-04", variant_id: "10", harga: "65000.00", jumlah_pedagang: 3,
    variant: { nama: "Cabai Rawit Merah" }, satuan: { display: "kg" },
    creator: { user_name: "petugas", email: "x@y.z", nip: "123" },
    created_by_user: { first_name: "A" }, verifikasi_1_by_user: { first_name: "B" },
  };

  test("never carries staff identity fields", () => {
    const projected = toPriceRow(raw)!;
    expect(Object.keys(projected).sort()).toEqual(["harga", "jumlahPedagang", "satuan", "tanggal", "variantId", "variantNama"]);
    expect(JSON.stringify(projected)).not.toMatch(/petugas|email|nip|first_name/);
  });

  test("drops zero-price and malformed rows", () => {
    expect(toPriceRow({ ...raw, harga: "0.00" })).toBeNull();
    expect(toPriceRow({ ...raw, tanggal: "04/12/2026" })).toBeNull();
    expect(toPriceRow({ ...raw, variant: undefined })).toBeNull();
  });

  test("pages until a short page and surfaces HTTP errors", async () => {
    const pages: string[] = [];
    const fake = async (url: string) => {
      pages.push(url);
      return new Response(JSON.stringify({ data: Array.from({ length: pages.length === 1 ? 500 : 2 }, () => raw) }), { status: 200 });
    };
    expect((await fetchHargaHarian(517, "2026-11-20", "2026-12-04", fake)).length).toBe(502);
    expect(pages.length).toBe(2);
    await expect(fetchHargaHarian(517, "a", "b", async () => new Response("", { status: 503 }))).rejects.toThrow("503");
  });
});

describe("render", () => {
  const results = evaluate([row("2026-12-03", 50000), row("2026-12-04", 65000)], [ACUAN], "2026-12-04");
  const md = renderBrief(results, { asOf: "2026-12-04", windowDays: 14, pasarId: 517, pasarNama: "Pasar Sebukit Rama Mempawah" });

  test("formats Indonesian currency and percentages", () => {
    expect(rupiah(1234567)).toBe("Rp 1.234.567");
    expect(persen(5)).toBe("+5,0%");
    expect(persen(-3.25)).toBe("-3,3%");
    expect(persen(null)).toBe("-");
  });

  test("states its limits and never claims legal force for HAP", () => {
    expect(md).toContain("Belum divalidasi");
    expect(md).toContain("Satu pasar");
    expect(md).toContain("HAP bukan batas hukum");
    expect(md).toContain("di atas acuan");
    expect(md).toContain("Perlu Perhatian");
  });
});

describe("evidence-backed reference data", () => {
  test("loads the repository file and keeps every range ordered", async () => {
    const all = await loadAcuan();
    expect(all.length).toBeGreaterThanOrEqual(12);
    for (const a of all) expect(a.min).toBeLessThanOrEqual(a.max);
    const secondary = all.filter((a) => a.verification !== "teks-diarsipkan").map((a) => a.id);
    expect(secondary).toContain("het-minyakita");
  });
});
