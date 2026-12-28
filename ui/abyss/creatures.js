// The mechanical anglerfish called Judas, the documents it uses as bait, and the
// intruders that swim toward them. All of it is computed, there is no 3D file.

import { chain, clamp, identity, mix, move, normalize, smooth, turnX, turnY, turnZ } from "./math.js";
import { Sculpt } from "./sculpt.js";

export const JADE = [0.22, 1, 0.66];
export const CORAL = [1, 0.17, 0.08];

export const BONE = { body: 0, jaw: 1, rod: 2, bait: 3, eyeL: 4, eyeR: 5, lidL: 6, lidR: 7, finL: 8, finR: 9, tail: 10 };
export const BONES = 11;

/** Kinds of surface, drawn differently by the shader. */
const KIND = { plain: 0, lens: 1, hull: 2, fin: 3, spark: 4, page: 5, throat: 6 };

const HULL = { color: [0.075, 0.105, 0.115], metal: 0.82, rough: 0.36, kind: KIND.hull };
const PLATE = { color: [0.16, 0.2, 0.205], metal: 0.86, rough: 0.3, kind: KIND.hull };
const STEEL = { color: [0.42, 0.45, 0.46], metal: 1, rough: 0.24 };
const BRASS = { color: [0.72, 0.46, 0.17], metal: 1, rough: 0.26 };
const RUBBER = { color: [0.012, 0.016, 0.018], metal: 0.1, rough: 0.6 };
const TOOTH = { color: [0.72, 0.82, 0.78], metal: 0.05, rough: 0.12 };
const FIN = { color: [0.03, 0.09, 0.085], metal: 0.2, rough: 0.35, glow: 0.5, kind: KIND.fin };

/** Always the same numbers: the fish has the same scars everywhere. */
function dice(seed) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const HINGE = [0, -0.06, -0.62];
const SKULL = [1.04, 0.98, 1.3];
const CHIN = [1.1, 0.84, 1.46];
const forward = turnX(Math.PI / 2);

/** A point of the head: `side` turns around it, `rise` goes from the lips to the top. */
const dome = ([rx, ry, rz], side, rise, size = 1) => {
  // Square enough to have a forehead, round enough to stay a fish.
  const ring = Math.cos(rise) ** 0.8;
  return [rx * size * ring * Math.sin(side), ry * size * Math.sin(rise) ** 0.92, rz * size * ring * Math.cos(side)];
};

const height = (z) => mix(0.24, 0.99, smooth(-3.3, 0.1, z) ** 0.86);
const depth = (z) => mix(0.18, 0.86, smooth(-3.1, 0, z) ** 1.05);
const width = (z) => mix(0.1, 1.05, smooth(-3.2, 0.15, z));

function plates(sculpt) {
  // Overlapping rings, like armour. Each one slides under the next when the fish swims.
  const cuts = [0.12, -0.5, -1, -1.46, -1.88, -2.26, -2.6, -2.9];
  for (let ring = 0; ring < cuts.length - 1; ring++) {
    const [front, back] = [cuts[ring] + 0.1, cuts[ring + 1]];
    const shape = (u, v) => {
      const [angle, z] = [u * Math.PI * 2, mix(front, back, v)];
      const flare = 1 - ring * 0.004 + 0.045 * v - 0.035 * smooth(0.9, 1, v);
      const [c, s] = [Math.cos(angle), Math.sin(angle)];
      return [width(z) * flare * Math.sign(s) * Math.abs(s) ** 0.92, (c > 0 ? height(z) : depth(z)) * flare * c, z];
    };
    sculpt.surface(72, 12, shape, ring % 2 ? PLATE : HULL);
    // The edge of the plate is folded inside.
    sculpt.surface(72, 1, (u, v) => { const p = shape(u, 1); return [p[0] * (1 - v * 0.08), p[1] * (1 - v * 0.08), p[2] + v * 0.02]; }, STEEL);
  }
}

