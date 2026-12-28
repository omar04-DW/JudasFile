// The director: what the fish does, where the camera is, and how an intruder ends.

import { apply, chain, clamp, ease, grow, identity, mix, move, smooth, snap, turnX, turnY, turnZ } from "./math.js";
import { baitOf, BONES, buildFish, buildIntruder, buildPage, CORAL, JADE, poseFish } from "./creatures.js";
import { Renderer } from "./renderer.js";

const STILL = new Float32Array(BONES * 16);
for (let bone = 0; bone < BONES; bone++) STILL.set(identity(), bone * 16);

/** Each page of the interface has its own point of view. */
const SHOTS = {
  home: { eye: [0, 0.35, 10.2], target: [0, 0.1, 0], angle: 0.56, fish: [2.15, -0.05, 0], yaw: -0.82, light: 1 },
  decoys: { eye: [0, 1.5, 11], target: [0, 0.1, 0], angle: 0.6, fish: [2.9, -0.15, -1.8], yaw: -0.75, light: 0.95 },
  case: { eye: [0, 0.25, 9.6], target: [0, 0.05, 0], angle: 0.56, fish: [2.6, -0.3, 0], yaw: -0.5, light: 1 },
  // The fish swims around whatever lies in the middle of the page.
  around: { eye: [0, 0.3, 11], target: [0, 0, 0], angle: 0.6, fish: [0, 0, -7], yaw: 1.57, light: 0.8 },
  calm: { eye: [0, 0.2, 11], target: [0, 0, 0], angle: 0.6, fish: [4.6, 0.6, -5.2], yaw: -2.1, light: 0.5 },
};

/** Where the teeth meet, in the space of the fish. */
const BITE = [0, -0.1, 1.34];

const bezier = (a, b, c, t) => a.map((value, axis) => (1 - t) ** 2 * value + 2 * (1 - t) * t * b[axis] + t * t * c[axis]);

export class Abyss {
  constructor(canvas) {
    this.renderer = new Renderer(canvas);
    const { software } = this.renderer;
    // Every facet costs time when the processor draws alone.
    const fineness = software ? 0.45 : 1;
    this.fish = this.renderer.upload(buildFish(fineness));
    this.page = this.renderer.upload(buildPage(fineness));
    this.intruder = this.renderer.upload(buildIntruder(fineness));
    this.dust = this.renderer.grains(Float32Array.from({ length: (software ? 220 : 1500) * 8 }, (_, index) => (index % 8 === 7 ? 1 : Math.random())));
    this.sparks = [];
    this.flying = this.renderer.grains(new Float32Array(260 * 8), true);
    this.canvas = canvas;
    this.time = 0;
    this.shot = "home";
    this.now = structuredClone(SHOTS.home);
    this.decoys = [];
    this.pointer = [0, 0];
    this.gaze = [0, 0];
    this.sway = [0, 0, 0, 0];
    this.alarm = 0;
    this.peep = 0;
    this.lids = 0;
    this.play = { name: "calm", since: 0 };
    this.scale = software ? 0.55 : 1;
    this.still = software || matchMedia("(prefers-reduced-motion: reduce)").matches;
    this.running = 0;
    this.slow = 0;
    addEventListener("pointermove", (event) => { this.pointer = [(event.clientX / innerWidth) * 2 - 1, 1 - (event.clientY / innerHeight) * 2]; }, { passive: true });
    new ResizeObserver(() => this.wake()).observe(canvas);
    document.addEventListener("visibilitychange", () => this.wake());
    canvas.addEventListener("webglcontextlost", (event) => event.preventDefault());
  }

  /** @param shot one of SHOTS, or with `peep` the view through the peephole */
  look(shot, { peep = false, glass = [0.7, 0.5, 0.36] } = {}) {
    [this.shot, this.wanted, this.glass] = [shot, peep ? 1 : 0, glass];
    if (this.still) this.settle();
    this.wake();
  }

