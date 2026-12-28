import { useEffect, useRef, useState, type ReactNode } from 'react';
import { TOOLS_DEMO } from '../../data/content';
import { usePrefersReducedMotion } from '../../hooks/useMotion';
import { shouldEnable3D } from '../../motion/config';
import type { OpalModelId, OpalSceneController } from './opalScene';

export interface GlassObject3DProps {
  model: OpalModelId;
  className?: string;
  /** Folder open/close state (for model="folder") */
  isOpen?: boolean;
  /** Padlock unlock state (for model="lock") */
  isUnlocked?: boolean;
  /** Increment to trigger a subtle motion pulse (for model="shield") */
  pulseSignal?: number;
  /** Expose separate folder and tool buttons for keyboard and pointer input */
  interactive?: boolean;
  ariaLabel?: string;
  ariaExpanded?: boolean;
  onSelectTool?: (index: number) => void;
  onToggle?: () => void;
  /** WebP poster shown ONLY until the first WebGL frame is rendered (or when fallback is active) */
  children: ReactNode;
}

export function GlassObject3D({
  model,
  className = '',
  isOpen = true,
  isUnlocked = false,
  pulseSignal = 0,
  interactive = false,
  ariaLabel,
  ariaExpanded,
  onToggle,
  onSelectTool,
  children,
}: GlassObject3DProps) {
  const hostRef = useRef<HTMLElement | null>(null);
  const canvasSlotRef = useRef<HTMLSpanElement | null>(null);
  const controllerRef = useRef<OpalSceneController | null>(null);
  const [ready3D, setReady3D] = useState(false);
  const [flatFallback, setFlatFallback] = useState(false);

  const reduced = usePrefersReducedMotion();
  const latestOpen = useRef(isOpen);
  latestOpen.current = isOpen;

  // Lazy-load Three.js & GLB when approaching the viewport (or immediately for Hero)
  useEffect(() => {
    if (flatFallback || reduced || !shouldEnable3D()) return;
    const host = hostRef.current;
    const canvasMount = canvasSlotRef.current;
    if (!host || !canvasMount) {
      setFlatFallback(true);
      return;
    }

    let cancelled = false;

    const startScene = async () => {
      try {
        const { mountOpalScene } = await import('./opalScene');
        if (cancelled) return;
        const controller = await mountOpalScene({
          host,
          canvasMount,
          modelId: model,
          initialOpen: latestOpen.current,
          initialUnlocked: isUnlocked,
          onReady: () => {
            if (!cancelled) setReady3D(true);
          },
          onContextLost: () => {
            if (!cancelled) {
              setReady3D(false);
              setFlatFallback(true);
            }
          },
        });
        if (cancelled) {
          controller.dispose();
          return;
        }
        controllerRef.current = controller;
        controller.setOpen(latestOpen.current);
      } catch {
        if (!cancelled) {
          setReady3D(false);
          setFlatFallback(true);
        }
      }
    };

    if (model === 'folder' || typeof IntersectionObserver === 'undefined') {
      void startScene();
      return () => {
        cancelled = true;
        controllerRef.current?.dispose();
        controllerRef.current = null;
        setReady3D(false);
      };
    }

    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) {
          observer.disconnect();
          void startScene();
        }
      },
      { rootMargin: '260px 0px' }
    );

    observer.observe(host);

    return () => {
      cancelled = true;
      observer.disconnect();
      controllerRef.current?.dispose();
      controllerRef.current = null;
      setReady3D(false);
    };
    // Mount once per model/fallback mode; dynamic state syncs via effects below
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [model, flatFallback, reduced]);

  useEffect(() => {
    controllerRef.current?.setOpen(isOpen);
  }, [isOpen]);

  useEffect(() => {
    controllerRef.current?.setUnlocked(isUnlocked);
  }, [isUnlocked]);

  useEffect(() => {
    if (pulseSignal > 0) {
      controllerRef.current?.pulseShield();
    }
  }, [pulseSignal]);

  const stateClasses = [
    'glass-3d-host',
    `glass-3d-${model}`,
    ready3D ? 'is-3d-ready' : '',
    flatFallback || reduced ? 'is-flat-mode' : '',
    model === 'folder' && !isOpen ? 'is-closed' : '',
    className,
  ]
    .filter(Boolean)
    .join(' ');

  const content = (
    <>
      <span
        ref={canvasSlotRef}
        className="glass-3d-canvas-slot"
        aria-hidden="true"
      />
      {!ready3D && <span className="glass-poster-layer">{children}</span>}
    </>
  );

  return (
    <div
      ref={(el) => {
        hostRef.current = el;
      }}
      className={stateClasses}
      data-3d-ready={ready3D ? 'true' : 'false'}
    >
      {content}
      {interactive && (
        <>
          <button
            className="folder-body"
            type="button"
            aria-label={ariaLabel}
            aria-expanded={ariaExpanded}
            onClick={onToggle}
          />
          {TOOLS_DEMO.map((tool, index) => (
            <button
              key={tool.id}
              type="button"
              className="folder-tool"
              hidden={!isOpen}
              data-tool={tool.id}
              aria-label={tool.name}
              onClick={() => onSelectTool?.(index)}
            />
          ))}
        </>
      )}
    </div>
  );
}