function teeth(sculpt, rim, count, up, roll, frame = identity()) {
  for (let index = 0; index < count; index++) {
    const part = (index + 0.5) / count;
    const side = mix(-1.72, 1.72, part) + (roll() - 0.5) * 0.05;
    const nose = Math.cos(side * 0.8);
    const length = (up ? 0.26 + 0.44 * nose : 0.2 + 0.32 * nose) * (index % 2 ? 0.62 : 1) * (0.85 + roll() * 0.3);
    const thick = 0.034 + length * 0.07;
    const [x, , z] = dome(rim, side, 0.02, 0.965);
    const [inward, lean] = [0.1 + roll() * 0.05, (roll() - 0.5) * 0.16];
    const out = normalize([Math.sin(side), 0, Math.cos(side)]);
    const direction = up ? 1 : -1;
    sculpt.at(frame).tube((t) => {
      // Curved toward the inside, so that nothing can leave.
      const bend = Math.sin(t * Math.PI * 0.55) * 0.12 - t * t * inward * 2.1;
      return [x + out[0] * bend + out[2] * lean * t * length, direction * (t * length - 0.05), z + out[2] * bend - out[0] * lean * t * length];
    }, (t) => thick * (1 - t) ** 0.72 + 0.0015, TOOTH, 12, 10);
    sculpt.at(chain(frame, move(x, 0, z))).pebble([thick * 1.5, 0.045, thick * 1.5], [0.8, 1], RUBBER, 12);
  }
}

/** A fan of thin bones with a glowing skin between them. */
function fan(sculpt, { root, tips, thickness = 0.02, bulge = 0.16 }) {
  const at = (u, v) => {
    const place = u * (tips.length - 1);
    const index = Math.min(tips.length - 2, Math.floor(place));
    const t = place - index;
    const tip = tips[index].map((value, axis) => mix(value, tips[index + 1][axis], t));
    // The skin is shorter between two bones.
    const reach = v * (1 - bulge * Math.sin(t * Math.PI) * v);
    return root(u).map((value, axis) => mix(value, tip[axis], reach));
  };
  sculpt.surface((tips.length - 1) * 8, 10, at, (u, v) => ({ ...FIN, glow: 0.12 + 0.9 * v ** 2.2 }));
  tips.forEach((_, index) => {
    const u = index / (tips.length - 1);
    sculpt.tube((t) => at(u, t * 1.02), (t) => thickness * (1.1 - t * 0.85), STEEL, 8, 6);
  });
}