  /** @param decoys [{ id, state }] the lamps that drift in the dark */
  show(decoys) {
    this.decoys = decoys.slice(0, 24).map(({ id, state }, index) => {
      const known = this.decoys.find((decoy) => decoy.id === id);
      return { heat: 0, near: 0, born: this.time, ...known, id, state };
    });
    this.wake();
  }

  /** Brings one decoy to the front, while the pointer is on its name. */
  point(id) {
    this.pointed = id;
    this.wake();
  }

  /** "calm", "hunt" (an intruder comes and is caught), "held", "freed", "crushed" */
  act(name) {
    if (this.play.name === name || (name === "held" && this.play.name === "hunt")) return;
    this.play = { name: this.still && name === "hunt" ? "held" : this.still && name !== "held" ? "calm" : name, since: this.time };
    this.wake();
  }

  /** Without animation, go straight to the end. */
  settle() {
    const wanted = SHOTS[this.shot];
    this.now = structuredClone(wanted);
    this.peep = this.wanted ?? 0;
    this.alarm = this.play.name === "held" ? 1 : 0;
  }

  wake() {
    if (this.running || document.hidden) return;
    this.drawn = this.before = 0;
    const loop = (stamp) => {
      this.running = 0;
      if (document.hidden) return;
      const dt = this.drawn ? clamp((stamp - this.drawn) / 1000, 0.001, 0.1) : 0.016;
      if (this.still) { this.time = 2.4; this.settle(); this.frame(0.016); return; }
      this.running = requestAnimationFrame(loop);
      // Nobody is looking at a window in the background: save the battery.
      if (!document.hasFocus() && this.play.name === "calm" && stamp - (this.drawn ?? 0) < 90) return;
      this.drawn = stamp;
      this.pace(stamp);
      this.time += dt;
      this.frame(dt);
    };
    this.running = requestAnimationFrame(loop);
  }

  /** Fewer pixels on slow graphics cards, so that the movement stays smooth. */
  pace(stamp) {
    // Background windows are slow on purpose.
    if (this.before && document.hasFocus()) this.slow = mix(this.slow, clamp(stamp - this.before, 0, 100), 0.04);
    this.before = stamp;
    if (this.slow > 24 && this.scale > 0.5 && this.time > (this.changed ?? 0) + 1.5) { this.scale *= 0.84; this.changed = this.time; }
  }

