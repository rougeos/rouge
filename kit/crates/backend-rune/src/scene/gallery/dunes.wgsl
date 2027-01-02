// Dunes, from Slowlight (MIT, Copyright (c) 2026 Dawid Olko; NOTICE): wallpapers/dunes.wgsl, unchanged
// below, without its head of notes. Its colors are the wallpaper's first palette, dusk and night (gallery.rs,
// where the sun at dusk is made warmer).


const HORIZON: f32 = 0.30;

fn ridge(phase: f32) -> f32 {
  let f = fract(phase);
  let rise = f / 0.7;
  let fall = (1.0 - f) / 0.3;
  return select(fall * fall * (1.6 - 0.6 * fall), rise * rise * (3.0 - 2.0 * rise) * 0.45 + 0.55 * rise * rise, f < 0.7);
}

fn terrain(q: vec2f) -> f32 {
  let bend = noise(q * vec2f(0.13, 0.10));
  let drift = noise(q * vec2f(0.31, 0.21) + 11.0);
  let strength = 0.35 + 0.65 * soft(q * 0.11 + 3.0);
  let big = ridge(q.x * 0.115 + q.y * 0.045 + bend * 1.25 + drift * 0.28 + 0.2);
  let small = ridge(q.x * 0.33 - q.y * 0.12 + bend * 1.8 + drift * 0.75 + 0.61);
  return big * strength * 2.5 + small * 0.34 * (1.0 - 0.6 * big) + bend * 0.7;
}

fn eye(p: vec2f) -> vec3f {
  return normalize(vec3f(p.x * 0.52, (p.y - HORIZON) * 0.52, 1.0));
}

fn lamp() -> vec3f {
  return normalize(vec3f(sun_x() * 1.15, 0.12 + 0.75 * abs(sun_y()), 0.42));
}

fn bake(p: vec2f, uv: vec2f) -> vec4f {
  let ray = eye(p);
  let origin = vec3f(16.5, 4.5, 6.0);
  var t = 0.6;
  var step = 0.0;
  var hit = false;
  for (var i = 0; i < 340; i++) {
    let q = origin + ray * t;
    let gap = q.y - terrain(q.xz);
    if (gap < 0.0) {
      hit = true;
      break;
    }
    step = max(gap * 0.34, 0.0021 * t);
    t += step;
    if (t > 260.0 || q.y > 5.2) { break; }
  }
  if (!hit) { return vec4f(-1.0, 0.0, 0.0, 0.0); }
  var near = t - step;
  for (var i = 0; i < 7; i++) {
    let middle = 0.5 * (near + t);
    let q = origin + ray * middle;
    if (q.y < terrain(q.xz)) { t = middle; } else { near = middle; }
  }
  let q = origin + ray * t;
  let e = max(0.02, t * 0.0022);
  let h = terrain(q.xz);
  let normal = normalize(vec3f(
    terrain(q.xz - vec2f(e, 0.0)) - terrain(q.xz + vec2f(e, 0.0)),
    2.0 * e,
    terrain(q.xz - vec2f(0.0, e)) - terrain(q.xz + vec2f(0.0, e))));
  let light = lamp();
  var shade = 1.0;
  var s = 0.05 + 0.07 * hash21(floor(uv * frame.size.xy));
  for (var i = 0; i < 48; i++) {
    let r = q + vec3f(0.0, 0.02, 0.0) + light * s;
    let gap = r.y - terrain(r.xz);
    shade = min(shade, 0.5 + 0.5 * gap / (0.045 * s));
    if (shade < 0.0) { break; }
    s += clamp(gap * 0.45, 0.035, 0.9);
  }
  shade = smoothstep(0.0, 1.0, shade);
  let ripple_fade = exp(-t * 0.075);
  let wander = noise(q.xz * 0.9) * 2.4 + noise(q.xz * 2.7) * 0.7;
  let ripple = sin((q.x * 5.4 + q.z * 1.7) * 2.6 + wander * 2.6) * ripple_fade * smoothstep(0.35, 0.95, normal.y);
  let grains = (soft(q.xz * 64.0) - 0.5) * exp(-t * 0.16) * 1.5;
  let tilted = normalize(normal + vec3f(ripple * 0.17 + grains * 0.10, 0.0, ripple * 0.05));
  let direct = max(dot(tilted, light), 0.0) * shade;
  let open = saturate1(0.45 + 0.42 * normal.y + 0.10 * h);
  return vec4f(t, direct, open * (1.0 + grains * 0.10), saturate1(h * 0.36));
}

