// The `gold` scene: flakes of metal in three dimensions, tumbling as they drift through dusty air
// lit by one light. The light has one direction (from beyond the upper left, behind the scene) and
// passes through gaps in something between it and the scene (the occluder, a pattern in the
// light's own plane); the same light and the same gaps decide the shafts seen in the air, which
// flakes are lit and flare, and how the clock is lit. Seen through a camera with a shallow depth
// of field; a tone curve and a dither when it is composed into the interface.
//
// The palette comes from one color (the chosen person's): the flakes' metal, the light, the flare,
// the ground and an accent are worked out from it on the processor (gold.rs).
//
// Layers: drawn whole (layer 0), or in two elements around a shape the interface lays out (the
// clock's time): layer 1 what lies deeper than `depth`, under the shape; layer 2 what lies nearer,
// over it, and the shape itself, drawn here from its mask as a surface standing at `depth` and
// lit by the scene. Nothing of the shape reaches the flakes: their pass is bound without it.
//
// Passes (scene.rs, gold.rs):
// 1. `fs_shafts`, `fs_shafts_h`, `fs_shafts_v`: at a quarter of the element's size, the light
//    scattered toward the camera by the air along each view ray, marched through the occluder's
//    pattern; split at the shape's depth (red: beyond it, green: before it); then a small blur.
// 2. `vs_gold`/`fs_gold`: one instanced quad per flake, additive, into a float target the size of
//    the element. As in the dust, a flake's place, turn and light are pure functions of its seed
//    and the time: nothing is kept between frames, and places are never rounded to a pixel.
// 3. `fs_down`, `fs_blur_h`, `fs_blur_v`: the bright part of that target, at a quarter of its size,
//    blurred both ways: the bloom.
// 4. `vs_full` with `fs_compose` (layer 0 or 1) or `fs_front` (layer 2).

struct U {
    // The element's size in device pixels; the time in seconds; the count of far and mid flakes.
    size: vec2f,
    time: f32,
    count: f32,
    // The flakes' metal, linear; w: 1 in the dark appearance, 0 in the light.
    metal: vec4f,
    // x: brightness, y: aperture of the motes near the lens, z: device pixels per point, w: seed.
    look: vec4f,
    // x: focal distance, y: tangent of half the vertical field of view, z: the dither's frame,
    // w: 1 when the target holds sRGB-encoded values (write encoded), 0 when it holds linear.
    cam: vec4f,
    // Compose: the scissor in target pixels (x0, y0, x1, y1). In the scene's own passes, x: how
    // the broad shafts move, y: how fast (`fan_light`).
    clip: vec4f,
    // xy: compose only, the element's top-left in target pixels; z: the near flakes' count;
    // w: the light's strength.
    place: vec4f,
    // xy: the quarter targets' size in pixels; z: the flakes' shine; w: the other flakes' aperture
    // beyond the focal plane (before it, 1.4 times as wide).
    bloom: vec4f,
    // The light's color, linear; w: the occluder (0 broad shafts, 1 leaves, 2 one wide beam).
    light: vec4f,
    // The shape's mask in the element, in device pixels (x, y, width, height).
    shape: vec4f,
    // x: how much a flake streaks as the camera passes it at sign-in (1 as designed, 0 none: the
    // flakes keep their shape, T310); y: 1 when the move's progress is already eased (on the
    // interface's curve), 0 to ease it here; z: the screen's corner radius in points (0 square);
    // w: 1 when there is a shape.
    field: vec4f,
    // x: the layer (0 whole, 1 behind, 2 in front); y: the shape's depth; z: the opacity; w: how
    // much of the flakes' glow the shape takes.
    layer: vec4f,
    // x: the sign-in move's progress, 0 to 1; y: how far the camera travels; z: the least contrast
    // of the shape against what is behind it; w: how much the shape blurs at the end of the move,
    // in points.
    enter: vec4f,
    // The ground's color, linear; w: over how deep a band a flake near the lens fades as the camera
    // passes it (0: at once).
    ground: vec4f,
    // The flare's color, linear; w: how dark the veil is at the top and the bottom (0 none).
    flare: vec4f,
    // The accent (one flake in seventeen, and the warm discs), linear; w: how much of the shape is
    // there, 0 to 1 (it can come in).
    accent: vec4f,
    // x: one band of depth alone (0 all, 1 near, 2 mid, 3 far); the shape's look: y its tint
    // toward the metal, z its light where no shaft reaches, w what a shaft adds.
    pad: vec4f,
};

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var glow: texture_2d<f32>;
@group(0) @binding(3) var shafts: texture_2d<f32>;
@group(0) @binding(4) var mask: texture_2d<f32>;
@group(0) @binding(5) var linear: sampler;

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

// ---- The light ---------------------------------------------------------------------------------

// Value noise on a line and on a plane, smooth (cubic between lattice points).
fn h1(i: i32) -> f32 {
    return f32(pcg(u32(i + 100000) * 3u + 17u) >> 8u) / 16777216.0;
}

