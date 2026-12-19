// The `gold` scene: flakes of gold in three dimensions, tumbling as they drift, lit by a fan of
// moving rays from beyond the upper left; each flake flares as one of its faces turns to the
// light, and the brightest bloom. Seen through a camera with depth of field; a tone curve and a
// dither when it is composed into the interface.
//
// Layers: drawn whole (layer 0), or in two elements around a shape the interface draws (the
// clock): layer 1 what lies deeper than `depth`, under the shape; layer 2 what lies nearer, added
// over it, held off the shape's own pixels so the text stays legible. The shape also comes as a
// soft field (a blurred mask): the flakes part around it and pick up light near it, and the
// rays take its shadow.
//
// Passes (scene.rs, gold.rs):
// 1. `vs_gold`/`fs_gold`: one instanced quad per flake, additive, into a float target the size of
//    the element. As in the dust, a flake's place, turn and light are pure functions of its seed
//    and the time: nothing is kept between frames, and places are never rounded to a pixel.
// 2. `fs_down`, `fs_blur_h`, `fs_blur_v`: the bright part of that target, at a quarter of its size,
//    blurred both ways: the bloom.
// 3. `vs_full`/`fs_compose`: the ground (a deep warm gradient), the rays as volumes of light, the
//    flakes and their bloom, a vignette, a tone curve, the target's encoding and a dither.

struct U {
    // The element's size in device pixels; the time in seconds; the flake count.
    size: vec2f,
    time: f32,
    count: f32,
    // The color, linear; w: 1 in the dark appearance, 0 in the light.
    color: vec4f,
    // x: brightness, y: aperture (depth of field), z: device pixels per point, w: seed.
    look: vec4f,
    // x: focal distance, y: tangent of half the vertical field of view, z: the dither's frame,
    // w: 1 when the target holds sRGB-encoded values (write encoded), 0 when it holds linear.
    cam: vec4f,
    // Compose only: the scissor in target pixels (x0, y0, x1, y1).
    clip: vec4f,
    // xy: compose only, the element's top-left in target pixels; z: unused; w: the rays' strength.
    place: vec4f,
    // xy: the bloom's size in pixels; z: the flakes' shine; w: unused.
    bloom: vec4f,
    // Unused for now.
    extra: vec4f,
    // The shape's mask in the element, in device pixels (x, y, width, height).
    shape: vec4f,
    // x: the field's reach around the mask in pixels; yz: its size in its own pixels (a quarter);
    // w: 1 when there is a shape.
    field: vec4f,
    // x: the layer (0 whole, 1 behind, 2 in front); y: the shape's depth; z: the opacity.
    layer: vec4f,
    // x: the sign-in move's progress, 0 to 1; y: how far the camera travels.
    enter: vec4f,
    pad0: vec4f,
    pad1: vec4f,
    pad2: vec4f,
    pad3: vec4f,
};

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var glow: texture_2d<f32>;
@group(0) @binding(3) var field: texture_2d<f32>;
@group(0) @binding(4) var mask: texture_2d<f32>;

const TAU: f32 = 6.2831853;

fn pcg(v: u32) -> u32 {
    let s = v * 747796405u + 2891336453u;
    let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return (w >> 22u) ^ w;
}

// A number in [0, 1) for flake `i`, stream `k`.
fn rnd(i: u32, k: u32) -> f32 {
    return f32(pcg(i * 16u + k + u32(u.look.w) * 7919u + 1013u) >> 8u) / 16777216.0;
}