  frame(dt) {
    const { time, now } = this;
    const ratio = Math.min(devicePixelRatio || 1, 2) * this.scale;
    const [width, height] = [Math.round(this.canvas.clientWidth * ratio), Math.round(this.canvas.clientHeight * ratio)];
    if (!width || !height) return;
    this.renderer.resize(width, height);
    const narrow = clamp((1.25 - width / height) / 0.6);

    // The camera glides from one point of view to the next, and leans toward the pointer.
    const wanted = SHOTS[this.shot];
    for (const key of ["eye", "target", "fish"]) now[key] = now[key].map((value, axis) => ease(value, wanted[key][axis], 2.4, dt));
    for (const key of ["angle", "yaw", "light"]) now[key] = ease(now[key], wanted[key], 2.4, dt);
    if (this.shot === "around") {
      const turn = time * 0.16 + 0.9;
      now.fish = [Math.sin(turn) * 7.4, Math.sin(turn * 1.7) * 0.9, -5.5 + Math.cos(turn) * 3];
      now.yaw = Math.atan2(Math.cos(turn) * 7.4, -Math.sin(turn) * 3);
    }
    this.peep = ease(this.peep, this.wanted ?? 0, 5, dt);
    const lean = this.still ? [0, 0] : this.pointer;
    this.lean = (this.lean ?? [0, 0]).map((value, axis) => ease(value, lean[axis], 2.5, dt));

    // ---- the play
    const age = time - this.play.since;
    const { name } = this.play;
    const [ARRIVE, BITING] = [0.95, 0.13];
    let [jaw, lunge, prey, fade, hurt, shake] = [0.4 + 0.05 * Math.sin(time * 0.9), 0, null, 1, 0, 0];
    let danger = 0;
    if (name === "hunt") {
      if (age < ARRIVE) {
        jaw = mix(jaw, 0.86, smooth(0.35, ARRIVE, age));
        lunge = -0.22 * smooth(0.3, ARRIVE, age);
        prey = { way: smooth(0, ARRIVE, age) };
        danger = 0.25 * smooth(0.5, ARRIVE, age);
      } else {
        const bite = clamp((age - ARRIVE) / BITING);
        jaw = mix(0.86, 0.17, snap(bite));
        lunge = mix(-0.22, 0.95, 1 - (1 - bite) ** 3) * mix(1, 0.32, smooth(0.5, 1.8, age - ARRIVE));
        prey = { way: 1, held: 1 };
        danger = 1;
        hurt = Math.exp(-(age - ARRIVE) * 3.2);
        shake = hurt * 0.09;
        if (!this.play.burst) { this.play.burst = true; this.burst(90, CORAL, 2.6); }
      }
    } else if (name === "held") {
      [jaw, lunge, prey, danger] = [0.17 + 0.012 * Math.sin(time * 21) * smooth(0.6, 1, Math.sin(time * 0.8)), 0.3, { way: 1, held: 1 }, 0.72 + 0.28 * Math.sin(time * 2.2)];
    } else if (name === "freed") {
      jaw = mix(0.17, 0.62, smooth(0, 0.5, age));
      lunge = 0.3 * (1 - smooth(0, 1, age));
      prey = { way: 1, held: 1 - smooth(0.25, 1.5, age), flee: smooth(0.3, 1.7, age) };
      danger = 1 - smooth(0, 0.9, age);
      if (age > 1.8) this.act("calm");
    } else if (name === "crushed") {
      jaw = mix(0.17, 0.02, snap(clamp(age / 0.12)));
      lunge = 0.3 * (1 - smooth(0.4, 1.6, age));
      hurt = Math.exp(-age * 4) * 0.8;
      shake = hurt * 0.07;
      danger = 1 - smooth(0.3, 1.4, age);
      if (!this.play.burst) { this.play.burst = true; this.burst(170, CORAL, 3.4); }
      if (age > 1.7) this.act("calm");
    }
    this.alarm = this.still ? danger : ease(this.alarm, danger, danger > this.alarm ? 26 : 5, dt);

    // ---- the fish
    const fish = now.fish.map((value, axis) => value + [narrow * (axis === 0 ? -1.6 : 0), Math.sin(time * 0.7) * 0.07 + narrow * 1.15, 0][axis]);
    const depth = narrow * 2.6;
    // At rest, the fish shows its side and the bait does not hide its eye.
    this.rest = ease(this.rest ?? 0, this.shot === "case" && name === "calm" ? 1 : 0, this.still ? 1e3 : 2.5, dt);
    const heading = now.yaw - this.rest * 0.42 + Math.sin(time * 0.31) * 0.05 + this.lean[0] * 0.05;
    const front = [Math.sin(heading), 0, Math.cos(heading)];
    const jitter = () => (Math.random() - 0.5) * shake;
    const model = chain(move(fish[0] + front[0] * lunge + jitter(), fish[1] + jitter(), fish[2] + front[2] * lunge - depth), turnY(heading), turnZ(Math.sin(time * 0.53) * 0.03), turnX(Math.sin(time * 0.41) * 0.03 + 0.05 - this.lean[1] * 0.03));
    // The rod is a spring, and the bait hangs under it.
    const push = [Math.sin(time * 0.8) * 0.05 + Math.sin(time * 1.37) * 0.03, Math.sin(time * 0.66) * 0.045 - lunge * 0.42];
    for (const axis of [0, 1]) {
      this.sway[axis + 2] += ((push[axis] - this.sway[axis]) * 60 - this.sway[axis + 2] * 7) * dt;
      this.sway[axis] += this.sway[axis + 2] * dt;
    }
    const eyes = name === "calm" ? [clamp(this.lean[0] * 0.8 + 0.25, -1, 1), this.lean[1] * 0.7] : [0.1, -0.45];
    this.gaze = this.gaze.map((value, axis) => ease(value, eyes[axis], 7, dt));
    const blink = Math.max(0, 1 - Math.abs(((time + 1.3) % 5.7) - 0.12) / 0.12);
    this.lids = ease(this.lids, this.shot === "calm" ? 0.72 : name === "calm" ? 0.2 : 0.05, 6, dt);
    const { bones } = poseFish({ jaw, sway: [this.sway[0], this.sway[1]], bait: [-this.sway[0] * 0.6, -this.sway[1] * 0.4 + 0.04 * Math.sin(time * 1.1)], gaze: this.gaze, lids: clamp(this.lids + blink), flap: 0.34 * Math.sin(time * 1.25), tail: 0.42 * Math.sin(time * 1.5 - 3.4) });
    const bait = chain(model, baitOf(bones));
    const lamp = [bait[12], bait[13], bait[14]];
    const flicker = 1 + 0.05 * Math.sin(time * 7.3) * Math.sin(time * 3.1) + hurt * 0.6;
    const tint = JADE.map((value, axis) => mix(value, CORAL[axis], this.alarm) * flicker);
    const actors = [
      { gpu: this.fish, bones, model, swim: 0.42, pace: 1.5, gaze: this.gaze, shadow: true },
      { gpu: this.page, bones: STILL, model: chain(bait, turnY(-heading * 0.72 + Math.sin(time * 0.9) * 0.35), grow(1.12)), page: [...tint, 1.35] },
    ];

    // ---- the intruder
    if (prey) {
      const bite = apply(model, BITE).slice(0, 3);
      const start = [lamp[0] - 6.4, lamp[1] + 2.1, lamp[2] + 1.4];
      let place = bezier(start, [lamp[0] - 2.4, lamp[1] - 0.7, lamp[2] + 1.6], lamp, prey.way);
      if (prey.held) place = place.map((value, axis) => mix(value, bite[axis], prey.held));
      if (prey.flee) place = bezier(bite, [bite[0] - 1.6, bite[1] - 0.7, bite[2] + 1.4], start, prey.flee);
      const nervous = prey.held ? 0.012 : 0.03;
      place = place.map((value) => value + (Math.random() - 0.5) * nervous * (this.still ? 0 : 1));
      const turn = prey.flee ? -1.9 : prey.held ? heading + Math.PI + 0.5 : 1.35;
      actors.push({ gpu: this.intruder, bones: STILL, model: chain(move(...place), turnY(turn), turnZ(time * (prey.held ? 0 : 3)), turnX(0.2), grow(prey.held ? 1.25 : 1.15)), fade, alarm: 1, pulse: Math.sin(time * 17), swim: 0, shadow: true });
      this.prey = place;
    } else this.prey = null;

    // ---- the other decoys: far away in the dark, or turning around the fish on their page
    this.near = ease(this.near ?? 0, this.shot === "decoys" ? 1 : 0, 2.4, dt);
    this.decoys.forEach((decoy, index) => {
      const hot = decoy.state === "damaged" || decoy.state === "lost";
      const awake = decoy.state === "armed" || decoy.state === "touched" || hot;
      const pointed = this.near > 0.5 && decoy.id === this.pointed;
      const toward = (value, wanted, speed) => (this.still ? wanted : ease(value, wanted, speed, dt));
      decoy.heat = toward(decoy.heat, hot || decoy.state === "touched" ? 1 : 0, 6);
      decoy.power = toward(decoy.power ?? 0, awake ? 1 : 0.1, 2);
      decoy.close = toward(decoy.close ?? 0, pointed ? 1 : 0, 9);
      // Spread evenly, but only on the side without text.
      const away = [((index * 0.618 + 0.1) % 1) * 7.4 + 0.1 - narrow * 3.4, ((index * 0.755 + 0.86) % 1) * 5.6 - 2.3, -5 - (index % 5) * 1.3];
      const turn = (index / this.decoys.length) * Math.PI * 2 + time * 0.11;
      const ring = [fish[0] + Math.sin(turn) * 2.75, fish[1] + 0.1 + 0.95 * Math.sin(index * 1.7), fish[2] + Math.cos(turn) * 2.75 - depth];
      const front = [fish[0] - 1.1, fish[1] + 0.3, fish[2] + 4.4 - depth];
      const place = away.map((value, axis) => mix(mix(value, ring[axis], this.near), front[axis], decoy.close) + (axis === 1 ? 0.12 * Math.sin(time * 0.5 + index * 1.9) : 0));
      const color = JADE.map((value, axis) => mix(value, CORAL[axis], decoy.heat));
      const facing = mix(Math.sin(time * 0.3 + index) * 0.6, Math.sin(turn) * 0.5, this.near) * (1 - decoy.close);
      const born = smooth(0, 0.8, this.still ? 1 : time - decoy.born);
      actors.push({ gpu: this.page, bones: STILL, model: chain(move(...place), turnY(facing), turnZ(Math.sin(time * 0.42 + index * 2.1) * 0.1), grow(mix(mix(0.62, 0.95, this.near), 1.35, decoy.close) * born)), page: [...color, mix(mix(0.5, 0.75, this.near), 1.2, decoy.close) * decoy.power * (1 + 0.15 * Math.sin(time * 1.6 + index * 1.3))] });
    });

    this.drift(dt);
    const eye = [now.eye[0] + this.lean[0] * 0.35 + jitter() * 0.6, now.eye[1] + this.lean[1] * 0.2 + jitter() * 0.6, now.eye[2]];
    this.renderer.draw(actors, {
      eye, target: now.target, angle: now.angle * (1 + narrow * 0.25), time, alarm: this.alarm, hurt, lamp, lampColor: tint, lampTarget: apply(model, [0, 0.05, 0.4]).slice(0, 3),
      dust: this.dust, sparks: this.flying, peep: this.peep, glass: this.glass, light: now.light,
    });
  }