fn noise1(x: f32) -> f32 {
    let i = i32(floor(x));
    let f = x - floor(x);
    let s = f * f * (3.0 - 2.0 * f);
    return mix(h1(i), h1(i + 1), s);
}

fn h2(i: vec2i) -> f32 {
    return f32(pcg(u32(i.x + 50000) * 73856093u ^ u32(i.y + 50000) * 19349663u) >> 8u) / 16777216.0;
}

fn noise2(p: vec2f) -> f32 {
    let i = vec2i(floor(p));
    let f = p - floor(p);
    let s = f * f * (3.0 - 2.0 * f);
    let a = h2(i);
    let b = h2(i + vec2i(1, 0));
    let c = h2(i + vec2i(0, 1));
    let d = h2(i + vec2i(1, 1));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

// The direction toward the light: from beyond the top of the picture, a quarter of the way in
// from the left, and behind the scene, so that the shafts open out toward the camera from a point
// just above the top edge, as sunlight does when one looks toward the sun. It sways by a degree or
// two over minutes.
fn sun(t: f32) -> vec3f {
    return normalize(vec3f(-0.373 + 0.02 * sin(t * 0.011), 0.58 + 0.015 * sin(t * 0.017 + 1.0), 1.0));
}

// A place in the scene in the light's own plane: every point on one line of light has the same
// coordinates, so a shaft is a straight tube in space and the gaps decide where the tubes are. The
// line of light through the camera is the origin, and the first coordinate grows toward the right
// of the picture, the second toward its top.
fn light_plane(p: vec3f, s: vec3f) -> vec2f {
    let a = normalize(cross(vec3f(0.0, 1.0, 0.0), s));
    let b = cross(s, a);
    return vec2f(dot(p, a), dot(p, b));
}

// A value that changes with time as well as along the line: each lattice point of `noise1` has a
// life of its own, so that a ray comes, widens, fades and goes at its own time, and they never all
// pause at once.
fn live(x: f32, tt: f32) -> f32 {
    let i = floor(x);
    let f = x - i;
    let v = mix(noise1(tt + i * 17.37), noise1(tt + (i + 1.0) * 17.37), f * f * (3.0 - 2.0 * f));
    // Two interpolations flatten it: its contrast is given back.
    return 0.5 + (v - 0.5) * 1.3;
}

// The broad shafts' light by their angle on the screen: bars of irregular widths, and inside each
// gap finer streaks. Both the air (`fs_shafts`) and what stands in it (`reach`) ask here, so that
// they move as one light.
//
// `u.clip.x` chooses how it moves (T3116; 0 is the shipped motion), `u.clip.y` how fast. Every
// motion is a function of the time alone, so a held scene stands still.
fn fan_light(th: f32, t: f32) -> f32 {
    let motion = u32(u.clip.x);
    let mt = t * u.clip.y;
    let drift = t * 0.0045;
    var a = th;
    var bars: f32;
    var streaks: f32;
    var shade = 1.0;
    if (motion == 0u) {
        bars = 0.65 * noise1(a * 5.5 + 3.0) + 0.35 * noise1(a * 14.0 + 11.0 + drift);
        streaks = noise1(a * 55.0 + drift * 3.0);
    } else if (motion == 1u) {
        // The whole fan sways (periods of 14 and 8 s, which do not meet again for minutes), and a
        // soft shade passes over it, as leaves or a cloud would.
        a += 0.075 * sin(mt * 0.449) + 0.030 * sin(mt * 0.757 + 1.7);
        bars = 0.65 * noise1(a * 5.5 + 3.0) + 0.35 * noise1(a * 14.0 + 11.0);
        streaks = noise1(a * 55.0);
        shade = 0.72 + 0.56 * noise1(th * 2.6 - mt * 0.16);
    } else if (motion == 2u) {
        bars = 0.65 * live(a * 5.5 + 3.0, mt * 0.16) + 0.35 * live(a * 14.0 + 11.0, mt * 0.24);
        streaks = live(a * 55.0, mt * 0.13);
    } else if (motion == 3u) {
        // Wide soft rays turn one way (1.4 degrees a second), thinner ones the other (2.1).
        bars = 0.55 * noise1(a * 5.5 + 3.0 - mt * 0.13) + 0.45 * noise1(a * 14.0 + 11.0 + mt * 0.52);
        streaks = noise1(a * 55.0 + mt * 0.9);
    } else {
        a += 0.038 * sin(mt * 0.40) + 0.016 * sin(mt * 0.67 + 1.7);
        bars = 0.65 * live(a * 5.5 + 3.0, mt * 0.11) + 0.35 * live(a * 14.0 + 11.0, mt * 0.17);
        streaks = live(a * 55.0, mt * 0.13);
    }
    return (0.2 + 0.8 * smoothstep(0.40, 0.64, bars)) * (0.65 + 0.35 * streaks) * shade;
}

// How much light reaches a place, 0 to 1: the occluder's gaps over a soft opening. Seen from the
// camera, a tube of light whose place in the light's plane lies at an angle from the origin is a
// shaft leaving the light's point on the screen at that angle: so the gaps are laid out by angle
// and distance there, and the shafts fan out from that point as parallel sunlight does in
// perspective. The pattern sways slowly and as one, a few degrees over minutes, as a window's
// frame or leaves would as the light moves.
fn reach(p: vec3f, t: f32) -> f32 {
    let s = sun(t);
    let q = light_plane(p, s);
    // The angle on the screen, 0 to the right, -1.57 straight down; the distance from the line
    // through the camera.
    let th = atan2(q.y, q.x) + 0.08 * sin(t * 0.011);
    let rho = length(q);
    let drift = t * 0.0045;
    let kind = u.light.w;
    if (kind < 0.5) {
        // Broad shafts: a fan from straight down-left to the right of the middle, crossed by bars of
        // irregular widths; inside each gap, finer streaks of brighter and dimmer light.
        let fan = smoothstep(-2.75, -2.45, th) * (1.0 - smoothstep(-0.30, -0.05, th)) * (1.0 - smoothstep(1.6, 3.2, rho));
        return fan * fan_light(th, t);
    }
    if (kind < 1.5) {
        // Leaves: many small gaps of every size, the light through them in fine shafts.
        let fan = smoothstep(-2.9, -2.4, th) * (1.0 - smoothstep(-0.25, 0.1, th)) * (1.0 - smoothstep(1.6, 3.4, rho));
        let w = q * 9.0 + vec2f(drift * 30.0, sin(t * 0.07) * 0.15);
        let f = 0.55 * noise2(w) + 0.30 * noise2(w * 2.2 + vec2f(7.0, 3.0)) + 0.15 * noise2(w * 4.7 + vec2f(1.0, 9.0));
        return fan * smoothstep(0.50, 0.62, f);
    }
    // One wide beam: a single opening with soft edges, and a faint grain of streaks inside it.
    let fan = smoothstep(-2.05, -1.75, th) * (1.0 - smoothstep(-0.85, -0.55, th)) * (1.0 - smoothstep(1.6, 3.2, rho));
    return fan * (0.80 + 0.20 * noise1(th * 60.0 + drift * 3.0));
}

// The air is a little denser near the floor: a lit mist along the bottom of the picture.
fn air(p: vec3f) -> f32 {
    return 1.0 + 2.2 * smoothstep(-0.55 * p.z * 0.466, -1.05 * p.z * 0.466, p.y);
}

// The view ray through a place in the element (uv in [0, 1], y down), at unit depth.
fn ray(uv: vec2f) -> vec3f {
    let aspect = u.size.x / u.size.y;
    let ndc = vec2f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    return vec3f(ndc.x * u.cam.y * aspect, ndc.y * u.cam.y, 1.0);
}

// Henyey-Greenstein: dust scatters light mostly forward, so the air is brightest looking toward
// the light. Scaled to 1 at a right angle.
fn phase(c: f32) -> f32 {
    let g = 0.6;
    let k = 1.0 + g * g;
    return pow(k / (k - 2.0 * g * c), 1.5);
}

// Where the light's source falls in the element (uv), beyond its edge.
fn source_uv(t: f32) -> vec2f {
    let s = sun(t);
    let aspect = u.size.x / u.size.y;
    let ndc = vec2f(s.x / (s.z * u.cam.y * aspect), s.y / (s.z * u.cam.y));
    return vec2f(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
}

// The shafts: light scattered toward the camera along each view ray, at a quarter of the size.
// Red: beyond the shape's depth; green: before it.
//
// This is `reach`(p) * `air`(p) summed along the ray, with what does not change along it taken out
// of the sum: the camera is the light plane's origin, so a ray's place there is one direction
// (`th`, and with it the fan, the bars and the streaks) at a distance that grows with the depth;
// and the mist's height is measured against the depth, so it is one number a ray too. What is left
// is smooth (the light's opening closing with the distance, the air's own fading), and five places
// before the shape's depth and five beyond it sum it to within half a hundredth. The leaves' gaps
// change along the ray: theirs is marched. `reach` is what the flakes and the shape use: a change
// there is made here too.
@fragment
fn fs_shafts(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    let d = ray(fc.xy / u.bloom.xy);
    let t = u.time;
    let s = sun(t);
    let q = light_plane(d, s);
    let th = atan2(q.y, q.x) + 0.08 * sin(t * 0.011);
    let rho = length(q);
    let drift = t * 0.0045;
    let kind = u.light.w;
    // What the whole ray shares, and the distance over which the light's opening closes.
    var along: f32;
    var open = vec2f(1.6, 3.2);
    if (kind < 0.5) {
        along = smoothstep(-2.75, -2.45, th) * (1.0 - smoothstep(-0.30, -0.05, th));
    } else if (kind < 1.5) {
        along = smoothstep(-2.9, -2.4, th) * (1.0 - smoothstep(-0.25, 0.1, th));
        open = vec2f(1.6, 3.4);
    } else {
        along = smoothstep(-2.05, -1.75, th) * (1.0 - smoothstep(-0.85, -0.55, th));
    }
    if (along <= 0.0) {
        return vec4f(0.0);
    }
    if (kind < 0.5) {
        along *= fan_light(th, t);
    } else if (kind > 1.5) {
        along *= 0.80 + 0.20 * noise1(th * 60.0 + drift * 3.0);
    }
    along *= air(d) * phase(dot(normalize(d), s));
    let near = 0.45;
    let far = 12.0;
    let isSplit = u.layer.x > 0.5;
    if (kind < 0.5 || kind > 1.5) {
        let end = min(far, open.y / max(rho, 1.0e-4));
        let middle = clamp(u.layer.y, near, end);
        let front = in_air(near, middle, rho, open);
        let back = in_air(middle, end, rho, open);
        return vec4f(select(vec2f(0.0, front + back), vec2f(back, front), isSplit) * along, 0.0, 0.0);
    }
    let n = 36;
    let jitter = fract(52.9829189 * fract(dot(fc.xy, vec2f(0.06711056, 0.00583715))));
    var back = 0.0;
    var front = 0.0;
    let depth = select(1.0e6, u.layer.y, isSplit);
    // Steps even in the logarithm of the depth: as fine near the camera as far from it.
    let span = log(far / near) / f32(n);
    let next = exp(span);
    var z = near * exp(span * jitter);
    for (var i = 0; i < n; i++) {
        let from_line = rho * z;
        if (from_line >= open.y) {
            break;
        }
        let w = q * z * 9.0 + vec2f(drift * 30.0, sin(t * 0.07) * 0.15);
        let f = 0.55 * noise2(w) + 0.30 * noise2(w * 2.2 + vec2f(7.0, 3.0)) + 0.15 * noise2(w * 4.7 + vec2f(1.0, 9.0));
        let v = (1.0 - smoothstep(open.x, open.y, from_line)) * exp(-z * 0.09) * z * smoothstep(0.50, 0.62, f);
        if (z < depth) {
            front += v;
        } else {
            back += v;
        }
        z *= next;
    }
    return vec4f(back, front, 0.0, 0.0) * along * span;
}

// The light a ray gathers between two depths where the pattern does not change along it: Gauss's
// five places and weights.
fn in_air(from_z: f32, to_z: f32, rho: f32, open: vec2f) -> f32 {
    let middle = 0.5 * (from_z + to_z);
    let half = 0.5 * (to_z - from_z);
    if (half <= 0.0) {
        return 0.0;
    }
    let a = vec4f(middle) + half * vec4f(-0.9061798, -0.5384693, 0.5384693, 0.9061798);
    let v = (1.0 - smoothstep(vec4f(open.x), vec4f(open.y), rho * a)) * exp(-0.09 * a);
    let m = (1.0 - smoothstep(open.x, open.y, rho * middle)) * exp(-0.09 * middle);
    return half * (dot(v, vec4f(0.2369269, 0.4786287, 0.4786287, 0.2369269)) + 0.5688889 * m);
}

// Five pixels weighted 1 4 6 4 1, the outer pairs read as one sample each between their two pixels.
fn blur5(fc: vec4f, dir: vec2f) -> vec4f {
    let px = 1.0 / u.bloom.xy;
    let at = fc.xy * px;
    let off = dir * 1.2 * px;
    return textureSampleLevel(src, linear, at, 0.0) * 0.375 + (textureSampleLevel(src, linear, at - off, 0.0) + textureSampleLevel(src, linear, at + off, 0.0)) * 0.3125;
}

@fragment
fn fs_shafts_h(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    return blur5(fc, vec2f(1.0, 0.0));
}

@fragment
fn fs_shafts_v(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    return blur5(fc, vec2f(0.0, 1.0));
}

// ---- The flakes --------------------------------------------------------------------------------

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
    let isNear = f32(ii) >= u.count;
    // A flake whose depth at rest is further from the shape's than the flow can carry it (`curl`'s
    // third part is under 2.11, times 0.21) is the other layer's: nothing more is worked out for it.
    let home = select(mix(1.3, 11.0, pow(rnd(ii, 0u), 0.75)), mix(0.30, 1.05, rnd(ii, 0u)), isNear);
    if ((u.layer.x > 1.5 && home > u.layer.y + 0.45) || (u.layer.x > 0.5 && u.layer.x < 1.5 && home < u.layer.y - 0.45)) {
        o.pos = vec4f(2.0, 2.0, 0.0, 1.0);
        return o;
    }
    var p: vec3f;
    var seam = 1.0;
    var pace = 0.7 + 0.6 * rnd(ii, 1u);
    if (isNear) {
        // A few motes close to the lens: large soft discs that cross the picture faster, by
        // parallax, and are gone in seconds.
        // Each in its own band of the picture's height (so that they are spread over all of it,
        // the clock's and the field's bands included), crossing from left to right and coming
        // back round just beyond the edges.
        let z0 = home;
        let k = f32(ii) - u.count;
        let halfh = z0 * th;
        let halfw = z0 * th * aspect * 1.2 + 0.12;
        var x = (rnd(ii, 2u) * 2.0 - 1.0) * halfw + 0.045 * pace * t;
        x = fract((x + halfw) / (2.0 * halfw)) * 2.0 * halfw - halfw;
        var y = (((k + rnd(ii, 3u)) / f32(u.place.z)) * 2.0 - 1.0) * halfh * 1.05 + 0.010 * sin(t * 0.05 + 6.0 * rnd(ii, 10u));
        seam = 1.0 - smoothstep(0.80, 1.0, abs(x) / halfw);
        p = vec3f(x, y, z0);
    } else {
        let z0 = home;
        let halfh = z0 * th * 1.18 + 0.15;
        let halfw = z0 * th * aspect * 1.12 + 0.3;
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
        seam = (1.0 - smoothstep(0.86, 1.0, abs(x) / halfw)) * (1.0 - smoothstep(0.86, 1.0, abs(y) / halfh));
        p = vec3f(x, y, z0) + curl(vec3f(x, y, z0) * 0.40, t * 0.07) * 0.21;
        p -= vec3f(0.20 * sin(t * 0.027), 0.09 * sin(t * 0.019 + 1.0), 0.0);
    }
    // Which side of the shape's depth the flake is on, before any sign-in move: each layer
    // draws its own side.
    let zs = p.z;
    let world = p;
    let depth = u.layer.y;
    var keep = 1.0;
    if ((u.layer.x > 0.5 && u.layer.x < 1.5 && zs < depth) || (u.layer.x > 1.5 && zs >= depth)) {
        keep = 0.0;
    }
    // One band of depth alone, for showing them apart: 1 the motes near the lens, 2 the mid field
    // (to 4.5 units), 3 the far field.
    let only = u.pad.x;
    if ((only > 0.5 && only < 1.5 && !isNear) || (only > 1.5 && only < 2.5 && (isNear || zs >= 4.5)) || (only > 2.5 && (isNear || zs < 4.5))) {
        keep = 0.0;
    }
    // Signing in, the camera moves forward through the flakes (eased in and out): the near
    // ones grow, blur and pass by the edges; those it reaches are gone.
    let e = u.enter.x;
    let ease = select(e * e * (3.0 - 2.0 * e), e, u.field.y > 0.5);
    let rest = p.z;
    p.z -= u.enter.y * 1.8 * ease;
    if (p.z < 0.2) {
        keep = 0.0;
    } else if (u.ground.w > 0.0 && e > 0.0) {
        // Fading over a band in front of the lens instead (T310: locking, the flakes the camera
        // leaves behind came back all at once at the end): full again by the flake's own depth at
        // rest, so that nothing changes when the move ends.
        keep *= smoothstep(0.2, max(min(0.2 + u.ground.w, rest), 0.201), p.z);
    }
    p.z = max(p.z, 0.2);

    let ppu = u.size.y * 0.5 / (p.z * th);
    let ndc = vec2f(p.x / (p.z * th * aspect), p.y / (p.z * th));
    let center = (ndc * vec2f(0.5, -0.5) + 0.5) * u.size;

    // The lens: a flake away from the focal plane is a disc of light, the same light spread over
    // it. The motes near the lens are drawn with a wide aperture (large discs), the rest with a
    // narrower one before the focal plane and narrower still beyond it (small discs far away), as
    // in the reference's picture.
    var grain = mix(0.0024, 0.0095, pow(rnd(ii, 4u), 3.0));
    if (isNear) {
        grain = mix(0.010, 0.022, rnd(ii, 4u));
    }
    let r0 = grain * ppu;
    let f = u.cam.x;
    let ap = select(select(u.bloom.w, u.bloom.w * 1.4, p.z < f), u.look.y, isNear);
    let coc = ap * abs(p.z - f) / p.z * u.size.y;
    let rmax = 0.30 * u.size.y;
    let r = clamp(sqrt(r0 * r0 + coc * coc), 0.55, rmax);
    let total = r0 * r0;

    // The light here: what the occluder lets through, the same as in the air.
    let s = sun(t);
    let lit = reach(world, t);
    // A flake tumbles: its face's normal turns on two slow spins of its own. When the normal
    // comes near the half-way between the light and the eye, the face sends the light into the
    // camera: a flare, brief and bright, which the bloom spreads. Only in the light.
    let a = TAU * rnd(ii, 5u) + t * (0.25 + 1.2 * rnd(ii, 6u));
    let b = TAU * rnd(ii, 11u) + t * (0.18 + 0.9 * rnd(ii, 12u));
    let n = vec3f(sin(a) * cos(b), sin(a) * sin(b), cos(a));
    let h = normalize(s - normalize(world));
    let facing = abs(dot(n, h));
    let flare = pow(facing, 40.0) * 34.0 * u.bloom.z * lit;

    let fog = exp(-p.z * 0.10);
    let inside = select(0.0, 1.0, ndc.x > -1.3 && ndc.x < 1.3 && ndc.y > -1.3 && ndc.y < 1.3);
    let beam = lit * u.place.w;
    // The face's light: a little from the air everywhere, much more inside a shaft.
    let diffuse = (0.35 + 0.65 * facing) * (0.045 + 1.9 * beam);
    let glint = flare * (0.04 + beam);
    // The far field: small discs that still read as points of light, as the reference's do.
    let far_lift = mix(1.0, 4.0, smoothstep(3.0, 9.0, zs));
    var strength = u.look.x * 1.5 * (0.30 + 0.70 * rnd(ii, 7u)) * fog * seam * inside * keep * far_lift;
    var body = u.metal.rgb * mix(1.0, 1.35, rnd(ii, 8u));
    if (rnd(ii, 13u) < 0.06) {
        body = u.accent.rgb;
    }
    var tint = body * diffuse + u.flare.rgb * glint;
    if (isNear) {
        // A mote near the lens is seen by the light it scatters, not by a flare: a faint disc,
        // the metal's color lightened, brighter inside a shaft.
        tint = mix(u.light.rgb, u.metal.rgb, 0.45) * (0.10 + 0.9 * beam) * 1.3;
        if (rnd(ii, 13u) < 0.15) {
            tint = u.accent.rgb * (0.10 + 0.9 * beam) * 1.0;
        }
        // Each comes and goes, as in the reference: seen for about a third of its cycle of 16 to
        // 30 s, fading in and out over a few seconds, so that none stays over the clock or the
        // field for long.
        let life = 0.5 - 0.5 * cos(TAU * (t / (16.0 + 14.0 * rnd(ii, 14u)) + rnd(ii, 15u)));
        strength *= life * life * life;
    }
    let energy = strength * dot(tint, vec3f(1.0));

    var corners = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0), vec2f(-1.0, 1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0));
    let half = r * 1.12 + 1.0;
    // Signing in, a flake streaks away from the middle as the camera passes it: its disc is
    // drawn stretched along that line, its light spread over the longer shape (by u.field.x;
    // none at 0, where a flake only grows as it nears).
    let away = center - u.size * 0.5;
    let dir = select(vec2f(1.0, 0.0), normalize(away), length(away) > 1.0);
    let stretch = 1.0 + u.field.x * 14.0 * ease * (1.0 - ease) * u.enter.y / p.z;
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

