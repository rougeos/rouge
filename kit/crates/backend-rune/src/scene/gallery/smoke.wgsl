// Smoke Ring, from Paper Shaders (Apache License 2.0; NOTICE):
// packages/shaders/src/shaders/smoke-ring.ts. Changed: translated from GLSL to WGSL; the "solar"
// preset's numbers with five layers of noise; the noise texture replaced by a hash of our own; the
// dither left to ours.

fn hash(p: vec2f) -> f32 {
  var q = fract(p.xyx * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}

fn value(p: vec2f) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let u = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2f(1.0, 0.0)), u.x), mix(hash(i + vec2f(0.0, 1.0)), hash(i + vec2f(1.0, 1.0)), u.x), u.y);
}

const NOISE_SCALE: f32 = 2.0;

fn ring_noise(x: f32, pu: vec2f, t: f32) -> f32 {
  let period = abs(NOISE_SCALE * TAU);
  var n0 = pu + 0.03 * t;
  var n1 = vec2f(fract(pu.x / period) * period, pu.y) + 0.03 * t;
  var total = vec2f(0.0);
  var amp = 0.4;
  for (var i = 0; i < 5; i++) {
    total += vec2f(value(n0), value(n1)) * amp;
    n0 *= 1.99;
    n1 *= 1.99;
    amp *= 0.65;
  }
  return mix(total.y, total.x, smoothstep(-0.25, 0.25, x));
}

fn picture(uv: vec2f) -> vec3f {
  let t = seconds();
  // The library's object space (the shorter side is 1, y up), at twice the size and a side lower.
  let least = min(frame.size.x, frame.size.y);
  var p = (uv - 0.5) * frame.size.xy / least * vec2f(1.0, -1.0);
  p = (p + vec2f(0.0, 1.0)) / 2.0;
  let period = 6.0;
  let t1 = fract((0.1 * t + 3.0) / period) * period;
  let t2 = fract(0.1 * t / period) * period;
  let blend = 0.5 + 0.5 * sin(0.1 * t * 3.14159265 / 3.0 - 0.5 * 3.14159265);
  let angle = atan2(p.y, p.x) + 0.001;
  let radial = 0.5 * length(p) - inverseSqrt(max(1e-4, length(p)));
  let noise = mix(ring_noise(p.x, vec2f(angle, t1 - radial) * NOISE_SCALE, t), ring_noise(p.x, vec2f(angle, t2 - radial) * NOISE_SCALE, t), blend);
  p *= 0.8 + 1.2 * noise;
  let radius = 0.4;
  let thickness = 0.8;
  let d = length(p);
  var ring = 1.0 - smoothstep(radius, radius + thickness, d);
  ring *= smoothstep(radius - 8.0 * thickness, radius, d);
  let mixer = ring * ring * 3.0;
  // The colors, from the ring's core outward: the last is let through by two fifths.
  var gradient = vec4f(frame.colour[4].rgb, 0.4);
  gradient = vec4f(gradient.rgb * gradient.a, gradient.a);
  for (var i = 2; i >= 0; i--) {
    gradient = mix(gradient, vec4f(frame.colour[1 + i].rgb, 1.0), clamp(mixer - f32(2 - i), 0.0, 1.0));
  }
  return gradient.rgb * ring + frame.colour[0].rgb * (1.0 - gradient.a * ring);
}
