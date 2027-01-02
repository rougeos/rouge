// Fluted, from Slowlight (MIT, Copyright (c) 2026 Dawid Olko; NOTICE): wallpapers/fluted.wgsl, unchanged
// below, without its head of notes. Its colors are the wallpaper's first palette, dusk and night (gallery.rs,
// where the sun at dusk is made warmer).


const RIB: f32 = 0.092;

fn behind(p: vec2f) -> vec3f {
  let t = seconds();
  let line = -0.36 + 0.035 * sin(p.x * 0.9 + t * 0.021) + 0.02 * sin(p.x * 2.1 - t * 0.034);
  let up = saturate1((p.y - line) / (1.0 - line));
  var sky = mix(tone(1), tone(0), smoothstep(0.0, 1.0, pow(up, 0.75)));
  let place = vec2f(sun_x() * aspect() * 0.62, line - 0.10 + 0.86 * abs(sun_y()));
  let d = distance(p, place);
  sky = mix(sky, tone(4), 0.62 * exp(-d * 1.9) * mix(1.0, 0.35, night()));
  let drift = vec2f(aspect() * 0.75 * sin(t * 0.017 + 1.0), 0.45 + 0.25 * cos(t * 0.023));
  sky = mix(sky, tone(5), 0.42 * exp(-pow(distance(p, drift) * 1.15, 2.0)));
  let radius = mix(0.30, 0.17, night());
  sky = mix(sky, tone(4), smoothstep(radius + 0.018, radius - 0.018, d));
  let down = saturate1((line - p.y) / (line + 1.0));
  var ground = mix(tone(2), tone(3), smoothstep(0.0, 1.0, down));
  let glow = exp(-pow((p.x - place.x) * mix(1.6, 1.0, down), 2.0)) * exp(-down * 1.7);
  ground = mix(ground, mix(tone(4), mix(tone(1), tone(5), 0.45), 0.92 * night()), 0.50 * glow * (0.35 + 0.65 * abs(sun_y())) * mix(1.0, 0.5, night()));
  ground = mix(ground, tone(5), 0.26 * exp(-pow((p.x + drift.x) * 1.2, 2.0)) * (1.0 - down * 0.5));
  return mix(ground, sky, smoothstep(-0.012, 0.012, p.y - line));
}

fn paint(p: vec2f, uv: vec2f) -> vec3f {
  let g = p.x / RIB;
  let id = floor(g);
  let u = (g - id) * 2.0 - 1.0;
  /* A round rib turns the view: its middle looks straight on, its edges far aside. */
  let bend = u * abs(u) * 0.165 + u * 0.045;
  let lift = 0.010 * sin(id * 2.4);
  let wide = 0.010 + 0.030 * u * u;
  let q = vec2f((id + 0.5) * RIB - bend, p.y + lift);
  var colour = 0.40 * behind(q) + 0.30 * behind(q + vec2f(wide, 0.012)) + 0.30 * behind(q - vec2f(wide, 0.012));
  let edge = smoothstep(0.80, 1.0, abs(u));
  let light = sun_x() * 0.8;
  colour *= 1.0 - 0.17 * edge;
  colour = mix(colour, mix(tone(4), tone(5), 0.65 * night()), 0.13 * exp(-pow((u - light * 0.62) * 5.0, 2.0)) * mix(1.0, 0.45, night()));
  colour = mix(colour, tone(1), 0.10 * smoothstep(0.90, 0.985, abs(u)) * step(0.0, u * light + 0.02));
  return colour * (1.0 + 0.012 * noise(p * vec2f(3.0, 40.0)));
}
