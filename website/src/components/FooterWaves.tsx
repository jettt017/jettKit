import { useEffect, useRef } from 'react';

export function FooterWaves({ paused }: { paused: boolean }) {
  const ref = useRef<HTMLCanvasElement>(null);
  const time = useRef(0);
  useEffect(() => {
    const canvas = ref.current!;
    const footer = canvas.parentElement!;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    let width = 0, height = 0, span = 0, frame = 0, last = 0;
    let visible = false, inside = false;
    let x = 0, y = 0, strength = 0;

    const paint = () => {
      const t = time.current;
      ctx.clearRect(0, 0, width, height);
      const small = width <= 720;
      const unit = Math.max(2, Math.min(5, span / 42));
      const lines = small ? 3 : 6;
      for (let side = 0; side < 2; side++) {
        for (let j = 0; j < lines; j++) {
          const seed = j * 2.73 + side * 1.76;
          const length = (small ? 156 : height * .86) * [.73,1,.85,.58,.45,.3][j]
            * (.96 + .04 * Math.sin(seed + t));
          const count = Math.ceil(length / unit);
          for (let k = 0; k < count; k++) {
            const u = k / count;
            const row = height + unit - k * unit;
            const offset = span * (.025 + .85*j/lines + .063*Math.sin(9*u+t+seed)
              + .045*Math.sin(4*u-t+seed) - .055*u);
            const hue = (side ? 282 : 169) + 55*Math.sin(3*u+t+seed*.3) + j*9;
            const spread = unit * (.87 + .36*Math.cos(8*u+t+seed));
            const fade = (1-u)**.42 * (.8 + .2*Math.sin(13*u-2*t+seed));
            for (let l = -3; l <= 3; l++) {
              const noise = Math.sin(83*k+37*l+j*42)*43758.54 % 1;
              if (Math.abs(l) >= 2 && noise < .04) continue;
              const edge = offset + spread*l;
              let col = side ? width-edge : edge;
              const dx = col-x, dy = row-y;
              const force = strength * Math.max(0, 1-(dx*dx+dy*dy)/22500)**2;
              col += force * (dx*.32 + 8*Math.sin(14*u+t));
              const alpha = fade * (1.14+.22*noise) * (1-Math.abs(l)*.27);
              ctx.fillStyle = `hsla(${hue+6*l+force*38},88%,${62+4*l}%,${Math.min(.97,alpha*(1+force))})`;
              ctx.fillRect(Math.round(col/unit)*unit, Math.round(row/unit)*unit, unit*.9, unit*.9);
            }
          }
        }
      }
    };

    const loop = (now: number) => {
      frame = requestAnimationFrame(loop);
      // Match the reference's slower pixel motion without redrawing at display refresh rate.
      if (now-last < 32) return;
      time.current += Math.min(55, now-last)*.00085;
      last = now;
      strength += (Number(inside)-strength)*.16;
      paint();
    };
    const sync = () => {
      cancelAnimationFrame(frame);
      if (!visible || document.hidden) return;
      paint();
      if (!paused) frame = requestAnimationFrame(loop);
    };
    const resize = new ResizeObserver(() => {
      width = footer.clientWidth;
      height = footer.clientHeight;
      span = width <= 720 ? width*.155 : Math.min(360, (width-footer.querySelector('.footer-inner')!.clientWidth)*.49);
      const ratio = Math.min(2, window.devicePixelRatio);
      canvas.width = width*ratio;
      canvas.height = height*ratio;
      ctx.setTransform(ratio,0,0,ratio,0,0);
      sync();
    });
    const observer = new IntersectionObserver(([entry]) => {
      visible = entry.isIntersecting;
      sync();
    });
    const move = (event: PointerEvent) => {
      if (event.pointerType === 'touch' || paused) return;
      inside = true;
      x = event.clientX;
      y = event.clientY-footer.getBoundingClientRect().top;
    };
    const leave = () => { inside = false; };
    resize.observe(footer);
    observer.observe(footer);
    footer.addEventListener('pointermove', move);
    footer.addEventListener('pointerleave', leave);
    document.addEventListener('visibilitychange', sync);
    return () => {
      resize.disconnect();
      observer.disconnect();
      cancelAnimationFrame(frame);
      footer.removeEventListener('pointermove', move);
      footer.removeEventListener('pointerleave', leave);
      document.removeEventListener('visibilitychange', sync);
    };
  }, [paused]);

  return <canvas ref={ref} aria-hidden="true" />;
}
