// The `liquid` scene: a black pill that comes out of the black menu bar like a drop leaving a
// surface (T226). One pass, drawn in the element's place with transparency: the outline is the
// zero of a signed distance made of three shapes: the bar's lower edge (a line, pressed down a
// little at the middle where the pill goes back in), the pill (a rectangle whose ends are the
// bar's black pills', `corner-smoothing-bar-pill`, as the renderer draws them, so its curvature is
// continuous), and the neck (a vertical stroke from inside the bar to the pill's middle, of a
// given thickness). The neck flares into the bar and into the pill through a polynomial smooth
// minimum of a wide radius; the bar and the pill meet each other only through a narrow fillet, so
// once the neck has let go they never join again. Where the shapes are one, the outline is one
// curve of continuous slope; once the neck is gone, it is the pill's own outline exactly.
//
// The pill itself is usually an element of the interface (the scene's shape: a black box with
// continuous corners that holds the overlay's content), drawn after the scene at the place the
// frame gives it. Then the scene adds only what lies outside that pill (the neck, the fillets, the
// bar's edge), so the two edges are not laid twice.
//
// The motion (where the pill is, how thick the neck is) is worked out on the processor for each
// frame from the time alone (kit_core::liquid); this shader draws the outline those numbers give,
// antialiased from the distance. Only what lies below the bar's edge is drawn: the bar's own
// pixels, its items included, are never covered.

struct U {
    // xy: the element's top-left in target pixels; z: device pixels per point; w: the bar's
    // height in points (its lower edge, from the element's top).
    place: vec4f,
    // x: the pill's half width; y: its half height; z: its top below the bar's edge (negative:
    // inside the bar); w: 1 when the interface draws the pill itself, 0 when the scene does.
    pill: vec4f,
    // x: how far the bar's edge is pressed down at the middle; y: unused; z: the smoothing radius
    // where the neck flares; w: the fillet between the bar and the pill (all in points).
    neck: vec4f,
    // x: unused; y: the width of the bar's dip; z: unused; w: the neck's thickness on each side
    // (points; at or below zero it has let go).
    widths: vec4f,
    // The color, premultiplied, in the target's values.
    color: vec4f,
    // x: the element's width in points; y: the neck's thickness where it meets the bar and the
    // pill (widths.w is its thickness at the middle of the gap); z: the pill ends' exponent where
    // they meet the long edges; w: how far each end runs along them, in half heights.
    frame: vec4f,
};

@group(0) @binding(0) var<uniform> u: U;

@vertex
fn vs_full(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4f {
    var p = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    return vec4f(p[vi], 0.0, 1.0);
}

// A bell of width `w`: 1 at the middle, e^-1 at `w`.
fn bell(x: f32, w: f32) -> f32 {
    let r = x / max(w, 0.001);
    return exp(-r * r);
}

// The polynomial smooth minimum: min(a, b) where they differ by more than k, a fillet of
// continuous slope where they are nearer.
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let kk = max(k, 0.0001);
    let h = max(kk - abs(a - b), 0.0) / kk;
    return min(a, b) - h * h * kk * 0.25;
}

// The pill's signed distance, about: a rectangle whose ends are |x / (L r)|^n + |y / r|^2 = 1, of
// the half height r, each running L half heights along the long edges (no further than the
// middle) and leaving them with exponent n: the renderer's `sd_pill_end` (clip.wgsl), the same
// level over its gradient's length, so the outline and its antialiasing are the element's. Along
// the straight edges it is the distance to them.
fn pill_field(p: vec2f) -> f32 {
    let r = u.pill.y;
    let cy = u.place.w + u.pill.z + r;
    let ex = min(u.frame.w * r, u.pill.x);
    let v = vec2f(abs(p.x) - (u.pill.x - ex), abs(p.y - cy));
    if (v.x <= 0.0 || r <= 0.0) { return v.y - r; }
    let n = u.frame.z;
    let a = vec2f(v.x / ex, v.y / r);
    let ax = pow(a.x, n - 1.0);
    let g = vec2f(n * ax / ex, 2.0 * a.y / r);
    return (ax * a.x + a.y * a.y - 1.0) / max(length(g), 1e-6);
}

// The signed distance in points (negative inside) of the whole outline at a point: x from the
// element's middle, y from its top. `d_pill` is the pill's alone.
fn field(p: vec2f, d_pill: f32) -> f32 {
    let bar = u.place.w;
    let x = p.x;
    // The bar's lower edge, pulled down near the middle: the distance to that graph, its slope
    // taken into account.
    let wb = max(u.widths.y, 0.001);
    let dip = u.neck.x * bell(x, wb);
    let slope = -2.0 * x / (wb * wb) * dip;
    let d_bar = (p.y - (bar + dip)) * inverseSqrt(1.0 + slope * slope);
    // The neck: a vertical stroke from inside the bar down to the pill's top. Its top end sits
    // inside the bar, deep enough that a thick neck does not show there; its lower end at the
    // pill's top, so that its round end stays well inside the pill, out of reach of its bottom.
    let k = u.neck.z;
    let top_y = bar + u.pill.z;
    let y0 = bar - k - max(max(u.widths.w, u.frame.y), 0.0);
    let y1 = max(top_y, y0);
    // Its thickness: `ends` where it meets the bar and the pill, the middle's across the gap
    // between them, along a half sine (an hourglass when the middle is thinner).
    let along = clamp((p.y - bar) / max(top_y - bar, 0.001), 0.0, 1.0);
    let r = mix(u.frame.y, u.widths.w, sin(3.14159265 * along));
    let d_neck = length(vec2f(x, p.y - clamp(p.y, y0, y1))) - r;
    // It flares into each side; the two sides meet each other only through the narrow fillet.
    let with_bar = smin(d_bar, d_neck, k);
    let with_pill = smin(d_pill, d_neck, k);
    return smin(with_bar, with_pill, u.neck.w);
}

// Coverage of a pixel from a distance in device pixels, its rate of change measured on screen,
// so the edge is one pixel soft wherever the smoothing has bent the field.
fn cover(d: f32) -> f32 {
    let g = max(length(vec2f(dpdx(d), dpdy(d))), 0.25);
    return clamp(0.5 - d / g, 0.0, 1.0);
}

@fragment
fn fs_liquid(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    // (The scissor keeps the pass inside the element and its clip; derivatives below need every
    // pixel of a quad to run, so nothing is discarded.)
    let scale = u.place.z;
    let local = (fc.xy - u.place.xy) / scale;
    let p = vec2f(local.x - u.frame.x * 0.5, local.y);
    let d_pill = pill_field(p);
    let whole = cover(field(p, d_pill) * scale);
    let pill = cover(d_pill * scale) * u.pill.w;
    // Where the interface draws the pill over this, only what it leaves is added: the pill's
    // own coverage is taken out so that, laid under it, the two make the whole outline's.
    let a = clamp((whole - pill) / max(1.0 - pill, 0.001), 0.0, 1.0);
    // Nothing above the bar's edge: those pixels are the bar's.
    let below = select(0.0, 1.0, local.y >= u.place.w);
    return u.color * (a * below);
}