// A disc of a real lens's blur: flat inside, a slightly brighter rim, an edge about a pixel and a
// twentieth of the radius soft; the largest show a faint fringe of color at their edge, the red a
// little wider than the blue.
@fragment
fn fs_gold(g: Flake) -> @location(0) vec4f {
    let d = length(g.local);
    let r = g.radius;
    let soft = 1.0 + 0.05 * max(r - 2.0, 0.0);
    let fringe = select(0.0, 0.012, r > 16.0);
    let cr = clamp((r * (1.0 + fringe) + 0.5 * soft - d) / soft, 0.0, 1.0);
    let cg = clamp((r + 0.5 * soft - d) / soft, 0.0, 1.0);
    let cb = clamp((r * (1.0 - fringe) + 0.5 * soft - d) / soft, 0.0, 1.0);
    let rim = select(1.0, 0.86 + 0.32 * smoothstep(0.55, 0.96, d / r), r > 4.0);
    return vec4f(g.light * vec3f(cr, cg, cb) * rim, 0.0);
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
    // Four samples, each at the corner four pixels share: their mean.
    let px = 1.0 / u.size;
    let base = floor(fc.xy) * 4.0;
    let c = 0.25 * (textureSampleLevel(src, linear, (base + vec2f(1.0, 1.0)) * px, 0.0).rgb
        + textureSampleLevel(src, linear, (base + vec2f(3.0, 1.0)) * px, 0.0).rgb
        + textureSampleLevel(src, linear, (base + vec2f(1.0, 3.0)) * px, 0.0).rgb
        + textureSampleLevel(src, linear, (base + vec2f(3.0, 3.0)) * px, 0.0).rgb);
    let m = max(c.r, max(c.g, c.b));
    // A flare is many times brighter than the rest: held to a ceiling here, so that its bloom is a
    // round glow and not the blur's square reach.
    return vec4f(c * smoothstep(0.015, 0.12, m) * min(1.0, 1.2 / max(m, 1e-4)), 0.0);
}

