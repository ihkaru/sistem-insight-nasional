/**
 * Hybrid Mobile + Desktop Chart Crosshair Scrubber (2026 Pointer Events Standard).
 * Supports native vertical scroll (`touch-action: pan-y`), 140ms hold-to-scrub,
 * horizontal vector scrub, tap-to-pin, pointer capture, and keyboard navigation.
 */

export interface ScrubberBounds {
  viewWidth: number;
  padLeft: number;
  innerWidth: number;
  count: number;
}

export interface ScrubberCallbacks {
  onActiveChange: (index: number | null) => void;
  onPinnedChange: (pinned: boolean) => void;
  onScrubLockChange: (locked: boolean) => void;
}

export interface ChartScrubberController {
  handlePointerDown: (e: PointerEvent, el: SVGSVGElement) => void;
  handlePointerMove: (e: PointerEvent, el: SVGSVGElement) => void;
  handlePointerUp: (e: PointerEvent, el: SVGSVGElement) => void;
  handlePointerCancel: (e: PointerEvent, el: SVGSVGElement) => void;
  handlePointerLeave: (e: PointerEvent) => void;
  handleTouchMove: (e: TouchEvent) => void;
  handleContextMenu: (e: Event) => void;
  handleKeyDown: (e: KeyboardEvent) => void;
  clear: () => void;
  destroy: () => void;
  isScrubLocked: () => boolean;
}

const HOLD_DELAY_MS = 140;
const MOVE_SLOP_PX = 8;

export function clientXToChartIndex(
  clientX: number,
  rect: Pick<DOMRect, "left" | "width">,
  bounds: ScrubberBounds,
): number | null {
  if (bounds.count <= 0 || rect.width <= 0) return null;
  if (bounds.count === 1) return 0;
  const relX = ((clientX - rect.left) / rect.width) * bounds.viewWidth;
  const ratio = Math.max(0, Math.min(1, (relX - bounds.padLeft) / bounds.innerWidth));
  return Math.round(ratio * (bounds.count - 1));
}

