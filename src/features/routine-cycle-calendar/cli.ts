#!/usr/bin/env bun
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { buildRoutineCyclePlan, renderRoutinePlanMarkdown, type CalendarEvent } from "./planner.ts";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const CALENDAR_PATH = resolve(REPO_ROOT, "docs/references/00-index/kalender-tenggat.json");

function main(): void {
  const args = process.argv.slice(2);
  const todayIdx = args.indexOf("--today");
  const today = todayIdx >= 0 && args[todayIdx + 1] ? args[todayIdx + 1] : "2026-12-06";
  const daysIdx = args.indexOf("--days");
  const days = daysIdx >= 0 && args[daysIdx + 1] ? Number(args[daysIdx + 1]) : 90;

  const raw = JSON.parse(readFileSync(CALENDAR_PATH, "utf-8")) as { events: CalendarEvent[] };
  const plan = buildRoutineCyclePlan(raw.events, today, days);
  if (args.includes("--json")) {
    process.stdout.write(JSON.stringify(plan, null, 2) + "\n");
    return;
  }
  process.stdout.write(renderRoutinePlanMarkdown(plan));
}

if (import.meta.main) {
  main();
}
