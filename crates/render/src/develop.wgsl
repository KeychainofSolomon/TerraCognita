// From light to picture, as a photograph is developed.
//
// The scene is drawn with its true range of light: the sun is many times
// brighter than white paper. Here, first, what is too bright to look at
// spreads a glow (bloom). Then the eye adapts: it opens in the dark and
// narrows in glare. Then very bright light is bent to fit the screen,
// and last comes the art direction's grade.

struct Numbers {
    glare: vec4f,  // x: strength of the glow, y: brightness where it begins, z: how strongly the eye adapts, w: unused
    grade: vec4f,  // brightness, contrast, amount of colour, lift
    shade: vec4f,  // tint of the dark parts; w: 1 for two inks only
    bright: vec4f, // tint of the light parts; w: grain
    more: vec4f,   // x: tones below this turn black, y: brightness from which the light tint takes over, z: how far colours shift to blue in the dark
    hot: vec4f,    // x: the viewer's clock in seconds, for air that trembles; over hot ground far off: y the dot row of the horizon, z dots that the band over it is high, w dots that it shifts at the most
    heat: array<vec4f, 8>, // hot air over fire, each: xy where its foot is in the picture (dots), z: dots that it stands high, w: dots that it shifts what is seen through it at the most; 0 for none
};
@group(0) @binding(0) var<uniform> n: Numbers;
@group(0) @binding(1) var soft: sampler;
@group(0) @binding(2) var picture: texture_2d<f32>;
@group(0) @binding(3) var glow: texture_2d<f32>;
@group(0) @binding(4) var eye: texture_2d<f32>;

struct Out {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
};

@vertex
fn vs_all(@builtin(vertex_index) i: u32) -> Out {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    var out: Out;
    out.clip = vec4f(p * 2.0 - 1.0, 0.0, 1.0);
    out.uv = vec2f(p.x, 1.0 - p.y);
    return out;
}

fn brightness(c: vec3f) -> f32 {
    return dot(c, vec3f(0.2126, 0.7152, 0.0722));
}

// Light as it can be. Should one point of the picture ever come out as no
// number at all, it is dark by itself: let through to the glow, it would
// spread over a whole block of the screen as a black square.
fn sane(c: vec3f) -> vec3f {
    return min(max(c, vec3f(0.0)), vec3f(6.0e4));
}

// Halves the picture and keeps only what is too bright.
@fragment
fn fs_first(in: Out) -> @location(0) vec4f {
    let px = 1.0 / vec2f(textureDimensions(picture));
    var sum = vec3f(0.0);
    var all = 0.0;
    for (var i = 0u; i < 4u; i++) {
        let at = in.uv + (vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0) * px * 0.75;
        let c = sane(textureSampleLevel(picture, soft, at, 0.0).rgb);
        let b = brightness(c);
        // One dazzling pixel must not flicker: the brighter, the less it counts.
        let w = 1.0 / (1.0 + b);
        sum += c * max(b - n.glare.y, 0.0) / max(b, 1.0e-4) * w;
        all += w;
    }
    return vec4f(sum / all, 1.0);
}

// Halves it again.
@fragment
fn fs_down(in: Out) -> @location(0) vec4f {
    let px = 1.0 / vec2f(textureDimensions(picture));
    var c = textureSampleLevel(picture, soft, in.uv, 0.0).rgb * 4.0;
    c += textureSampleLevel(picture, soft, in.uv + px * vec2f(-1.0, -1.0), 0.0).rgb;
    c += textureSampleLevel(picture, soft, in.uv + px * vec2f(1.0, -1.0), 0.0).rgb;
    c += textureSampleLevel(picture, soft, in.uv + px * vec2f(-1.0, 1.0), 0.0).rgb;
    c += textureSampleLevel(picture, soft, in.uv + px * vec2f(1.0, 1.0), 0.0).rgb;
    return vec4f(c / 8.0, 1.0);
}

// Back up: each size is softened and added to the next larger.
@fragment
fn fs_up(in: Out) -> @location(0) vec4f {
    let px = 1.0 / vec2f(textureDimensions(picture));
    var c = vec3f(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let w = f32((2 - abs(x)) * (2 - abs(y))) / 16.0;
            c += textureSampleLevel(picture, soft, in.uv + px * vec2f(f32(x), f32(y)), 0.0).rgb * w;
        }
    }
    return vec4f(c * 0.80, 1.0);
}

// How bright the picture is, as the eye judges it: the middle counts for more.
@fragment
fn fs_eye(in: Out) -> @location(0) vec4f {
    var sum = 0.0;
    var all = 0.0;
    for (var y = 0; y < 9; y++) {
        for (var x = 0; x < 16; x++) {
            let at = (vec2f(f32(x), f32(y)) + 0.5) / vec2f(16.0, 9.0);
            let c = sane(textureSampleLevel(picture, soft, at, 0.0).rgb);
            let w = 1.0 - 0.6 * smoothstep(0.1, 0.6, length(at - 0.5));
            sum += log(clamp(brightness(c), 0.015, 4.0)) * w;
            all += w;
        }
    }
    return vec4f(sum / all, 0.0, 0.0, 1.0);
}

