// The light under the sea. The bait is the main lamp: it draws the shadows of the
// teeth, it glows in the water around it, and the water eats the colours far away.

import { BONES } from "./creatures.js";

const HEAD = `#version 300 es
precision highp float;
`;

const SKIN = `${HEAD}
uniform mat4 uBones[${BONES}];
uniform mat4 uModel;
uniform float uTime, uSwim, uPace;
vec4 swim(vec4 p, inout vec3 n) {
  float s = smoothstep(.1, -4.2, p.z);
  float a = uTime * uPace + p.z * 1.15;
  float reach = uSwim * s * s;
  p.x += reach * sin(a);
  n.z -= n.x * reach * 1.15 * cos(a);
  return p;
}
`;

/** Everything that happens between a point and the eye. */
const WATER = `
uniform vec3 uEye, uLamp, uLampColor;
uniform float uAlarm;
const vec3 DEEP = vec3(.0016, .0062, .0088);
// Light sent back by the water along a ray, from a lamp with a soft core. This integral has an exact answer.
float haze(vec3 from, vec3 ray, float reach, vec3 lamp) {
  vec3 q = from - lamp;
  float b = dot(ray, q);
  float h = sqrt(max(dot(q, q) - b * b, 0.) + .05);
  return (atan((reach + b) / h) - atan(b / h)) / h;
}
vec3 through(vec3 light, vec3 from, vec3 world) {
  vec3 way = world - from;
  float far = length(way);
  // Red disappears first, blue travels the furthest.
  vec3 left = exp(-far * vec3(.105, .06, .055));
  return light * left + DEEP * (1. - left) + uLampColor * haze(from, way / far, far, uLamp) * .0105;
}
`;

export const SHADOW = {
  vertex: `${SKIN}
uniform mat4 uView;
layout(location=0) in vec3 aPoint;
layout(location=4) in float aBone;
void main() { vec3 n = vec3(0.); gl_Position = uView * uModel * swim(uBones[int(aBone)] * vec4(aPoint, 1.), n); }`,
  fragment: `${HEAD}void main() {}`,
};

