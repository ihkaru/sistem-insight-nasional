import { describe, expect, test } from "bun:test";
import { buildDeckModel, type EpssFacts } from "./analyze/model.ts";
import { fiscalYears, ownRevenueShare, ratio, realisationColumn, surplusCheck, totalRevenue } from "./analyze/fiscal.ts";
import { latestYear, modifiedIsBatch, opdFreshness } from "./analyze/freshness.ts";
import { buildIndicatorView, lastChange, parseTarget, rankAmongPeers, toPoints } from "./analyze/indicators.ts";
import { investmentRows } from "./analyze/investment.ts";
import { nibYears } from "./analyze/licensing.ts";
import { formalWorkforce } from "./analyze/workforce.ts";
import { cellKey, fetchBpsSeries, mergeResponse, yearWindows } from "./bps.ts";
import { parseCsv } from "./ckan.ts";
import { median, parseFlexibleNumber, parseRupiah } from "./numbers.ts";
import { assertNoKey } from "./snapshot.ts";
import type { BpsSpec } from "./sources.ts";
import type { BpsSeries, CkanDataset, Snapshot } from "./types.ts";

const KEY = "SECRET-KEY-123";

const emptySeries = (id = "x", varId = 39): BpsSeries => ({ id, varId, title: "", unit: null, decimals: 2, subject: "", lastUpdate: null, rowLabels: {}, values: {} });
const spec = (over: Partial<BpsSpec> = {}): BpsSpec => ({ id: "miskin", varId: 39, turvar: "0", higherIsBetter: false, ...over });

describe("numbers", () => {
  test("parseRupiah reads Rp strings and negatives", () => {
    expect(parseRupiah("Rp126.087.706.872")).toBe(126087706872);
    expect(parseRupiah("-Rp112.098.012.996")).toBe(-112098012996);
    expect(parseRupiah("tidak ada")).toBeNull();
  });
  test("parseFlexibleNumber handles Indonesian, English, and thousands notation", () => {
    expect(parseFlexibleNumber("431,78").value).toBe(431.78);
    expect(parseFlexibleNumber("4,250.85").value).toBe(4250.85);
    expect(parseFlexibleNumber("10,16%").value).toBe(10.16);
    expect(parseFlexibleNumber("1.234").value).toBe(1234);
    expect(parseFlexibleNumber("1.234").ambiguous).toBe(true);
    expect(parseFlexibleNumber("0.254").value).toBe(0.254);
    expect(parseFlexibleNumber("abc").value).toBeNull();
  });
  test("median", () => {
    expect(median([3, 1, 2])).toBe(2);
    expect(median([4, 1, 2, 3])).toBe(2.5);
  });
});

describe("bps", () => {
  test("yearWindows never exceed three years and cover the range", () => {
    const w = yearWindows(2015, 2025);
    expect(w).toEqual(["115:117", "118:120", "121:123", "124:125"]);
  });
  test("cellKey concatenates without separators", () => {
    expect(cellKey(6104, 39, "0", 125, 95)).toBe("610439012595");
  });
  test("mergeResponse reads only present numeric cells and strips label markup", () => {
    const series = emptySeries();
    mergeResponse(series, spec(), {
      "data-availability": "available",
      var: [{ label: "Persentase Penduduk Miskin", unit: "Persen", decimal: 2 }],
      vervar: [{ val: 6104, label: "<b><u>Mempawah<u><b>" }],
      tahun: [{ val: 124, label: "2024" }, { val: 125, label: "2025" }],
      turtahun: [{ val: 95, label: "Tahun" }],
      datacontent: { "610439012495": 4.83 },
    });
    expect(series.values["6104"]).toEqual({ "2024": 4.83 });
    expect(series.rowLabels["6104"]).toBe("Mempawah");
    expect(series.unit).toBe("Persen");
  });
  test("mergeResponse ignores unavailable and list-shaped content", () => {
    const series = emptySeries();
    mergeResponse(series, spec(), { "data-availability": "not available" });
    mergeResponse(series, spec(), { "data-availability": "available", datacontent: [] });
    expect(series.values).toEqual({});
  });
  test("fetchBpsSeries retries on 429 and never leaks the key into errors", async () => {
    let calls = 0;
    const fetchFn = async () => {
      calls++;
      return calls === 1 ? new Response("", { status: 429 }) : new Response(JSON.stringify({ "data-availability": "not available" }), { status: 200 });
    };
    const s = await fetchBpsSeries(spec(), KEY, { fetchFn, sleep: async () => {} });
    expect(s.values).toEqual({});
    expect(calls).toBe(1 + yearWindows().length);
    const failing = async () => {
      throw new Error(`boom https://x/key/${KEY}/`);
    };
    const err = await fetchBpsSeries(spec(), KEY, { fetchFn: failing, sleep: async () => {} }).catch((e) => String(e));
    expect(err).not.toContain(KEY);
  });
});

