import { DECK_EXTRA_CSS, buildDeckScript } from "./extras.ts";
import { buildSpeakerNotes } from "./notes.ts";
import { SLIDES } from "./slides/index.ts";
import type { DeckInputs, SlideContext } from "./types.ts";

export const DECK_TITLE = "Indikator Strategis Kabupaten Mempawah · Deck Insight";
export const DECK_THEME = "safety-orange";
export const DECK_LANG = "id";

const PLACEHOLDER = "[必填]";
const HTML_OPEN = /<html\b[^>]*>/;
const TITLE_TAG = /<title>[\s\S]*?<\/title>/;
const DECK_REGION = /<div id="deck">[\s\S]*?\n<\/div>\n\n<div id="nav">/;
const NOTES_REGION = /const SPEAKER_NOTES = \[[\s\S]*?\];\nwindow\.__SPEAKER_NOTES__ = SPEAKER_NOTES;/;

function replaceOnce(source: string, pattern: RegExp, replacement: string, label: string): string {
  if (!pattern.test(source)) throw new Error(`Template vendor tidak memuat bagian ${label}`);
  return source.replace(pattern, () => replacement);
}

/** Inserts text before the last occurrence of a closing tag. */
function insertBefore(source: string, tag: string, text: string): string {
  const at = source.lastIndexOf(tag);
  if (at === -1) throw new Error(`Template vendor tidak memuat ${tag}`);
  return `${source.slice(0, at)}${text}${source.slice(at)}`;
}

function renderSlides(base: Omit<SlideContext, "position" | "total">): string {
  const total = SLIDES.length;
  return SLIDES.map((slide, index) => slide.render({ ...base, position: index + 1, total })).join("\n\n");
}

/** Notes become a JS literal inside a script tag, so `<` is escaped to keep `</script>` out of the text. */
function notesLiteral(notes: unknown): string {
  const json = JSON.stringify(notes, null, 2).replace(/</g, "\\u003c");
  return `const SPEAKER_NOTES = ${json};\nwindow.__SPEAKER_NOTES__ = SPEAKER_NOTES;`;
}

function setHtmlAttributes(html: string): string {
  return replaceOnce(html, HTML_OPEN, `<html lang="${DECK_LANG}" data-ui-lang="${DECK_LANG}" data-family="swiss" data-medium="slide" data-theme="${DECK_THEME}">`, "tag html");
}

/** Pure function of the model, the calendar, and the vendored template. No clock, randomness, or machine paths. */
export function assembleDeck(inputs: DeckInputs): string {
  const base = { model: inputs.model, calendar: inputs.calendar };
  let html = inputs.template.replace(/\r\n/g, "\n");
  html = setHtmlAttributes(html);
  html = replaceOnce(html, TITLE_TAG, `<title>${DECK_TITLE}</title>`, "title");
  html = replaceOnce(html, DECK_REGION, `<div id="deck">\n\n${renderSlides(base)}\n\n</div>\n\n<div id="nav">`, "deck");
  html = replaceOnce(html, NOTES_REGION, notesLiteral(buildSpeakerNotes(base)), "SPEAKER_NOTES");
  html = insertBefore(html, "</style>", DECK_EXTRA_CSS);
  html = insertBefore(html, "</body>", `<script>${buildDeckScript()}</script>\n`);
  if (html.includes(PLACEHOLDER)) throw new Error("Sisa penanda [必填] masih ada di hasil render");
  return html;
}