export const CREATURE = {
  vertex: `${SKIN}
uniform mat4 uView, uShade;
layout(location=0) in vec3 aPoint;
layout(location=1) in vec3 aNormal;
layout(location=2) in vec3 aPaint;
layout(location=3) in vec4 aFinish;
layout(location=4) in float aBone;
out vec3 vWorld, vNormal, vLocal, vPaint;
out vec4 vShade;
flat out vec4 vFinish;
out float vGlow;
void main() {
  mat4 bone = uBones[int(aBone)];
  vec3 normal = mat3(bone) * aNormal;
  vec4 world = uModel * swim(bone * vec4(aPoint, 1.), normal);
  vWorld = world.xyz;
  vNormal = mat3(uModel) * normal;
  vLocal = aPoint;
  vPaint = aPaint;
  vFinish = aFinish;
  vGlow = aFinish.z;
  vShade = uShade * world;
  gl_Position = uView * world;
}`,
  fragment: `${HEAD}
precision highp sampler2DShadow;
${WATER}
uniform sampler2DShadow uShadow;
uniform float uTime, uFade, uPulse;
uniform vec2 uGaze;
uniform vec4 uPage;
in vec3 vWorld, vNormal, vLocal, vPaint;
in vec4 vShade;
flat in vec4 vFinish;
in float vGlow;
out vec4 color;
const float PI = 3.14159265;

float hash(vec3 p) { p = fract(p * .3183 + .1); p *= 17.; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
float noise(vec3 x) {
  vec3 i = floor(x), f = fract(x);
  f = f * f * (3. - 2. * f);
  return mix(mix(mix(hash(i), hash(i + vec3(1,0,0)), f.x), mix(hash(i + vec3(0,1,0)), hash(i + vec3(1,1,0)), f.x), f.y),
             mix(mix(hash(i + vec3(0,0,1)), hash(i + vec3(1,0,1)), f.x), mix(hash(i + vec3(0,1,1)), hash(i + vec3(1,1,1)), f.x), f.y), f.z);
}

float softbox(vec3 r, vec3 dir, vec2 size, float blur) {
  float d = dot(r, dir);
  if (d <= 0.) return 0.;
  vec3 right = normalize(cross(vec3(0., 1., 0.), dir));
  vec2 p = abs(vec2(dot(r, right), dot(r, cross(dir, right))) / d);
  vec2 q = 1. - smoothstep(max(size - blur, 0.), size + blur, p);
  return q.x * q.y;
}

// What the metal reflects: the faint surface far above, and two cold lamps behind.
vec3 around(vec3 r, float rough) {
  float blur = mix(.05, 1.2, rough);
  vec3 c = mix(vec3(.003, .01, .013), vec3(.03, .075, .09), smoothstep(-.3, 1., r.y));
  c += vec3(.42, .82, 1.) * .95 * softbox(r, normalize(vec3(.35, 1., .15)), vec2(.75, .3), blur) * (1. - rough * .5);
  c += vec3(.35, .75, .95) * 1.3 * softbox(r, normalize(vec3(.95, .15, -.75)), vec2(.16, .9), blur);
  c += vec3(.3, .6, .8) * .5 * softbox(r, normalize(vec3(-.6, .5, .8)), vec2(.3, .22), blur) * (1. - rough * .6);
  return c;
}

float shadow() {
  if (vShade.w <= 0.) return 1.;
  vec3 p = vShade.xyz / vShade.w * .5 + .5;
  if (any(lessThan(p, vec3(0.))) || any(greaterThan(p, vec3(1.)))) return 1.;
  vec2 texel = 1.6 / vec2(textureSize(uShadow, 0));
  float light = 0.;
  for (int x = -1; x <= 1; x++) for (int y = -1; y <= 1; y++) light += texture(uShadow, vec3(p.xy + vec2(x, y) * texel, p.z - .0009));
  return light / 9.;
}

void main() {
  vec3 V = normalize(uEye - vWorld);
  vec3 N = normalize(vNormal);
  vec3 face = cross(dFdx(vWorld), dFdy(vWorld));
  if (dot(face, V) < 0.) face = -face;
  if (dot(N, face) < 0.) N = -N;
  float metal = vFinish.x, rough = vFinish.y;
  vec3 paint = vPaint, light = vec3(0.);
  vec3 jade = vec3(.22, 1., .66), coral = vec3(1., .17, .08);
  int kind = int(vFinish.w + .5);

  if (kind == 2) {
    // Old metal: worn at the edges, stained by the sea.
    float stain = noise(vLocal * 5.) * .6 + noise(vLocal * 17.) * .4;
    paint = mix(paint, paint * vec3(.55, 1.05, .95), smoothstep(.45, .8, stain));
    rough = clamp(rough + (stain - .5) * .34, .12, .9);
    float turn = atan(vLocal.x, vLocal.y) / PI * 9.;
    float seam = smoothstep(.0, .05, abs(fract(turn) - .5)) ;
    paint *= mix(.35, 1., seam);
    vec2 bolt = vec2(fract(turn * 2.) - .5, fract(vLocal.z * 6.2) - .5);
    float head = 1. - smoothstep(.07, .1, length(bolt * vec2(.5, 1.)));
    paint = mix(paint, vec3(.3, .32, .32), head * .5);
  } else if (kind == 1) {
    // The peephole: a deep lens, an iris with blades that follows you.
    vec3 p = normalize(vLocal / vec3(.27, .27, .2));
    vec2 q = p.xy - uGaze * .34;
    float r = length(q) + step(p.z, 0.) * 2.;
    float open = mix(.3, .14, uAlarm) + .012 * sin(uTime * 1.7);
    float a = atan(q.y, q.x);
    float blades = .6 + .4 * abs(sin(a * 4. + r * 5. + uTime * .25));
    float fine = .75 + .25 * sin(a * 46.);
    float iris = smoothstep(open, open + .035, r) * (1. - smoothstep(.56, .68, r));
    float ring = smoothstep(.7, .73, length(p.xy)) * (1. - smoothstep(.78, .82, length(p.xy)));
    vec3 tint = mix(jade, coral, uAlarm);
    light = tint * (iris * blades * fine * mix(.85, 1.9, uAlarm) + ring * .35 + (1. - smoothstep(0., .05, r)) * 1.2);
    paint = vec3(.004); metal = 0.; rough = .03;
  } else if (kind == 3) {
    // Skin of the fins: light runs in it when the fish moves.
    float ripple = .55 + .45 * sin(vLocal.y * 7. - uTime * 1.8 + vLocal.z * 3.);
    vec3 tint = mix(vec3(.08, .75, .62), coral, uAlarm * .8);
    light = tint * vGlow * ripple * .34;
  } else if (kind == 4) {
    float wave = .5 + .5 * sin(vLocal.z * 3.2 + uTime * 1.6);
    bool hot = vPaint.r > .9;
    light = hot ? vPaint * vGlow * (.75 + .5 * uPulse) : mix(jade, coral, uAlarm) * vGlow * mix(.35 + .75 * wave, 1.2, uAlarm);
    paint = vec3(.01);
  } else if (kind == 5) {
    // A sheet of paper, or the light that looks like one.
    vec2 p = vLocal.xy / vec2(.29, .38);
    float row = (.62 - p.y) * 7.;
    float words = step(.35, fract(row)) * step(.0, row) * step(row, 9.);
    float width = .35 + .5 * fract(sin(floor(row) * 12.9) * 437.5);
    words *= step(-.72, p.x) * step(p.x, mix(-.72, .74, width));
    float title = step(abs(p.y - .78), .055) * step(-.72, p.x) * step(p.x, -.05);
    float edge = smoothstep(.86, .98, max(abs(p.x), abs(p.y)));
    float ink = max(words, title);
    light = uPage.rgb * uPage.a * vGlow * (mix(.42, 1.5, ink) + edge * .9);
    paint = mix(vec3(.3, .36, .35), vec3(.02), ink) * (1. - min(uPage.a, .8));
  } else if (kind == 6) {
    float inside = smoothstep(.9, -.6, vLocal.z);
    light = coral * inside * (.11 + .5 * uAlarm);
    float ribs = .5 + .5 * sin(vLocal.z * 26.);
    paint *= .5 + .5 * ribs;
  }

  float facing = max(dot(N, V), 0.);
  vec3 base = mix(vec3(.04), paint, metal);
  vec3 edge = base + (max(vec3(1. - rough), base) - base) * pow(1. - facing, 5.);
  vec3 R = reflect(-V, N);

  // The lamp
  vec3 way = uLamp - vWorld;
  float far = length(way);
  vec3 L = way / far;
  float shade = kind == 5 ? 1. : shadow();
  float power = 7.5 / (1. + far * far * 1.15) * shade;
  float lit = max(dot(N, L), 0.);
  vec3 H = normalize(L + V);
  float a = rough * rough + .012;
  float nh = max(dot(N, H), 0.);
  float spread = a * a / (PI * pow(nh * nh * (a * a - 1.) + 1., 2.));
  vec3 c = uLampColor * power * lit * (paint * (1. - metal) * .5 + edge * min(spread, 24.) * .4 + paint * metal * .09);
  // The light that comes from above, almost nothing
  c += paint * (1. - metal * .7) * mix(vec3(.004, .01, .012), vec3(.05, .13, .155), N.y * .5 + .5);
  float hidden = .35 + .65 * smoothstep(-1., .4, N.y);
  c += edge * around(R, rough) * hidden;
  if (kind == 1) c += (.05 + .8 * pow(1. - facing, 4.)) * around(R, .02) * 1.4;
  // A thin cold line on the outline, to cut the fish out of the dark
  c += vec3(.16, .42, .5) * pow(1. - facing, 3.4) * smoothstep(-.4, .9, N.y + .35) * .55 * (kind == 5 ? 0. : 1.);
  c += light;
  color = vec4(through(c, uEye, vWorld) * uFade, uFade);
}`,
};