// The same divergence-free flow as the dust's (curl of plane waves in three directions).
fn curl(q: vec3f, t: f32) -> vec3f {
    var v = vec3f(0.0);
    var f = 1.0;
    var amp = 1.0;
    for (var k = 0; k < 3; k++) {
        let fk = f32(k);
        let a = vec3f(0.83, 0.41, -0.37) * f;
        let b = vec3f(-0.29, 0.91, 0.30) * f;
        let c = vec3f(0.47, -0.22, 0.86) * f;
        let ca = cos(dot(q, a) + t * (0.71 + 0.13 * fk) + 1.3 * fk);
        let cb = cos(dot(q, b) - t * (0.53 + 0.17 * fk) + 2.1 * fk);
        let cc = cos(dot(q, c) + t * (0.61 - 0.11 * fk) + 0.7 * fk);
        v += amp * vec3f(cc * c.y - cb * b.z, ca * a.z - cc * c.x, cb * b.x - ca * a.y);
        f *= 1.93;
        amp *= 0.52;
    }
    return v;
}

// The rays at a place on the screen (uv in [0, 1], y down): a fan of four beams from one source
// beyond the upper left. Each beam's angle and strength wander on their own slow periods, and a
// shimmer runs down each beam (a slow wave in the beam's own distance), so the light moves
// without anything in it jumping.
fn rays(uv: vec2f, t: f32, aspect: f32) -> f32 {
    let p = vec2f((uv.x - 0.5) * aspect, uv.y - 0.5);
    let s = vec2f(-0.50 * aspect - 0.10, -0.95);
    let rel = p - s;
    let d = length(rel);
    let th = atan2(rel.y, rel.x);
    var sum = 0.0;
    for (var k = 0; k < 4; k++) {
        let fk = f32(k);
        let base = 0.50 + 0.17 * fk;
        let c = base + 0.030 * sin(t * (0.051 + 0.013 * fk) + 1.7 * fk) + 0.012 * sin(t * (0.13 + 0.021 * fk) + 0.4 * fk);
        let w = 0.030 + 0.012 * fract(fk * 0.618 + 0.3);
        let strength = 0.55 + 0.25 * sin(t * (0.067 + 0.011 * fk) + 2.3 * fk) + 0.20 * sin(t * (0.19 + 0.05 * fk) + fk);
        let shimmer = 0.82 + 0.18 * sin(d * (7.0 + fk) - t * (0.45 + 0.07 * fk) + 3.1 * fk);
        let a = th - c;
        sum += strength * shimmer * exp(-a * a / (w * w));
    }
    // Light thins with distance from its source, and the fan begins beyond the frame.
    return sum * smoothstep(0.15, 0.7, d) * exp(-max(d - 0.7, 0.0) * 0.75);
}

// The shape's coverage at a place in the element (device pixels), 0 outside it.
fn mask_at(px: vec2f) -> f32 {
    if (u.field.w < 0.5) {
        return 0.0;
    }
    let q = px - u.shape.xy;
    if (q.x < 0.0 || q.y < 0.0 || q.x >= u.shape.z || q.y >= u.shape.w) {
        return 0.0;
    }
    return textureLoad(mask, vec2i(q), 0).a;
}

