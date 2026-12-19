// The `liquid` scene: a black pill that comes out of the black menu bar like a drop leaving a
// surface (T226). One pass, drawn in the element's place with transparency: the outline is the
// zero of a signed distance made of three shapes: the bar's lower edge (a line, pressed down a
// little at the middle once the neck lets go), the pill (a stadium, its top pressed in a little
// then), and the neck (a vertical stroke from inside the bar to the pill's middle, of a given
// thickness). The neck flares into the bar and into the pill through a polynomial smooth minimum
// of a wide radius; the bar and the pill meet each other only through a narrow fillet, so once
// the neck has let go they never join again. Where the shapes are one, the outline is one curve
// of continuous slope.
//
// The motion (where the pill is, how thick the neck is, how the edges ring) is worked out on the
// processor for each frame from the time alone (kit_core::liquid); this shader draws the outline
// those numbers give, antialiased from the distance. Only what lies below the bar's edge is drawn:
// the bar's own pixels, its items included, are never covered.

struct U {
    // xy: the element's top-left in target pixels; z: device pixels per point; w: the bar's
    // height in points (its lower edge, from the element's top).
    place: vec4f,
    // x: the pill's half width; y: its half height; z: its top below the bar's edge (negative:
    // inside the bar); w: its vertical scale (stretched above 1, squashed below).
    pill: vec4f,
    // x: how far the bar's edge is pressed down at the middle; y: how far the pill's top is
    // pulled up at the middle (negative: pressed in); z: the smoothing radius where the neck
    // flares; w: the fillet between the bar and the pill (all in points).
    neck: vec4f,
    // x: the pill's horizontal scale; y, z: the widths of the bar's dip and of the pill's lift;
    // w: the neck's thickness on each side (points; at or below zero it has let go).
    widths: vec4f,
    // The color, premultiplied, in the target's values.
    color: vec4f,
    // x: the element's width in points; y: the neck's thickness where it meets the bar and the
    // pill (widths.w is its thickness at the middle of the gap).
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

// The signed distance in points (negative inside) at a point: x from the element's middle, y from
// its top.
fn field(p: vec2f) -> f32 {
    let bar = u.place.w;
    let x = p.x;
    // The bar's lower edge, pulled down near the middle: the distance to that graph, its slope
    // taken into account.
    let wb = max(u.widths.y, 0.001);
    let dip = u.neck.x * bell(x, wb);
    let slope = -2.0 * x / (wb * wb) * dip;
    let d_bar = (p.y - (bar + dip)) * inverseSqrt(1.0 + slope * slope);
    // The pill: a stadium, scaled about its middle, its top pulled up near the middle (the pull
    // fades out towards its middle line, so its bottom stays round).
    let sy = max(u.pill.w, 0.01);
    let sx = max(u.widths.x, 0.01);
    let hh = u.pill.y * sy;
    let cy = bar + u.pill.z + hh;
    let lift = u.neck.y * bell(x, u.widths.z) * clamp((cy - p.y) / max(hh, 0.001), 0.0, 1.0);
    let q = vec2f(abs(x) / sx, (p.y + lift - cy) / sy);
    let e = vec2f(max(q.x - (u.pill.x - u.pill.y), 0.0), q.y);
    let d_pill = (length(e) - u.pill.y) * min(sx, sy);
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

@fragment
fn fs_liquid(@builtin(position) fc: vec4f) -> @location(0) vec4f {
    // (The scissor keeps the pass inside the element and its clip; derivatives below need every
    // pixel of a quad to run, so nothing is discarded.)
    let scale = u.place.z;
    let local = (fc.xy - u.place.xy) / scale;
    let d = field(vec2f(local.x - u.frame.x * 0.5, local.y)) * scale;
    // Coverage from the distance in device pixels, its rate of change measured on screen, so the
    // edge is one pixel soft wherever the smoothing has bent the field.
    let g = max(length(vec2f(dpdx(d), dpdy(d))), 0.25);
    let a = clamp(0.5 - d / g, 0.0, 1.0);
    // Nothing above the bar's edge: those pixels are the bar's.
    let below = select(0.0, 1.0, local.y >= u.place.w);
    return u.color * (a * below);
}
