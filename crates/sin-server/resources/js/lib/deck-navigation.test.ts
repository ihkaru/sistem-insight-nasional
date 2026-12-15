import { describe, expect, it } from "bun:test";
import {
  computeSlideFit,
  createDeckWheelHandler,
  resolveDeckKeyAction,
  resolveDeckSwipeAction,
} from "./deck-navigation";

describe("deck-navigation strict horizontal controls", () => {
  it("computes auto-fit scale 1 when content fits and scales down proportionally without clipping", () => {
    expect(computeSlideFit(1000, 500, 1100, 600)).toEqual({
      scale: 1,
      scaledWidth: 1000,
      scaledHeight: 500,
    });
    const fit = computeSlideFit(1000, 800, 1000, 600);
    expect(fit.scale).toBeCloseTo(0.75, 2);
    expect(fit.scaledHeight).toBeLessThanOrEqual(600);
    expect(fit.scaledWidth).toBeLessThanOrEqual(1000);
    const extreme = computeSlideFit(360, 2000, 360, 600);
    expect(extreme.scale).toBeCloseTo(0.3, 2);
    expect(computeSlideFit(0, 0, 1000, 600).scale).toBe(1);
  });
  it("blocks vertical arrow keys and maps horizontal arrows to prev/next", () => {
    expect(resolveDeckKeyAction("ArrowRight", false)).toBe("next");
    expect(resolveDeckKeyAction("ArrowLeft", false)).toBe("prev");
    expect(resolveDeckKeyAction("ArrowDown", false)).toBe("block");
    expect(resolveDeckKeyAction("ArrowUp", false)).toBe("block");
    expect(resolveDeckKeyAction(" ", false)).toBe("next");
    expect(resolveDeckKeyAction("p", true)).toBeNull();
    expect(resolveDeckKeyAction("p", false)).toBe("notes");
  });

  it("flips slides strictly on horizontal swipes and ignores vertical gestures", () => {
    expect(resolveDeckSwipeAction(-80, 12)).toBe("next");
    expect(resolveDeckSwipeAction(80, -10)).toBe("prev");
    expect(resolveDeckSwipeAction(20, 140)).toBeNull();
    expect(resolveDeckSwipeAction(-30, 5)).toBeNull();
  });

  it("converts wheel events to horizontal slide steps with cooldown and prevents vertical scroll", () => {
    const calls: string[] = [];
    let now = 1000;
    const onWheel = createDeckWheelHandler({
      isBlocked: () => false,
      onNext: () => calls.push("next"),
      onPrev: () => calls.push("prev"),
      now: () => now,
      cooldownMs: 350,
      threshold: 40,
    });

    let prevented = 0;
    const ev = (deltaY: number, deltaX = 0) =>
      ({
        deltaX,
        deltaY,
        target: null,
        preventDefault: () => {
          prevented += 1;
        },
      }) as unknown as WheelEvent;

    onWheel(ev(60));
    onWheel(ev(60)); // still inside cooldown -> ignored, still prevented
    now = 1400;
    onWheel(ev(-55));
    expect(calls).toEqual(["next", "prev"]);
    expect(prevented).toBe(3);
  });
});
