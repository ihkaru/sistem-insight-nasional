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

export interface SlideFitResult {
  scale: number;
  scaledWidth: number;
  scaledHeight: number;
}

export function computeSlideFit(
  contentW: number,
  contentH: number,
  availW: number,
  availH: number,
  minScale = 0.3,
): SlideFitResult {
  if (
    !Number.isFinite(contentW) ||
    !Number.isFinite(contentH) ||
    !Number.isFinite(availW) ||
    !Number.isFinite(availH) ||
    contentW <= 0 ||
    contentH <= 0 ||
    availW <= 0 ||
    availH <= 0
  ) {
    return { scale: 1, scaledWidth: Math.max(0, contentW || 0), scaledHeight: Math.max(0, contentH || 0) };
  }
  if (contentW <= availW && contentH <= availH) {
    return { scale: 1, scaledWidth: contentW, scaledHeight: contentH };
  }
  const raw = Math.min(1, availW / contentW, availH / contentH);
  const scale = Math.max(minScale, Math.min(1, raw));
  return {
    scale,
    scaledWidth: Math.floor(contentW * scale),
    scaledHeight: Math.floor(contentH * scale),
  };
}

export function attachSlideAutoFit(
  slideBox: HTMLElement,
  fitBox: HTMLElement,
  innerEl: HTMLElement,
): () => void {
  let rafId = 0;
  let applying = false;
  let lastSig = "";

  const measureAndApply = () => {
    rafId = 0;
    if (applying) return;
    applying = true;
    try {
      fitBox.style.width = "";
      fitBox.style.height = "";
      innerEl.style.width = "";
      innerEl.style.transform = "";
      innerEl.style.transformOrigin = "";

      const cs = window.getComputedStyle(slideBox);
      const padX = (parseFloat(cs.paddingLeft) || 0) + (parseFloat(cs.paddingRight) || 0);
      const padY = (parseFloat(cs.paddingTop) || 0) + (parseFloat(cs.paddingBottom) || 0);
      const availW = Math.max(0, slideBox.clientWidth - padX);
      const availH = Math.max(0, slideBox.clientHeight - padY);
      const naturalW = Math.max(innerEl.scrollWidth, innerEl.offsetWidth);
      const naturalH = Math.max(innerEl.scrollHeight, innerEl.offsetHeight);

      const sig = `${Math.round(availW)}x${Math.round(availH)}:${Math.round(naturalW)}x${Math.round(naturalH)}`;
      const { scale, scaledWidth, scaledHeight } = computeSlideFit(naturalW, naturalH, availW, availH);

      if (scale >= 0.995) {
        if (lastSig !== `${sig}:1`) {
          lastSig = `${sig}:1`;
        }
        return;
      }

      lastSig = `${sig}:${scale.toFixed(4)}`;
      fitBox.style.width = `${scaledWidth}px`;
      fitBox.style.height = `${scaledHeight}px`;
      innerEl.style.width = `${naturalW}px`;
      innerEl.style.transform = `scale(${scale.toFixed(4)})`;
      innerEl.style.transformOrigin = "top left";
    } finally {
      applying = false;
    }
  };

  const schedule = () => {
    if (applying || rafId) return;
    rafId = window.requestAnimationFrame(measureAndApply);
  };

  schedule();
  const ro =
    typeof ResizeObserver !== "undefined"
      ? new ResizeObserver(() => {
          if (!applying) schedule();
        })
      : null;
  ro?.observe(slideBox);
  ro?.observe(innerEl);
  void document.fonts?.ready?.then(() => schedule());

  return () => {
    if (rafId) window.cancelAnimationFrame(rafId);
    ro?.disconnect();
    fitBox.style.width = "";
    fitBox.style.height = "";
    innerEl.style.width = "";
    innerEl.style.transform = "";
    innerEl.style.transformOrigin = "";
  };
}
