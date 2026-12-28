// Builds shapes as triangles. Everything of one creature ends up in one mesh, where
// each point knows its material and the bone that moves it.

import { apply, cross, identity, normalize } from "./math.js";

const power = (value, exponent) => Math.sign(value) * Math.abs(value) ** exponent;

export class Sculpt {
  /** @param fineness 1 for every facet, 0.5 for half as many in each direction */
  constructor(fineness = 1) {
    this.fineness = fineness;
    Object.assign(this, { points: [], normals: [], paint: [], finish: [], bones: [], index: [] });
    this.pen = { bone: 0, at: identity() };
  }

  /** Everything added after this call follows this bone. */
  on(bone) {
    this.pen = { bone, at: identity() };
    return this;
  }

  at(matrix) {
    this.pen.at = matrix;
    return this;
  }

  /** @param material { color, metal, rough, glow, kind } */
  add(point, normal, material) {
    const { at, bone } = this.pen;
    this.points.push(...apply(at, point).slice(0, 3));
    this.normals.push(...normalize(apply(at, normal, 0)));
    this.paint.push(...material.color);
    this.finish.push(material.metal ?? 0, material.rough ?? 0.5, material.glow ?? 0, material.kind ?? 0);
    this.bones.push(bone);
  }

  grid(columns, rows, build) {
    columns = Math.max(3, Math.round(columns * this.fineness));
    if (rows > 1) rows = Math.max(2, Math.round(rows * this.fineness));
    const first = this.points.length / 3;
    for (let row = 0; row <= rows; row++) for (let column = 0; column <= columns; column++) build(column / columns, row / rows);
    for (let row = 0; row < rows; row++) {
      for (let column = 0; column < columns; column++) {
        const a = first + row * (columns + 1) + column;
        const b = a + columns + 1;
        this.index.push(a, a + 1, b, b, a + 1, b + 1);
      }
    }
    return this;
  }

  /** Any surface given as a function of (u, v). Its normals are measured. */
  surface(columns, rows, shape, material) {
    const step = 1e-3;
    return this.grid(columns, rows, (u, v) => {
      const [u0, u1, v0, v1] = [Math.max(0, u - step), Math.min(1, u + step), Math.max(0, v - step), Math.min(1, v + step)];
      const [a, b, c, d] = [shape(u0, v), shape(u1, v), shape(u, v0), shape(u, v1)];
      this.add(shape(u, v), cross([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [d[0] - c[0], d[1] - c[1], d[2] - c[2]]), typeof material === "function" ? material(u, v) : material);
    });
  }

  /** From a ball (1, 1) to a box with soft edges (0.3, 0.3). */
  pebble([rx, ry, rz], [e1, e2], material, detail = 32, [from, to] = [0, 1]) {
    return this.grid(detail, Math.round(detail * 0.7), (u, v) => {
      const [a, b] = [(u * 2 - 1) * Math.PI, (from + (to - from) * v - 0.5) * Math.PI];
      const [ca, sa, cb, sb] = [Math.cos(a), Math.sin(a), Math.max(0, Math.cos(b)), Math.sin(b)];
      const ring = power(cb, e1);
      const slope = power(cb, 2 - e1);
      this.add([rx * ring * power(sa, e2), ry * power(sb, e1), rz * ring * power(ca, e2)], [(slope * power(sa, 2 - e2)) / rx, power(sb, 2 - e1) / ry, (slope * power(ca, 2 - e2)) / rz], material);
    });
  }

  /** Turns a profile [radius, height] around the vertical axis. Sharp corners stay sharp. */
  lathe(profile, material, detail = 40) {
    const facing = profile.slice(1).map(([r, y], index) => normalize([y - profile[index][1], profile[index][0] - r, 0]));
    const soft = (a, b) => (b && a[0] * b[0] + a[1] * b[1] > 0.75 ? normalize([a[0] + b[0], a[1] + b[1], 0]) : a);
    facing.forEach((normal, index) => {
      const ends = [soft(normal, facing[index - 1]), soft(normal, facing[index + 1])];
      this.grid(detail, 1, (u, v) => {
        const angle = u * Math.PI * 2;
        const [r, y] = profile[index + v];
        const [out, up] = ends[v];
        const [sin, cos] = [Math.sin(angle), Math.cos(angle)];
        this.add([r * sin, y, r * cos], [out * sin, up, out * cos], material);
      });
    });
    return this;
  }

  torus(radius, thickness, material, detail = 40) {
    return this.grid(detail, 10, (u, v) => {
      const [a, b] = [u * Math.PI * 2, v * Math.PI * 2];
      const out = Math.cos(b);
      this.add([(radius + thickness * out) * Math.sin(a), thickness * Math.sin(b), (radius + thickness * out) * Math.cos(a)], [out * Math.sin(a), Math.sin(b), out * Math.cos(a)], material);
    });
  }

  /** A tube along a curve: `path(t)` gives the place, `radius(t)` the thickness. */
  tube(path, radius, material, rows = 24, detail = 12) {
    const step = 1e-3;
    return this.surface(detail, rows, (u, v) => {
      const [p, a, b] = [path(v), path(Math.max(0, v - step)), path(Math.min(1, v + step))];
      const along = normalize([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
      const side = normalize(cross(Math.abs(along[1]) > 0.94 ? [1, 0, 0] : [0, 1, 0], along));
      const up = cross(along, side);
      const [c, s, r] = [Math.cos(u * Math.PI * 2), Math.sin(u * Math.PI * 2), radius(v)];
      return p.map((value, axis) => value + r * (side[axis] * c + up[axis] * s));
    }, material);
  }

  done() {
    return {
      points: new Float32Array(this.points), normals: new Float32Array(this.normals), paint: new Float32Array(this.paint),
      finish: new Float32Array(this.finish), bones: new Float32Array(this.bones), index: new Uint32Array(this.index),
    };
  }
}