// Thirteen pixels under a Gaussian brought down to nothing at the ends, so that no edge shows:
// exp(-k * k / 18) - exp(-49 / 18) for k from -6 to 6, over their sum. The middle one, then each pair
// (1 and 2, 3 and 4, 5 and 6 away) as one sample at the place between the two that weighs them so.
fn blur(fc: vec4f, dir: vec2f) -> vec4f {
    let px = 1.0 / u.bloom.xy;
    let at = fc.xy * px;
    var c = textureSampleLevel(src, linear, at, 0.0).rgb * 0.1449925;
    c += (textureSampleLevel(src, linear, at + dir * 1.4550463 * px, 0.0).rgb + textureSampleLevel(src, linear, at - dir * 1.4550463 * px, 0.0).rgb) * 0.2506741;
    c += (textureSampleLevel(src, linear, at + dir * 3.3897419 * px, 0.0).rgb + textureSampleLevel(src, linear, at - dir * 3.3897419 * px, 0.0).rgb) * 0.1375300;
    c += (textureSampleLevel(src, linear, at + dir * 5.2748752 * px, 0.0).rgb + textureSampleLevel(src, linear, at - dir * 5.2748752 * px, 0.0).rgb) * 0.0392996;
    return vec4f(c, 0.0);
}

@fragment
fn fs_blur_h(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    return blur(fc, vec2f(1.0, 0.0));
}

