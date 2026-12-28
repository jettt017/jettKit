import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { RoomEnvironment } from 'three/examples/jsm/environments/RoomEnvironment.js';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import { ensureGsapPlugins } from '../../motion/gsapReveal';
import { isReducedMotion } from '../../motion/config';

export type GlassModelId = 'folder' | 'lock' | 'shield';

export interface GlassSceneOptions {
  host: HTMLElement;
  modelId: GlassModelId;
  initialOpen?: boolean;
  initialUnlocked?: boolean;
  onReady?: () => void;
  onContextLost?: () => void;
}

export interface GlassSceneController {
  setOpen: (open: boolean) => void;
  setUnlocked: (unlocked: boolean) => void;
  pulseCheckmark: () => void;
  dispose: () => void;
}

const loader = new GLTFLoader();
const modelCache = new Map<string, Promise<THREE.Group>>();

function loadModelTemplate(name: string): Promise<THREE.Group> {
  const existing = modelCache.get(name);
  if (existing) return existing;

  const promise = loader
    .loadAsync(`assets/models/${name}.glb`)
    .then((gltf) => gltf.scene)
    .catch((err) => {
      modelCache.delete(name);
      throw err;
    });

  modelCache.set(name, promise);
  return promise;
}

function cloneModelWithMaterials(template: THREE.Group): THREE.Group {
  const clone = template.clone(true);
  clone.traverse((obj) => {
    const mesh = obj as THREE.Mesh;
    if (!mesh.isMesh) return;
    if (Array.isArray(mesh.material)) {
      mesh.material = mesh.material.map((m) => tuneGlassMaterial(m.clone()));
    } else if (mesh.material) {
      mesh.material = tuneGlassMaterial(mesh.material.clone());
    }
  });
  return clone;
}

function tuneGlassMaterial(material: THREE.Material): THREE.Material {
  if ((material as THREE.MeshPhysicalMaterial).isMeshPhysicalMaterial) {
    const phys = material as THREE.MeshPhysicalMaterial;
    phys.transmission = 0;
    phys.envMapIntensity = 0.78;
    phys.iridescence = 0.68;
    phys.metalness = 0.18;
    phys.clearcoat = 1;
    phys.clearcoatRoughness = 0.08;
  }
  return material;
}

function disposeObjectMaterials(root: THREE.Object3D): void {
  root.traverse((obj) => {
    const mesh = obj as THREE.Mesh;
    if (!mesh.isMesh) return;
    if (mesh.userData.ownedGeometry && mesh.geometry) {
      mesh.geometry.dispose();
    }
    const mats = Array.isArray(mesh.material) ? mesh.material : [mesh.material];
    for (const mat of mats) {
      if (mat) mat.dispose();
    }
  });
}

const HERO_MEDIA_SPECS: ReadonlyArray<
  readonly [string, number, number, number, number, number]
> = [
  ['video', -1.52, 1.09, -0.19, 0.78, 0.22],
  ['pdf', -0.31, 1.6, -0.15, 0.73, -0.11],
  ['image', 1.17, 1.16, 0.19, 0.73, -0.22],
  ['audio', -0.54, 0.51, 0.47, 0.63, 0.09],
  ['download', 2.02, 0.03, 0.75, 0.48, -0.18],
];

