// The `dust` scene: thousands of grains of dust in three dimensions, drifting on a slow wind and
// swirled by a divergence-free flow, seen through a camera with depth of field, lit by a soft
// shaft of light, with a tone curve and dither when it is composed into the interface.
//
// Two passes (scene.rs):
// 1. `vs_dust`/`fs_dust`: one instanced quad per grain, additive, into a float target the size of
//    the element. A grain's place is a pure function of its seed and the time: nothing is kept
//    between frames, any instant can be drawn on its own (a still, a frozen entry), and the
//    motion depends on time, never on the frame count. Places are never rounded to a pixel: a
//    grain's disc is shaded by its distance to a fractional center.
// 2. `vs_full`/`fs_compose`: the background (a deep gradient of the color, the shaft of light, a
//    vignette) plus the grains, a tone curve, the target's encoding and a triangular dither of
//    one step, drawn in the element's place in the interface.

struct U {
    // The element's size in device pixels; the time in seconds; the grain count.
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
    // Compose only: xy the element's top-left in target pixels.
    place: vec4f,
};

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var grains: texture_2d<f32>;

const TAU: f32 = 6.2831853;

fn pcg(v: u32) -> u32 {
    let s = v * 747796405u + 2891336453u;
    let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return (w >> 22u) ^ w;
}

// A number in [0, 1) for grain `i`, stream `k`.
fn rnd(i: u32, k: u32) -> f32 {
    return f32(pcg(i * 16u + k + u32(u.look.w) * 7919u) >> 8u) / 16777216.0;
}

// The curl of a potential made of three octaves of plane waves in three directions each: a
// smooth, divergence-free field (grains swirl without gathering in sinks) whose frequencies are
// not multiples of each other, so it does not visibly repeat. Its derivative is exact, cheap.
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
        // psi = (sin a.q, sin b.q, sin c.q); curl psi = (dz/dy - dy/dz, dx/dz - dz/dx, dy/dx - dx/dy).
        v += amp * vec3f(cc * c.y - cb * b.z, ca * a.z - cc * c.x, cb * b.x - ca * a.y);
        f *= 1.93;
        amp *= 0.52;
    }
    return v;
}

// The light in the scene at a place on the screen (uv in [0, 1], y down): a broad shaft falling
// from beyond the upper left, and a low pool of light at the lower right. Both drift slowly.
fn light(uv: vec2f, t: f32, aspect: f32) -> f32 {
    let p = vec2f((uv.x - 0.5) * aspect, uv.y - 0.5);
    let src = vec2f(-0.42 * aspect + 0.06 * sin(t * 0.043), -0.62 + 0.04 * sin(t * 0.031 + 1.0));
    let dir = normalize(vec2f(0.62 + 0.05 * sin(t * 0.027), 1.0));
    let rel = p - src;
    let along = dot(rel, dir);
    let across = rel.x * dir.y - rel.y * dir.x;
    let width = 0.022 + 0.045 * max(along, 0.0) * max(along, 0.0);
    let shaft = exp(-across * across / width) * smoothstep(-0.05, 0.35, along) * exp(-along * 0.8);
    let pc = vec2f(0.32 * aspect + 0.04 * sin(t * 0.037 + 2.0), 0.34);
    let d = p - pc;
    let pool = exp(-dot(d, d) * 3.2);
    return shaft + pool * 0.28;
}

struct Grain {
    @builtin(position) pos: vec4f,
    // Offset from the grain's center, in device pixels.
    @location(0) local: vec2f,
    @location(1) radius: f32,
    @location(2) light: vec3f,
};

