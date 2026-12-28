import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { isReducedMotion } from '../../motion/config';
import { createLockOpalMaterial, createOpalMaterial } from './opalMaterial';

export type OpalModelId = 'folder' | 'lock' | 'shield';

export interface OpalSceneOptions {
  host: HTMLElement;
  canvasMount?: HTMLElement;
  modelId: OpalModelId;
  initialOpen?: boolean;
  initialUnlocked?: boolean;
  onReady?: () => void;
  onContextLost?: () => void;
}

export interface OpalSceneController {
  setOpen: (open: boolean) => void;
  setUnlocked: (unlocked: boolean) => void;
  pulseShield: () => void;
  dispose: () => void;
}

const loader = new GLTFLoader();
const glbCache = new Map<string, Promise<THREE.Group>>();

function loadGlbTemplate(name: string): Promise<THREE.Group> {
  const cached = glbCache.get(name);
  if (cached) return cached;

  const promise = loader
    .loadAsync(`assets/models/${name}.glb`)
    .then((gltf) => gltf.scene)
    .catch((err) => {
      glbCache.delete(name);
      throw err;
    });

  glbCache.set(name, promise);
  return promise;
}

function cloneWithOwnGeometries(template: THREE.Object3D): THREE.Group {
  const clone = template.clone(true) as THREE.Group;
  clone.traverse((obj) => {
    const mesh = obj as THREE.Mesh;
    if (mesh.isMesh && mesh.geometry) {
      mesh.geometry = mesh.geometry.clone();
    }
  });
  return clone;
}

function disposeSceneResources(root: THREE.Object3D): void {
  root.traverse((obj) => {
    const mesh = obj as THREE.Mesh;
    if (!mesh.isMesh) return;
    if (mesh.geometry) {
      mesh.geometry.dispose();
    }
    const materials = Array.isArray(mesh.material)
      ? mesh.material
      : [mesh.material];
    for (const mat of materials) {
      if (!mat) continue;
      for (const value of Object.values(mat)) {
        if (value && typeof value === 'object' && 'isTexture' in value) {
          (value as THREE.Texture).dispose();
        }
      }
      mat.dispose();
    }
  });
}

function createNoopController(): OpalSceneController {
  return {
    setOpen: () => {},
    setUnlocked: () => {},
    pulseShield: () => {},
    dispose: () => {},
  };
}

const HERO_ITEM_SPECS: ReadonlyArray<
  readonly [string, number, number, number, number, number]
> = [
  ['video', -1.52, 1.09, -0.19, 0.78, 0.22],
  ['pdf', -0.31, 1.6, -0.15, 0.73, -0.11],
  ['image', 1.17, 1.16, 0.19, 0.73, -0.22],
  ['audio', -0.54, 0.51, 0.47, 0.63, 0.09],
  ['download', 2.02, 0.03, 0.75, 0.48, -0.18],
];

const BADGE_POLYGONS: ReadonlyArray<ReadonlyArray<readonly [number, number]>> =
  [
    [
      [0, 0.25],
      [0.31, 0.42],
      [0.31, -0.2],
      [0, -0.38],
    ],
    [
      [0, -0.38],
      [-0.35, -0.2],
      [-0.12, -0.06],
      [0, -0.13],
    ],
  ];

