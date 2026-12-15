import { describe, expect, it } from "bun:test";
import {
  findProvisionalIndices,
  splitLinePathByProvisional,
} from "./line-chart-geometry";

describe("line-chart-geometry provisional handling", () => {
  const xAt = (i: number) => i * 10;
  const yAt = (v: number) => 100 - v;

  it("splits trailing provisional segment out of solid path while leaving historical solid", () => {
    const res = splitLinePathByProvisional(
      [10, 20, 30, null, null],
      [2],
      xAt,
      yAt,
    );
    expect(res.solidPath).toBe("M0.0,90.0 L10.0,80.0");
    expect(res.provisionalPath).toBe("M10.0,80.0 L20.0,70.0");
  });

  it("keeps full path solid when provisionalIndices is empty", () => {
    const res = splitLinePathByProvisional([10, 20, 30], [], xAt, yAt);
    expect(res.solidPath).toBe("M0.0,90.0 L10.0,80.0 L20.0,70.0");
    expect(res.provisionalPath).toBe("");
  });

  it("detects starred provisional labels and trailing quarterly points on annual series", () => {
    expect(findProvisionalIndices(["2024", "2025", "2026*", "2027"])).toEqual([2]);
    expect(findProvisionalIndices(["2024", "2025", "2026 Q3"])).toEqual([2]);
    // Pure quarterly series must not flag intermediate Q1-Q4 points
    expect(findProvisionalIndices(["2025 Q3", "2025 Q4", "2026 Q3"])).toEqual([]);
  });
});