@fragment
fn fs_blur_v(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    return blur(fc, vec2f(0.0, 1.0));
}

// ---- Composing ---------------------------------------------------------------------------------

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

fn tone(c: vec3f) -> vec3f {
    return c / (1.0 + c * 0.85);
}

fn luma(c: vec3f) -> f32 {
    return dot(c, vec3f(0.2126, 0.7152, 0.0722));
}

// A quarter-size target at a place in element pixels: between its four nearest pixels.
fn quarter(tex: texture_2d<f32>, local: vec2f) -> vec4f {
    return textureSampleLevel(tex, linear, local / (4.0 * u.bloom.xy), 0.0);
}

// The ground: the air's own dim glow, lifted on the side of the light and falling to near black in
// the far corner; a little lighter along the bottom, where the mist is.
fn ground_at(uv: vec2f) -> vec3f {
    let aspect = u.size.x / u.size.y;
    let src_uv = source_uv(u.time);
    let toward = length((uv - src_uv) * vec2f(aspect, 1.0));
    var c = u.ground.rgb * mix(1.3, 0.35, smoothstep(0.4, 2.3, toward));
    c += u.ground.rgb * 0.45 * smoothstep(0.72, 1.0, uv.y);
    return c * mix(1.8, 1.0, u.metal.w);
}

