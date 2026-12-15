/**
 * Strict Horizontal Presentation Mode Navigation & Viewport Lock Engine.
 * Enforces zero vertical scrolling in presentation mode (100dvh, overflow hidden,
 * wheel -> horizontal slide flip, horizontal swipe only, ArrowUp/ArrowDown blocked).
 */

export type DeckKeyAction =
  | "next"
  | "prev"
  | "first"
  | "last"
  | "overview"
  | "notes"
  | "low_power"
  | "fullscreen"
  | "block"
  | null;

export interface DeckWheelOptions {
  isBlocked: () => boolean;
  onNext: () => void;
  onPrev: () => void;
  threshold?: number;
  cooldownMs?: number;
  now?: () => number;
}

export function resolveDeckKeyAction(key: string, audienceOnly: boolean): DeckKeyAction {
  if (key === "ArrowRight" || key === "PageDown" || key === " ") return "next";
  if (key === "ArrowLeft" || key === "PageUp") return "prev";
  if (key === "ArrowDown" || key === "ArrowUp") return "block";
  if (key === "Home") return "first";
  if (key === "End") return "last";
  if (key === "Escape") return "overview";
  const lower = key.toLowerCase();
  if (!audienceOnly && lower === "p") return "notes";
  if (lower === "b") return "low_power";
  if (lower === "f") return "fullscreen";
  return null;
}

export function resolveDeckSwipeAction(
  dx: number,
  dy: number,
  minDistance = 44,
): "next" | "prev" | null {
  if (Math.abs(dx) < minDistance) return null;
  if (Math.abs(dx) <= Math.abs(dy) * 1.15) return null;
  return dx < 0 ? "next" : "prev";
}

function isMapInteractiveTarget(target: EventTarget | null): boolean {
  if (!target || typeof Element === "undefined" || !(target instanceof Element)) return false;
  return Boolean(target.closest(".map-stage, .maplibregl-canvas-container, .deck-overview"));
}

export function createDeckWheelHandler(opts: DeckWheelOptions): (ev: WheelEvent) => void {
  const threshold = opts.threshold ?? 42;
  const cooldownMs = opts.cooldownMs ?? 360;
  const nowFn = opts.now ?? (() => Date.now());
  let lastTriggerAt = 0;
  let accum = 0;

  return (ev: WheelEvent) => {
    if (opts.isBlocked() || isMapInteractiveTarget(ev.target)) return;
    ev.preventDefault();

    const now = nowFn();
    if (now - lastTriggerAt < cooldownMs) {
      accum = 0;
      return;
    }

    const dominant = Math.abs(ev.deltaX) > Math.abs(ev.deltaY) ? ev.deltaX : ev.deltaY;
    accum += dominant;

    if (Math.abs(accum) >= threshold) {
      lastTriggerAt = now;
      const dir = accum > 0 ? "next" : "prev";
      accum = 0;
      if (dir === "next") opts.onNext();
      else opts.onPrev();
    }
  };
}

export function lockPresentationViewport(): () => void {
  if (typeof document === "undefined") return () => {};
  const html = document.documentElement;
  const body = document.body;
  const prevScrollY = window.scrollY;
  html.classList.add("is-presentation-locked");
  body.classList.add("is-presentation-locked");
  return () => {
    html.classList.remove("is-presentation-locked");
    body.classList.remove("is-presentation-locked");
    window.scrollTo({ top: prevScrollY, behavior: "auto" });
  };
}
