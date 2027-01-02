// Windowlight, from Slowlight (MIT, Copyright (c) 2026 Dawid Olko; NOTICE): wallpapers/windowlight.wgsl, unchanged
// below, without its head of notes. Its colors are the wallpaper's first palette, dusk and night (gallery.rs,
// where the sun at dusk is made warmer).


const SHELF: f32 = -0.60;

/* One pointed leaf from the origin along x. */
fn leaf(p: vec2f, long: f32, wide: f32) -> f32 {
  let s = clamp(p.x / long, 0.0, 1.0);
  let half = wide * sqrt(max(s, 0.0)) * (1.0 - s) * 2.6;
  let over = max(-p.x, p.x - long);
  return max(abs(p.y) - half, over);
}

/* How much of the branch covers a point of the window, blurred by its distance from the wall. */
fn branch(p: vec2f, blur: f32) -> f32 {
  let t = seconds();
  var cover = 0.0;
  for (var b = 0; b < 3; b++) {
    let n = f32(b);
    let wind = 0.035 * sin(t * 0.55 + n * 1.7) + 0.05 * noise(vec2f(t * 0.16 + n * 5.0, 2.0));
    let root = vec2f(-0.78 + 0.16 * n, 0.95 - 0.62 * n);
    var q = turn(0.42 - 0.24 * n - wind) * (p - root);
    q.y += 0.16 * q.x * q.x;
    if (abs(q.y) > 0.42) { continue; }
    cover = max(cover, smoothstep(blur, -blur, max(abs(q.y) - 0.007, max(-q.x, q.x - 1.35))));
    /* Only the leaves whose place on the twig can reach this point. */
    let first = i32(floor((q.x - 0.16) / 0.135)) - 2;
    for (var i = max(first, 0); i <= min(first + 3, 8); i++) {
      let k = f32(i);
      let r = hash22(vec2f(k, 40.0 + n));
      let side = select(1.0, -1.0, i % 2 == 0);
      let at = vec2f(0.16 + 0.135 * k, 0.0);
      let flutter = 0.10 * sin(t * (0.8 + 0.5 * r.x) + k * 1.3 + n) + 1.6 * wind;
      let l = turn(side * -(0.62 + 0.35 * r.y) + flutter) * (q - at);
      if (l.x < -0.1 || l.x > 0.5) { continue; }
      cover = max(cover, smoothstep(blur, -blur, leaf(l, 0.27 + 0.10 * r.x, 0.062 + 0.02 * r.y)));
    }
  }
  return cover;
}

/* The window as light: panes, bars and the branch. `q` runs over the window from -1 to 1. */
fn window(q: vec2f, blur: f32) -> f32 {
  let edge = vec2f(blur);
  let frame_ = smoothstep(edge, -edge, abs(q) - vec2f(0.70, 1.0));
  let bar_x = smoothstep(-blur, blur, abs(q.x) - 0.034);
  let bar_y = smoothstep(-blur, blur, abs(abs(q.y) - 0.34) - 0.030);
  let light = frame_.x * frame_.y * bar_x * bar_y;
  if (light <= 0.001) { return 0.0; }
  return light * (1.0 - 0.86 * branch(q, blur * 1.5 + 0.02));
}

fn vase(p: vec2f) -> vec2f {
  let q = p - vec2f(aspect() * 0.52, SHELF);
  let y = q.y / 0.40;
  if (y < 0.0 || y > 1.0) { return vec2f(1.0, 0.0); }
  let belly = 0.060 + 0.085 * sin(3.14159 * pow(y, 0.72)) - 0.030 * smoothstep(0.62, 0.86, y) + 0.016 * smoothstep(0.90, 1.0, y);
  return vec2f(abs(q.x) - belly, clamp(q.x / belly, -1.0, 1.0));
}

fn stems(p: vec2f) -> f32 {
  let q = p - vec2f(aspect() * 0.52, SHELF + 0.38);
  var d = 1.0;
  for (var i = 0; i < 4; i++) {
    let n = f32(i);
    let r = hash22(vec2f(n, 71.0));
    let tall = 0.42 + 0.34 * r.x;
    let y = clamp(q.y, 0.0, tall);
    let x = (n - 1.5) * 0.012 + (n - 1.5) * 0.16 * y + 0.10 * (r.y - 0.5) * y * y * 4.0;
    d = min(d, max(abs(q.x - x) - 0.0026, max(-q.y, q.y - tall)));
    for (var j = 0; j < 6; j++) {
      let h = tall * (0.48 + 0.104 * f32(j));
      let bx = (n - 1.5) * 0.012 + (n - 1.5) * 0.16 * h + 0.10 * (r.y - 0.5) * h * h * 4.0;
      let side = select(1.0, -1.0, j % 2 == 0);
      let e = (q - vec2f(bx + side * 0.014, h + 0.008)) / vec2f(0.012, 0.018);
      d = min(d, (length(e) - 1.0) * 0.012);
    }
  }
  return d;
}

/* x: the plaster or the wood, y: the shadow of the vase, z: the stems. */
fn bake(p: vec2f, uv: vec2f) -> vec4f {
  let reach = -0.10 * sun_x() + 0.02;
  let ghost = min(vase(p - vec2f(reach, 0.0)).x, stems(p - vec2f(reach * (1.0 + (p.y - SHELF) * 0.9), 0.0)));
  let shadow = smoothstep(0.035, -0.025, ghost) * step(SHELF, p.y);
  var grain_ = 0.5 * noise(p * vec2f(13.0, 15.0)) + 0.32 * noise(p * 41.0) + 0.5 * noise(p * 2.3);
  if (p.y < SHELF) { grain_ = 0.5 + 0.5 * noise(vec2f(p.x * 2.2, p.y * 34.0)) + 0.25 * noise(vec2f(p.x * 9.0, p.y * 120.0)); }
  return vec4f(grain_, shadow, smoothstep(pixel(), -pixel(), stems(p)), 0.0);
}

