// The second step of the retro look: the small picture is enlarged with hard
// pixel edges, and its colours are reduced. An ordered pattern decides the
// rounding, so that gradients become dots (ordered dither).

struct Settings {
    size: vec4f,  // width and height of the small picture, steps per colour channel, way of reducing
    ink: vec4f,   // the dark colour of the one-bit way; w: strength of lines
    paper: vec4f, // its light colour; w: brightness that counts as half
    palette: array<vec4f, 16>,
};
@group(0) @binding(0) var<uniform> settings: Settings;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(0) @binding(2) var nearest: sampler;

struct Out {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
};

@vertex
fn vs_retro(@builtin(vertex_index) i: u32) -> Out {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    var out: Out;
    out.clip = vec4f(p * 2.0 - 1.0, 0.0, 1.0);
    out.uv = vec2f(p.x, 1.0 - p.y);
    return out;
}

// The Bayer pattern, four by four: thresholds spread as evenly as possible.
const PATTERN = array<f32, 16>(
    0.0, 8.0, 2.0, 10.0,
    12.0, 4.0, 14.0, 6.0,
    3.0, 11.0, 1.0, 9.0,
    15.0, 7.0, 13.0, 5.0,
);

// A pixel of the small picture, as the eye sees brightness.
fn shown(cell: vec2f) -> vec3f {
    let inside = clamp(cell, vec2f(0.0), settings.size.xy - 1.0);
    let seen = textureSampleLevel(picture, nearest, (inside + 0.5) / settings.size.xy, 0.0).rgb;
    return pow(max(seen, vec3f(0.0)), vec3f(1.0 / 2.2));
}

// The same between pixels: a soft blend of the four nearest.
fn softly(at: vec2f) -> vec3f {
    let corner = floor(at - 0.5);
    let f = at - 0.5 - corner;
    return mix(mix(shown(corner), shown(corner + vec2f(1.0, 0.0)), f.x),
        mix(shown(corner + vec2f(0.0, 1.0)), shown(corner + 1.0), f.x), f.y);
}

fn brightness(c: vec3f) -> f32 {
    return dot(c, vec3f(0.30, 0.59, 0.11));
}

@fragment
fn fs_retro(in: Out) -> @location(0) vec4f {
    let cell = floor(in.uv * settings.size.xy);
    let here = shown(cell);
    let at = u32(cell.x) % 4u + (u32(cell.y) % 4u) * 4u;
    let threshold = (PATTERN[at] + 0.5) / 16.0;
    var out = here;
    let way = u32(settings.size.w);
    if (way == 3u) {
        // The dots of the few colours belong to the small picture too.
        let dots = (threshold - 0.5) / settings.size.z;
        out = softly(in.uv * settings.size.xy) + dots * 0.6;
    } else if (way == 0u) {
        // Few steps per colour channel.
        out = floor(here * settings.size.z + threshold) / settings.size.z;
    } else if (way == 1u) {
        // Two colours. A line wherever the picture changes sharply (Sobel).
        let a = brightness(shown(cell + vec2f(-1.0, -1.0)));
        let b = brightness(shown(cell + vec2f(0.0, -1.0)));
        let c = brightness(shown(cell + vec2f(1.0, -1.0)));
        let d = brightness(shown(cell + vec2f(-1.0, 0.0)));
        let e = brightness(shown(cell + vec2f(1.0, 0.0)));
        let f = brightness(shown(cell + vec2f(-1.0, 1.0)));
        let g = brightness(shown(cell + vec2f(0.0, 1.0)));
        let h = brightness(shown(cell + vec2f(1.0, 1.0)));
        let across = (c + 2.0 * e + h) - (a + 2.0 * d + f);
        let down = (f + 2.0 * g + h) - (a + 2.0 * b + c);
        let edge = length(vec2f(across, down));
        // Mostly plain dark and plain light; dots only where one becomes the
        // other. `paper.w` is the brightness that counts as half.
        let middle = settings.paper.w;
        let tone = smoothstep(middle * 0.45, middle * 1.75, brightness(here));
        var light = step(threshold, tone);
        // Dark lines on light ground.
        if (edge > 0.42 / max(settings.ink.w, 0.01) && tone > 0.3) { light = 0.0; }
        out = mix(settings.ink.rgb, settings.paper.rgb, light);
    } else {
        // Sixteen colours: the pattern pushes each pixel a little lighter or
        // darker, and it takes the nearest colour there is. Between two
        // colours that makes dots of both.
        let pushed = here + (threshold - 0.5) * 0.20;
        var best = 1.0e9;
        for (var i = 0; i < 16; i++) {
            let p = settings.palette[i].rgb;
            let away = pushed - p;
            // Brightness counts for more than hue.
            let d = dot(away, away) + 2.0 * brightness(away) * brightness(away);
            if (d < best) {
                best = d;
                out = p;
            }
        }
    }
    return vec4f(pow(out, vec3f(2.2)), 1.0);
}