// The shape's soft field at a place in the element: bilinear in the blurred quarter-size mask.
fn field_at(px: vec2f) -> f32 {
    if (u.field.w < 0.5) {
        return 0.0;
    }
    let q = (px - u.shape.xy + u.field.x) / 4.0 - 0.5;
    let lim = vec2i(u.field.yz) - vec2i(1);
    if (q.x < -1.0 || q.y < -1.0 || q.x > f32(lim.x) + 1.0 || q.y > f32(lim.y) + 1.0) {
        return 0.0;
    }
    let i = vec2i(floor(q));
    let f = q - floor(q);
    let a = textureLoad(field, clamp(i, vec2i(0), lim), 0).r;
    let b = textureLoad(field, clamp(i + vec2i(1, 0), vec2i(0), lim), 0).r;
    let c = textureLoad(field, clamp(i + vec2i(0, 1), vec2i(0), lim), 0).r;
    let d = textureLoad(field, clamp(i + vec2i(1, 1), vec2i(0), lim), 0).r;
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

struct Flake {
    @builtin(position) pos: vec4f,
    @location(0) local: vec2f,
    @location(1) radius: f32,
    @location(2) light: vec3f,
};

@vertex
fn vs_gold(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> Flake {
    var o: Flake;
    let t = u.time;
    let aspect = u.size.x / u.size.y;
    let th = u.cam.y;
    let z0 = mix(0.95, 10.0, pow(rnd(ii, 0u), 0.75));
    let halfh = z0 * th * 1.18 + 0.15;
    let halfw = z0 * th * aspect * 1.12 + 0.3;
    // A slower wind than the dust's, toward the right.
    let pace = 0.7 + 0.6 * rnd(ii, 1u);
    var x = (rnd(ii, 2u) * 2.0 - 1.0) * halfw + 0.034 * pace * t;
    x = fract((x + halfw) / (2.0 * halfw)) * 2.0 * halfw - halfw;
    // Most flakes travel in a river across the middle of the picture, rising a little to the
    // right; the rest are scattered.
    var y: f32;
    if (rnd(ii, 9u) < 0.62) {
        let spread = (rnd(ii, 3u) + rnd(ii, 10u) - 1.0) * 0.42;
        y = halfh * (-0.06 + 0.22 * x / halfw + spread);
    } else {
        y = (rnd(ii, 3u) * 2.0 - 1.0) * halfh - 0.008 * pace * t;
        y = fract((y + halfh) / (2.0 * halfh)) * 2.0 * halfh - halfh;
    }
    let seam = (1.0 - smoothstep(0.86, 1.0, abs(x) / halfw)) * (1.0 - smoothstep(0.86, 1.0, abs(y) / halfh));
    var p = vec3f(x, y, z0) + curl(vec3f(x, y, z0) * 0.40, t * 0.07) * 0.21;
    p -= vec3f(0.20 * sin(t * 0.027), 0.09 * sin(t * 0.019 + 1.0), 0.0);
    // Which side of the shape's depth the flake is on, before any sign-in move: each layer
    // draws its own side.
    let zs = p.z;
    let depth = u.layer.y;
    var keep = 1.0;
    if ((u.layer.x > 0.5 && u.layer.x < 1.5 && zs < depth) || (u.layer.x > 1.5 && zs >= depth)) {
        keep = 0.0;
    }
    // Signing in, the camera moves forward through the flakes (eased in and out): the near
    // ones grow, blur and pass by the edges; those it reaches are gone.
    let e = u.enter.x;
    let ease = e * e * (3.0 - 2.0 * e);
    p.z -= u.enter.y * 1.8 * ease;
    if (p.z < 0.3) {
        keep = 0.0;
    }
    p.z = max(p.z, 0.3);

    let ppu = u.size.y * 0.5 / (p.z * th);
    let ndc = vec2f(p.x / (p.z * th * aspect), p.y / (p.z * th));
    var center = (ndc * vec2f(0.5, -0.5) + 0.5) * u.size;

    // Near the shape's depth the flakes part around it: a flake inside the field is moved out
    // along its slope, by up to 40 pt where the field is strong, so a calm margin follows the
    // letters; those on the margin catch the letters' light.
    var pickup = 0.0;
    if (u.field.w > 0.5) {
        let near = exp(-pow((zs - depth) / 1.3, 2.0));
        let here = field_at(center);
        let dx = 6.0 * u.look.z;
        let g = vec2f(field_at(center + vec2f(dx, 0.0)) - field_at(center - vec2f(dx, 0.0)), field_at(center + vec2f(0.0, dx)) - field_at(center - vec2f(0.0, dx)));
        // On a ridge the slope vanishes: such a flake leaves upward or downward, by its index.
        let away = select(vec2f(0.0, select(-1.0, 1.0, rnd(ii, 14u) < 0.5)), -normalize(g), length(g) > 1.0e-4);
        center += away * smoothstep(0.02, 0.30, here) * 40.0 * u.look.z * near;
        pickup = smoothstep(0.0, 0.25, here) * near;
    }

    let grain = mix(0.0024, 0.0095, pow(rnd(ii, 4u), 3.0));
    let r0 = grain * ppu;
    let coc = u.look.y * abs(p.z - u.cam.x) / p.z * u.size.y;
    let rmax = 30.0 * u.look.z;
    let r = clamp(sqrt(r0 * r0 + coc * coc), 0.55, rmax);
    let total = r0 * r0;

    // A flake tumbles: its face's normal turns on two slow spins of its own. When the normal
    // comes near the half-way between the light and the eye, the face sends the light into the
    // camera: a flare, brief and bright, which the bloom spreads.
    let a = TAU * rnd(ii, 5u) + t * (0.25 + 1.2 * rnd(ii, 6u));
    let b = TAU * rnd(ii, 11u) + t * (0.18 + 0.9 * rnd(ii, 12u));
    let n = vec3f(sin(a) * cos(b), sin(a) * sin(b), cos(a));
    let h = normalize(normalize(vec3f(-0.55, 0.70, -0.35)) + vec3f(0.0, 0.0, -1.0));
    let facing = abs(dot(n, h));
    let flare = pow(facing, 40.0) * 34.0 * u.bloom.z;

    let beam = rays(center / u.size, t, aspect) * u.place.w;
    let lit = 0.020 + 2.2 * beam + 3.0 * pickup;
    let fog = exp(-p.z * 0.10);
    let inside = select(0.0, 1.0, ndc.x > -1.3 && ndc.x < 1.3 && ndc.y > -1.3 && ndc.y < 1.3);
    // Diffuse light of the face as it turns, and the flare, which needs a beam to be seen.
    let diffuse = (0.35 + 0.65 * facing) * lit;
    let glint = flare * (0.10 + beam);
    let strength = u.look.x * 1.5 * (0.30 + 0.70 * rnd(ii, 7u)) * fog * seam * inside * keep;
    let gold = u.color.rgb;
    // The face's own color is gold, deeper or paler from flake to flake; a flare is the light's
    // own color off the metal, near white.
    var body = gold * mix(1.0, 1.35, rnd(ii, 8u));
    if (rnd(ii, 13u) < 0.06) {
        body = vec3f(0.85, 0.36, 0.14);
    }
    let tint = body * diffuse + mix(gold, vec3f(1.0, 0.95, 0.86), 0.65) * glint;
    let energy = strength * (diffuse + glint);

    var corners = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0), vec2f(-1.0, 1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0));
    let half = r * 1.12 + 1.0;
    // Signing in, a flake streaks away from the middle as the camera passes it: its disc is
    // drawn stretched along that line, its light spread over the longer shape.
    let away = center - u.size * 0.5;
    let dir = select(vec2f(1.0, 0.0), normalize(away), length(away) > 1.0);
    let stretch = 1.0 + 14.0 * ease * (1.0 - ease) * u.enter.y / p.z;
    let c = corners[vi];
    let at = center + dir * (c.x * half * stretch) + vec2f(-dir.y, dir.x) * (c.y * half);
    o.pos = vec4f(at / u.size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
    if (energy <= 0.0) {
        o.pos = vec4f(2.0, 2.0, 0.0, 1.0);
    }
    o.local = c * half;
    o.radius = r;
    o.light = tint * strength * total / (r * r * stretch);
    return o;
}

@fragment
fn fs_gold(g: Flake) -> @location(0) vec4f {
    let d = length(g.local);
    let soft = 1.0 + 0.25 * max(g.radius - 2.0, 0.0);
    let a = clamp((g.radius + 0.5 * soft - d) / soft, 0.0, 1.0);
    let rim = select(1.0, 0.88 + 0.2 * smoothstep(0.45, 0.95, d / g.radius), g.radius > 4.0);
    return vec4f(g.light * a * rim, 0.0);
}

@vertex
fn vs_full(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4f {
    var p = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    return vec4f(p[vi], 0.0, 1.0);
}

// The bloom's first step: each of its pixels the mean of the 4 by 4 flake pixels it covers, of
// which only the bright part is kept (a soft knee, so the flares bloom and the dim flakes do not).
@fragment
fn fs_down(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    let base = vec2i(fc.xy) * 4;
    let lim = vec2i(u.size) - vec2i(1);
    var c = vec3f(0.0);
    for (var j = 0; j < 4; j++) {
        for (var i = 0; i < 4; i++) {
            c += textureLoad(src, min(base + vec2i(i, j), lim), 0).rgb;
        }
    }
    c /= 16.0;
    let m = max(c.r, max(c.g, c.b));
    return vec4f(c * smoothstep(0.015, 0.12, m), 0.0);
}

// The field's first step: each of its pixels the mean coverage of the 4 by 4 mask pixels it
// covers, the mask standing `field.x` pixels in from its corner.
@fragment
fn fs_field_down(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    let base = vec2i(fc.xy) * 4 - vec2i(i32(u.field.x));
    let size = vec2i(u.shape.zw);
    var a = 0.0;
    for (var j = 0; j < 4; j++) {
        for (var i = 0; i < 4; i++) {
            let q = base + vec2i(i, j);
            if (q.x >= 0 && q.y >= 0 && q.x < size.x && q.y < size.y) {
                a += textureLoad(mask, q, 0).a;
            }
        }
    }
    return vec4f(a / 16.0, 0.0, 0.0, 0.0);
}

@fragment
fn fs_field_h(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    // Every second texel: the field reaches about 48 device pixels around the letters.
    return blur(fc, vec2i(2, 0), vec2i(u.field.yz) - vec2i(1));
}

@fragment
fn fs_field_v(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    return blur(fc, vec2i(0, 2), vec2i(u.field.yz) - vec2i(1));
}

fn blur(fc: vec4f, dir: vec2i, lim: vec2i) -> vec4f {
    let at = vec2i(fc.xy);
    var c = vec3f(0.0);
    var total = 0.0;
    for (var k = -6; k <= 6; k++) {
        let w = exp(-f32(k * k) / 18.0);
        c += textureLoad(src, clamp(at + dir * k, vec2i(0), lim), 0).rgb * w;
        total += w;
    }
    return vec4f(c / total, 0.0);
}

@fragment
fn fs_blur_h(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    return blur(fc, vec2i(1, 0), vec2i(u.bloom.xy) - vec2i(1));
}

@fragment
fn fs_blur_v(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    return blur(fc, vec2i(0, 1), vec2i(u.bloom.xy) - vec2i(1));
}

fn encode(c: vec3f) -> vec3f {
    let lo = c * 12.92;
    let hi = 1.055 * pow(max(c, vec3f(0.0)), vec3f(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3f(0.0031308));
}

fn decode(c: vec3f) -> vec3f {
    let lo = c / 12.92;
    let hi = pow(max((c + 0.055) / 1.055, vec3f(0.0)), vec3f(2.4));
    return select(hi, lo, c <= vec3f(0.04045));
}

fn ign(p: vec2f) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715))));
}