export async function mountOpalScene(
  options: OpalSceneOptions
): Promise<OpalSceneController> {
  const {
    host,
    canvasMount = host,
    modelId,
    initialOpen = true,
    initialUnlocked = false,
    onReady,
    onContextLost,
  } = options;

  const isHero = modelId === 'folder';
  const isLock = modelId === 'lock';
  const isShield = modelId === 'shield';
  const reduced = isReducedMotion();

  let disposed = false;

  const renderer = new THREE.WebGLRenderer({
    alpha: true,
    antialias: true,
    powerPreference: 'low-power',
    preserveDrawingBuffer: true,
  });
  // Opal shaders write display-ready colors directly; disable tone mapping so colors stay vivid
  renderer.toneMapping = THREE.NoToneMapping;

  const canvas = renderer.domElement;
  canvas.className = 'glass-3d-canvas';
  canvas.setAttribute('aria-hidden', 'true');

  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(isLock ? 28 : 30, 1, 0.1, 50);
  camera.position.z = isHero ? 11.3 : isLock ? 8.35 : 5.9;

  const root = new THREE.Group();
  scene.add(root);

  // Load required GLB(s)
  const baseTemplate = await loadGlbTemplate(modelId);
  if (disposed) {
    renderer.dispose();
    return createNoopController();
  }

  let hinge: THREE.Group | null = null;
  let lockHook: THREE.Group | null = null;
  let lockRoot: THREE.Object3D | null = null;
  const heroItems: Array<{
    model: THREE.Group;
    x: number;
    y: number;
    z: number;
    s: number;
    r: number;
  }> = [];

  if (isLock) {
    const templateRoot = baseTemplate.children[0] ?? baseTemplate;
    const cloned = cloneWithOwnGeometries(templateRoot);
    root.add(cloned);
    lockRoot = cloned;

    lockHook = new THREE.Group();
    lockHook.position.x = 0.6;
    cloned.add(lockHook);

    for (const child of [...cloned.children]) {
      const mesh = child as THREE.Mesh;
      if (!mesh.isMesh) continue;
      const isArch = mesh.name !== 'Crystal';
      if (isArch) {
        lockHook.attach(mesh);
      }
      mesh.material = createLockOpalMaterial(isArch);
    }

    cloned.rotation.set(-0.13, -0.3, -0.245);
  } else {
    const base = cloneWithOwnGeometries(baseTemplate);
    root.add(base);

    if (isHero) {
      base.position.y = -0.96;
      const front = base.getObjectByName('Front');
      if (front && base.children[0]) {
        hinge = new THREE.Group();
        base.children[0].add(hinge);
        hinge.position.set(0, -1.22, 0.27);
        hinge.add(front);
        front.position.set(0, 0.94, 0);

        const badge = new THREE.Group();
        for (const pts of BADGE_POLYGONS) {
          const shape = new THREE.Shape(
            pts.map(([px, py]) => new THREE.Vector2(px, py))
          );
          const geo = new THREE.ExtrudeGeometry(shape, {
            depth: 0.012,
            bevelSize: 0.008,
            bevelThickness: 0.008,
            bevelSegments: 2,
          });
          const badgeMesh = new THREE.Mesh(geo);
          badge.add(badgeMesh);
        }
        badge.position.set(0, 0, 0.136);
        front.add(badge);
      }

      const loadedItems = await Promise.all(
        HERO_ITEM_SPECS.map(async ([name, x, y, z, s, r]) => {
          const tmpl = await loadGlbTemplate(name);
          return { tmpl, x, y, z, s, r };
        })
      );
      if (disposed) {
        disposeSceneResources(scene);
        renderer.dispose();
        return createNoopController();
      }

      for (const item of loadedItems) {
        const model = cloneWithOwnGeometries(item.tmpl);
        root.add(model);
        heroItems.push({
          model,
          x: item.x,
          y: item.y,
          z: item.z,
          s: item.s,
          r: item.r,
        });
      }
    }

    // Apply Opal shader to all meshes (including unnamed badge meshes -> pearl)
    root.traverse((obj) => {
      const mesh = obj as THREE.Mesh;
      if (mesh.isMesh) {
        mesh.material = createOpalMaterial(mesh);
      }
    });
  }

  // Animation & interaction state (Frame 1 matches reference PNGs immediately)
  let pointerX = 0;
  let pointerY = 0;
  let openTarget = isHero ? initialOpen : isLock ? initialUnlocked : true;
  let t = openTarget ? 1 : 0;
  let rotY = isHero ? -0.26 : isLock ? -0.3 : -0.33;
  let rotX = isLock ? -0.13 : -0.12;
  let shieldPulseOffset = 0;

  let rafId = 0;
  let inViewport = true;

  const updateSize = () => {
    const rect = host.getBoundingClientRect();
    const cssW = Math.max(1, Math.round(rect.width || host.clientWidth || 320));
    const cssH = Math.max(
      1,
      Math.round(rect.height || host.clientHeight || cssW)
    );
    const maxDpr = window.innerWidth < 768 ? 1.5 : 2;
    const dpr = Math.min(maxDpr, window.devicePixelRatio || 1);
    const maxDim = isLock ? 1152 : 1200;
    const scale = Math.min(dpr, maxDim / Math.max(cssW, cssH));

    renderer.setSize(
      Math.max(1, Math.round(cssW * scale)),
      Math.max(1, Math.round(cssH * scale)),
      false
    );
    camera.aspect = cssW / cssH;
    camera.updateProjectionMatrix();
  };

  const applyTransforms = (step: number) => {
    const targetT = openTarget ? 1 : 0;

    if (isLock && lockRoot && lockHook) {
      const targetY = -0.3 + pointerX;
      const targetX = -0.13 + pointerY;

      t += (targetT - t) * step;
      rotY += (targetY - rotY) * step;
      rotX += (targetX - rotX) * step;

      lockHook.position.y = 0.39 * Math.min(1, t * 1.45);
      lockHook.rotation.y = Math.max(0, t - 0.58) * 1.62;
      lockRoot.position.y = -0.05 - 0.19 * t;
      lockRoot.rotation.set(rotX, rotY, -0.245);

      return (
        Math.abs(targetT - t) +
        Math.abs(targetY - rotY) +
        Math.abs(targetX - rotX)
      );
    }

    const baseRotY = isHero ? -0.26 : -0.33;
    const targetY = baseRotY + pointerX + shieldPulseOffset;
    const targetX = -0.12 + pointerY;

    rotY += (targetY - rotY) * step;
    rotX += (targetX - rotX) * step;
    t += (targetT - t) * step;
    shieldPulseOffset *= 1 - step * 0.6;
    if (Math.abs(shieldPulseOffset) < 0.001) shieldPulseOffset = 0;

    root.rotation.set(rotX, rotY, isHero ? -0.091 : isShield ? -0.14 : 0.13);

    if (isHero) {
      if (hinge) {
        hinge.rotation.x = 0.09 + 0.49 * t;
      }
      root.position.y = 0.73 * (1 - t);
      heroItems.forEach(({ model, x, y, z, s, r }, i) => {
        const q = THREE.MathUtils.clamp(t * 1.17 - 0.04 * i, 0, 1);
        model.position.set(x * q, -0.94 * (1 - q) + y * q, z * q);
        model.rotation.set(0.09 * Math.cos(i), 0.22 * Math.sin(i) + 0.24, r * q);
        model.scale.setScalar(Math.max(0.001, s * q));
      });
    }

    return (
      Math.abs(targetY - rotY) +
      Math.abs(targetX - rotX) +
      Math.abs(targetT - t) +
      Math.abs(shieldPulseOffset)
    );
  };

  const renderFrame = () => {
    rafId = 0;
    if (disposed || !inViewport || document.hidden) return;

    const k = reduced ? 1 : isLock ? 0.14 : 0.145;
    const remaining = applyTransforms(k);
    renderer.render(scene, camera);

    if (remaining > 0.001) {
      requestRender();
    }
  };

  const requestRender = () => {
    if (disposed || !inViewport || document.hidden || rafId !== 0) return;
    rafId = window.requestAnimationFrame(renderFrame);
  };

  const cancelRender = () => {
    if (rafId !== 0) {
      window.cancelAnimationFrame(rafId);
      rafId = 0;
    }
  };

  // Pointer follow
  const onPointerMove = (e: PointerEvent) => {
    if (reduced || e.pointerType === 'touch') return;
    const b = host.getBoundingClientRect();
    if (!b.width || !b.height) return;
    if (isLock) {
      pointerX = ((e.clientX - b.left) / b.width - 0.5) * 1.45;
      pointerY = ((e.clientY - b.top) / b.height - 0.5) * 0.8;
    } else {
      pointerX = ((e.clientX - b.left) / b.width - 0.5) * 1.1;
      pointerY = ((e.clientY - b.top) / b.height - 0.5) * 0.64;
    }
    requestRender();
  };

  const onPointerLeave = () => {
    pointerX = 0;
    pointerY = 0;
    requestRender();
  };

  const onVisibilityChange = () => {
    if (document.hidden) {
      cancelRender();
    } else if (inViewport) {
      requestRender();
    }
  };

  const onContextLostEvent = (event: Event) => {
    event.preventDefault();
    cancelRender();
    onContextLost?.();
  };

  host.addEventListener('pointermove', onPointerMove, { passive: true });
  host.addEventListener('pointerleave', onPointerLeave, { passive: true });
  document.addEventListener('visibilitychange', onVisibilityChange);
  canvas.addEventListener('webglcontextlost', onContextLostEvent);

  const resizeObserver = new ResizeObserver(() => {
    if (disposed) return;
    updateSize();
    if (inViewport && !document.hidden) {
      applyTransforms(1);
      renderer.render(scene, camera);
    }
  });
  resizeObserver.observe(host);

  const intersectionObserver = new IntersectionObserver(
    (entries) => {
      const visible = entries.some((entry) => entry.isIntersecting);
      inViewport = visible;
      if (!visible) {
        cancelRender();
      } else if (!document.hidden) {
        requestRender();
      }
    },
    { threshold: 0 }
  );
  intersectionObserver.observe(host);

  // Render exact Frame 1 synchronously BEFORE mounting canvas & dismissing poster
  updateSize();
  applyTransforms(1);
  renderer.render(scene, camera);
  host.setAttribute('data-3d-ready', 'true');
  canvasMount.appendChild(canvas);
  onReady?.();

  return {
    setOpen(open: boolean) {
      if (!isHero) return;
      openTarget = open;
      requestRender();
    },
    setUnlocked(unlocked: boolean) {
      if (!isLock) return;
      openTarget = unlocked;
      requestRender();
    },
    pulseShield() {
      if (!isShield || reduced) return;
      shieldPulseOffset = 0.24;
      requestRender();
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      cancelRender();
      resizeObserver.disconnect();
      intersectionObserver.disconnect();
      host.removeEventListener('pointermove', onPointerMove);
      host.removeEventListener('pointerleave', onPointerLeave);
      document.removeEventListener('visibilitychange', onVisibilityChange);
      canvas.removeEventListener('webglcontextlost', onContextLostEvent);
      disposeSceneResources(scene);
      renderer.dispose();
      host.setAttribute('data-3d-ready', 'false');
      if (canvas.parentNode === canvasMount) {
        canvasMount.removeChild(canvas);
      }
    },
  };
}
