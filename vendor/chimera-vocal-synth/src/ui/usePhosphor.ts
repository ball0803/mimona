import { useEffect, useRef } from "react";
import { Glow } from "./render/vector.ts";
import { cssScale, type CanvasFrame } from "./useCanvas.ts";
import { activity, isActive, onWake } from "./frameGate.ts";

/**
 * Canvas for a vector-display screen: devicePixelRatio scaling (capped at 2), resize observer,
 * a rAF loop that clears to black, calls draw() in CSS pixels, then adds the glow.
 *
 * THE LOOP DRAWS ONLY WHILE A FRAME CAN SHOW SOMETHING NEW: while the app is active, and for as
 * long as `awake` says the view itself is still changing. At rest it stops asking for frames, so a
 * screen of still pictures costs nothing. A view that animates off the clock passes `awake`.
 */
export function usePhosphor(
  draw: (f: CanvasFrame) => void,
  opts: { sigma?: number; alpha?: number; awake?: (now: number) => boolean } = {},
) {
  const ref = useRef<HTMLCanvasElement>(null);
  const drawRef = useRef(draw);
  drawRef.current = draw;
  const awakeRef = useRef(opts.awake);
  awakeRef.current = opts.awake;
  const { sigma, alpha } = opts;
  // this component re-rendered, so what it draws may have changed even if the store did not
  useEffect(() => {
    activity();
  });
  useEffect(() => {
    const canvas = ref.current;
    // a component that renders nothing on its first pass has no canvas to draw on yet
    if (!canvas) return;
    const ctx = canvas.getContext("2d")!;
    const glow = new Glow(sigma, alpha);
    let w = 0, h = 0, dpr = 1;
    let dirty = true;
    let shown = true;
    const fit = () => {
      const r = canvas.getBoundingClientRect();
      dpr = Math.min(2, window.devicePixelRatio || 1);
      w = r.width;
      h = r.height;
      canvas.width = Math.max(1, Math.round(w * dpr));
      canvas.height = Math.max(1, Math.round(h * dpr));
      dirty = true;
    };
    const ro = new ResizeObserver(fit);
    ro.observe(canvas);
    let raf = 0;
    let last = performance.now();
    const loop = (now: number) => {
      raf = 0;
      const dt = Math.min(0.05, (now - last) / 1000);
      last = now;
      // a window moved to a display with another scale changes DPR without a resize
      if (Math.min(2, window.devicePixelRatio || 1) !== dpr) fit();
      const wants = dirty || isActive(now) || (awakeRef.current?.(now) ?? false);
      if (shown && w > 0 && h > 0 && wants) {
        ctx.setTransform(1, 0, 0, 1, 0, 0);
        ctx.globalCompositeOperation = "source-over";
        ctx.globalAlpha = 1;
        ctx.fillStyle = "#000";
        ctx.fillRect(0, 0, canvas.width, canvas.height);
        cssScale(ctx, w, h);
        drawRef.current({ ctx, w, h, dpr, dt, now });
        glow.apply(canvas, ctx, dpr);
        dirty = false;
      }
      if (shown && wants) raf = requestAnimationFrame(loop);
    };
    const wake = () => {
      dirty = true;
      if (!raf) raf = requestAnimationFrame(loop);
    };
    // a canvas scrolled out of view is not drawn at all, and draws as soon as it is back
    const io = new IntersectionObserver((entries) => {
      shown = entries[entries.length - 1].isIntersecting;
      if (shown) wake();
    });
    io.observe(canvas);
    const off = onWake(wake);
    raf = requestAnimationFrame(loop);
    return () => {
      cancelAnimationFrame(raf);
      off();
      io.disconnect();
      ro.disconnect();
    };
  }, [sigma, alpha]);
  return ref;
}
