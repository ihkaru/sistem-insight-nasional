import { describe, expect, it } from "bun:test";
import { clientXToChartIndex, createChartScrubber } from "./chart-scrubber";

function fakeSvg() {
  let capturedId: number | null = null;
  const el = {
    getBoundingClientRect: () => ({ left: 0, width: 520 }),
    setPointerCapture: (id: number) => {
      capturedId = id;
    },
    hasPointerCapture: (id: number) => capturedId === id,
    releasePointerCapture: (id: number) => {
      if (capturedId === id) capturedId = null;
    },
    getCaptured: () => capturedId,
  };
  return el as unknown as SVGSVGElement & { getCaptured: () => number | null };
}

function ptr(
  pointerType: "touch" | "mouse",
  clientX: number,
  clientY = 80,
  pointerId = 1,
): PointerEvent {
  return { pointerType, clientX, clientY, pointerId, button: 0 } as unknown as PointerEvent;
}

describe("chart-scrubber (mobile hold/scrub + desktop hover + keyboard)", () => {
  const bounds = () => ({ viewWidth: 520, padLeft: 50, innerWidth: 450, count: 10 });

  it("maps clientX accurately to clamped data indices", () => {
    const rect = { left: 0, width: 520 };
    expect(clientXToChartIndex(0, rect, bounds())).toBe(0);
    expect(clientXToChartIndex(50, rect, bounds())).toBe(0);
    expect(clientXToChartIndex(275, rect, bounds())).toBe(5);
    expect(clientXToChartIndex(500, rect, bounds())).toBe(9);
    expect(clientXToChartIndex(600, rect, bounds())).toBe(9);
  });

  it("engages vertical crosshair & pointer capture when smartphone user holds stationary (~150ms)", async () => {
    let active: number | null = null;
    let pinned = false;
    let locked = false;
    const svg = fakeSvg();
    const ctrl = createChartScrubber(bounds, {
      onActiveChange: (i) => (active = i),
      onPinnedChange: (p) => (pinned = p),
      onScrubLockChange: (l) => (locked = l),
    });

    ctrl.handlePointerDown(ptr("touch", 275, 80, 7), svg);
    expect(locked).toBe(false);

    await new Promise((r) => setTimeout(r, 175));
    expect(locked).toBe(true);
    expect(pinned).toBe(true);
    expect(active).toBe(5);
    expect(svg.getCaptured()).toBe(7);

    // Touchmove while locked calls preventDefault so page does not wobble
    let prevented = false;
    ctrl.handleTouchMove({
      cancelable: true,
      preventDefault: () => {
        prevented = true;
      },
    } as unknown as TouchEvent);
    expect(prevented).toBe(true);

    // Dragging finger right updates crosshair live
    ctrl.handlePointerMove(ptr("touch", 450, 95, 7), svg);
    await new Promise((r) => setTimeout(r, 20));
    expect(active).toBe(8);

    // Lifting finger unlocks scroll while keeping last inspected point pinned
    ctrl.handlePointerUp(ptr("touch", 450, 95, 7), svg);
    expect(locked).toBe(false);
    expect(svg.getCaptured()).toBe(null);
    expect(pinned).toBe(true);
    expect(active).toBe(8);
    ctrl.destroy();
  });

  it("never hijacks native vertical page scroll when touch moves vertically", async () => {
    let active: number | null = null;
    let locked = false;
    const svg = fakeSvg();
    const ctrl = createChartScrubber(bounds, {
      onActiveChange: (i) => (active = i),
      onPinnedChange: () => {},
      onScrubLockChange: (l) => (locked = l),
    });

    ctrl.handlePointerDown(ptr("touch", 200, 80, 3), svg);
    ctrl.handlePointerMove(ptr("touch", 202, 108, 3), svg); // vertical scroll!

    await new Promise((r) => setTimeout(r, 175));
    expect(locked).toBe(false);
    expect(active).toBe(null);

    let prevented = false;
    ctrl.handleTouchMove({
      cancelable: true,
      preventDefault: () => {
        prevented = true;
      },
    } as unknown as TouchEvent);
    expect(prevented).toBe(false);
    ctrl.destroy();
  });

  it("locks immediately on horizontal touch drag and cleans up on pointercancel", () => {
    let active: number | null = null;
    let locked = false;
    const svg = fakeSvg();
    const ctrl = createChartScrubber(bounds, {
      onActiveChange: (i) => (active = i),
      onPinnedChange: () => {},
      onScrubLockChange: (l) => (locked = l),
    });

    ctrl.handlePointerDown(ptr("touch", 150, 80, 4), svg);
    ctrl.handlePointerMove(ptr("touch", 172, 82, 4), svg);
    expect(locked).toBe(true);
    expect(active).not.toBe(null);

    ctrl.handlePointerCancel(ptr("touch", 172, 82, 4), svg);
    expect(locked).toBe(false);
    expect(svg.getCaptured()).toBe(null);
    ctrl.destroy();
  });

  it("supports quick touch tap-to-pin toggle and keyboard arrow stepping", () => {
    let active: number | null = null;
    let pinned = false;
    const svg = fakeSvg();
    const ctrl = createChartScrubber(bounds, {
      onActiveChange: (i) => (active = i),
      onPinnedChange: (p) => (pinned = p),
      onScrubLockChange: () => {},
    });

    // Quick tap pins point
    ctrl.handlePointerDown(ptr("touch", 275, 80, 9), svg);
    ctrl.handlePointerUp(ptr("touch", 275, 80, 9), svg);
    expect(pinned).toBe(true);
    expect(active).toBe(5);

    // Keyboard stepping
    ctrl.handleKeyDown({ key: "ArrowRight", preventDefault: () => {} } as unknown as KeyboardEvent);
    expect(active).toBe(6);
    ctrl.handleKeyDown({ key: "Home", preventDefault: () => {} } as unknown as KeyboardEvent);
    expect(active).toBe(0);
    ctrl.handleKeyDown({ key: "Escape", preventDefault: () => {} } as unknown as KeyboardEvent);
    expect(active).toBe(null);
    expect(pinned).toBe(false);
    ctrl.destroy();
  });
});
