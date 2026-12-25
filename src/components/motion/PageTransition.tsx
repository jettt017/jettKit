import { useEffect, useRef } from "react";

interface PageTransitionProps {
  routeKey: string;
  reducedMotion: boolean;
  children: React.ReactNode;
}

/**
 * Smooth content-area page transition (110 + 190 ms pattern).
 * Keeps the sidebar stationary and animates only the content panel with
 * GPU-friendly transform & opacity. Under Reduced Motion, renders immediately.
 */
export function PageTransition({
  routeKey,
  reducedMotion,
  children,
}: PageTransitionProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const firstRenderRef = useRef(true);

  useEffect(() => {
    if (firstRenderRef.current) {
      firstRenderRef.current = false;
      return;
    }
    if (reducedMotion) return;

    const el = containerRef.current;
    if (!el || typeof el.animate !== "function") return;

    const anim = el.animate(
      [
        { opacity: 0, transform: "translate3d(12px, 0, 0)" },
        { opacity: 1, transform: "translate3d(0, 0, 0)" },
      ],
      {
        duration: 190,
        easing: "cubic-bezier(.2,.8,.2,1)",
        fill: "both",
      }
    );

    return () => anim.cancel();
  }, [routeKey, reducedMotion]);

  return (
    <div ref={containerRef} className="w-full">
      {children}
    </div>
  );
}
