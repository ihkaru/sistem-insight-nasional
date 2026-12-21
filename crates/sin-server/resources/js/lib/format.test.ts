import { describe, expect, test } from "bun:test";
import { formatCountLabel, safeDec, safeInt, safeJoin, safePct, safeText } from "./format";

describe("format (break-ui null-safe & edge-case formatting)", () => {
  test("safeInt handles valid, huge, zero, negative, and invalid values", () => {
    expect(safeInt(0)).toBe("0");
    expect(safeInt(1)).toBe("1");
    expect(safeInt(1_284_900)).toBe("1.284.900");
    expect(safeInt(-42.6)).toBe("-43");
    expect(safeInt(null)).toBe("-");
    expect(safeInt(undefined)).toBe("-");
    expect(safeInt(Number.NaN)).toBe("-");
    expect(safeInt(Number.POSITIVE_INFINITY)).toBe("-");
  });

  test("safeDec and safePct format Indonesian decimal commas cleanly", () => {
    expect(safeDec(2.9, 2)).toBe("2,90");
    expect(safeDec(8.2449, 2)).toBe("8,24");
    expect(safeDec(undefined, 2)).toBe("-");
    expect(safePct(57.39, 1)).toBe("57,4%");
    expect(safePct(Number.NaN, 1)).toBe("-");
  });

  test("safeText and safeJoin handle empty, whitespace, and missing optional fields", () => {
    expect(safeText("")).toBe("-");
    expect(safeText("   ")).toBe("-");
    expect(safeText(null, "Belum diisi")).toBe("Belum diisi");
    expect(safeText("  Desa Sejegi  ")).toBe("Desa Sejegi");
    expect(safeJoin(["BPKAD", "", null, "Diskominfo"])).toBe("BPKAD · Diskominfo");
    expect(safeJoin([])).toBe("-");
    expect(safeJoin(undefined)).toBe("-");
  });

  test("formatCountLabel formats counts safely via Intl.PluralRules", () => {
    expect(formatCountLabel(0, "desa")).toBe("0 desa");
    expect(formatCountLabel(1, "desa")).toBe("1 desa");
    expect(formatCountLabel(1284, "keluarga")).toBe("1.284 keluarga");
    expect(formatCountLabel(null, "indikator")).toBe("0 indikator");
  });
});