// How strong the shafts are drawn, for one unit of scattered light.
const SHAFT: f32 = 0.0018;

fn place_of(fc: vec4f) -> vec2f {
    return fc.xy - u.place.xy;
}

// How much of a pixel lies inside the element's rounded corners (T310: a rounded screen; the
// renderer clips a scene to its rectangle only). The circle is a quarter larger than the radius,
// so that it lies inside the screen's continuous corner of that radius.
fn corner_cover(local: vec2f) -> f32 {
    let r = u.field.z * u.look.z * 1.25;
    if (r <= 0.0) {
        return 1.0;
    }
    let q = abs(local - u.size * 0.5) - (u.size * 0.5 - vec2f(r));
    let d = length(max(q, vec2f(0.0))) - r;
    return clamp(0.5 - d, 0.0, 1.0);
}

@fragment
fn fs_compose(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    if (fc.x < u.clip.x || fc.y < u.clip.y || fc.x >= u.clip.z || fc.y >= u.clip.w) {
        discard;
    }
    let local = place_of(fc);
    let uv = local / u.size;
    var c = ground_at(uv);
    // The shafts in the air: all of them for the whole scene, those beyond the shape behind it.
    let sh = quarter(shafts, local);
    let air_light = select(sh.r + sh.g, sh.r, u.layer.x > 0.5);
    c += u.light.rgb * air_light * SHAFT * u.place.w * u.look.x;
    // The flakes and their bloom, held back a little down the middle where the text sits.
    let aside = (uv.x - 0.5) / 0.19;
    let calm = exp(-aside * aside) * smoothstep(0.98, 0.7, uv.y);
    let texel = vec2i(clamp(local, vec2f(0.0), u.size - vec2f(1.0)));
    c += (textureLoad(src, texel, 0).rgb + quarter(glow, local).rgb * 1.1) * (1.0 - 0.5 * calm);
    let v = (uv - 0.5) * vec2f(1.0, 1.15);
    c *= 1.0 - 0.38 * smoothstep(0.32, 0.95, length(v));
    c = tone(c);

    let n = ign(fc.xy + u.cam.z * 5.588) + ign(fc.yx * 1.31 + u.cam.z * 3.17 + 17.0) - 1.0;
    var out = clamp(encode(c) + vec3f(n / 255.0), vec3f(0.0), vec3f(1.0));
    if (u.cam.w < 0.5) {
        out = decode(out);
    }
    // The veil: black over the picture, clear in the middle and its darkest at the top and the
    // bottom, as a gradient of the interface's over the scene would be, without its cost.
    out *= 1.0 - u.flare.w * abs(1.0 - 2.0 * uv.y);
    // Premultiplied by the opacity of a fading ancestor: what is behind shows through.
    let op = u.layer.z * corner_cover(local);
    return vec4f(out * op, op);
}

