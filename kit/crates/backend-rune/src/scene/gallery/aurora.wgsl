// Aurora, from bleed (MIT, Copyright (c) 2026 Ryan Vogel; NOTICE): pkg/shaders/presets.blood,
// preset_aurora. Changed: our uniforms, the preset's colors and numbers written here, the tilt in
// radians, a lower intensity in the light appearance, and no clamp of its own.

fn picture(uv: vec2f) -> vec3f {
  let tm = seconds() * 0.5;
  let x = (uv.x + (uv.y - 0.5) * -0.2) * 1.4 * 3.2;
  let w1 = 0.45 + 0.16 * sin(x + tm) + 0.08 * sin(x * 2.3 - tm * 1.4);
  let w2 = 0.36 + 0.14 * cos(x * 1.3 - tm * 0.8) + 0.07 * sin(x * 3.1 + tm);
  let b1 = exp(-abs(uv.y - w1) * 7.5) * (0.65 + 0.35 * sin(x * 5.0 + tm * 1.7));
  let b2 = exp(-abs(uv.y - w2) * 6.0) * (0.65 + 0.35 * cos(x * 4.2 - tm * 1.2));
  let fade = smoothstep(1.0, 0.15, uv.y) * select(0.9, 1.1, is_dark());
  let bg = frame.colour[0].rgb;
  return bg + (frame.colour[1].rgb * b1 + frame.colour[2].rgb * b2 * 0.85) * fade;
}
