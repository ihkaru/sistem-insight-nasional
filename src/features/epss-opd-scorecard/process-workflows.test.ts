import { describe, expect, test } from "bun:test";
import { loadAndValidateBusinessProcesses } from "./process-workflows.ts";

describe("Business Process as Code (BP-01..BP-05)", () => {
  test("loads and cross-validates all 5 workflows against actor-registry and OSCAL catalog", () => {
    const result = loadAndValidateBusinessProcesses();
    expect(result.catalogId).toBe("mempawah-decision-workflows-v1");
    expect(result.workflowCount).toBe(5);
    expect(result.decisionPointCount).toBe(12);
    expect(result.validatedEntityIds).toBeGreaterThanOrEqual(20);
    expect(result.validatedEpssCodes).toBe(4);
    expect(result.workflows.map((w) => w.id)).toEqual(["BP-01", "BP-02", "BP-03", "BP-04", "BP-05"]);
  });
});
