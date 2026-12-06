import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { buildRoutineCyclePlan, renderRoutinePlanMarkdown, type CalendarEvent } from "./planner.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");

describe("routine-cycle-calendar (PH-0036B)", () => {
  test("computes deterministic T-minus countdowns & MVI command bindings from real kalender-tenggat.json", () => {
    const raw = JSON.parse(
      readFileSync(resolve(REPO_ROOT, "docs/references/00-index/kalender-tenggat.json"), "utf-8"),
    ) as { events: CalendarEvent[] };
    const plan = buildRoutineCyclePlan(raw.events, "2026-12-06", 90);
    expect(plan.totalUpcoming).toBeGreaterThanOrEqual(7);
    const sdi = plan.items.find((i) => i.eventId === "CAL-RENCANA-AKSI-SDI-MEMPAWAH");
    expect(sdi?.daysRemaining).toBe(25);
    expect(sdi?.dueDate).toBe("2026-12-31");
    expect(sdi?.suggestedSinCommands.some((c) => c.includes("scorecard:opd"))).toBe(true);
    const md = renderRoutinePlanMarkdown(plan);
    expect(md).toContain("T-25");
    expect(md).toContain("PH-0036B");
  });
});