export function buildFish(fineness) {
  const sculpt = new Sculpt(fineness);
  const roll = dice(4807);

  // ------------------------------------------------ body
  sculpt.on(BONE.body);
  plates(sculpt);
  const skull = (size, from = 0) => (u, v) => dome(SKULL, (u * 2 - 1) * Math.PI, mix(from, Math.PI / 2, v), size);
  sculpt.surface(88, 36, skull(1.03), HULL);
  sculpt.surface(64, 20, (u, v) => skull(0.9)(1 - u, v), { color: [0.09, 0.012, 0.014], rough: 0.42, kind: KIND.throat });
  // The upper lip, and a brow of brighter metal
  sculpt.tube((t) => { const [x, , z] = dome(SKULL, mix(-1.9, 1.9, t), 0, 0.97); return [x, 0.015, z]; }, (t) => 0.075 * Math.sin(Math.PI * clamp(t, 0.06, 0.94)) ** 0.35, PLATE, 48, 12);
  sculpt.surface(40, 8, (u, v) => dome(SKULL, mix(-1.25, 1.25, u), mix(0.98, 1.22, v), 1.055 - 0.02 * Math.abs(v - 0.5)), PLATE);
  // A crest runs from the forehead to the back
  for (let index = 0; index < 6; index++) {
    const z = 0.2 - index * 0.46;
    const tall = 0.42 * Math.sin(((index + 1.4) / 7.4) * Math.PI) + 0.1;
    sculpt.at(chain(move(0, height(z) * 1.03 - 0.06, z), turnX(-0.72))).pebble([0.028, tall, 0.13], [1.5, 0.9], index % 2 ? STEEL : PLATE, 20);
  }
  sculpt.at(identity());
  // Gills: three slits where the light of the machine shows
  for (const side of [-1, 1]) {
    for (let slit = 0; slit < 3; slit++) {
      const z = -0.66 - slit * 0.17;
      sculpt.tube((t) => { const a = mix(1.15, 2.05, t); return [side * width(z) * 1.055 * Math.sin(a) ** 0.92, (Math.cos(a) > 0 ? height(z) : depth(z)) * 1.05 * Math.cos(a), z + 0.09 * Math.sin(t * Math.PI)]; }, (t) => 0.021 * Math.sin(Math.PI * clamp(t, 0.03, 0.97)) ** 0.5, { color: JADE, rough: 0.4, glow: 1.1, kind: KIND.spark }, 18, 8);
    }
    // Lights along the flank, and bolts under them
    for (let spot = 0; spot < 11; spot++) {
      const z = -1.18 - spot * 0.16;
      const a = 1.32 + 0.1 * Math.sin(spot * 0.9);
      sculpt.at(move(side * width(z) * 1.045 * Math.sin(a), height(z) * 1.04 * Math.cos(a), z)).pebble([0.03, 0.03, 0.03].map((r) => r * (1.25 - spot * 0.06)), [1, 1], { color: JADE, rough: 0.3, glow: 1.6, kind: KIND.spark }, 10);
    }
    // The hinge of the jaw, big enough to be believed
    sculpt.at(chain(move(side * 0.98, HINGE[1], HINGE[2] + 0.02), turnZ(-side * Math.PI / 2)))
      .lathe([[0, 0.13], [0.09, 0.13], [0.1, 0.1], [0.2, 0.1], [0.225, 0.075], [0.3, 0.07], [0.33, 0.03], [0.33, -0.12]], BRASS, 36);
    for (let bolt = 0; bolt < 6; bolt++) {
      const a = (bolt / 6) * Math.PI * 2;
      sculpt.at(chain(move(side * 1.075, HINGE[1] + 0.262 * Math.cos(a), HINGE[2] + 0.02 + 0.262 * Math.sin(a)))).pebble([0.022, 0.026, 0.026], [0.8, 1], STEEL, 8);
    }
  }
  sculpt.at(identity());
  teeth(sculpt, SKULL, 17, false, roll);

  // ------------------------------------------------ jaw, placed around its hinge
  const down = move(-HINGE[0], -HINGE[1], -HINGE[2]);
  sculpt.on(BONE.jaw).at(down);
  const chin = (size) => (u, v) => { const [x, y, z] = dome(CHIN, mix(-1.95, 1.95, 1 - u), mix(0, Math.PI / 2, v), size); return [x, -0.05 - y, z]; };
  sculpt.surface(80, 28, chin(1.02), HULL);
  sculpt.surface(60, 18, (u, v) => { const [x, y, z] = chin(0.9)(1 - u, v); return [x, y + 0.05, z]; }, { color: [0.09, 0.012, 0.014], rough: 0.42, kind: KIND.throat });
  sculpt.tube((t) => { const [x, , z] = dome(CHIN, mix(-1.9, 1.9, t), 0, 0.965); return [x, -0.05, z]; }, (t) => 0.082 * Math.sin(Math.PI * clamp(t, 0.06, 0.94)) ** 0.35, PLATE, 48, 12);
  // Three keels under the chin
  for (const side of [-0.42, 0, 0.42]) sculpt.tube((t) => { const [x, y, z] = dome(CHIN, side, mix(0.12, 1.25, t), 1.03); return [x, -0.05 - y, z]; }, (t) => 0.03 * Math.sin(Math.PI * clamp(t, 0.04, 0.96)) ** 0.5, STEEL, 20, 8);
  teeth(sculpt, CHIN, 19, true, roll, chain(down, move(0, -0.05, 0)));

  // ------------------------------------------------ the rod and the bait
  sculpt.on(BONE.rod);
  sculpt.at(chain(move(0, -0.02, 0), turnX(0.25))).lathe([[0, 0.1], [0.09, 0.1], [0.12, 0.06], [0.16, 0.05], [0.18, -0.08]], BRASS, 28).at(identity());
  sculpt.tube(rod, (t) => mix(0.046, 0.017, t), HULL, 44, 12);
  for (let ring = 1; ring < 9; ring++) sculpt.tube((t) => rod(ring / 9 + (t - 0.5) * 0.012), () => mix(0.062, 0.03, ring / 9), ring % 3 ? STEEL : BRASS, 2, 14);

  // ------------------------------------------------ eyes: the peepholes of a door
  for (const eye of [0, 1]) {
    sculpt.on(BONE.eyeL + eye).at(forward).lathe([[0.27, -0.25], [0.335, -0.06], [0.345, 0.035], [0.325, 0.07], [0.29, 0.075], [0.275, 0.05], [0.268, -0.02]], BRASS, 44);
    for (let notch = 0; notch < 12; notch++) { const a = (notch / 12) * Math.PI * 2; sculpt.at(move(0.31 * Math.sin(a), 0.31 * Math.cos(a), 0.072)).pebble([0.013, 0.013, 0.008], [1, 1], RUBBER, 6); }
    sculpt.at(identity()).pebble([0.27, 0.27, 0.2], [1, 1], { color: JADE, rough: 0.04, glow: 1, kind: KIND.lens }, 40);
    sculpt.on(BONE.lidL + eye).pebble([0.292, 0.292, 0.235], [1, 1], PLATE, 32, [0.5, 1]);
  }

  // ------------------------------------------------ fins
  for (const side of [-1, 1]) {
    sculpt.on(side < 0 ? BONE.finL : BONE.finR);
    fan(sculpt, { root: (u) => [0, mix(0.13, -0.13, u), mix(0.05, -0.05, u)], tips: [[0.78, 0.34, -0.3], [1.02, 0.12, -0.52], [1.08, -0.14, -0.72], [0.92, -0.38, -0.82], [0.62, -0.52, -0.76]].map(([x, y, z]) => [side * x, y, z]) });
    sculpt.at(chain(turnZ(-side * Math.PI / 2))).lathe([[0, 0.05], [0.13, 0.05], [0.17, 0], [0.17, -0.08]], BRASS, 24).at(identity());
  }
  sculpt.on(BONE.tail);
  fan(sculpt, { root: (u) => [0, mix(0.2, -0.16, u), 0.06], tips: [[0, 0.98, -0.92], [0, 0.72, -1.3], [0, 0.34, -1.46], [0, -0.04, -1.5], [0, -0.42, -1.4], [0, -0.76, -1.16], [0, -0.94, -0.78]], thickness: 0.028 });

  return sculpt.done();
}