// The bloom at a place in flake pixels: bilinear between its four nearest pixels.
fn bloom_at(local: vec2f) -> vec3f {
    let q = local / 4.0 - 0.5;
    let i = vec2i(floor(q));
    let f = q - floor(q);
    let lim = vec2i(u.bloom.xy) - vec2i(1);
    let a = textureLoad(glow, clamp(i, vec2i(0), lim), 0).rgb;
    let b = textureLoad(glow, clamp(i + vec2i(1, 0), vec2i(0), lim), 0).rgb;
    let c = textureLoad(glow, clamp(i + vec2i(0, 1), vec2i(0), lim), 0).rgb;
    let d = textureLoad(glow, clamp(i + vec2i(1, 1), vec2i(0), lim), 0).rgb;
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

@fragment
fn fs_compose(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    if (fc.x < u.clip.x || fc.y < u.clip.y || fc.x >= u.clip.z || fc.y >= u.clip.w) {
        discard;
    }
    let local = fc.xy - u.place.xy;
    let uv = local / u.size;
    let aspect = u.size.x / u.size.y;
    let t = u.time;
    let gold = u.color.rgb;
    let dark = u.color.w;

    // A deep warm ground, darkest at the top.
    let top = gold * 0.004 + vec3f(0.0036, 0.0031, 0.0029);
    let bottom = gold * 0.014 + vec3f(0.0150, 0.0122, 0.0100);
    var c = mix(top, bottom, smoothstep(0.0, 1.0, uv.y));
    c *= mix(1.8, 1.0, dark);
    // The rays, as volumes of light in the air.
    let cream = mix(gold, vec3f(1.0, 0.93, 0.82), 0.62);
    // The shape's shadow down the rays: how much of it stands between here and the light.
    var shadow = 0.0;
    if (u.field.w > 0.5) {
        let source = vec2f(-0.1 / aspect, -0.45) * u.size;
        let toward = normalize(source - local);
        for (var k = 1; k <= 10; k++) {
            shadow += field_at(local + toward * f32(k) * 14.0 * u.look.z) * (1.0 - f32(k) / 11.0);
        }
        shadow = clamp(shadow * 0.45, 0.0, 0.85);
    }
    c += cream * rays(uv, t, aspect) * 0.085 * u.place.w * u.look.x * (1.0 - shadow);
    // The flakes and their bloom, held back down the middle where the text sits.
    let calm = exp(-pow((uv.x - 0.5) / 0.19, 2.0)) * smoothstep(0.98, 0.7, uv.y);
    let texel = vec2i(clamp(local, vec2f(0.0), u.size - vec2f(1.0)));
    c += (textureLoad(src, texel, 0).rgb + bloom_at(local) * 1.1) * (1.0 - 0.5 * calm);
    let v = (uv - 0.5) * vec2f(1.0, 1.15);
    c *= 1.0 - 0.42 * smoothstep(0.32, 0.95, length(v));
    if (u.pad0.x > 0.5) {
        c = vec3f(field_at(local), mask_at(local), shadow) * 0.6;
    }
    c = c / (1.0 + c * 0.85);

    let n = ign(fc.xy + u.cam.z * 5.588) + ign(fc.yx * 1.31 + u.cam.z * 3.17 + 17.0) - 1.0;
    let e = clamp(encode(c) + vec3f(n / 255.0), vec3f(0.0), vec3f(1.0));
    let out = select(decode(e), e, u.cam.w > 0.5);
    // Premultiplied by the opacity of a fading ancestor: what is behind shows through.
    let op = u.layer.z;
    return vec4f(out * op, op);
}

// The front layer: only the flakes nearer than the shape, and their bloom, added over the
// interface. Near the shape only, and held off its own pixels (at most a fifth of their light
// over a letter), so the text under them stays legible.
@fragment
fn fs_front(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    if (fc.x < u.clip.x || fc.y < u.clip.y || fc.x >= u.clip.z || fc.y >= u.clip.w) {
        discard;
    }
    let local = fc.xy - u.place.xy;
    let texel = vec2i(clamp(local, vec2f(0.0), u.size - vec2f(1.0)));
    var c = textureLoad(src, texel, 0).rgb + bloom_at(local) * 1.1;
    if (u.field.w > 0.5) {
        let r = u.shape;
        let q = clamp(local, r.xy, r.xy + r.zw);
        let d = length(local - q);
        c *= 1.0 - smoothstep(80.0 * u.look.z, 260.0 * u.look.z, d);
        c *= 1.0 - 0.8 * clamp(field_at(local) * 2.5 + mask_at(local), 0.0, 1.0);
    }
    c = c / (1.0 + c * 0.85);
    let out = select(c, encode(c), u.cam.w > 0.5) * u.layer.z;
    return vec4f(out, 0.0);
}