describe("ckan csv", () => {
  test("parseCsv detects semicolons, drops empty rows, tolerates BOM", () => {
    const rows = parseCsv("\uFEFFtahun;nama\n2022;A\n;;\n2023;B\n");
    expect(rows).toEqual([{ tahun: "2022", nama: "A" }, { tahun: "2023", nama: "B" }]);
  });
  test("parseCsv falls back to commas", () => {
    expect(parseCsv("a,b\n1,2")).toEqual([{ a: "1", b: "2" }]);
  });
});

describe("indicators", () => {
  test("toPoints sorts by year", () => {
    expect(toPoints({ "2025": 1, "2023": 3 }).map((p) => p.year)).toEqual([2023, 2025]);
  });
  test("lastChange ranks the latest move against earlier moves", () => {
    const c = lastChange(toPoints({ "2020": 7.55, "2021": 7.71, "2022": 7.48, "2023": 7.33, "2024": 6.78, "2025": 4.74 }));
    expect(c?.delta).toBeCloseTo(-2.04);
    expect(c?.biggestRank).toBe(1);
    expect(c?.of).toBe(5);
  });
  test("lastChange is null when the last two points are not consecutive years", () => {
    expect(lastChange(toPoints({ "2023": 1, "2025": 2 }))).toBeNull();
  });
  test("parseTarget uses the lower bound of a range", () => {
    expect(parseTarget("6.65–6.87")?.low).toBe(6.65);
    expect(parseTarget("4.80")?.low).toBe(4.8);
    expect(parseTarget(undefined)).toBeNull();
  });
  test("rankAmongPeers excludes the province row and is direction aware", () => {
    const s = emptySeries();
    s.values = { "6100": { "2025": 1 }, "6101": { "2025": 5 }, "6104": { "2025": 4 }, "6105": { "2025": 3 } };
    expect(rankAmongPeers(s, 2025, false)).toEqual({ position: 2, of: 3 });
    expect(rankAmongPeers(s, 2025, true)).toEqual({ position: 2, of: 3 });
    expect(rankAmongPeers(s, 2024, true)).toBeNull();
  });
  test("status compares with the target year and respects direction", () => {
    const s = emptySeries();
    s.values = { "6104": { "2024": 5, "2025": 4.5 }, "6101": { "2025": 6 } };
    const indicator: any = { nama: "Tingkat Kemiskinan", satuan: "%", targets: { "2025": "4.80" } };
    expect(buildIndicatorView(spec(), s, indicator).status).toBe("tercapai");
    s.values["6104"]!["2025"] = 5;
    expect(buildIndicatorView(spec(), s, indicator).status).toBe("belum-tercapai");
    delete s.values["6104"]!["2025"];
    const old = buildIndicatorView(spec(), s, indicator);
    expect(old.status).toBe("belum-ada-data-tahun-target");
    expect(old.caveats.join(" ")).toContain("2024");
  });
});

describe("workforce", () => {
  test("formal share counts employers with permanent workers plus employees", () => {
    const s = emptySeries("status-pekerjaan", 362);
    s.values = { "3": { "2023": 100 }, "4": { "2023": 300 }, "8": { "2023": 1000 } };
    const w = formalWorkforce(s);
    expect(w?.formal).toBe(400);
    expect(w?.share).toBeCloseTo(0.4);
  });
  test("returns null without a total row", () => {
    expect(formalWorkforce(emptySeries())).toBeNull();
  });
});

const csvDataset = (rows: Record<string, string>[], slug = "pendapatan"): CkanDataset => ({
  slug,
  title: slug,
  organization: "BPKAD",
  modified: "2026-12-04",
  resources: [{ name: "Data-Tahun-2022.csv", format: "CSV", lastModified: null, rows }],
});

describe("fiscal", () => {
  const revenue = csvDataset([
    { tahun: "2022", pendapatan_daerah: "Pendapatan Asli Daerah (PAD)", anggaran: "Rp100", relisasi: "Rp150" },
    { tahun: "2022", pendapatan_daerah: "Pendapatan Transfer", anggaran: "Rp900", relisasi: "Rp850" },
  ]);
  const spending = csvDataset([
    { tahun: "2022", belanja_daerah: "Belanja Modal", anggaran: "Rp500", relisasi: "Rp400" },
    { tahun: "2022", belanja_daerah: "Belanja Operasi", anggaran: "Rp700", relisasi: "Rp590" },
    { tahun: "2022", belanja_daerah: "Surplus/Defisit", anggaran: "-Rp200", relisasi: "Rp10" },
  ]);
  const [y] = fiscalYears(revenue, spending);
  test("totals, own-revenue share, and realisation ratios", () => {
    expect(totalRevenue(y!)).toBe(1000);
    expect(ownRevenueShare(y!)).toBeCloseTo(0.15);
    expect(ratio(y!.spending["Belanja Modal"])).toBeCloseTo(0.8);
  });
  test("surplus line is separated from spending and cross-checked", () => {
    expect(y!.recordedSurplus).toBe(10);
    expect(surplusCheck(y!)).toEqual({ computed: 10, recorded: 10, consistent: true });
  });
  test("a mismatching surplus is reported as inconsistent", () => {
    const bad = csvDataset([{ tahun: "2022", belanja_daerah: "Surplus/Defisit", anggaran: "Rp0", relisasi: "Rp998" }, { tahun: "2022", belanja_daerah: "Belanja Modal", anggaran: "Rp1", relisasi: "Rp1" }]);
    expect(surplusCheck(fiscalYears(revenue, bad)[0]!)?.consistent).toBe(false);
  });
  test("realisation column spelling is detected", () => {
    expect(realisationColumn({ relisasi: "1" })).toBe("relisasi");
    expect(realisationColumn({ realisasi: "1" })).toBe("realisasi");
    expect(realisationColumn({})).toBeNull();
  });
});