/** The curve of the rod, from the forehead to the place where the bait hangs. */
function rod(t) {
  const [a, b, c, d] = [[0, 0, 0], [0, 1.05, 0.1], [0, 1.25, 1.25], [0, 0.56, 1.98]];
  const s = 1 - t;
  return a.map((value, axis) => s ** 3 * value + 3 * s * s * t * b[axis] + 3 * s * t * t * c[axis] + t ** 3 * d[axis]);
}

/** One document. The same mesh serves for the bait, the other decoys and the ordinary files. */
export function buildPage(fineness) {
  const sculpt = new Sculpt(fineness);
  const [w, h, fold, thick] = [0.29, 0.38, 0.13, 0.014];
  const page = { color: [0.8, 0.95, 0.88], rough: 0.5, glow: 1, kind: KIND.page };
  // A slightly curled sheet with a cut corner. Its lines of text are drawn by the shader.
  for (const face of [1, -1]) {
    sculpt.surface(16, 20, (u, v) => {
      const y = mix(-h, h, v);
      const right = y > h - fold ? w - (y - (h - fold)) : w;
      const x = mix(-w, right, face > 0 ? u : 1 - u);
      return [x, y, face * thick + 0.05 * Math.sin((x / w) * 1.4) * (0.6 + y)];
    }, page);
  }
  sculpt.surface(4, 4, (u, v) => { const [a, b] = [u * (1 - v), v]; return [w - fold + a * fold, h - fold + b * fold * (1 - u * 0.4), thick + 0.055 - 0.03 * (u + v)]; }, { ...page, glow: 0.6 });
  return sculpt.done();
}

