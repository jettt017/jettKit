import {
  useEffect,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { shouldEnable3D } from '../../motion/config';
import type { GlassModelId, GlassSceneController } from './sceneEngine';

export interface GlassObject3DProps {
  model: GlassModelId;
  className?: string;
  /** Folder open/close state (for model="folder") */
  isOpen?: boolean;
  /** Padlock unlock state (for model="lock") */
  isUnlocked?: boolean;
  /** Increment to trigger a subtle checkmark pulse (for model="shield") */
  pulseSignal?: number;
  /** Makes the host an interactive accessible button (used for Hero folder) */
  interactive?: boolean;
  ariaLabel?: string;
  ariaExpanded?: boolean;
  onToggle?: () => void;
  /** Instant WebP fallback rendered first and kept if WebGL is unavailable */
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
  children,
}: GlassObject3DProps) {
  const hostRef = useRef<HTMLElement | null>(null);
  const controllerRef = useRef<GlassSceneController | null>(null);
  const [ready3D, setReady3D] = useState(false);
  const [flatFallback, setFlatFallback] = useState(() => !shouldEnable3D());

  // Lazy-load Three.js & GLB only when approaching the viewport
  useEffect(() => {
    if (flatFallback) return;
    const host = hostRef.current;
    if (!host || typeof IntersectionObserver === 'undefined') {
      setFlatFallback(true);
      return;
    }

    let cancelled = false;

    const startScene = async () => {
      try {
        const { mountGlassScene } = await import('./sceneEngine');
        if (cancelled) return;
        const controller = await mountGlassScene({
          host,
          modelId: model,
          initialOpen: isOpen,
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
      } catch {
        if (!cancelled) {
          setReady3D(false);
          setFlatFallback(true);
        }
      }
    };

    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) {
          observer.disconnect();
          void startScene();
        }
      },
      { rootMargin: '220px 0px' }
    );

    observer.observe(host);

    return () => {
      cancelled = true;
      observer.disconnect();
      controllerRef.current?.dispose();
      controllerRef.current = null;
      setReady3D(false);
    };
    // Intentionally mount once per model/fallback mode; dynamic state syncs via effects below
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [model, flatFallback]);

  useEffect(() => {
    controllerRef.current?.setOpen(isOpen);
  }, [isOpen]);

  useEffect(() => {
    controllerRef.current?.setUnlocked(isUnlocked);
  }, [isUnlocked]);

  useEffect(() => {
    if (pulseSignal > 0) {
      controllerRef.current?.pulseCheckmark();
    }
  }, [pulseSignal]);

  const stateClasses = [
    'glass-3d-host',
    `glass-3d-${model}`,
    ready3D ? 'is-3d-ready' : '',
    flatFallback ? 'is-flat-mode' : '',
    model === 'folder' && !isOpen ? 'is-closed' : '',
    className,
  ]
    .filter(Boolean)
    .join(' ');

  if (interactive) {
    return (
      <button
        ref={(el) => {
          hostRef.current = el;
        }}
        type="button"
        className={stateClasses}
        aria-label={ariaLabel}
        aria-expanded={ariaExpanded}
        onClick={onToggle}
      >
        {children}
      </button>
    );
  }

  return (
    <div
      ref={(el) => {
        hostRef.current = el;
      }}
      className={stateClasses}
    >
      {children}
    </div>
  );
}
