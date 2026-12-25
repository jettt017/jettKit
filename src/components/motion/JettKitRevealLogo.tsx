import type { CSSProperties } from "react";

interface JettKitRevealLogoProps {
  animated?: boolean;
  durationMs?: number;
  className?: string;
  style?: CSSProperties;
}

/**
 * Inline JettKit geometric logo derived from src/assets/motion/jettkit-reveal.svg.
 * Uses currentColor so it adapts cleanly to app Light/Dark themes independent of OS theme.
 */
export function JettKitRevealLogo({
  animated = false,
  durationMs = 550,
  className = "",
  style,
}: JettKitRevealLogoProps) {
  const inlineStyle: CSSProperties = {
    overflow: "visible",
    ...(animated ? ({ "--jk-time": `${durationMs}ms` } as CSSProperties) : {}),
    ...style,
  };

  return (
    <svg
      className={`${animated ? "jk-reveal" : ""} ${className}`.trim()}
      style={inlineStyle}
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 40 44"
      fill="currentColor"
      role="img"
      aria-label="JettKit"
    >
      <path d="M21 9 37 1v28q0 4-4 6l-12 6Z" />
      <path d="M3 34 15 27l14 10-8 4q-3 1-6 0Z" opacity="0.84" />
      <path d="M15 27l6 2v12Z" opacity="0.36" />
    </svg>
  );
}