describe("investment and licensing", () => {
  test("flags inconsistent decimal notation and implausible magnitude against the RPJMD unit", () => {
    const ds = csvDataset([{ tahun: "2019", target: "4,250.85", realisasi: "431,78", capaian: "10,16%", satuan: "triliun" }]);
    const [row] = investmentRows(ds, "triliun rupiah");
    expect(row!.flags).toContain("notasi-desimal-tidak-konsisten");
    expect(row!.flags).toContain("satuan-tidak-sebanding");
    expect(row!.target).toBe(4250.85);
    expect(row!.realized).toBe(431.78);
  });
  test("nibYears finds the peak month and verifies the total", () => {
    const months = { januari: "10", febuari: "10", maret: "10", april: "10", mei: "10", juni: "10", juli: "300", agustus: "10", september: "10", oktober: "10", november: "10", desember: "10" };
    const ds = csvDataset([{ jenis_perizinan: "Nomor Induk Berusaha (NIB)", tahun: "2023", ...months, total: "410" }, { jenis_perizinan: "Penanaman Modal Asing (PMA)", tahun: "2023", ...months, total: "1" }]);
    const [y] = nibYears(ds);
    expect(nibYears(ds)).toHaveLength(1);
    expect(y!.peak.month).toBe(6);
    expect(y!.peak.share).toBeCloseTo(300 / 410);
    expect(y!.totalMatchesMonths).toBe(true);
  });
});

describe("freshness", () => {
  const ds = (slug: string, names: string[], modified: string): CkanDataset => ({ slug, title: slug, organization: "OPD", modified, resources: names.map((name) => ({ name, format: "CSV", lastModified: null })) });
  const list = [ds("data-tahun-2020", ["a-2020.csv", "a-2022.csv"], "2026-12-04"), ds("lain-2019", ["b-2019.csv"], "2026-12-05"), ds("tanpa-tahun", ["c.csv"], "2026-12-05")];
  test("latestYear reads the highest year in resource names", () => {
    expect(latestYear(list[0]!)).toBe(2022);
    expect(latestYear(list[2]!)).toBeNull();
  });
  test("lag, stale datasets, and title-year mismatch", () => {
    const f = opdFreshness(list, "OPD", 2026);
    expect(f.newestYear).toBe(2022);
    expect(f.lagYears).toBe(4);
    expect(f.staleDatasets).toBe(2);
    expect(f.titleYearMismatch).toBe(1);
  });
  test("a narrow modified range is flagged as a batch upload", () => {
    expect(modifiedIsBatch(opdFreshness(list, "OPD", 2026))).toBe(true);
    const spread = [ds("a-2020", ["a-2020.csv"], "2024-01-01"), ds("b-2020", ["b-2020.csv"], "2026-12-05")];
    expect(modifiedIsBatch(opdFreshness(spread, "OPD", 2026))).toBe(false);
  });
});

describe("model and snapshot", () => {
  const epss: EpssFacts = { verification: "praktisi", source: "tes", assessments: [{ evidenceYear: 2024, ips: 2.9, rankKalbar: 8 }], archiveStageIps: 2.558, targetIps2028: 3.97 };
  const snapshot: Snapshot = { schema_version: "1.0.0", retrieved: "2026-12-05", reference_year: 2026, sources: { bps: "b", ckan: "c" }, bps: [], ckan: [] };
  test("buildDeckModel is deterministic and tolerates empty inputs", () => {
    const a = JSON.stringify(buildDeckModel(snapshot, [], epss));
    expect(a).toBe(JSON.stringify(buildDeckModel(snapshot, [], epss)));
    const m = buildDeckModel(snapshot, [], epss);
    expect(m.indicators).toEqual([]);
    expect(m.workforce).toBeNull();
    expect(m.microSlot.status).toBe("terkunci");
  });
  test("the model never carries a clock or machine paths", () => {
    const text = JSON.stringify(buildDeckModel(snapshot, [], epss));
    expect(text).not.toMatch(/\/root|\/tmp|file:\/\//);
  });
  test("assertNoKey refuses output that contains the key", () => {
    expect(() => assertNoKey(`{"u":"https://x/key/${KEY}/"}`, KEY)).toThrow("API key");
    expect(() => assertNoKey("{}", KEY)).not.toThrow();
    expect(() => assertNoKey("{}", "")).not.toThrow();
  });
});