/** The empty water: a few rays from the surface, and the glow of the lamp. */
export const BACKGROUND = {
  vertex: `${HEAD}
out vec2 vPlace;
void main() { vPlace = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2) * 2. - 1.; gl_Position = vec4(vPlace, .99999, 1.); }`,
  fragment: `${HEAD}
${WATER}
uniform mat4 uBack;
uniform float uTime;
in vec2 vPlace;
out vec4 color;
float hash(float n) { return fract(sin(n) * 43758.5453); }
float noise(float x) { float i = floor(x), f = fract(x); return mix(hash(i), hash(i + 1.), f * f * (3. - 2. * f)); }
void main() {
  vec4 far = uBack * vec4(vPlace, 1., 1.);
  vec3 ray = normalize(far.xyz / far.w - uEye);
  float up = smoothstep(-.35, .75, ray.y + .12 * ray.x);
  vec3 c = mix(DEEP * .55, vec3(.003, .02, .029), up * up);
  // Rays of light fall from a point high above on the left.
  vec2 p = vec2(ray.x + .55, 1.25 - ray.y);
  float a = atan(p.x, p.y) * 9.;
  float beam = noise(a + uTime * .05) * noise(a * 2.3 - uTime * .08 + 7.);
  c += vec3(.02, .085, .11) * smoothstep(.22, .85, beam) * smoothstep(-.25, .65, ray.y) * .6;
  c += uLampColor * haze(uEye, ray, 40., uLamp) * .0105;
  color = vec4(c, 1.);
}`,
};