fn sky(p: vec2f, disc: f32) -> vec3f {
  let up = saturate1((p.y - HORIZON) / 1.0);
  var colour = mix(tone(1), tone(0), 1.0 - exp(-up * 2.6));
  let place = vec2f(sun_x() * aspect() * 0.72, HORIZON - 0.03 + abs(sun_y()) * 1.35);
  let d = distance(p, place);
  let low = 1.0 - smoothstep(0.1, 0.8, abs(sun_y()));
  colour += tone(4) * (0.32 * exp(-d * 3.2) * (0.3 + low) + 0.10 * exp(-d * 1.1) * low) * (1.0 - 0.75 * night());
  let radius = mix(0.055, 0.042, night());
  colour = mix(colour, tone(4) * mix(1.25, 0.95, night()), smoothstep(radius + 0.004, radius - 0.004, d) * disc);
  let streak = soft_fbm(vec2f(p.x * 0.9 + seconds() * 0.004, p.y * 7.0 - p.x * 0.5), 4);
  let cloud = smoothstep(0.52, 0.86, streak) * smoothstep(0.02, 0.3, up) * 0.32;
  colour = mix(colour, mix(tone(1), tone(4), 0.45), cloud * (1.0 - night()));
  if (night() > 0.01) { colour += tone(5) * stars(p) * night() * smoothstep(0.0, 0.35, up); }
  return colour;
}

fn view(p: vec2f, uv: vec2f) -> vec3f {
  let layer = baked(uv);
  if (layer.x < 0.0) { return sky(p, 1.0); }
  let above = sky(vec2f(p.x, HORIZON), 0.0);
  let q = vec2f(16.5, 6.0) + eye(p).xz * layer.x;
  let wind = seconds() * 0.16;
  let shade = smoothstep(0.30, 0.62, soft_fbm(q * 0.045 + vec2f(wind * 0.06, 0.0), 3));
  let light = layer.y * mix(0.55, 1.12, shade);
  var colour = mix(tone(3) * (0.42 + 0.62 * layer.z), tone(2), saturate1(light * 1.12));
  colour += tone(2) * light * light * 0.16;
  let veil = soft_fbm(vec2f(q.x * 0.55 - wind * 2.4, q.y * 0.10 + p.y * 3.0), 3);
  let lifted = smoothstep(0.50, 0.85, veil) * layer.w * smoothstep(3.0, 24.0, layer.x);
  colour = mix(colour, tone(5), lifted * (0.16 + 0.22 * dusk()));
  let haze = 1.0 - exp(-pow(layer.x * 0.0125, 1.25));
  return mix(colour, above, haze * 0.93);
}

/* A crest is a jump in depth. Only the few pixels on it are mixed with their four neighbours. */
fn paint(p: vec2f, uv: vec2f) -> vec3f {
  let x = vec2f(frame.size.z, 0.0);
  let y = vec2f(0.0, frame.size.w);
  let depth = vec4f(baked(uv + x).x, baked(uv - x).x, baked(uv + y).x, baked(uv - y).x);
  let near = min(min(depth.x, depth.y), min(depth.z, depth.w));
  let far = max(max(depth.x, depth.y), max(depth.z, depth.w));
  var colour = view(p, uv);
  if (far - near > abs(far) * 0.06) {
    let right = vec2f(x.x * 2.0 * aspect(), 0.0);
    let down = vec2f(0.0, y.y * -2.0);
    let around = view(p + right, uv + x) + view(p - right, uv - x) + view(p + down, uv + y) + view(p - down, uv - y);
    colour = (colour * 2.0 + around) / 6.0;
  }
  return colour;
}
