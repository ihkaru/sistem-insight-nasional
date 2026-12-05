import { describe, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import type { DeckModel } from "../analyze/model.ts";
import { assembleDeck } from "./assemble.ts";
import { PATHS, buildDeck, checkDeck, compareFile, type DeckFs } from "./build.ts";
import { buildMilestones } from "./calendar.ts";
import { formatCount, formatDate, formatDirection, formatNumber, formatRupiah, formatShare } from "./format.ts";
import { buildSpeakerNotes } from "./notes.ts";
import { REACTION_CHOICES, REACTION_QUESTIONS } from "./reaction.ts";
import { SLIDES } from "./slides/index.ts";
import type { CalendarFile, DeckInputs, SlideContext } from "./types.ts";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");
const readRepo = (rel: string) => readFileSync(join(ROOT, rel), "utf-8");
const REGISTERED = new Set(Array.from({ length: 22 }, (_, i) => `S${String(i + 1).padStart(2, "0")}`));

const model = JSON.parse(readRepo(PATHS.model)) as DeckModel;
const calendar = JSON.parse(readRepo(PATHS.calendar)) as CalendarFile;
const template = readRepo(PATHS.template);
const inputs: DeckInputs = { model, calendar, template };

const clone = <T>(value: T): T => structuredClone(value);
const ctxFor = (m: DeckModel, c: CalendarFile | null, index: number): SlideContext => ({ model: m, calendar: c, position: index + 1, total: SLIDES.length });
const renderAll = (m: DeckModel, c: CalendarFile | null) => SLIDES.map((s, i) => s.render(ctxFor(m, c, i)));
const slideById = (id: string, m = model, c: CalendarFile | null = calendar) => {
  const index = SLIDES.findIndex((s) => s.id === id);
  return SLIDES[index]!.render(ctxFor(m, c, index));
};
const deckRegion = (html: string) => html.slice(html.indexOf('<div id="deck">'), html.indexOf('<div id="nav">'));

function memoryFs(files: Record<string, string>): DeckFs & { files: Record<string, string> } {
  return { files, read: (rel) => files[rel] ?? null, write: (rel, text) => void (files[rel] = text) };
}
const sourceFiles = () => ({
  [PATHS.model]: readRepo(PATHS.model),
  [PATHS.calendar]: readRepo(PATHS.calendar),
  [PATHS.template]: template,
  [PATHS.motion]: readRepo(PATHS.motion),
});

describe("format", () => {
  test("numbers use Indonesian notation", () => {
    expect(formatNumber(4.49, 2)).toBe("4,49");
    expect(formatNumber(1234567.891, 1)).toBe("1.234.567,9");
    expect(formatNumber(0.254, 3)).toBe("0,254");
    expect(formatCount(149295)).toBe("149.295");
  });
  test("negative values keep the sign and rounded zero drops it", () => {
    expect(formatNumber(-0.31, 2)).toBe("-0,31");
    expect(formatNumber(-0.001, 2)).toBe("0,00");
  });
  test("rupiah scales to triliun, miliar, and juta", () => {
    expect(formatRupiah(1049311559446)).toBe("Rp1,05 triliun");
    expect(formatRupiah(98615210566)).toBe("Rp98,62 miliar");
    expect(formatRupiah(77612848.5)).toBe("Rp77,6 juta");
    expect(formatRupiah(950)).toBe("Rp950");
  });
  test("shares, dates, and directions", () => {
    expect(formatShare(0.4443, 1)).toBe("44,4%");
    expect(formatDate("2026-12-05")).toBe("5 Desember 2026");
    expect(formatDate("bukan tanggal")).toBe("bukan tanggal");
    expect(formatDirection(-2.04, 2)).toBe("turun 2,04 poin");
    expect(formatDirection(0.5, 1)).toBe("naik 0,5 poin");
  });
  test("output does not depend on the machine locale", () => {
    expect(formatNumber(1234.5, 2)).toBe("1.234,50");
  });
});

describe("slides", () => {
  const html = renderAll(model, calendar);

  test("there are fourteen slides and each carries a registered layout", () => {
    expect(SLIDES.length).toBe(14);
    for (const slide of SLIDES) expect(REGISTERED.has(slide.layout)).toBe(true);
    html.forEach((s, i) => expect(s).toContain(`data-layout="${SLIDES[i]!.layout}"`));
  });

  test("slide ids are unique and appear in the markup", () => {
    const ids = SLIDES.map((s) => s.id);
    expect(new Set(ids).size).toBe(ids.length);
    html.forEach((s, i) => expect(s).toContain(`data-slide-id="${ids[i]}"`));
  });

  test("no three adjacent slides share a layout", () => {
    for (let i = 2; i < SLIDES.length; i++) {
      const same = SLIDES[i]!.layout === SLIDES[i - 1]!.layout && SLIDES[i - 1]!.layout === SLIDES[i - 2]!.layout;
      expect(same).toBe(false);
    }
  });

  test("inline font sizes in px never go below 14", () => {
    for (const s of html) for (const m of s.matchAll(/font-size:\s*(\d+(?:\.\d+)?)px/g)) expect(Number(m[1])).toBeGreaterThanOrEqual(14);
  });

  test("slides have no em dash, no emoji, and no SVG text", () => {
    for (const s of html) {
      expect(s).not.toContain("\u2014");
      expect(/\p{Extended_Pictographic}/u.test(s)).toBe(false);
      expect(/<svg\b[\s\S]*<text\b/.test(s)).toBe(false);
    }
  });

  test("the TPT slide states the rank among changes and the heuristic warning", () => {
    const tpt = model.indicators.find((i) => i.id === "tpt")!;
    const s = slideById("tpt-timeline");
    expect(s.toLowerCase()).toContain(`terbesar ke-${tpt.change!.biggestRank} dari ${tpt.change!.of} perubahan`);
    expect(s).toContain("bukan uji signifikansi");
  });

  test("the EPSS slide separates practitioner results, archive score, and target", () => {
    const s = slideById("epss");
    expect(s).toContain(`EPSS ${model.epss.assessments[0]!.cycleYear}`);
    expect(s).toContain(`EPSS ${model.epss.assessments[1]!.cycleYear}`);
    expect(s).toContain(formatNumber(model.epss.assessments[0]!.ips, 2));
    expect(s).toContain(formatNumber(model.epss.assessments[1]!.ips, 2));
    expect(s).toContain(formatNumber(model.epss.archiveStageIps, 3));
    expect(s).toContain(formatNumber(model.epss.targetIps2028, 2));
    expect(s).toContain("belum direkonsiliasi");
    expect(s).toContain(">Praktisi<");
  });

  test("target status is written in words", () => {
    const s = slideById("status-board");
    expect(s).toContain("Memenuhi target");
    expect(s).toContain("Belum ada data");
  });

  test("the micro layer shows no numbers from microdata and stays locked", () => {
    const s = slideById("layers");
    expect(s).toContain("terkunci");
    for (const q of model.microSlot.questions) expect(s).toContain(q.slice(0, 20));
  });

  test("the cover starts presentation in fullscreen", () => {
    const s = slideById("cover");
    expect(s).toContain("Mulai presentasi (layar penuh)");
    expect(s).toContain('data-deck-action="start-fullscreen"');
  });

  test("the reaction card has four choices for two questions, a text field, and a copy button", () => {
    const s = slideById("closing");
    expect(REACTION_CHOICES.length).toBe(4);
    expect(s.match(/data-reaction-choice/g)?.length).toBe(REACTION_CHOICES.length * REACTION_QUESTIONS.filter((q) => q.kind === "choice").length);
    expect(s).toContain("data-reaction-text");
    expect(s).toContain("Salin log reaksi");
    expect(s).not.toMatch(/fetch\(|XMLHttpRequest|action="http/);
  });

  test("every button has visible text", () => {
    for (const s of html) for (const m of s.matchAll(/<button\b[^>]*>([\s\S]*?)<\/button>/g)) expect(m[1]!.replace(/<[^>]+>/g, "").trim().length).toBeGreaterThan(0);
  });
});

describe("empty model values", () => {
  test("missing workforce shows an honest placeholder", () => {
    const m = clone(model);
    m.workforce = null as unknown as DeckModel["workforce"];
    expect(slideById("formal-work", m)).toContain("Belum ada data");
  });

  test("an empty model and no calendar render all slides without invented numbers", () => {
    const m = clone(model);
    m.indicators = [];
    m.workforce = null as unknown as DeckModel["workforce"];
    m.bpkad = { years: [], crossCheck: null, headerTypo: false };
    m.dpmptsp = { nib: [], investment: { rows: [] } };
    m.freshness = [];
    m.epss = { ...m.epss, assessments: [] };
    const html = renderAll(m, null);
    expect(html.length).toBe(SLIDES.length);
    for (const s of html) {
      expect(s).not.toMatch(/NaN|undefined|\bnull\b|Infinity/);
      expect(s).toContain("data-layout=");
    }
    expect(slideById("roadmap", m, null)).toContain("Belum ada data");
    expect(slideById("epss", m, null)).toContain("Belum ada data");
  });

  test("an indicator without a latest value says there is no data", () => {
    const m = clone(model);
    const first = m.indicators.find((i) => i.target)!;
    first.latest = null;
    first.gap = null;
    first.status = "belum-ada-data-tahun-target";
    expect(slideById("status-board", m)).toContain("belum ada data");
  });
});

describe("calendar", () => {
  test("only verified events are quoted and dates come from the file", () => {
    const milestones = buildMilestones(calendar);
    expect(milestones.length).toBeGreaterThanOrEqual(5);
    for (const m of milestones) expect(["teks-diarsipkan", "dokumen-lokal"]).toContain(m.verification);
    const aksi = calendar.events.find((e) => e.id === "CAL-RENCANA-AKSI-SDI-MEMPAWAH")!;
    expect(milestones[0]!.id).toBe(aksi.id);
    expect(milestones[0]!.sortKey).toBe(aksi.date!);
    expect(milestones.at(-1)!.id).toBe("CAL-EPSS-2028");
  });

  test("an unverified event is skipped", () => {
    const c = clone(calendar);
    c.events.find((e) => e.id === "CAL-LKPJ")!.verification = "hipotesis";
    expect(buildMilestones(c).some((m) => m.id === "CAL-LKPJ")).toBe(false);
  });

  test("recurring deadlines fall after the anchor, using week N ends on day 7N", () => {
    const renja = buildMilestones(calendar).find((m) => m.id === "CAL-RENJA-SURAT-EDARAN")!;
    expect(renja.sortKey).toBe("2027-02-14");
    const lkpj = buildMilestones(calendar).find((m) => m.id === "CAL-LKPJ")!;
    expect(lkpj.sortKey).toBe("2027-03-31");
  });

  test("without a calendar there are no milestones", () => {
    expect(buildMilestones(null)).toEqual([]);
  });
});

describe("notes", () => {
  const base = { model, calendar };
  const notes = buildSpeakerNotes(base);

  test("one note per slide, in the same order and with the same ids", () => {
    expect(notes.length).toBe(SLIDES.length);
    notes.forEach((n, i) => expect(n.id).toBe(SLIDES[i]!.id));
  });

  test("planned minutes stay within ninety percent of twenty minutes", () => {
    const total = notes.reduce((sum, n) => sum + n.minutes, 0);
    expect(total).toBeLessThanOrEqual(18);
    expect(total).toBeGreaterThan(10);
  });

  test("notes are cue cards, not scripts", () => {
    for (const n of notes) {
      expect(n.talk.length).toBeGreaterThanOrEqual(3);
      expect(n.talk.length).toBeLessThanOrEqual(5);
      expect(n.purpose.length).toBeGreaterThan(0);
      expect(n.transition.length).toBeGreaterThan(0);
    }
  });
});

describe("assembled deck", () => {
  const html = assembleDeck(inputs);

  test("rendering is deterministic", () => {
    expect(assembleDeck(inputs)).toBe(html);
    expect(assembleDeck({ ...inputs, model: clone(model), calendar: clone(calendar) })).toBe(html);
  });

  test("no leftover template placeholders", () => {
    expect(html).not.toContain("[必填]");
    expect(html).not.toContain("SLIDES_HERE ·");
  });

  test("no machine paths, file URLs, or API keys", () => {
    expect(html).not.toMatch(/[/]root\b|[/]tmp\b|[/]data[/]data|file:[/]{2}/);
    expect(html).not.toMatch(/BPS_WEBAPI_KEY|[?&]key=|\b[0-9a-f]{32}\b/);
  });

  test("language, theme, and title are set for Indonesian", () => {
    expect(html).toMatch(/<html lang="id" data-ui-lang="id"[^>]*data-theme="safety-orange">/);
    expect(html).toContain("<title>Indikator Strategis Kabupaten Mempawah");
  });

  test("slide count equals speaker note count and the deck keeps the template slide class", () => {
    const sections = deckRegion(html).match(/<section class="slide/g)?.length;
    const notes = JSON.parse(html.match(/const SPEAKER_NOTES = (\[[\s\S]*?\]);\nwindow\.__SPEAKER_NOTES__/)![1]!) as { id: string }[];
    expect(sections).toBe(SLIDES.length);
    expect(notes.length).toBe(SLIDES.length);
    const ids = [...deckRegion(html).matchAll(/data-slide-id="([^"]+)"/g)].map((m) => m[1]);
    expect(ids).toEqual(notes.map((n) => n.id));
  });

  test("the template example slides are gone", () => {
    expect(deckRegion(html)).not.toContain("ascii-bg");
  });
});

describe("build and check", () => {
  test("check passes right after build", () => {
    const fs = memoryFs(sourceFiles());
    const written = buildDeck(fs);
    expect(written).toContain(PATHS.output);
    expect(checkDeck(fs)).toEqual({ ok: true, problems: [] });
  });

  test("check reports a missing output", () => {
    const result = checkDeck(memoryFs(sourceFiles()));
    expect(result.ok).toBe(false);
    expect(result.problems[0]).toContain("belum ada");
  });

  test("check detects a stale output after the model changes", () => {
    const fs = memoryFs(sourceFiles());
    buildDeck(fs);
    const changed = JSON.parse(fs.files[PATHS.model]!) as DeckModel;
    changed.meta.retrieved = "2030-01-01";
    fs.files[PATHS.model] = JSON.stringify(changed);
    const result = checkDeck(fs);
    expect(result.ok).toBe(false);
    expect(result.problems.join(" ")).toContain("basi");
  });

  test("check detects a hand-edited output", () => {
    const fs = memoryFs(sourceFiles());
    buildDeck(fs);
    fs.files[PATHS.output] = `${fs.files[PATHS.output]}<!-- edit tangan -->`;
    expect(checkDeck(fs).ok).toBe(false);
  });

  test("compareFile distinguishes the three states", () => {
    expect(compareFile(null, "x")).toBe("belum-ada");
    expect(compareFile("x", "x")).toBe("ok");
    expect(compareFile("y", "x")).toBe("basi");
  });

  test("the committed output is current", () => {
    if (!existsSync(join(ROOT, PATHS.output))) return;
    expect(readRepo(PATHS.output)).toBe(assembleDeck(inputs));
  });
});
