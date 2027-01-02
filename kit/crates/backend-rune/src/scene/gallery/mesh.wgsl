// Mesh Gradient, from bleed (MIT, Copyright (c) 2026 Ryan Vogel; NOTICE): pkg/shaders/presets.blood,
// preset_mesh_gradient. Changed: our uniforms, the preset's numbers written here, the grain by our
// own hash of the point (not of the pixel), and no clamp of its own.

fn weight(p: vec2f, c: vec2f) -> f32 {
  return 1.0 / (0.12 + dot(p - c, p - c));
}

fn picture(uv: vec2f) -> vec3f {
  let tm = seconds() * 0.6;
  let dist = 0.8;
  let swirl = 0.5;
  var p = uv - vec2f(0.5);
  let r = length(p);
  let a = swirl * (1.0 - clamp(r * 1.4, 0.0, 1.0)) * 2.4 + sin(tm * 0.4) * 0.25;
  let ca = cos(a);
  let sa = sin(a);
  p = vec2f(p.x * ca - p.y * sa, p.x * sa + p.y * ca) + vec2f(0.5);
  p.x += sin(p.y * 4.5 + tm) * 0.14 * dist;
  p.y += cos(p.x * 4.2 - tm * 0.85) * 0.14 * dist;
  let w1 = weight(p, vec2f(0.22 + 0.12 * sin(tm * 0.7), 0.25 + 0.1 * cos(tm * 0.6)));
  let w2 = weight(p, vec2f(0.78 - 0.1 * cos(tm * 0.5), 0.28 + 0.12 * sin(tm * 0.8)));
  let w3 = weight(p, vec2f(0.28 + 0.1 * cos(tm * 0.65), 0.78 - 0.1 * sin(tm * 0.55)));
  let w4 = weight(p, vec2f(0.76 - 0.1 * sin(tm * 0.45), 0.76 - 0.1 * cos(tm * 0.75)));
  let col = (frame.colour[0].rgb * w1 + frame.colour[1].rgb * w2 + frame.colour[2].rgb * w3 + frame.colour[3].rgb * w4) / (w1 + w2 + w3 + w4);
  let g = floor(uv * frame.size.xy / max(frame.view.z, 1.0));
  let n = fract(sin(dot(g, vec2f(12.9898, 78.233))) * 43758.5453) - 0.5;
  return col + n * 0.06;
}
