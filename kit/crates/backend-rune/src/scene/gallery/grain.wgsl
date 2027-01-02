// Grain Gradient, its "wave", from Paper Shaders (Apache License 2.0; NOTICE):
// packages/shaders/src/shaders/grain-gradient.ts. Changed: translated from GLSL to WGSL; the wave
// alone, with the "wave" preset's numbers; the noise texture and the simplex noise replaced by a
// value noise of our own.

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

fn turn(p: vec2f, a: f32) -> vec2f {
  return vec2f(cos(a) * p.x - sin(a) * p.y, sin(a) * p.x + cos(a) * p.y);
}

fn picture(uv: vec2f) -> vec3f {
  let t = 0.1 * (seconds() + 7.0);
  // The library's pattern space: points from the middle, y up.
  let pts = (uv - 0.5) * frame.size.xy / frame.view.z * vec2f(1.0, -1.0);
  let shape_uv = pts * 0.005;
  let grain_uv = pts * 1.6;
  let wave = cos(0.5 * shape_uv.x - 4.0 * t) * sin(1.5 * shape_uv.x + 2.0 * t) * (0.75 + 0.25 * cos(6.0 * t));
  var shape = 1.0 - smoothstep(-1.0, 1.0, shape_uv.y + wave);
  let count = 3.0;
  let base = value(grain_uv * 0.5) * 2.0 - 1.0;
  var f1 = 0.0;
  var f2 = 0.0;
  var f3 = 0.0;
  var amp = 0.2;
  var n0 = 0.002 * grain_uv + 10.0;
  var n2 = 0.001 * grain_uv;
  var n3 = turn(0.4 * grain_uv, 2.0);
  for (var i = 0; i < 3; i++) {
    n0 = turn(n0, 0.3);
    n2 = turn(n2, 0.3);
    n3 = turn(n3, 0.3);
    f1 += value(n0) * amp;
    f3 += value(n2) * amp;
    f2 += value(n3) * amp;
    n0 *= 1.99;
    n2 *= 1.99;
    n3 *= 1.99;
    amp *= 0.6;
  }
  let dist = base * (value(grain_uv * 0.2) * 2.0 - 1.0) - f1;
  let noise = clamp(0.75 * base - f2 - f3, 0.0, 1.0);
  shape += 0.15 * 2.0 / count * (dist + 0.5);
  shape += 0.5 * 10.0 / count * noise;
  let aa = fwidth(shape);
  shape = clamp(shape - 0.5 / count, 0.0, 1.0);
  let total = smoothstep(0.0, 0.7 + 2.0 * aa, clamp(shape * count, 0.0, 1.0));
  let mixer = shape * (count - 1.0);
  var gradient = frame.colour[1].rgb;
  for (var i = 1; i < 3; i++) {
    let l = smoothstep(0.15 - aa, 0.85 + aa, clamp(mixer - f32(i - 1), 0.0, 1.0));
    gradient = mix(gradient, frame.colour[1 + i].rgb, l);
  }
  return mix(frame.colour[0].rgb, gradient, total);
}