// One pixel of the shape's mask, 0 outside it.
fn mask_texel(i: vec2i) -> f32 {
    if (i.x < 0 || i.y < 0 || f32(i.x) >= u.shape.z || f32(i.y) >= u.shape.w) {
        return 0.0;
    }
    return textureLoad(mask, i, 0).a;
}

// The shape's coverage at a place in the element (device pixels), 0 outside it: between the
// mask's pixels, so that a shape standing at a fraction of a pixel is drawn there (T310). At a
// whole-pixel place it is the mask's own pixel.
fn mask_at(px: vec2f) -> f32 {
    if (u.field.w < 0.5) {
        return 0.0;
    }
    let q = px - u.shape.xy - vec2f(0.5);
    let i = floor(q);
    let f = q - i;
    let c = vec2i(i);
    let top = mix(mask_texel(c), mask_texel(c + vec2i(1, 0)), f.x);
    let bottom = mix(mask_texel(c + vec2i(0, 1)), mask_texel(c + vec2i(1, 1)), f.x);
    return mix(top, bottom, f.y);
}

// The coverage blurred by `r` device pixels (the sign-in move, T310), about as much as the
// interface's own blur of that radius: the place and three rings of eight around it, out to 1.8
// times the radius, weighted toward the middle (each ring turned from the last).
fn mask_soft(px: vec2f, r: f32) -> f32 {
    // Away from the shape there is nothing to read.
    let reach_px = 1.8 * r + 1.0;
    if (u.field.w < 0.5 || any(px < u.shape.xy - reach_px) || any(px > u.shape.xy + u.shape.zw + reach_px)) {
        return 0.0;
    }
    if (r < 0.5) {
        return mask_at(px);
    }
    var sum = mask_at(px) * 0.06;
    for (var k = 0; k < 8; k++) {
        let a = f32(k) * 0.7853982;
        let d0 = vec2f(cos(a), sin(a));
        let d1 = vec2f(cos(a + 0.2618), sin(a + 0.2618));
        let d2 = vec2f(cos(a + 0.5236), sin(a + 0.5236));
        sum += mask_at(px + d0 * r * 0.6) * 0.07 + mask_at(px + d1 * r * 1.2) * 0.035 + mask_at(px + d2 * r * 1.8) * 0.0125;
    }
    return sum;
}