/** An intruder: a small hungry machine with a hot core and thin legs. */
export function buildIntruder(fineness) {
  const sculpt = new Sculpt(fineness);
  const shell = { color: [0.05, 0.045, 0.05], metal: 0.9, rough: 0.28 };
  sculpt.pebble([0.12, 0.12, 0.12], [1, 1], { color: CORAL, rough: 0.2, glow: 2.4, kind: KIND.spark }, 24);
  for (let part = 0; part < 8; part++) {
    const [x, y, z] = [part & 1 ? 1 : -1, part & 2 ? 1 : -1, part & 4 ? 1 : -1];
    sculpt.at(chain(move(x * 0.1, y * 0.1, z * 0.1), turnY(x * z * 0.3), turnZ(x * y * 0.3))).pebble([0.085, 0.085, 0.085], [0.25, 0.25], shell, 14);
  }
  sculpt.at(identity());
  for (let leg = 0; leg < 7; leg++) {
    const a = (leg / 7) * Math.PI * 2;
    sculpt.tube((t) => { const r = 0.12 + 0.13 * Math.sin(t * 2.4); return [Math.sin(a + t * 0.5) * r, Math.cos(a + t * 0.5) * r, -0.08 - t * 0.62]; }, (t) => 0.021 * (1 - t) + 0.004, (u, v) => (v > 0.86 ? { color: CORAL, glow: 1.6, rough: 0.3, kind: KIND.spark } : shell), 16, 7);
  }
  sculpt.tube((t) => [0, 0, 0.14 + t * 0.2], (t) => 0.045 * (1 - t) + 0.003, STEEL, 4, 10);
  return sculpt.done();
}

/**
 * Where every bone of the fish is.
 * @param pose { jaw, sway: [x, z], bait: [x, z], gaze: [x, y], lids, flap, tail }
 */
export function poseFish({ jaw, sway, bait, gaze, lids, flap, tail }) {
  const bones = new Float32Array(BONES * 16);
  const put = (bone, matrix) => bones.set(matrix, bone * 16);
  const base = chain(move(0, 0.985, 0.34), turnZ(sway[0]), turnX(sway[1]));
  put(BONE.body, identity());
  put(BONE.jaw, chain(move(...HINGE), turnX(jaw)));
  put(BONE.rod, base);
  put(BONE.bait, chain(base, move(...rod(1)), turnZ(-sway[0] + bait[0]), turnX(-sway[1] + bait[1])));
  for (const side of [0, 1]) {
    const sign = side ? 1 : -1;
    const place = dome(SKULL, sign * 0.86, 0.62, 1.0);
    const socket = chain(move(...place), turnY(sign * 0.62), turnX(-0.3));
    put(BONE.eyeL + side, socket);
    put(BONE.lidL + side, chain(socket, turnX(mix(-0.5, 1.45, lids))));
    put(BONE.finL + side, chain(move(sign * 0.93, -0.36, -1.12), turnZ(sign * (flap - 0.15)), turnY(sign * flap * 0.5)));
  }
  put(BONE.tail, chain(move(0, 0.02, -2.86), turnY(tail)));
  return { bones, gaze };
}

/** The place of the bait in the space of the fish. */
export function baitOf(bones) {
  const at = BONE.bait * 16;
  return chain(Array.from(bones.subarray(at, at + 16)), move(0, -0.56, 0));
}

