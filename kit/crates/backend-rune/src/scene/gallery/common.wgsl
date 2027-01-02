// Ours: what stands before every background of the gallery (gallery.rs). A background gives
// `picture(uv)`, sRGB-encoded, with uv 0 to 1 and y down.

struct Frame {
  // The element's size in device pixels, and one over it.
  size: vec4f,
  // The same size, and z: device pixels per point.
  view: vec4f,
  // x: seconds.
  time: vec4f,
  // Slowlight's: the sun's place (x, height), how much it is day, how much dusk.
  sun: vec4f,
  colour: array<vec4f, 6>,
  // xy: the element's top-left in the target; z: a fading ancestor's opacity; w: 1 where the target
  // holds encoded values.
  place: vec4f,
  // x: 1 in the dark appearance; y: corner radius in pixels; z: the veil.
  look: vec4f,
}

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var bake_texture: texture_2d<f32>;
@group(0) @binding(2) var linear_sampler: sampler;

const TAU: f32 = 6.28318530718;

fn seconds() -> f32 { return frame.time.x; }
fn is_dark() -> bool { return frame.look.x > 0.5; }

@vertex
fn vs_scene(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  var p = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
  return vec4f(p[i], 0.0, 1.0);
}

fn encode(c: vec3f) -> vec3f {
  return select(1.055 * pow(max(c, vec3f(0.0)), vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308));
}

fn decode(c: vec3f) -> vec3f {
  return select(pow(max((c + 0.055) / 1.055, vec3f(0.0)), vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
}

fn dither(p: vec2f) -> f32 {
  return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715))));
}

@fragment
fn fs_scene(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let local = at.xy - frame.place.xy;
  let uv = local * frame.size.zw;
  var c = decode(clamp(picture(uv), vec3f(0.0), vec3f(1.0)));
  // White text stands on this: down the middle, where the time, the date, the person and the field
  // are, no light is brighter than gives them a contrast of 3.4; toward the sides it may be.
  let off = (uv.x - 0.5) / 0.19;
  let most = mix(0.55, 0.26, exp(-off * off * off * off));
  let knee = most * 0.55;
  let lum = dot(c, vec3f(0.2126, 0.7152, 0.0722));
  if (lum > knee) {
    let over = lum - knee;
    c *= (knee + (most - knee) * over / (over + most - knee)) / lum;
  }
  // Darker at the top and the bottom, as over the gold (its veil).
  var e = encode(c) * (1.0 - frame.look.z * abs(uv.y * 2.0 - 1.0));
  e = clamp(e + vec3f((dither(at.xy) + dither(at.yx * 1.31 + 17.0) - 1.0) / 255.0), vec3f(0.0), vec3f(1.0));
  // The screen's round corners.
  let radius = frame.look.y;
  let q = abs(local - 0.5 * frame.size.xy) - (0.5 * frame.size.xy - radius);
  let d = length(max(q, vec2f(0.0))) - radius;
  let a = clamp(0.5 - d, 0.0, 1.0) * frame.place.z;
  let out = select(decode(e), e, frame.place.w > 0.5);
  return vec4f(out * a, a);
}
