// From Slowlight (MIT, Copyright (c) 2026 Dawid Olko; NOTICE): shaders/lib.wgsl, what its
// wallpapers share. Changed: the frame uniform and the bindings are common.wgsl's, the helpers
// read our fields, what these four do not use is left out, and `picture` does what entry.wgsl does.

fn hour() -> f32 { return 19.0; }
fn aspect() -> f32 { return frame.size.x * frame.size.w; }
fn pixel() -> f32 { return 2.0 * frame.size.w; }
fn point_size() -> f32 { return 2.0 * frame.view.z / frame.view.y; }
fn sun_x() -> f32 { return frame.sun.x; }
fn sun_y() -> f32 { return frame.sun.y; }
fn day() -> f32 { return frame.sun.z; }
fn dusk() -> f32 { return frame.sun.w; }
fn night() -> f32 { return 1.0 - frame.sun.z - frame.sun.w; }
fn tone(i: i32) -> vec3f { return frame.colour[i].rgb; }

fn baked(uv: vec2f) -> vec4f {
  return textureSampleLevel(bake_texture, linear_sampler, uv, 0.0);
}

fn saturate1(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }
fn luma(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
fn turn(a: f32) -> mat2x2f { return mat2x2f(cos(a), sin(a), -sin(a), cos(a)); }

fn mix_bits(v: vec2u) -> vec2u {
  var q = v * 1664525u + 1013904223u;
  q.x += q.y * 1664525u;
  q.y += q.x * 1664525u;
  q = q ^ (q >> vec2u(16u));
  q.x += q.y * 1664525u;
  q.y += q.x * 1664525u;
  return q ^ (q >> vec2u(16u));
}

fn cell(p: vec2f) -> vec2u { return vec2u(vec2i(p) + vec2i(32768)); }
fn hash22(p: vec2f) -> vec2f { return vec2f(mix_bits(cell(p)) >> vec2u(8u)) / 16777216.0; }
fn hash21(p: vec2f) -> f32 { return hash22(p).x; }
fn hash11(x: f32) -> f32 { return hash22(vec2f(x, 7.0)).x; }

fn gradient(c: vec2f) -> vec2f {
  let h = hash22(c) * 2.0 - 1.0;
  return h * 1.35;
}

/* Gradient noise with its slope: x is the value in about -1..1, yz the derivative. */
fn noised(p: vec2f) -> vec3f {
  let i = floor(p);
  let f = p - i;
  let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let du = 30.0 * f * f * (f * (f - 2.0) + 1.0);
  let ga = gradient(i);
  let gb = gradient(i + vec2f(1.0, 0.0));
  let gc = gradient(i + vec2f(0.0, 1.0));
  let gd = gradient(i + vec2f(1.0, 1.0));
  let va = dot(ga, f);
  let vb = dot(gb, f - vec2f(1.0, 0.0));
  let vc = dot(gc, f - vec2f(0.0, 1.0));
  let vd = dot(gd, f - vec2f(1.0, 1.0));
  let k = va - vb - vc + vd;
  let value = va + u.x * (vb - va) + u.y * (vc - va) + u.x * u.y * k;
  let slope = ga + u.x * (gb - ga) + u.y * (gc - ga) + u.x * u.y * (ga - gb - gc + gd)
    + du * (u.yx * k + vec2f(vb, vc) - va);
  return vec3f(value, slope);
}

fn noise(p: vec2f) -> f32 { return noised(p).x; }

/* Cheap value noise in 0..1, for textures and masks. */
fn soft(p: vec2f) -> f32 {
  let i = floor(p);
  let f = p - i;
  let u = f * f * (3.0 - 2.0 * f);
  let a = hash22(i);
  let b = hash22(i + vec2f(1.0, 0.0));
  let c = hash22(i + vec2f(0.0, 1.0));
  let d = hash22(i + vec2f(1.0, 1.0));
  return mix(mix(a.x, b.x, u.x), mix(c.x, d.x, u.x), u.y);
}

fn fbm(p: vec2f, octaves: i32) -> f32 {
  var q = p;
  var amplitude = 0.5;
  var sum = 0.0;
  for (var i = 0; i < octaves; i++) {
    sum += amplitude * noise(q);
    q = vec2f(1.6 * q.x + 1.2 * q.y, -1.2 * q.x + 1.6 * q.y) + 17.3;
    amplitude *= 0.5;
  }
  return sum;
}

fn soft_fbm(p: vec2f, octaves: i32) -> f32 {
  var q = p;
  var amplitude = 0.5;
  var sum = 0.0;
  var total = 0.0;
  for (var i = 0; i < octaves; i++) {
    sum += amplitude * soft(q);
    total += amplitude;
    q = vec2f(1.6 * q.x + 1.2 * q.y, -1.2 * q.x + 1.6 * q.y) + 17.3;
    amplitude *= 0.5;
  }
  return sum / total;
}

/* A quiet sky: few bright stars, many faint ones, none of them on a grid. */
fn stars(p: vec2f) -> f32 {
  var sum = 0.0;
  for (var i = 0; i < 3; i++) {
    let scale = 9.0 * pow(2.1, f32(i));
    let g = p * scale + f32(i) * 31.7;
    let c = floor(g);
    let r = hash22(c);
    let s = hash22(c + 77.0);
    let rank = pow(s.x, 6.0) * pow(0.62, f32(i));
    let width = point_size() * (0.55 + 0.95 * rank) * scale;
    let d = g - c - 0.15 - 0.7 * r;
    sum += exp(-dot(d, d) / (width * width)) * (0.10 + 1.25 * rank) * step(0.30, s.y);
  }
  return sum;
}


/* Leaves everything under 0.8 alone and rolls brighter light off towards white. */
fn shoulder(c: vec3f) -> vec3f {
  let over = max(c - 0.8, vec3f(0.0));
  return min(c, vec3f(0.8)) + over / (1.0 + over * 5.0);
}

fn picture(uv: vec2f) -> vec3f {
  let p = vec2f((uv.x * 2.0 - 1.0) * aspect(), 1.0 - uv.y * 2.0);
  return encode(shoulder(paint(p, uv)));
}