/** Marine snow, bubbles and sparks: small lights that the lamp reveals. */
export const DUST = {
  vertex: `${HEAD}
${WATER}
uniform mat4 uView;
uniform float uTime, uHeight, uFlying;
layout(location=0) in vec4 aSeed;
layout(location=1) in vec4 aTint;
out vec4 vTint;
void main() {
  vec3 p = aSeed.xyz;
  float size = aSeed.w;
  vec3 tint = aTint.rgb;
  if (uFlying < .5) {
    // An endless box around the eye. Each grain falls slowly and drifts.
    vec3 box = vec3(13., 8., 13.);
    p = p * box + vec3(sin(uTime * .11 + aSeed.x * 40.) * .5, -uTime * (.05 + .07 * aSeed.w), cos(uTime * .09 + aSeed.y * 40.) * .5);
    p = mod(p - uEye + box * .5, box) - box * .5 + uEye;
    float d = distance(p, uLamp);
    tint = uLampColor * 1.5 / (1. + d * d * 2.2) + vec3(.012, .035, .042);
    size = .006 + .016 * aSeed.w * aSeed.w;
  }
  gl_Position = uView * vec4(p, 1.);
  float away = distance(p, uEye);
  gl_PointSize = clamp(uHeight * size * 2.6 / gl_Position.w, 1., 46.);
  float near = smoothstep(.6, 2.2, away);
  vTint = vec4(tint * exp(-away * .07) * near * aTint.a, 1.);
}`,
  fragment: `${HEAD}
in vec4 vTint;
out vec4 color;
void main() {
  float d = length(gl_PointCoord - .5) * 2.;
  color = vec4(vTint.rgb * pow(max(1. - d, 0.), 1.6), 0.);
}`,
};

const SCREEN = `${HEAD}
out vec2 vPlace;
void main() { vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); vPlace = p; gl_Position = vec4(p * 2. - 1., 0., 1.); }`;

