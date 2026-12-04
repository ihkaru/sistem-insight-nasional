import { formatDate } from "./format.ts";
import { SANS, esc } from "./html.ts";

export const REACTION_STORAGE_KEY = "insight-mempawah-deck-reaksi-v1";

export const REACTION_CHOICES = ["Tertarik", "Minta tambahan", "Menunda", "Menolak"] as const;

export interface ReactionQuestion {
  key: string;
  label: string;
  kind: "choice" | "text";
}

export const REACTION_QUESTIONS: ReactionQuestion[] = [
  { key: "masuk-akal", label: "Apakah isi deck ini masuk akal?", kind: "choice" },
  { key: "bermanfaat", label: "Apakah deck ini bermanfaat untuk pekerjaan Anda?", kind: "choice" },
  { key: "tambahan", label: "Bagian mana yang perlu ditambah?", kind: "text" },
];

const BUTTON_STYLE = `min-height:48px;min-width:44px;padding:0 18px;cursor:pointer;${SANS};font-weight:500;font-size:max(min(16px,2.222vh),.9vw);background:var(--paper);color:var(--ink);border:2px solid var(--ink)`;

function choiceGroup(q: ReactionQuestion): string {
  const buttons = REACTION_CHOICES.map((choice) => `<button type="button" data-reaction-choice data-q="${q.key}" data-v="${esc(choice)}" aria-pressed="false" style="${BUTTON_STYLE}">${esc(choice)}</button>`).join("");
  return `<fieldset data-reaction-question="${q.key}" data-q-label="${esc(q.label)}" style="border:0;padding:0;min-width:0">
    <legend style="${SANS};font-weight:500;font-size:max(min(18px,2.5vh),1vw);margin-bottom:1vh;padding:0">${esc(q.label)}</legend>
    <div style="display:flex;flex-wrap:wrap;gap:.8vh .6vw">${buttons}</div>
  </fieldset>`;
}

function textField(q: ReactionQuestion): string {
  return `<div data-reaction-question="${q.key}" data-q-label="${esc(q.label)}">
    <label for="reaksi-${q.key}" style="display:block;${SANS};font-weight:500;font-size:max(min(18px,2.5vh),1vw);margin-bottom:1vh">${esc(q.label)}</label>
    <input id="reaksi-${q.key}" type="text" maxlength="200" data-reaction-text data-q="${q.key}" autocomplete="off" placeholder="Tulis singkat" style="width:100%;min-height:48px;padding:0 14px;${SANS};font-weight:400;font-size:max(min(18px,2.5vh),1vw);background:var(--paper);color:var(--ink);border:2px solid var(--ink)">
  </div>`;
}

/** Reaction card. State lives only in the browser's localStorage and is copied out by hand. */
export function reactionCard(retrieved: string): string {
  const fields = REACTION_QUESTIONS.map((q) => (q.kind === "choice" ? choiceGroup(q) : textField(q))).join("");
  return `<form data-deck-interactive data-reaction-card data-log-title="Log reaksi deck indikator strategis Mempawah" data-log-date="${esc(formatDate(retrieved))}" onsubmit="return false" aria-label="Kartu reaksi" style="display:flex;flex-direction:column;gap:2.4vh">
    ${fields}
    <div style="display:flex;flex-wrap:wrap;gap:.8vh .6vw;align-items:center">
      <button type="button" data-reaction-copy style="${BUTTON_STYLE};background:var(--ink);color:var(--paper)">Salin log reaksi</button>
      <button type="button" data-reaction-clear style="${BUTTON_STYLE}">Hapus reaksi</button>
    </div>
    <p data-reaction-status role="status" aria-live="polite" class="body-sm" style="color:var(--text-secondary);opacity:1;margin:0">Reaksi tersimpan hanya di peramban ini dan tidak dikirim ke mana pun.</p>
  </form>`;
}