// Up to 0.6 nothing changes. Beyond, more light adds less and less, and
// what is far too bright loses its colour, as in the eye.
fn fit(c: vec3f) -> vec3f {
    const KNEE = 0.6;
    let top = max(c.r, max(c.g, c.b));
    if (top <= KNEE) { return c; }
    let bent = KNEE + (1.0 - KNEE) * (1.0 - exp(-(top - KNEE) / (1.0 - KNEE) * 0.75));
    let kept = c * (bent / top);
    // Each colour bent by itself: red fire turns orange, then yellow, then white.
    let hot = select(c, KNEE + (1.0 - KNEE) * (1.0 - exp(-(c - KNEE) / (1.0 - KNEE) * 0.75)), c > vec3f(KNEE));
    return mix(kept, hot, smoothstep(0.8, 2.5, top));
}

// The air over a fire trembles: it is hot and rises, and light is bent on
// its way through it, so that what lies behind is seen a little beside
// where it is, and never twice in the same place. Over each knot of flames
// stands a column of such air, narrow at the flames and wider above,
// strongest just over them and gone at its top; ripples climb it. How far a
// dot is shifted, in dots.
fn trembles(at: vec2f) -> vec2f {
    var shift = vec2f(0.0);
    let t = n.hot.x;
    for (var k = 0; k < 8; k++) {
        let h = n.heat[k];
        if (h.w <= 0.0) { continue; }
        // (Down the picture the dots count up.)
        let up = (h.y - at.y) / h.z;
        if (up < -0.05 || up > 1.0) { continue; }
        let wide = h.z * (0.22 + 0.30 * up);
        let off = (at.x - h.x) / wide;
        if (abs(off) >= 1.0) { continue; }
        let much = (1.0 - off * off) * smoothstep(-0.05, 0.08, up) * (1.0 - up);
        let fine = 40.0 / h.z;
        let ripple = vec2f(
            sin((at.y * 0.9 + at.x * 0.31) * fine + t * 9.0) + 0.6 * sin((at.y * 2.3 - at.x * 0.7) * fine + t * 14.0),
            0.5 * cos((at.y * 1.1 - at.x * 0.45) * fine + t * 7.0));
        // (A fifth more than it was first set: the owner's word, for the
        // fire's sake.)
        shift += ripple * (h.w * much * 1.2);
    }
    // Over ground that the sun has made hotter than the air, far off, where
    // one looks along it: the same trembling in a low band at the horizon,
    // and a little below it, where the far ground lies.
    if (n.hot.w > 0.0) {
        let up = (n.hot.y - at.y) / n.hot.z;
        if (up > -1.5 && up < 1.0) {
            let much = select(1.0 - up, 1.0 + up / 1.5, up < 0.0);
            let fine = 30.0 / n.hot.z;
            shift += vec2f(
                sin(at.y * 2.1 * fine + at.x * 0.045 + t * 5.0) + 0.5 * sin(at.y * 4.3 * fine - at.x * 0.09 + t * 8.0),
                0.35 * cos(at.x * 0.06 + t * 4.0)) * (n.hot.w * much);
        }
    }
    return shift;
}

@fragment
fn fs_develop(in: Out) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(picture));
    let taken = clamp(in.clip.xy + trembles(in.clip.xy), vec2f(0.0), size - 1.0);
    var c = sane(textureLoad(picture, vec2i(taken), 0).rgb);
    c += textureSampleLevel(glow, soft, in.uv, 0.0).rgb * n.glare.x;
    let seen = exp(textureLoad(eye, vec2i(0), 0).r);
    // In the dark the eye sees with other cells: hardly any red, more blue,
    // and all of it bluish (the Purkinje shift). What is lit keeps its colour.
    let rods = dot(c, vec3f(0.06, 0.42, 0.62));
    let dim = n.more.z / (1.0 + brightness(c) * 45.0) / (1.0 + seen * 12.0);
    c = mix(c, rods * vec3f(0.66, 0.72, 1.55), dim);
    c *= clamp(pow(0.13 / seen, 0.52 * n.glare.z), 0.60, 2.6);

    // The grade. See look.rs.
    c = fit(max(c, vec3f(0.0)) * n.grade.x);
    let tone = brightness(c);
    c = max(mix(vec3f(tone), c, n.grade.z), vec3f(0.0));
    // Contrast turns about a middle grey; the darkest tones go to black.
    c = max(0.18 * pow(c / 0.18, vec3f(n.grade.y)) - n.more.x, vec3f(0.0));
    // The shade takes one colour and what is lit another. In a look of two
    // inks, those are all the colour there is.
    let lum = brightness(c);
    let lit = smoothstep(n.more.y * 0.5, n.more.y * 0.5 + 0.5, pow(lum, 0.45));
    let tint = mix(n.shade.rgb, n.bright.rgb, lit);
    c = mix(c, vec3f(lum), n.shade.w) * tint;
    // Grain, as of paper or print.
    let speck = fract(sin(dot(floor(in.clip.xy), vec2f(12.9898, 78.233))) * 43758.5453) - 0.5;
    c *= 1.0 + n.bright.w * speck * 2.0;
    // A sky without steps: less than one step of the screen's brightness, strewn.
    c = pow(c + n.shade.rgb * n.grade.w, vec3f(1.0 / 2.2)) + speck / 255.0;
    return vec4f(pow(max(c, vec3f(0.0)), vec3f(2.2)), 1.0);
}