  burst(count, color, speed) {
    const from = this.prey ?? [0, 0, 0];
    for (let index = 0; index < count && this.sparks.length < 260; index++) {
      const [a, b] = [Math.random() * Math.PI * 2, Math.acos(Math.random() * 2 - 1)];
      const power = speed * (0.25 + Math.random());
      const bubble = Math.random() < 0.35;
      this.sparks.push({ at: [...from], go: [Math.sin(b) * Math.cos(a) * power, Math.cos(b) * power, Math.sin(b) * Math.sin(a) * power], life: 0.7 + Math.random() * 1.5, age: 0, bubble, color: bubble ? [0.25, 0.6, 0.62] : color });
    }
  }

  drift(dt) {
    const data = [];
    this.sparks = this.sparks.filter((spark) => (spark.age += dt) < spark.life);
    for (const spark of this.sparks) {
      const drag = Math.exp(-3.4 * dt);
      spark.go = spark.go.map((value, axis) => value * drag + (axis === 1 && spark.bubble ? 2.2 * dt : 0));
      spark.at = spark.at.map((value, axis) => value + spark.go[axis] * dt);
      const left = 1 - spark.age / spark.life;
      data.push(...spark.at, spark.bubble ? 0.022 : 0.016 * left + 0.006, ...spark.color, (spark.bubble ? 0.5 : 2.6) * left);
    }
    this.renderer.refresh(this.flying, new Float32Array(data));
  }
}