@vertex
fn vs_dust(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> Grain {
    var o: Grain;
    let t = u.time;
    let aspect = u.size.x / u.size.y;
    let th = u.cam.y;
    // Depth: more grains far away (where each covers less of the screen), a few very near.
    let z0 = mix(1.15, 9.0, pow(rnd(ii, 0u), 0.8));
    // The box the grain lives in at its depth, a little wider than what the camera sees so that
    // grains enter and leave the picture rather than appear in it.
    let halfh = z0 * th * 1.18 + 0.15;
    let halfw = z0 * th * aspect * 1.12 + 0.3;
    // A slow wind toward the right and slightly up, each grain at its own pace.
    let pace = 0.7 + 0.6 * rnd(ii, 1u);
    var x = (rnd(ii, 2u) * 2.0 - 1.0) * halfw + 0.050 * pace * t;
    var y = (rnd(ii, 3u) * 2.0 - 1.0) * halfh - 0.012 * pace * t;
    // Wrapped in the box; a grain fades out near the seam so that the wrap is never seen.
    x = fract((x + halfw) / (2.0 * halfw)) * 2.0 * halfw - halfw;
    y = fract((y + halfh) / (2.0 * halfh)) * 2.0 * halfh - halfh;
    let seam = (1.0 - smoothstep(0.86, 1.0, abs(x) / halfw)) * (1.0 - smoothstep(0.86, 1.0, abs(y) / halfh));
    // Swirled by the flow, around where the wind has carried it.
    var p = vec3f(x, y, z0) + curl(vec3f(x, y, z0) * 0.42, t * 0.075) * 0.17;
    // The camera drifts a little, so near and far grains move against each other.
    p -= vec3f(0.22 * sin(t * 0.029), 0.10 * sin(t * 0.021 + 1.0), 0.0);
    p.z = max(p.z, 0.25);

    // Perspective: a point at depth z covers (size.y / 2) / (z * th) device pixels per unit.
    let ppu = u.size.y * 0.5 / (p.z * th);
    let ndc = vec2f(p.x / (p.z * th * aspect), p.y / (p.z * th));
    let center = (ndc * vec2f(0.5, -0.5) + 0.5) * u.size;

    // A grain's own size, most of them small, and its disc's radius once out of focus (the
    // circle of confusion of a thin lens, capped so that a grain against the lens stays soft
    // and cheap). The light it gives is kept: spread over a larger disc, each pixel gets less.
    let grain = mix(0.0028, 0.0105, pow(rnd(ii, 4u), 3.0));
    let r0 = grain * ppu;
    let coc = u.look.y * abs(p.z - u.cam.x) / p.z * u.size.y;
    let rmax = 18.0 * u.look.z;
    let r = clamp(sqrt(r0 * r0 + coc * coc), 0.55, rmax);
    let total = r0 * r0;

    // It glints as it turns, is lit more inside the shaft, and fades with distance.
    let glint = 0.62 + 0.38 * sin(t * (0.5 + 1.7 * rnd(ii, 5u)) + TAU * rnd(ii, 6u));
    let lit = 0.004 + 3.4 * light(center / u.size, t, aspect);
    let fog = exp(-p.z * 0.11);
    let inside = select(0.0, 1.0, ndc.x > -1.3 && ndc.x < 1.3 && ndc.y > -1.3 && ndc.y < 1.3);
    let energy = u.look.x * 1.7 * (0.35 + 0.65 * rnd(ii, 7u)) * glint * lit * fog * seam * inside;
    let tint = mix(u.color.rgb * 1.7 + vec3f(0.10), vec3f(1.0, 0.88, 0.72), 0.30 + 0.55 * rnd(ii, 8u));

    // Six corners of a square around the disc, one pixel of margin for its soft edge.
    var corners = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0), vec2f(-1.0, 1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0));
    let half = r * 1.12 + 1.0;
    let at = center + corners[vi] * half;
    o.pos = vec4f(at / u.size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
    if (energy <= 0.0) {
        o.pos = vec4f(2.0, 2.0, 0.0, 1.0);
    }
    o.local = corners[vi] * half;
    o.radius = r;
    o.light = tint * energy * total / (r * r);
    return o;
}

@fragment
fn fs_dust(g: Grain) -> @location(0) vec4f {
    let d = length(g.local);
    // Coverage of a disc of this radius by the pixel, to one pixel of softness for a sharp grain
    // (the sum over the pixels stays the same wherever the center falls between them), softer
    // for a large disc, whose edge a real lens also smears.
    let soft = 1.0 + 0.22 * max(g.radius - 2.0, 0.0);
    let a = clamp((g.radius + 0.5 * soft - d) / soft, 0.0, 1.0);
    // An out-of-focus disc is a little brighter toward its rim, as through a real lens.
    let rim = select(1.0, 0.9 + 0.16 * smoothstep(0.4, 0.95, d / g.radius), g.radius > 4.0);
    return vec4f(g.light * a * rim, 0.0);
}

@vertex
fn vs_full(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4f {
    var p = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    return vec4f(p[vi], 0.0, 1.0);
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

// Interleaved gradient noise: well spread from pixel to pixel, cheap.
fn ign(p: vec2f) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715))));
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
    let tone = u.color.rgb;
    let dark = u.color.w;

    // A deep gradient of the color, darkest at the top where the clock sits.
    let top = tone * 0.012 + vec3f(0.0035, 0.004, 0.006);
    let bottom = tone * 0.060 + vec3f(0.008, 0.008, 0.010);
    var c = mix(top, bottom, smoothstep(0.0, 1.0, uv.y));
    c *= mix(1.9, 1.0, dark);
    // The volume of light the dust drifts through.
    let beam = mix(tone, vec3f(1.0, 0.9, 0.78), 0.45);
    // Calm down the middle, where the clock, the names and the field sit: the light and the
    // grains there are held back, the edges keep them.
    let calm = exp(-pow((uv.x - 0.5) / 0.19, 2.0)) * smoothstep(0.98, 0.7, uv.y);
    c += beam * light(uv, t, aspect) * 0.11 * u.look.x * (1.0 - 0.4 * calm);
    // The grains.
    let texel = vec2i(clamp(local, vec2f(0.0), u.size - vec2f(1.0)));
    c += textureLoad(grains, texel, 0).rgb * (1.0 - 0.62 * calm);
    // A vignette, and a tone curve with a soft shoulder: light piles up without clipping.
    let v = (uv - 0.5) * vec2f(1.0, 1.15);
    c *= 1.0 - 0.38 * smoothstep(0.35, 0.95, length(v));
    c = c / (1.0 + c * 0.9);

    // One step of triangular dither in the encoded values, so dark gradients do not band.
    let n = ign(fc.xy + u.cam.z * 5.588) + ign(fc.yx * 1.31 + u.cam.z * 3.17 + 17.0) - 1.0;
    let e = clamp(encode(c) + vec3f(n / 255.0), vec3f(0.0), vec3f(1.0));
    let out = select(decode(e), e, u.cam.w > 0.5);
    return vec4f(out, 1.0);
}
