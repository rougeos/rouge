//! Shaders for the modern look on the OpenGL ES path: rounded window corners
//! (a texture shader that masks every surface of a window) and a large soft
//! drop shadow (a pixel shader). Written for this spike.

/// 1.0 when gl_FragCoord's y axis has to be flipped to get top-left origin
/// coordinates in the offscreen framebuffer. Determined empirically (see
/// README, step 4).
pub const FRAGCOORD_FLIP: f32 = 0.0;

pub struct ShadowParams {
    /// Gaussian sigma, logical pixels.
    pub sigma: f64,
    /// Vertical offset, logical pixels.
    pub offset_y: f64,
    pub opacity: f32,
}

impl Default for ShadowParams {
    fn default() -> Self {
        ShadowParams { sigma: 22.0, offset_y: 10.0, opacity: 0.55 }
    }
}

/// Texture shader: like Smithay's default texture shader, but multiplies by
/// a rounded-rectangle coverage mask computed from the fragment position.
pub const CLIP_SHADER: &str = r#"#version 100

//_DEFINES_

#if defined(EXTERNAL)
#extension GL_OES_EGL_image_external : require
#endif

precision highp float;
#if defined(EXTERNAL)
uniform samplerExternalOES tex;
#else
uniform sampler2D tex;
#endif

uniform float alpha;
varying vec2 v_coords;

#if defined(DEBUG_FLAGS)
uniform float tint;
#endif

uniform vec4 rrect;     // x, y, w, h in framebuffer pixels, top-left origin
uniform float radius;
uniform float fb_height;
uniform float flip;

float sd_rrect(vec2 p, vec2 lo, vec2 hi, float r) {
    vec2 c = (lo + hi) * 0.5;
    vec2 h = (hi - lo) * 0.5;
    vec2 q = abs(p - c) - h + vec2(r);
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

void main() {
    vec4 color = texture2D(tex, v_coords);

#if defined(NO_ALPHA)
    color = vec4(color.rgb, 1.0) * alpha;
#else
    color = color * alpha;
#endif

    vec2 p = gl_FragCoord.xy;
    if (flip > 0.5) {
        p.y = fb_height - p.y;
    }
    float d = sd_rrect(p, rrect.xy, rrect.xy + rrect.zw, radius);
    color *= clamp(0.5 - d, 0.0, 1.0);

#if defined(DEBUG_FLAGS)
    if (tint == 1.0)
        color = vec4(0.0, 0.2, 0.0, 0.2) + color * 0.8;
#endif

    gl_FragColor = color;
}
"#;

/// Pixel shader: the shadow of a rounded box, approximated by applying a
/// Gaussian falloff (via an erf approximation) to the box's signed distance,
/// and cut out where the window itself sits.
pub const SHADOW_SHADER: &str = r#"
precision highp float;
varying vec2 v_coords;
uniform vec2 size;
uniform float alpha;
#if defined(DEBUG_FLAGS)
uniform float tint;
#endif

uniform vec4 box;     // shadow-casting box: x0, y0, x1, y1 (element pixels)
uniform vec4 hole;    // window rectangle: x0, y0, x1, y1 (element pixels)
uniform vec4 params;  // radius, sigma, opacity, unused

float sd_rrect(vec2 p, vec2 lo, vec2 hi, float r) {
    vec2 c = (lo + hi) * 0.5;
    vec2 h = (hi - lo) * 0.5;
    vec2 q = abs(p - c) - h + vec2(r);
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

// Abramowitz-Stegun style erf approximation.
float erf_approx(float x) {
    float s = sign(x);
    float a = abs(x);
    float t = 1.0 + (0.278393 + (0.230389 + 0.078108 * (a * a)) * a) * a;
    t *= t;
    return s - s / (t * t);
}

void main() {
    vec2 p = v_coords * size;
    float radius = params.x;
    float sigma = max(params.y, 0.001);
    float d = sd_rrect(p, box.xy, box.zw, radius);
    float a = 0.5 - 0.5 * erf_approx(d / (sigma * 1.41421356));
    // Do not draw under the window (matters for translucent windows).
    float outside = clamp(sd_rrect(p, hole.xy, hole.zw, radius) + 0.5, 0.0, 1.0);
    float cov = a * outside * params.z * alpha;
    vec4 color = vec4(0.0, 0.0, 0.0, cov);
#if defined(DEBUG_FLAGS)
    if (tint == 1.0)
        color = vec4(0.0, 0.2, 0.0, 0.2) + color * 0.8;
#endif
    gl_FragColor = color;
}
"#;
