import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import {
  buildEpssEvidenceMap,
  buildOpdScorecard,
  renderOpdScorecardMarkdown,
  type OpdProfileInput,
} from "./scorecard.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");

describe("epss-opd-scorecard (PH-0036 + PH-0051 + PH-0052)", () => {
  test("scores all 23 real Mempawah OPDs and flags stale BPKAD + live forensic anomalies", () => {
    const raw = JSON.parse(
      readFileSync(
        resolve(REPO_ROOT, "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json"),
        "utf-8",
      ),
    ) as { opds: OpdProfileInput[] };

    const report = buildOpdScorecard(raw.opds, {
      total_flagged_rows: 2,
      total_flagged_indicators: 1,
      by_flag: [{ flag: "year_as_value_leak", rows: 1, indicators: 1 }],
      rows: [
        {
          obs_id: "o1",
          indicator_id: "ckan.dinas-perhubungan-dan-lingku.sekolah-adiwiyata",
          indicator_name: "Sekolah Adiwiyata",
          ref_area_code: "6104110",
          time_period: "2023",
          obs_value: 2023,
          unit: "unit",
          flags: ["year_as_value_leak"],
          source_system: "ckan",
        },
      ],
    });
    expect(report.totalOpds).toBe(23);
    expect(report.lokusEmasOpds.length).toBeGreaterThanOrEqual(2);
    const dishub = report.rows.find((r) => r.shortName === "Dishub-LH");
    expect(dishub?.liveFlagTypes).toContain("year_as_value_leak");
    const md = renderOpdScorecardMarkdown(report);
    expect(md).toContain("BPKAD");
    expect(md).toContain("DPMPTSPKUKM");
  });

  test("maps all 38 Perban BPS 3/2022 EPSS indicators against real repo evidence", () => {
    const map = buildEpssEvidenceMap(REPO_ROOT);
    expect(map.totalIndicatorsMapped).toBe(38);
    expect(map.siapCount).toBeGreaterThanOrEqual(30);
  });

  test("evaluates NIST OSCAL 1.1.3 UU 28/2026 governance catalog and 23 OPD budget gates", async () => {
    const { evaluateGovernancePolicyGates } = await import("./governance-gate.ts");
    const gate = evaluateGovernancePolicyGates(REPO_ROOT);
    expect(gate.oscalVersion).toBe("1.1.3");
    expect(gate.officialLetter).toBe("B-365/03000/ES/2026");
    expect(gate.baselineIps2026).toBe(2.9);
    expect(gate.totalControls).toBe(38);
    expect(gate.penyelenggaraCount).toBe(16);
    expect(gate.kegiatanCount).toBe(22);
    expect(gate.gapCodes).toEqual(["20502", "30302", "40302", "50301"]);
    expect(gate.opdGates.length).toBe(23);
  });
});
