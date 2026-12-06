import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import {
  buildSpatialMicroTargetingReport,
  validateEnclaveAggregatePayload,
  type WilkerstatKecamatan,
  type WilkerstatVillage,
} from "./targeting.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");

describe("spatial-micro-targeting & Enclave Privacy Gate (PH-0035C)", () => {
  test("ranks all 9 kecamatan and 67 desa from real Wilkerstat 2026_1 data", () => {
    const raw = JSON.parse(
      readFileSync(
        resolve(REPO_ROOT, "docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.json"),
        "utf-8",
      ),
    ) as { kecamatan: WilkerstatKecamatan[]; villages: WilkerstatVillage[] };
    const report = buildSpatialMicroTargetingReport(raw);
    expect(report.totals.kecamatan).toBe(9);
    expect(report.totals.desaKelurahan).toBe(67);
    expect(report.totals.usaha).toBe(40363);
    expect(report.topUmkmBusinessDesa).toHaveLength(12);
  });

  test("blocks PII/BNBA columns and suppresses small cells (<5) with secondary disclosure warning", () => {
    const blocked = validateEnclaveAggregatePayload([
      { geo_code: "6104080001", category: "usaha_mikro", count: 12, nik: "610208..." },
    ]);
    expect(blocked.approved).toBe(false);
    expect(blocked.piiColumnsDetected).toContain("nik");

    const ok = validateEnclaveAggregatePayload([
      { geo_code: "6104080001", parent_geo_code: "6104080", category: "desil_1", count: 3 },
      { geo_code: "6104080002", parent_geo_code: "6104080", category: "desil_1", count: 48 },
    ]);
    expect(ok.approved).toBe(true);
    expect(ok.primarySuppressedCount).toBe(1);
    expect(ok.sanitizedRows[0].suppressed).toBe(true);
    expect(ok.secondaryDisclosureWarnings).toHaveLength(1);
  });
});
