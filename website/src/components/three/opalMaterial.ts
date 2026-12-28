import * as THREE from 'three';

const OPAL_MESH_PREFIXES = [
  'Front',
  'Back',
  'Pocket',
  'Film',
  'Photo',
  'Bar',
  'Paper',
  'Arrow',
  'Tray',
  'Shield',
  'Crystal',
] as const;

const OPAL_PALETTE: ReadonlyArray<readonly [number, number]> = [
  [0.594, 0.043],
  [0.528, 0.036],
  [0.604, 0.03],
  [0.757, 0.09],
  [0.424, 0.065],
  [0.087, 0.046],
  [0.967, 0.064],
  [0.563, 0.07],
  [0.59, 0.05],
  [0.61, 0.218],
  [0.73, 0.21],
];

const OPAL_CORNER_RADIUS: Readonly<Record<string, number>> = {
  Front: 0.29,
  Film: 0.2,
  Photo: 0.21,
  Back: 0.27,
};

const OPAL_VERTEX_SHADER = `
varying float rim;
varying vec3 P, N, V;
void main() {
  rim = 1. - abs(normal.z);
  P = position;
  N = normalMatrix * normal;
  vec4 mv = modelViewMatrix * vec4(position, 1.);
  V = -mv.xyz;
  gl_Position = projectionMatrix * mv;
}
`;

const OPAL_FRAGMENT_SHADER = `
uniform float base, spread, radius;
uniform bool boxy, pearl, shield;
uniform vec3 halfSize;
varying float rim;
varying vec3 P, N, V;

float beam(float x, float w) {
  return exp(-x * x / (w * w));
}

vec3 film(float h) {
  return .52 + .48 * cos(6.283185 * (vec3(0., .667, .333) + h));
}

void main() {
  vec3 n = normalize(N), v = normalize(V), r = reflect(-v, n);
  vec2 q = P.xy / halfSize.xy;
  float f = 1. - abs(dot(n, v)), a = r.x + .32 * r.y;
  float h = base + spread * (.74 * q.x - .78 * q.y + .28 * r.x + .12 * r.y);
  vec3 c = mix(film(h), vec3(1.), .205 + .09 * q.y);
  c *= .93 + .07 * q.y;
  c += .15 * beam(q.x - .36 * q.y + .44 + .34 * r.x, .35) + .12 * beam(q.x + .45 * q.y - .58 + .51 * r.x, .14);
  if (boxy) {
    float d = radius - length(max(abs(P.xy) - halfSize.xy + radius, 0.));
    c = mix(c, film(h + .13 * sin(47. * d) + .09 * r.y), .66 * beam(d, .075));
    c += .65 * beam(d - .079, .012) + .44 * beam(d - .02, .01);
    c *= 1. - .22 * beam(d - .048, .017);
  }
  if (shield) {
    float u = abs(q.x);
    float dist = min(.94 - .32 * u - q.y, 1. - u - .75 * pow(max(0., -q.y + .1), 2.4));
    c += .28 * beam(dist - .085, .017);
  }
  c = mix(c, film(h + .15 * r.y + .088 * r.x), .65 * smoothstep(.13, .67, f));
  c *= 1. - .44 * beam(f - .57, .14);
  if (pearl) {
    c = mix(vec3(.995), vec3(.4, .61, .88) + .21 * film(h), smoothstep(.08, .82, f));
  }
  c += .82 * beam(f - .74, .045) + .46 * beam(f - .96, .05);
  float glint = beam(a + .63, .054) + beam(a - .79, .04) + beam(r.y - .76, .052) + beam(r.y + .91, .034);
  c += (.075 + .925 * smoothstep(.01, .18, rim)) * smoothstep(.105, .32, f) * (.85 * glint + .2 * beam(a + .55, .2) + .17 * beam(r.y - .64, .18));
  gl_FragColor = vec4(c, 1.);
}
`;

const LOCK_VERTEX_SHADER = `
varying vec3 n, p, v;
void main() {
  p = position;
  n = normalMatrix * normal;
  vec4 mv = modelViewMatrix * vec4(position, 1.);
  v = -mv.xyz;
  gl_Position = projectionMatrix * mv;
}
`;

