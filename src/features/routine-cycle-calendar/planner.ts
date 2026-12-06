/**
 * Vertical Slice: routine-cycle-calendar (PH-0036B)
 * Deterministic T-minus cycle planner riding mandatory scheduled regional forums (EA-09 / RISK-14).
 */

export interface CalendarRule {
  freq?: "yearly" | "monthly" | "weekly";
  month?: number;
  day?: number;
  week?: number;
}

export interface CalendarEvent {
  id: string;
  title: string;
  category: string;
  kind: "recurring" | "fixed" | "one-off";
  date?: string;
  rule?: CalendarRule;
  owners: string[];
  legal_basis?: string[];
  verification: string;
  roadmap?: string[];
  ride?: number;
  notes?: string;
}

export interface RoutineCycleBrief {
  eventId: string;
  title: string;
  dueDate: string;
  daysRemaining: number;
  rideScore: number;
  priorityBand: "T-0..14_segera" | "T-15..30_siapkan" | "T-31..90_rencana";
  owners: string[];
  verification: string;
  suggestedSinCommands: string[];
  mviSkeletonTitle: string;
  roadmapRefs: string[];
}

export interface RoutineCyclePlan {
  schemaVersion: "1.0.0";
  phaseId: "PH-0036B";
  referenceDate: string;
  windowDays: number;
  totalUpcoming: number;
  items: RoutineCycleBrief[];
}

function daysInMonth(year: number, month1: number): number {
  return new Date(Date.UTC(year, month1, 0)).getUTCDate();
}

export function resolveNextDueDate(ev: CalendarEvent, refDate: Date): Date | null {
  const refUtc = Date.UTC(refDate.getUTCFullYear(), refDate.getUTCMonth(), refDate.getUTCDate());
  if (ev.date) {
    const parsed = new Date(`${ev.date}T00:00:00Z`);
    if (Number.isNaN(parsed.getTime())) return null;
    return parsed.getTime() >= refUtc ? parsed : null;
  }
  const rule = ev.rule;
  if (!rule) return null;

  const refYear = refDate.getUTCFullYear();
  if (rule.freq === "yearly" && rule.month) {
    for (const yr of [refYear, refYear + 1]) {
      const maxD = daysInMonth(yr, rule.month);
      const day = rule.day
        ? Math.min(rule.day, maxD)
        : rule.week
          ? Math.min(rule.week * 7, maxD)
          : maxD;
      const cand = new Date(Date.UTC(yr, rule.month - 1, day));
      if (cand.getTime() >= refUtc) return cand;
    }
  } else if (rule.freq === "monthly") {
    for (let offset = 0; offset <= 2; offset++) {
      const m0 = refDate.getUTCMonth() + offset;
      const yr = refYear + Math.floor(m0 / 12);
      const month1 = (m0 % 12) + 1;
      const maxD = daysInMonth(yr, month1);
      const day = rule.day ? Math.min(rule.day, maxD) : maxD;
      const cand = new Date(Date.UTC(yr, month1 - 1, day));
      if (cand.getTime() >= refUtc) return cand;
    }
  }
  return null;
}

function suggestCommandsForEvent(ev: CalendarEvent): string[] {
  const text = `${ev.id} ${ev.title} ${ev.category}`.toLowerCase();
  if (text.includes("tpid") || text.includes("inatrade") || text.includes("harga") || text.includes("inflasi")) {
    return [
      "bun run brief:tpid",
      "sin query --area 6104 --facet frequency=monthly --limit 20 --json",
    ];
  }
  if (text.includes("renja") || text.includes("rkpd") || text.includes("musrenbang") || text.includes("lkpj") || text.includes("lppd") || text.includes("lakip")) {
    return [
      "bun run trajectory:report",
      "bun run fiscal:align",
      "sin query --area 6104 --period \"2026 Triwulan I\" --facet price_basis=ADHK --json",
    ];
  }
  if (text.includes("sdi") || text.includes("epss") || text.includes("tpss") || text.includes("kode-wilayah")) {
    return [
      "sin doctor --strict --json",
      "bun run scorecard:opd",
      "bun run epss:map",
    ];
  }
  return ["sin doctor --strict --json", "bun run insight:brief"];
}

export function buildRoutineCyclePlan(
  events: CalendarEvent[],
  referenceDateIso: string,
  windowDays = 90,
): RoutineCyclePlan {
  const ref = new Date(`${referenceDateIso}T00:00:00Z`);
  const refMs = ref.getTime();
  const items: RoutineCycleBrief[] = [];

  for (const ev of events) {
    const due = resolveNextDueDate(ev, ref);
    if (!due) continue;
    const diffDays = Math.round((due.getTime() - refMs) / 86_400_000);
    if (diffDays < 0 || diffDays > windowDays) continue;

    const priorityBand =
      diffDays <= 14
        ? "T-0..14_segera"
        : diffDays <= 30
          ? "T-15..30_siapkan"
          : "T-31..90_rencana";

    items.push({
      eventId: ev.id,
      title: ev.title,
      dueDate: due.toISOString().slice(0, 10),
      daysRemaining: diffDays,
      rideScore: ev.ride ?? 3,
      priorityBand,
      owners: ev.owners,
      verification: ev.verification,
      suggestedSinCommands: suggestCommandsForEvent(ev),
      mviSkeletonTitle: `Lembar Bahan Ringkas (MVI) — ${ev.title} (T-${diffDays})`,
      roadmapRefs: ev.roadmap ?? [],
    });
  }

  items.sort((a, b) => a.daysRemaining - b.daysRemaining || b.rideScore - a.rideScore || a.eventId.localeCompare(b.eventId));

  return {
    schemaVersion: "1.0.0",
    phaseId: "PH-0036B",
    referenceDate: referenceDateIso,
    windowDays,
    totalUpcoming: items.length,
    items,
  };
}

export function renderRoutinePlanMarkdown(plan: RoutineCyclePlan): string {
  const lines = [
    `# Rencana Siklus Kegiatan Rutin & Kerangka MVI (${plan.referenceDate}, jendela ${plan.windowDays} hari)`,
    "",
    `> Dibangkitkan deterministik oleh \`routine-cycle-calendar\` (\`PH-0036B\`, prinsip *Sekali Dayung* \`EA-09\`). Total kegiatan terjadwal: **${plan.totalUpcoming}**.`,
    "",
    "| T-minus | Tenggat | Ride | Kegiatan Wajib | Pemilik (Peran) | Verifikasi | Perintah Siap Jalan |",
    "|---:|---|---:|---|---|---|---|",
  ];
  for (const it of plan.items) {
    lines.push(
      `| T-${it.daysRemaining} | \`${it.dueDate}\` | ${it.rideScore} | ${it.title} | ${it.owners.join(", ")} | \`${it.verification}\` | \`${it.suggestedSinCommands[0]}\` |`,
    );
  }
  lines.push("");
  return lines.join("\n");
}
