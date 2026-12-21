/**
 * Safe inline rich-text tokenizer (no {@html}, XSS-safe by construction).
 * Splits backtick code spans and HTTP(S) URLs into structured render tokens
 * so long unbreakable URLs/paths become clean wrapped links or code chips.
 */

export type RichToken =
  | { kind: "text"; value: string }
  | { kind: "code"; value: string }
  | { kind: "link"; href: string; label: string };

const INLINE_PATTERN = /`([^`]+)`|(https?:\/\/[^\s<>()]+)/g;

function trimTrailingPunctuation(raw: string): { url: string; trailing: string } {
  let url = raw;
  let trailing = "";
  while (url.length > 0 && /[.,;:!?)]$/.test(url)) {
    trailing = url.slice(-1) + trailing;
    url = url.slice(0, -1);
  }
  return { url, trailing };
}

function shortenUrlLabel(href: string): string {
  try {
    const parsed = new URL(href);
    const host = parsed.hostname.replace(/^www\./, "");
    if (host === "drive.google.com" && parsed.pathname.includes("/folders/")) {
      return "drive.google.com/.../folders";
    }
    const cleanPath = parsed.pathname === "/" ? "" : parsed.pathname;
    const label = `${host}${cleanPath}`;
    return label.length > 42 ? `${label.slice(0, 39)}...` : label;
  } catch {
    return href.length > 42 ? `${href.slice(0, 39)}...` : href;
  }
}

export function tokenizeRichText(input: string): RichToken[] {
  if (!input) return [];
  const tokens: RichToken[] = [];
  let lastIndex = 0;

  for (const match of input.matchAll(INLINE_PATTERN)) {
    const idx = match.index ?? 0;
    if (idx > lastIndex) {
      tokens.push({ kind: "text", value: input.slice(lastIndex, idx) });
    }

    const codeInner = match[1];
    const bareUrl = match[2];

    if (codeInner !== undefined) {
      const trimmed = codeInner.trim();
      if (/^https?:\/\/\S+$/.test(trimmed)) {
        tokens.push({
          kind: "link",
          href: trimmed,
          label: shortenUrlLabel(trimmed),
        });
      } else {
        tokens.push({ kind: "code", value: codeInner });
      }
    } else if (bareUrl !== undefined) {
      const { url, trailing } = trimTrailingPunctuation(bareUrl);
      if (url.length > 0) {
        tokens.push({
          kind: "link",
          href: url,
          label: shortenUrlLabel(url),
        });
      }
      if (trailing.length > 0) {
        tokens.push({ kind: "text", value: trailing });
      }
    }

    lastIndex = idx + match[0].length;
  }

  if (lastIndex < input.length) {
    tokens.push({ kind: "text", value: input.slice(lastIndex) });
  }

  return tokens;
}
