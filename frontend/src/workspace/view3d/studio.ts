import type { LightJson, StageJson } from '../viz/types';

export type ViewLook = 'studio' | 'hero' | 'outdoor' | 'flat';

export const VIEW_LOOKS: ViewLook[] = ['studio', 'hero', 'outdoor', 'flat'];

type Rgb = [number, number, number];

interface Studio {
  lights: Omit<LightJson, 'id'>[];
  exposure: number;
  floor: Rgb;
  /** Linear colours of the seamless backdrop behind the stage, top of the view then bottom. */
  cove: [Rgb, Rgb];
  sky: (x: number, y: number, z: number) => Rgb;
}

const dir = (x: number, y: number, z: number): [number, number, number] => {
  const l = Math.hypot(x, y, z);
  return [-x / l, -y / l, -z / l];
};

const sun = (from: [number, number, number], color: Rgb, intensity: number, shadows: boolean): Omit<LightJson, 'id'> => ({
  kind: 'directional',
  position: [from[0] * 3000, from[1] * 3000, from[2] * 3000],
  direction: dir(from[0], from[1], from[2]),
  color,
  intensity,
  shadows,
});

const mix = (a: Rgb, b: Rgb, t: number): Rgb => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];

const STUDIOS: Record<Exclude<ViewLook, 'flat'>, Studio> = {
  studio: {
    lights: [
      sun([-0.5, 1.5, 0.7], [1.0, 0.97, 0.93], 1.45, true),
      sun([0.8, 0.25, 0.55], [0.86, 0.92, 1.0], 0.3, false),
      sun([0.25, 0.55, -0.9], [1.0, 1.0, 1.0], 0.85, false),
    ],
    exposure: 0,
    floor: [0.36, 0.36, 0.37],
    cove: [[0.16, 0.16, 0.17], [0.36, 0.36, 0.37]],
    sky: (_x, y) => (y >= 0 ? mix([0.26, 0.26, 0.27], [0.46, 0.46, 0.48], Math.pow(y, 0.6)) : mix([0.26, 0.26, 0.27], [0.12, 0.115, 0.11], Math.min(1, -y * 3))),
  },
  hero: {
    lights: [
      sun([-0.9, 0.95, 0.35], [1.0, 0.95, 0.88], 1.9, true),
      sun([0.85, 0.45, -0.6], [0.8, 0.88, 1.0], 1.4, false),
      sun([-0.3, 0.6, -0.9], [1.0, 1.0, 1.0], 0.9, false),
    ],
    exposure: 0,
    floor: [0.045, 0.045, 0.05],
    cove: [[0.008, 0.008, 0.009], [0.045, 0.045, 0.05]],
    sky: (_x, y) => (y >= 0 ? mix([0.03, 0.03, 0.035], [0.09, 0.09, 0.1], y) : [0.015, 0.015, 0.015]),
  },
  outdoor: {
    lights: [sun([0.45, 1.6, 0.35], [1.0, 0.95, 0.86], 1.7, true)],
    exposure: 0,
    floor: [0.3, 0.29, 0.27],
    cove: [[0.22, 0.36, 0.66], [0.55, 0.6, 0.65]],
    sky: (_x, y) => (y >= 0 ? mix([0.5, 0.54, 0.58], [0.22, 0.34, 0.62], Math.pow(y, 0.5)) : mix([0.27, 0.26, 0.23], [0.15, 0.15, 0.14], Math.min(1, -y * 2))),
  },
};

export function studioStage(look: ViewLook): StageJson | null {
  if (look === 'flat') return null;
  const s = STUDIOS[look];
  return { lights: s.lights.map((l, i) => ({ ...l, id: -1 - i })), hdri: null, hdri_rotation: 0, exposure: s.exposure, ground: true, background: null };
}

export function studioFloor(look: ViewLook): Rgb | null {
  return look === 'flat' ? null : STUDIOS[look].floor;
}

export function studioCove(look: ViewLook): [Rgb, Rgb] | null {
  return look === 'flat' ? null : STUDIOS[look].cove;
}

const shCache = new Map<ViewLook, Float32Array>();

/** Irradiance of the studio's surroundings as 9 spherical harmonic coefficients per channel, in the same basis and band weights as an image environment, so the mesh shader treats both alike. */
export function studioSH(look: ViewLook): Float32Array | null {
  if (look === 'flat') return null;
  const hit = shCache.get(look);
  if (hit) return hit;
  const sky = STUDIOS[look].sky;
  const W = 64;
  const H = 32;
  const acc = new Float64Array(27);
  for (let j = 0; j < H; j++) {
    const theta = ((j + 0.5) / H) * Math.PI;
    const st = Math.sin(theta);
    const dw = ((2 * Math.PI) / W) * (Math.PI / H) * st;
    for (let i = 0; i < W; i++) {
      const phi = ((i + 0.5) / W - 0.5) * 2 * Math.PI;
      const x = st * Math.sin(phi);
      const z = st * Math.cos(phi);
      const y = Math.cos(theta);
      const c = sky(x, y, z);
      const basis = [0.282095, 0.488603 * y, 0.488603 * z, 0.488603 * x, 1.092548 * x * y, 1.092548 * y * z, 0.315392 * (3 * z * z - 1), 1.092548 * x * z, 0.546274 * (x * x - y * y)];
      for (let n = 0; n < 9; n++) for (let k = 0; k < 3; k++) acc[n * 3 + k] += c[k] * dw * basis[n];
    }
  }
  const band = [1, 2 / 3, 2 / 3, 2 / 3, 0.25, 0.25, 0.25, 0.25, 0.25];
  const out = new Float32Array(27);
  for (let n = 0; n < 9; n++) for (let k = 0; k < 3; k++) out[n * 3 + k] = acc[n * 3 + k] * band[n];
  shCache.set(look, out);
  return out;
}
