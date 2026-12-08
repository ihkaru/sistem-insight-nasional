/**
 * Unified Article <-> Presentation Motion Choreography Engine.
 * Inspired by Guizang editorial/Swiss pacing curves, implemented with 100% native
 * Web standards (CSS View Transitions API + Web Animations API + BroadcastChannel).
 * Zero external animation libraries; full `prefers-reduced-motion` & `B` low-power support.
 */

export type SlideMotionKind = "cover" | "chart" | "section" | "feedback" | "policy";

export const EASE_EDITORIAL = "cubic-bezier(0.22, 1, 0.36, 1)";
export const EASE_EXPRESSIVE = "cubic-bezier(0.4, 0.14, 0.3, 1)";
export const EASE_PAGE = "cubic-bezier(0.77, 0, 0.175, 1)";

export function prefersReducedMotion(): boolean {
  return (
    typeof window !== "undefined" &&
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

/**
 * Wraps DOM mode/slide transitions in CSS View Transitions API when available,
 * falling back cleanly without jank when unsupported or when reduced motion is active.
 */
export function withViewTransition(
  update: () => void,
  lowPower = false,
): void {
  if (lowPower || prefersReducedMotion() || typeof document === "undefined") {
    update();
    return;
  }
  const doc = document as Document & {
    startViewTransition?: (cb: () => void) => unknown;
  };
  if (typeof doc.startViewTransition === "function") {
    try {
      doc.startViewTransition(update);
      return;
    } catch {
      // Fall back safely if another transition is mid-flight
    }
  }
  update();
}

function anim(
  el: Element | null,
  keyframes: Keyframe[],
  duration: number,
  delay: number,
  easing: string,
): void {
  if (!el || typeof (el as HTMLElement).animate !== "function") return;
  try {
    (el as HTMLElement).animate(keyframes, {
      duration,
      delay,
      easing,
      fill: "backwards",
    });
  } catch {
    // Graceful no-op on restricted webviews
  }
}

/**
 * Semantic Guizang-inspired entrance choreography:
 * matches motion rhythm to content type (cover rise, chart scale-reveal,
 * directional section glide, staggered rows) without ever leaving elements hidden.
 */
export function playSlideEntrance(
  root: HTMLElement | null,
  kind: SlideMotionKind,
  direction: 1 | -1,
  lowPower: boolean,
): void {
  if (!root || lowPower || prefersReducedMotion()) return;
  const dx = direction * 20;

  if (kind === "cover") {
    anim(root.querySelector(".card-meta, .deck-kicker"), [{ opacity: 0, transform: "translateY(8px)" }, { opacity: 1, transform: "translateY(0)" }], 320, 0, EASE_EDITORIAL);
    anim(root.querySelector("h1"), [{ opacity: 0, transform: "translateY(22px)" }, { opacity: 1, transform: "translateY(0)" }], 520, 60, EASE_EDITORIAL);
    anim(root.querySelector(".card-audience"), [{ opacity: 0, transform: "translateY(12px)" }, { opacity: 1, transform: "translateY(0)" }], 380, 140, EASE_EDITORIAL);
    anim(root.querySelector(".honesty-strip, .prose"), [{ opacity: 0, transform: "translateY(14px)" }, { opacity: 1, transform: "translateY(0)" }], 420, 210, EASE_EDITORIAL);
    return;
  }

  if (kind === "chart") {
    anim(root.querySelector(".deck-kicker"), [{ opacity: 0, transform: `translateX(${dx}px)` }, { opacity: 1, transform: "translateX(0)" }], 280, 0, EASE_EDITORIAL);
    anim(root.querySelector(".chart-figure"), [{ opacity: 0, transform: "scale(0.96) translateY(14px)" }, { opacity: 1, transform: "scale(1) translateY(0)" }], 480, 70, EASE_EXPRESSIVE);
    const svgBars = Array.from(root.querySelectorAll("svg rect, svg path, svg circle")).slice(0, 14);
    svgBars.forEach((node, i) => {
      anim(node, [{ opacity: 0 }, { opacity: 1 }], 320, 160 + i * 24, EASE_EDITORIAL);
    });
    return;
  }

  if (kind === "policy") {
    anim(root.querySelector(".policy-deck-bignum"), [{ opacity: 0, transform: "scale(0.9) translateY(12px)" }, { opacity: 1, transform: "scale(1) translateY(0)" }], 500, 40, EASE_EXPRESSIVE);
    anim(root.querySelector("h1"), [{ opacity: 0, transform: `translateX(${dx}px)` }, { opacity: 1, transform: "translateX(0)" }], 460, 90, EASE_EDITORIAL);
    const items = Array.from(root.querySelectorAll("ul > li")).slice(0, 8);
    items.forEach((li, i) => {
      anim(li, [{ opacity: 0, transform: "translateY(12px)" }, { opacity: 1, transform: "translateY(0)" }], 340, 170 + i * 50, EASE_EDITORIAL);
    });
    return;
  }

  // `section` & `feedback`: directional header + staggered semantic children
  anim(root.querySelector(".deck-kicker"), [{ opacity: 0, transform: `translateX(${dx}px)` }, { opacity: 1, transform: "translateX(0)" }], 280, 0, EASE_EDITORIAL);
  anim(root.querySelector("h2"), [{ opacity: 0, transform: `translateX(${dx}px)` }, { opacity: 1, transform: "translateX(0)" }], 440, 50, EASE_EDITORIAL);
  const blocks = Array.from(
    root.querySelectorAll(".prose > p, .prose > ul > li, .prose > ol > li, .prose > blockquote, .prose > h3, .prose > .table-wrap, .feedback-card")
  ).slice(0, 8);
  blocks.forEach((el, i) => {
    anim(el, [{ opacity: 0, transform: "translateY(14px)" }, { opacity: 1, transform: "translateY(0)" }], 360, 110 + i * 45, EASE_EDITORIAL);
  });
}

export interface PresenterSyncMessage {
  type: "slide";
  index: number;
  slug: string;
}

export function createPresenterChannel(
  slug: string,
  onReceive: (index: number) => void,
): { broadcast: (index: number) => void; close: () => void } {
  if (typeof window === "undefined" || typeof BroadcastChannel === "undefined") {
    return { broadcast: () => {}, close: () => {} };
  }
  const channel = new BroadcastChannel(`sin-presenter:${slug}`);
  channel.onmessage = (ev: MessageEvent<PresenterSyncMessage>) => {
    if (ev.data?.type === "slide" && ev.data.slug === slug && typeof ev.data.index === "number") {
      onReceive(ev.data.index);
    }
  };
  return {
    broadcast: (index: number) => {
      try {
        channel.postMessage({ type: "slide", index, slug } satisfies PresenterSyncMessage);
      } catch {
        // Ignore closed channel
      }
    },
    close: () => {
      try {
        channel.close();
      } catch {
        // Ignore
      }
    },
  };
}