/** Halves the picture. The first time, keeps only what is bright. */
export const SHRINK = {
  vertex: SCREEN,
  fragment: `${HEAD}
uniform sampler2D uPicture;
uniform float uFirst;
in vec2 vPlace;
out vec4 color;
vec3 take(vec2 p) {
  vec3 c = min(texture(uPicture, p).rgb, vec3(24.));
  if (uFirst < .5) return c;
  float peak = max(c.r, max(c.g, c.b));
  return c * smoothstep(.35, 1.4, peak) / (1. + peak * .12);
}
void main() {
  vec2 t = .5 / vec2(textureSize(uPicture, 0));
  vec3 c = take(vPlace) * 4.;
  c += take(vPlace + t * vec2(2., 2.)) + take(vPlace + t * vec2(-2., 2.)) + take(vPlace + t * vec2(2., -2.)) + take(vPlace - t * 2.);
  color = vec4(c / 8., 1.);
}`,
};

export const WIDEN = {
  vertex: SCREEN,
  fragment: `${HEAD}
uniform sampler2D uPicture;
in vec2 vPlace;
out vec4 color;
void main() {
  vec2 t = 1. / vec2(textureSize(uPicture, 0));
  vec3 c = vec3(0.);
  for (int x = -1; x <= 1; x++) for (int y = -1; y <= 1; y++) c += texture(uPicture, vPlace + vec2(x, y) * t).rgb * float((2 - abs(x)) * (2 - abs(y)));
  color = vec4(c / 16., 1.);
}`,
};

/** The last step: halo, film curve, and the round glass of the peephole. */
export const DEVELOP = {
  vertex: SCREEN,
  fragment: `${HEAD}
uniform sampler2D uPicture, uHalo;
uniform float uAspect, uPeep, uTime, uHurt, uLight;
uniform vec3 uGlass, uLampTint;
in vec2 vPlace;
out vec4 color;
vec3 film(vec3 x) { return clamp((x * (2.51 * x + .03)) / (x * (2.43 * x + .59) + .14), 0., 1.); }
float hash(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233)) + uTime) * 43758.5453); }
void main() {
  vec2 p = vPlace;
  vec2 q = (p - uGlass.xy) * vec2(uAspect, 1.) / uGlass.z;
  float r = length(q);
  // A peephole bends everything toward its edge.
  float bend = uPeep * smoothstep(1.02, .98, r);
  vec2 bent = uGlass.xy + q * mix(1., .62 + .62 * r * r, bend) * uGlass.z / vec2(uAspect, 1.);
  vec2 away = (bent - .5);
  float split = .0012 + .004 * uHurt + .006 * bend * r * r;
  vec3 c = vec3(texture(uPicture, bent + away * split).r, texture(uPicture, bent).g, texture(uPicture, bent - away * split).b);
  c += texture(uHalo, bent).rgb * .85;
  c *= uLight * (1. - .5 * pow(length(away * vec2(1.1, 1.)), 2.4));
  // The brass ring that holds the glass
  float rim = smoothstep(.99, 1., r) * smoothstep(1.075, 1.065, r);
  float round = 1. - pow(abs((r - 1.032) / .042), 2.);
  float side = .5 + .5 * dot(normalize(q), normalize(vec2(-.5, .8)));
  vec3 brass = vec3(.62, .4, .16) * (.05 + .9 * pow(side, 3.) * round) + uLampTint * .05 * (1. - side);
  c = pow(film(c * 1.25), vec3(1. / 2.2));
  float glass = 1. - uPeep * smoothstep(.985, 1.005, r) * .94;
  c *= glass * (1. - bend * .55 * smoothstep(.7, 1., r));
  c = mix(c, pow(film(brass), vec3(1. / 2.2)), rim * uPeep);
  color = vec4(c + (hash(gl_FragCoord.xy) - .5) / 160., 1.);
}`,
};