const LOCK_FRAGMENT_SHADER = `
varying vec3 n, p, v;
uniform bool arch;

float lobe(float a, float w) {
  return exp(-a * a / (w * w));
}

vec3 film(float t) {
  return .54 + .46 * cos(6.28318 * (t + vec3(0., .667, .333)));
}

void main() {
  vec3 N = normalize(n), V = normalize(v), R = reflect(-V, N);
  float f = 1. - abs(dot(N, V)), a = R.x + .35 * R.y;
  vec2 q = p.xy + vec2(0., .54);
  float hue = .625 + .23 * q.x - .115 * q.y + .075 * R.x + .04 * R.y;
  if (arch) hue = .93 + .06 * p.x + .05 * R.x;
  vec3 col = mix(film(hue), vec3(1.), arch ? .34 : .51);
  float e = length(max(abs(q) - vec2(.83, .53), 0.));
  float d = .184 - e;
  if (!arch) {
    col += .13 * lobe(q.x + .47 * q.y + .22, .36);
    col = mix(col, film(hue + .13 * sin(55. * d) + .17 * R.y), .77 * lobe(d, .066));
    col += .5 * lobe(d - .082, .012) + .34 * lobe(d - .025, .009);
    col *= 1. - .21 * lobe(d - .053, .017);
  } else {
    col = mix(col, film(.93 + .16 * R.y + .12 * sin(6. * a)), .29);
  }
  col = mix(col, film(hue + .21 * R.y + .24 * R.x), .56 * smoothstep(.13, .67, f));
  col *= 1. - .30 * lobe(f - .58, .155);
  col += .85 * lobe(f - .75, .048) + .4 * lobe(f - .95, .04);
  float glint = lobe(a + .63, .052) + lobe(a - .79, .031) + lobe(R.y - .76, .053) + lobe(R.y + .91, .026);
  col += .14 * lobe(q.x + .64 * q.y - .62, .125) * (arch ? 0. : 1.);
  col += smoothstep(.12, .36, f) * vec3(glint * .94 + .22 * lobe(a + .55, .2) + .23 * lobe(R.y - .64, .18));
  col += vec3(1., .72, .16) * lobe(a - .32, .12) * smoothstep(.06, .36, f);
  gl_FragColor = vec4(col, 1.);
}
`;

/**
 * Opal Spectrum direct-display ShaderMaterial adapted from JettKit-Opal-Spectrum/material.js.
 * Writes display-ready colors directly without tone mapping or extra gamma conversion.
 */
export function createOpalMaterial(mesh: THREE.Mesh): THREE.ShaderMaterial {
  const name = mesh.name || '';
  const index = OPAL_MESH_PREFIXES.findIndex((prefix) =>
    name.startsWith(prefix)
  );
  const [hue, width] = OPAL_PALETTE[index] ?? [0.59, 0.11];

  const geo = mesh.geometry;
  geo.computeBoundingBox();
  const size = geo.boundingBox
    ? geo.boundingBox.getSize(new THREE.Vector3()).multiplyScalar(0.5)
    : new THREE.Vector3(0.5, 0.5, 0.5);
  // Guard against zero-extent axes so q = P.xy / halfSize.xy never divides by zero
  if (size.x < 1e-4) size.x = 1e-4;
  if (size.y < 1e-4) size.y = 1e-4;

  const radius = OPAL_CORNER_RADIUS[name] ?? size.x;

  return new THREE.ShaderMaterial({
    toneMapped: false,
    uniforms: {
      base: { value: hue },
      spread: { value: width },
      halfSize: { value: size },
      radius: { value: radius },
      boxy: { value: index === 0 || index === 3 || index === 4 || index === 5 },
      pearl: { value: index < 0 },
      shield: { value: index === 9 },
    },
    vertexShader: OPAL_VERTEX_SHADER,
    fragmentShader: OPAL_FRAGMENT_SHADER,
  });
}

/**
 * Privacy Lock direct-display ShaderMaterial adapted from JettKit-Opal-Spectrum/lock/main.js.
 */
export function createLockOpalMaterial(arch: boolean): THREE.ShaderMaterial {
  return new THREE.ShaderMaterial({
    toneMapped: false,
    uniforms: {
      arch: { value: arch },
    },
    vertexShader: LOCK_VERTEX_SHADER,
    fragmentShader: LOCK_FRAGMENT_SHADER,
  });
}