export function createChartScrubber(
  getBounds: () => ScrubberBounds,
  cb: ScrubberCallbacks,
): ChartScrubberController {
  let activeIdx: number | null = null;
  let pinned = false;
  let scrubLocked = false;
  let state: "idle" | "pending_touch" | "scrolling" | "scrubbing" | "mouse_down" = "idle";
  let pointerId: number | null = null;
  let startX = 0;
  let startY = 0;
  let moved = false;
  let holdTimer: ReturnType<typeof setTimeout> | null = null;
  let rafId: number | null = null;
  let pendingX: number | null = null;
  let pendingEl: SVGSVGElement | null = null;

  const setActive = (idx: number | null) => {
    if (activeIdx !== idx) {
      activeIdx = idx;
      cb.onActiveChange(idx);
    }
  };
  const setPinned = (next: boolean) => {
    if (pinned !== next) {
      pinned = next;
      cb.onPinnedChange(next);
    }
  };
  const setLocked = (next: boolean) => {
    if (scrubLocked !== next) {
      scrubLocked = next;
      cb.onScrubLockChange(next);
    }
  };
  const clearTimer = () => {
    if (holdTimer !== null) {
      clearTimeout(holdTimer);
      holdTimer = null;
    }
  };
  const cancelRaf = () => {
    if (rafId !== null && typeof cancelAnimationFrame === "function") cancelAnimationFrame(rafId);
    rafId = null;
    pendingX = null;
    pendingEl = null;
  };
  const releaseCapture = (el: SVGSVGElement, id: number | null) => {
    if (id === null) return;
    try {
      if (el.hasPointerCapture?.(id)) el.releasePointerCapture(id);
    } catch {
      /* ignore */
    }
  };
  const applyX = (clientX: number, el: SVGSVGElement) => {
    setActive(clientXToChartIndex(clientX, el.getBoundingClientRect(), getBounds()));
  };
  const scheduleX = (clientX: number, el: SVGSVGElement) => {
    pendingX = clientX;
    pendingEl = el;
    if (typeof requestAnimationFrame !== "function") return applyX(clientX, el);
    if (rafId !== null) return;
    rafId = requestAnimationFrame(() => {
      rafId = null;
      if (pendingX !== null && pendingEl !== null) applyX(pendingX, pendingEl);
    });
  };

  function engageTouchScrub(el: SVGSVGElement, id: number, clientX: number, haptic: boolean) {
    clearTimer();
    state = "scrubbing";
    setLocked(true);
    setPinned(true);
    try {
      el.setPointerCapture?.(id);
    } catch {
      /* ignore */
    }
    if (haptic && typeof navigator !== "undefined") {
      try {
        navigator.vibrate?.(8);
      } catch {
        /* ignore */
      }
    }
    applyX(clientX, el);
  }

  function handlePointerDown(e: PointerEvent, el: SVGSVGElement) {
    if ((e.pointerType === "mouse" && e.button !== 0) || getBounds().count <= 0) return;
    clearTimer();
    pointerId = e.pointerId;
    startX = e.clientX;
    startY = e.clientY;
    moved = false;
    if (e.pointerType === "mouse") {
      state = "mouse_down";
      return;
    }
    state = "pending_touch";
    const downX = e.clientX;
    const pid = e.pointerId;
    holdTimer = setTimeout(() => {
      if (state === "pending_touch" && pointerId === pid) engageTouchScrub(el, pid, downX, true);
    }, HOLD_DELAY_MS);
  }

  function handlePointerMove(e: PointerEvent, el: SVGSVGElement) {
    if (e.pointerType === "mouse") {
      if (state === "mouse_down" && Math.hypot(e.clientX - startX, e.clientY - startY) > MOVE_SLOP_PX) moved = true;
      if (!pinned || state === "mouse_down") scheduleX(e.clientX, el);
      return;
    }
    if (pointerId !== e.pointerId) return;
    if (state === "scrubbing") {
      moved = true;
      return scheduleX(e.clientX, el);
    }
    if (state === "pending_touch") {
      const dx = Math.abs(e.clientX - startX);
      const dy = Math.abs(e.clientY - startY);
      if (dx < MOVE_SLOP_PX && dy < MOVE_SLOP_PX) return;
      moved = true;
      if (dx > dy * 1.15) {
        engageTouchScrub(el, e.pointerId, e.clientX, false);
      } else {
        clearTimer();
        state = "scrolling";
      }
    }
  }

  function handlePointerUp(e: PointerEvent, el: SVGSVGElement) {
    clearTimer();
    const prev = state;
    const wasMoved = moved;
    state = "idle";

    if (e.pointerType === "mouse") {
      pointerId = null;
      if (prev === "mouse_down" && !wasMoved) {
        const idx = clientXToChartIndex(e.clientX, el.getBoundingClientRect(), getBounds());
        if (pinned && idx === activeIdx) setPinned(false);
        else {
          setActive(idx);
          setPinned(true);
        }
      }
      return;
    }
    if (pointerId !== e.pointerId) return;
    releaseCapture(el, pointerId);
    pointerId = null;
    setLocked(false);

    if (prev === "pending_touch" && !wasMoved) {
      const idx = clientXToChartIndex(e.clientX, el.getBoundingClientRect(), getBounds());
      if (pinned && idx === activeIdx) {
        setPinned(false);
        setActive(null);
      } else {
        setActive(idx);
        setPinned(true);
      }
    }
  }

  function handlePointerCancel(e: PointerEvent, el: SVGSVGElement) {
    clearTimer();
    cancelRaf();
    if (pointerId === e.pointerId) {
      releaseCapture(el, pointerId);
      pointerId = null;
    }
    state = "idle";
    setLocked(false);
  }

  function handlePointerLeave(e: PointerEvent) {
    if (e.pointerType === "mouse" && !pinned) {
      cancelRaf();
      setActive(null);
    }
  }

  function handleKeyDown(e: KeyboardEvent) {
    const { count } = getBounds();
    if (count <= 0) return;
    if (e.key === "ArrowRight" || e.key === "ArrowLeft" || e.key === "Home" || e.key === "End") {
      e.preventDefault();
      const next =
        e.key === "Home"
          ? 0
          : e.key === "End"
            ? count - 1
            : e.key === "ArrowRight"
              ? activeIdx === null
                ? 0
                : Math.min(count - 1, activeIdx + 1)
              : activeIdx === null
                ? count - 1
                : Math.max(0, activeIdx - 1);
      setActive(next);
      setPinned(true);
    } else if (e.key === "Escape") {
      clear();
    }
  }

  function clear() {
    clearTimer();
    cancelRaf();
    state = "idle";
    pointerId = null;
    setLocked(false);
    setPinned(false);
    setActive(null);
  }

  return {
    handlePointerDown,
    handlePointerMove,
    handlePointerUp,
    handlePointerCancel,
    handlePointerLeave,
    handleTouchMove: (e) => {
      if (scrubLocked && e.cancelable) e.preventDefault();
    },
    handleContextMenu: (e) => {
      if (scrubLocked || state === "pending_touch") e.preventDefault();
    },
    handleKeyDown,
    clear,
    destroy: () => {
      clearTimer();
      cancelRaf();
    },
    isScrubLocked: () => scrubLocked,
  };
}