fn paint(p: vec2f, uv: vec2f) -> vec3f {
  let t = seconds();
  let dark = night();
  let low = 1.0 - saturate1(sun_y() * 1.15);
  let on_shelf = p.y < SHELF;
  let still_ = baked(uv);
  let grain_ = select(still_.x, 0.0, on_shelf);

  /* Where the light of the sun falls: high and short at noon, low and long at the ends of the day. */
  let slide = -sun_x();
  let centre = vec2f(slide * aspect() * 0.56, mix(-0.02, 0.10, low));
  let size = vec2f(0.60 + 0.34 * abs(slide), mix(0.66, 0.50, low));
  var q = p - centre;
  q.x += q.y * slide * 0.62;
  q /= size;
  let sunny = smoothstep(-0.02, 0.22, sun_y());
  var sun_light = 0.0;
  if (sunny > 0.0) { sun_light = window(q, mix(0.022, 0.060, low)) * sunny; }

  /* The lamp in the street stays where it is. */
  var s = p - vec2f(-0.30 * aspect(), 0.16);
  s.x -= s.y * 0.30;
  var lamp = 0.0;
  if (dark > 0.0) { lamp = window(s / vec2f(0.72, 0.62), 0.055) * dark; }

  /* A car passes about once in a minute and a half. */
  let trip = fract(t / 92.0) * 92.0;
  let run = trip / 7.0;
  var car = 0.0;
  if (dark > 0.0 && run < 1.0) {
    var c = p - vec2f(mix(-1.5, 1.5, run) * aspect(), 0.30);
    c.x += c.y * mix(-0.6, 0.6, run);
    car = window(c / vec2f(0.70, 0.55), 0.09) * sin(3.14159 * run) * dark;
  }

  let falloff = 1.0 - 0.28 * length((p - centre) / vec2f(aspect(), 1.4));
  var wall = tone(0) * (0.86 + 0.20 * falloff) * (1.0 + 0.055 * grain_);
  let bright = mix(tone(1), tone(1) * tone(1) / max(luma(tone(1)), 0.05), 0.25) * (1.0 + 0.045 * grain_);
  var colour = mix(wall, bright, sun_light * 0.92);
  let inside = smoothstep(1.35, 0.7, max(abs(q.x) / 0.70, abs(q.y))) * smoothstep(-0.02, 0.22, sun_y());
  colour = mix(colour, tone(2), 0.20 * inside * (1.0 - sun_light));

  if (on_shelf) {
    let deep = (SHELF - p.y) / 0.4;
    let wood = still_.x;
    colour = tone(3) * (0.62 + 0.40 * wood) * (1.0 - 0.35 * saturate1(deep));
    colour = mix(colour, bright * 0.8, 0.34 * sun_light + 0.10 * exp(-deep * 16.0));
  } else {
    colour *= 1.0 - 0.30 * exp((SHELF - p.y) * 15.0);
  }
  colour += tone(5) * (0.115 * lamp + 0.13 * car) * (1.0 + 0.10 * grain_) * select(1.0, 0.45, on_shelf);

  /* The shadow of the vase falls away from the sun, and the vase itself is lit from that side. */
  colour *= 1.0 - 0.34 * still_.y * (0.35 + 0.65 * sun_light) * (1.0 - 0.5 * dark);
  colour = mix(colour, mix(tone(3), tone(0), 0.30) * (0.75 + 0.5 * sun_light), still_.z);
  let v = vase(p);
  let body = smoothstep(pixel(), -pixel(), v.x);
  if (body > 0.0) {
    let side = saturate1(0.52 - 0.48 * v.y * sign(slide + 0.001) * smoothstep(0.0, 0.25, abs(slide)));
    let round_ = sqrt(max(1.0 - v.y * v.y, 0.0));
    let glaze = mix(0.34, 1.0, side) * (0.45 + 0.55 * round_);
    var clay = tone(4) * glaze * (0.72 + 0.42 * sun_light) * (1.0 + 0.03 * noise(p * vec2f(20.0, 90.0)));
    clay += tone(5) * dark * 0.10 * pow(saturate1(0.55 - v.y * 0.6), 3.0);
    colour = mix(colour, clay, body);
  }

  /* Dust, only where the light is. */
  if (inside <= 0.0 || on_shelf) { return colour; }
  for (var i = 0; i < 2; i++) {
    let n = f32(i);
    let g = (p + vec2f(0.012 * sin(t * 0.13 + n), -t * (0.0035 + 0.002 * n))) * (9.0 + 5.0 * n);
    let c = floor(g);
    let r = hash22(c + n * 90.0);
    let at = 0.5 + 0.32 * vec2f(sin(t * 0.21 * (0.5 + r.x) + r.y * 6.0), cos(t * 0.17 * (0.5 + r.y) + r.x * 6.0));
    let d = length(g - c - at) / (9.0 + 5.0 * n);
    colour += tone(1) * 0.42 * exp(-d * d / 0.0000065) * step(0.62, r.x) * inside * (0.5 + 0.5 * sin(t * 0.4 + r.y * 20.0));
  }
  return colour;
}