export async function mountGlassScene(
  options: GlassSceneOptions
): Promise<GlassSceneController> {
  const {
    host,
    modelId,
    initialOpen = true,
    initialUnlocked = false,
    onReady,
    onContextLost,
  } = options;

  ensureGsapPlugins();

  const reduced = isReducedMotion();
  const isHero = modelId === 'folder';

  let disposed = false;

  const renderer = new THREE.WebGLRenderer({
    antialias: true,
    alpha: true,
    powerPreference: 'low-power',
  });
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.04;
  renderer.outputColorSpace = THREE.SRGBColorSpace;

  const maxDpr = window.innerWidth < 768 ? 1.5 : 1.75;
  renderer.setPixelRatio(Math.min(maxDpr, window.devicePixelRatio || 1));

  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(30, 1, 0.1, 50);
  const root = new THREE.Group();
  scene.add(root);

  const pmrem = new THREE.PMREMGenerator(renderer);
  const roomEnv = new RoomEnvironment();
  const envTarget = pmrem.fromScene(roomEnv, 0.04);
  scene.environment = envTarget.texture;
  scene.environmentIntensity = 0.8;
  pmrem.dispose();
  roomEnv.dispose();

  const keyLight = new THREE.DirectionalLight(0xfff7fc, 1.48);
  keyLight.position.set(-3, 5, 4);
  const hemiLight = new THREE.HemisphereLight(0xffffff, 0xbadeff, 1.06);
  const accentLight = new THREE.PointLight(0xeef6ff, 0.9, 14);
  accentLight.position.set(2.2, 1.8, 3.6);
  scene.add(keyLight, hemiLight, accentLight);

  // Load main model (+ hero media items in parallel)
  const baseTemplate = await loadModelTemplate(modelId);
  if (disposed) {
    envTarget.dispose();
    renderer.dispose();
    return createNoopController();
  }

  const base = cloneModelWithMaterials(baseTemplate);
  root.add(base);

  const openState = { v: reduced ? (initialOpen ? 1 : 0) : 0 };
  const unlockState = { v: initialUnlocked ? 1 : 0 };
  const checkPulse = { v: 0 };
  const scrollState = { p: 0 };

  let hinge: THREE.Group | null = null;
  let shackle: THREE.Object3D | null = null;
  let shackleBaseY = 0;
  const checkParts: Array<{ obj: THREE.Object3D; baseZ: number }> = [];
  const mediaItems: Array<{
    model: THREE.Group;
    x: number;
    y: number;
    z: number;
    s: number;
    r: number;
  }> = [];

  if (isHero) {
    base.position.y = -0.96;
    const front = base.getObjectByName('Front');
    if (front && base.children[0]) {
      hinge = new THREE.Group();
      base.children[0].add(hinge);
      hinge.position.set(0, -1.22, 0.27);
      hinge.add(front);
      front.position.set(0, 0.94, 0);

      // White JettKit geometric emblem on front glass flap
      const badge = new THREE.Group();
      const badgeMat = new THREE.MeshStandardMaterial({
        color: 0xffffff,
        roughness: 0.22,
        metalness: 0.05,
      });
      const polygons: ReadonlyArray<ReadonlyArray<readonly [number, number]>> = [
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
      for (const pts of polygons) {
        const shape = new THREE.Shape(pts.map(([px, py]) => new THREE.Vector2(px, py)));
        const geom = new THREE.ExtrudeGeometry(shape, {
          depth: 0.012,
          bevelSize: 0.008,
          bevelThickness: 0.008,
          bevelSegments: 2,
        });
        const badgeMesh = new THREE.Mesh(geom, badgeMat.clone());
        badgeMesh.userData.ownedGeometry = true;
        badge.add(badgeMesh);
      }
      badgeMat.dispose();
      badge.position.set(0, 0, 0.136);
      front.add(badge);
    }

    const loadedMedia = await Promise.all(
      HERO_MEDIA_SPECS.map(async ([name, x, y, z, s, r]) => {
        const tpl = await loadModelTemplate(name);
        return { tpl, x, y, z, s, r };
      })
    );

    if (disposed) {
      disposeObjectMaterials(root);
      envTarget.dispose();
      renderer.dispose();
      return createNoopController();
    }

    for (const item of loadedMedia) {
      const cloned = cloneModelWithMaterials(item.tpl);
      root.add(cloned);
      mediaItems.push({
        model: cloned,
        x: item.x,
        y: item.y,
        z: item.z,
        s: item.s,
        r: item.r,
      });
    }
  } else if (modelId === 'lock') {
    shackle = base.getObjectByName('Shackle') ?? null;
    if (shackle) {
      shackleBaseY = shackle.position.y;
    }
  } else if (modelId === 'shield') {
    base.traverse((obj) => {
      if (obj.name.startsWith('Check')) {
        checkParts.push({ obj, baseZ: obj.position.z });
      }
    });
  }

  let pointerX = 0;
  let pointerY = 0;
  let hovered = false;
  let isInView = true;
  let isTabVisible = typeof document === 'undefined' ? true : !document.hidden;
  let rafId = 0;

  const gsapCtx = gsap.context(() => {
    if (!reduced) {
      if (isHero && initialOpen) {
        gsap.to(openState, {
          v: 1,
          duration: 1.18,
          ease: 'power3.out',
        });
      }
      gsap.to(scrollState, {
        p: 1,
        ease: 'none',
        scrollTrigger: {
          trigger: host,
          start: isHero ? 'top top' : 'top bottom',
          end: 'bottom top',
          scrub: 0.55,
        },
      });
    }
  }, host);

  const onPointerMove = (e: PointerEvent) => {
    if (reduced || e.pointerType === 'touch') return;
    const rect = host.getBoundingClientRect();
    if (!rect.width || !rect.height) return;
    pointerX = (e.clientX - rect.left) / rect.width - 0.5;
    pointerY = (e.clientY - rect.top) / rect.height - 0.5;
    hovered = true;
  };

  const onPointerLeave = () => {
    pointerX = 0;
    pointerY = 0;
    hovered = false;
  };

  host.addEventListener('pointermove', onPointerMove, { passive: true });
  host.addEventListener('pointerleave', onPointerLeave);
  host.addEventListener('pointercancel', onPointerLeave);

  const renderFrame = (now: number) => {
    if (disposed) return;

    const time = reduced ? 0 : now / 1000;
    const p = openState.v;

    const baseRotY = isHero ? -0.3 : modelId === 'lock' ? -0.28 : -0.24;
    const targetRotY = baseRotY + pointerX * (isHero ? 1.15 : 0.95) + scrollState.p * 0.42;
    const targetRotX = -0.09 + pointerY * (isHero ? 0.68 : 0.58);

    root.rotation.y += (targetRotY - root.rotation.y) * 0.09;
    root.rotation.x += (targetRotX - root.rotation.x) * 0.1;
    root.rotation.z = isHero ? -0.07 : modelId === 'lock' ? -0.18 : 0.1;

    const floatAmp = isHero ? 0.048 : 0.055;
    root.position.y =
      floatAmp * Math.sin(time * 1.45) + (isHero ? 0.68 * (1 - p) : 0);

    // Dynamic specular accent light follows pointer subtly
    accentLight.position.x += (2.2 + pointerX * 4.5 - accentLight.position.x) * 0.1;
    accentLight.position.y += (1.8 - pointerY * 3.2 - accentLight.position.y) * 0.1;
    accentLight.intensity = hovered ? 1.35 : 0.9;

    if (isHero && hinge) {
      hinge.rotation.x = 0.09 + 0.52 * p;
      mediaItems.forEach(({ model, x, y, z, s, r }, i) => {
        const q = THREE.MathUtils.clamp(p * 1.17 - 0.04 * i, 0, 1);
        const bob = 0.075 * Math.sin(time * 1.8 + i);
        model.position.set(
          x * q,
          -0.94 * (1 - q) + (y + bob + scrollState.p * (i * 0.11 + 0.06)) * q,
          z * q
        );
        model.rotation.set(
          0.14 * Math.cos(i + time),
          0.22 * Math.sin(i + time) + 0.24,
          r * q
        );
        model.scale.setScalar(Math.max(0.001, s * q));
      });
    } else if (modelId === 'lock' && shackle) {
      const unlockOffset = unlockState.v * 0.24;
      shackle.position.y = shackleBaseY + unlockOffset + scrollState.p * 0.1;
      shackle.rotation.y = -unlockState.v * 0.24;
    } else if (modelId === 'shield' && checkParts.length > 0) {
      const subtleBreath = hovered ? 0.06 : 0.025 * (0.5 + 0.5 * Math.sin(time * 2.2));
      const boost = checkPulse.v * 0.1 + subtleBreath;
      for (const part of checkParts) {
        part.obj.position.z = part.baseZ + boost;
      }
    }

    renderer.render(scene, camera);

    if (isInView && isTabVisible && !reduced && !disposed) {
      rafId = window.requestAnimationFrame(renderFrame);
    } else {
      rafId = 0;
    }
  };

  const ensureLoopRunning = () => {
    if (disposed || reduced) return;
    if (isInView && isTabVisible && rafId === 0) {
      rafId = window.requestAnimationFrame(renderFrame);
    }
  };

  const stopLoop = () => {
    if (rafId !== 0) {
      window.cancelAnimationFrame(rafId);
      rafId = 0;
    }
  };

  const resize = () => {
    if (disposed) return;
    const w = Math.max(1, host.clientWidth);
    const h = Math.max(1, host.clientHeight);
    camera.aspect = w / h;
    camera.position.z = isHero ? Math.max(10.5, 11.4 / camera.aspect) : 6.6;
    camera.updateProjectionMatrix();
    const dpr = Math.min(window.innerWidth < 768 ? 1.5 : 1.75, window.devicePixelRatio || 1);
    renderer.setPixelRatio(dpr);
    renderer.setSize(w, h, false);
    renderer.render(scene, camera);
  };

  const resizeObserver = new ResizeObserver(resize);
  resizeObserver.observe(host);

  const intersectionObserver = new IntersectionObserver(
    (entries) => {
      const entry = entries[0];
      if (!entry) return;
      isInView = entry.isIntersecting;
      if (isInView && isTabVisible) {
        ensureLoopRunning();
      } else {
        stopLoop();
      }
    },
    { threshold: 0.01 }
  );
  intersectionObserver.observe(host);

  const onVisibilityChange = () => {
    isTabVisible = !document.hidden;
    if (isTabVisible && isInView) {
      ensureLoopRunning();
    } else {
      stopLoop();
    }
  };
  document.addEventListener('visibilitychange', onVisibilityChange);

  const canvas = renderer.domElement;
  canvas.className = 'glass-3d-canvas';
  canvas.setAttribute('aria-hidden', 'true');

  const handleContextLost = (e: Event) => {
    e.preventDefault();
    stopLoop();
    onContextLost?.();
  };
  canvas.addEventListener('webglcontextlost', handleContextLost);

  host.appendChild(canvas);
  resize();
  renderFrame(performance.now());
  onReady?.();

  const controller: GlassSceneController = {
    setOpen(nextOpen: boolean) {
      if (disposed || !isHero) return;
      gsap.to(openState, {
        v: nextOpen ? 1 : 0,
        duration: reduced ? 0 : 0.85,
        ease: 'power3.inOut',
        overwrite: true,
        onUpdate: () => {
          if (reduced) renderer.render(scene, camera);
        },
      });
      ensureLoopRunning();
    },
    setUnlocked(nextUnlocked: boolean) {
      if (disposed || modelId !== 'lock') return;
      gsap.to(unlockState, {
        v: nextUnlocked ? 1 : 0,
        duration: reduced ? 0 : 0.65,
        ease: 'power3.inOut',
        overwrite: true,
        onUpdate: () => {
          if (reduced) renderer.render(scene, camera);
        },
      });
      ensureLoopRunning();
    },
    pulseCheckmark() {
      if (disposed || modelId !== 'shield' || reduced) return;
      gsap.fromTo(
        checkPulse,
        { v: 0 },
        {
          v: 1,
          duration: 0.32,
          yoyo: true,
          repeat: 1,
          ease: 'power2.out',
          overwrite: true,
        }
      );
      ensureLoopRunning();
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      stopLoop();
      resizeObserver.disconnect();
      intersectionObserver.disconnect();
      document.removeEventListener('visibilitychange', onVisibilityChange);
      host.removeEventListener('pointermove', onPointerMove);
      host.removeEventListener('pointerleave', onPointerLeave);
      host.removeEventListener('pointercancel', onPointerLeave);
      canvas.removeEventListener('webglcontextlost', handleContextLost);
      gsap.killTweensOf(openState);
      gsap.killTweensOf(unlockState);
      gsap.killTweensOf(checkPulse);
      gsap.killTweensOf(scrollState);
      gsapCtx.revert();
      ScrollTrigger.refresh();
      disposeObjectMaterials(root);
      scene.clear();
      envTarget.dispose();
      renderer.dispose();
      if (canvas.parentElement === host) {
        host.removeChild(canvas);
      }
    },
  };

  return controller;
}

function createNoopController(): GlassSceneController {
  return {
    setOpen: () => {},
    setUnlocked: () => {},
    pulseCheckmark: () => {},
    dispose: () => {},
  };
}