const FLAKES_BEHIND: f32 = 1.5;

// The front layer: the flakes nearer than the shape, the air before it, and the shape itself (the
// clock's time), drawn as a surface standing in the scene at `depth`: pale, tinted by the palette,
// brighter where a shaft crosses it and dimmer in the shadow between shafts, its edges that face
// the light catching it, and a little of the flakes' glow on it. Held at a contrast of at least
// u.enter.z (4.5:1 by default; WCAG 2's ratio of luminances) against what is behind it: the ground and the shafts, and the flakes lit in them, which this
// layer does not see and counts as half as much light again as the air itself (measured on stills:
// the flakes behind and their glow add about that much in a shaft, and little in the shadow).
@fragment
fn fs_front(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    if (fc.x < u.clip.x || fc.y < u.clip.y || fc.x >= u.clip.z || fc.y >= u.clip.w) {
        discard;
    }
    let local = place_of(fc);
    let uv = local / u.size;
    let texel = vec2i(clamp(local, vec2f(0.0), u.size - vec2f(1.0)));
    let sh = quarter(shafts, local);
    let bloom = quarter(glow, local).rgb;
    let before = u.light.rgb * sh.g * SHAFT * u.place.w * u.look.x;
    var c = textureLoad(src, texel, 0).rgb + bloom * 1.1 + before;
    let lit = tone(c);
    // The shape blurs with the interface as the move goes (T310).
    let e = u.enter.x;
    let soft = u.enter.w * u.look.z * select(e * e * (3.0 - 2.0 * e), e, u.field.y > 0.5);
    let m = mask_soft(local, soft) * u.accent.w;
    let encoded = u.cam.w > 0.5;
    var out = lit;
    if (encoded) {
        out = encode(min(lit, vec3f(1.0)));
    }
    var alpha = 0.0;
    if (m > 0.0) {
        let t = u.time;
        let p = ray(uv) * u.layer.y;
        let here = reach(p, t) * u.place.w;
        // The edges facing the light: the mask's slope, toward the light's place on the screen.
        let dpx = 1.5 * u.look.z;
        // A blurred shape has no edge to catch the light: it fades out as the blur grows.
        let crisp = clamp(1.0 - soft / (4.0 * u.look.z), 0.0, 1.0);
        let g = crisp * vec2f(mask_at(local + vec2f(dpx, 0.0)) - mask_at(local - vec2f(dpx, 0.0)), mask_at(local + vec2f(0.0, dpx)) - mask_at(local - vec2f(0.0, dpx)));
        let toward = normalize(source_uv(t) * u.size - local);
        let edge = clamp(dot(-g, toward), 0.0, 1.0);
        let face = mix(u.light.rgb, u.metal.rgb, u.pad.y);
        let surface = face * (u.pad.z + u.pad.w * here) + u.light.rgb * edge * (0.25 + 1.2 * here) + bloom * u.layer.w;
        var y = tone(surface * u.look.x);
        // What is behind: the ground and every shaft, as the back layer composes them.
        let behind = tone(ground_at(uv) + u.light.rgb * (sh.r + sh.g) * SHAFT * u.place.w * u.look.x);
        let need = u.enter.z * (FLAKES_BEHIND * luma(behind) + 0.05) - 0.05;
        let have = luma(y);
        if (have < need) {
            y = min(y * (need / max(have, 1.0e-4)), vec3f(1.0));
        }
        // The flakes and the air before the shape are added over it.
        out = select(y, encode(y), encoded) * m + out;
        alpha = m;
    }
    let op = u.layer.z * corner_cover(local);
    return vec4f(out * op, alpha * op);
}
