// A planet and its sky. Positions are relative to the camera, in metres.
// Colours are a first sketch; climate decides them from Phase 3.

struct Globals {
    view_proj: mat4x4f,
    cam_x: vec4f,
    cam_y: vec4f,
    cam_z: vec4f,
    sun: vec4f,       // direction; w: angular radius of its disc
    center: vec4f,    // planet centre; w is the radius
    misc: vec4f,      // x: camera height above sea level, y: angle of one pixel, z and w: cosine and sine of the planet's turn
    moon: vec4f,      // direction to the moon's pieces from the camera; w: strength of their light
    moon_at: vec4f,   // the middle of the pieces from the camera; w: radius of the unbroken moon
    pit: vec4f,       // depth and width of the pit, number of pieces, and how much larger than life they are drawn
    ring: vec4f,      // axis of the moon's orbit; w: how far the moon has gone around
    heights: vec4f,   // x: the highest tide possible, y: clock for drifting clouds, z: number of pulls, w: 1 while an eclipse of the sun is possible
    pulls: array<vec4f, 6>, // direction from the planet's centre to each body that raises a tide; w: its height
    sea: vec4f,       // number of waves, wind in m/s, surf and swash phase
    anchor: vec4f,    // camera position on the planet, repeating every 1024 m; w: pixels to one square of the ground's pattern
    ticks: vec4f,     // x: seconds for what moves on water, repeating every 4096; y: metres within which plants stand as objects
    breeze: vec4f,    // the weather's wind along the ground at the camera, in m/s; w: its speed
    look: array<vec4f, 8>, // colour and light of the chosen art direction. See look.rs.
    pieces: array<Piece, 8>,
    waves: array<Wave, 72>,
};

// One piece of the moon. See heavens.rs.
struct Piece {
    ax: vec4f,     // its frame; the three w together: the point it was broken around
    ay: vec4f,
    az: vec4f,
    origin: vec4f, // where the unbroken moon's centre would be, from the camera; w: offset of its fractures
    about: vec4f,  // the middle of what it belongs to, from the camera; w: its sea level, or 0 without air
    body: vec4f,   // its centre of gravity, from the camera; w: radius of a ball of its size
};

// One of the waves that together make the sea, longest first. See waves.rs.
struct Wave {
    k: vec4f,     // direction times 2 pi / length; w: height of its crest here
    phase: vec4f, // x: phase at the camera, y: its share of roughness, z: length, w: 2 pi / length
    along: vec4f, // k along the surface; w: roughness of this and all shorter waves
};
@group(0) @binding(0) var<uniform> g: Globals;
// The weather map: longitude across, latitude down; red is the share of sky
// that cloud covers, green how thick it is. See weather.wgsl.
@group(1) @binding(0) var weather_map: texture_2d<f32>;
@group(1) @binding(1) var weather_look: sampler;

// Clouds fill the air from their base up to this much higher where they
// are thickest. Where they are, and how thick, the weather map says.
// The lowest base, of the thickest cloud.
const CLOUD_BASE = 900.0;
const CLOUD_DEPTH = 9500.0;
// The view is stepped through them so many times.
const CLOUD_STEPS = 32.0;

const MIST_HEIGHT = 900.0;
const AIR_HEIGHT = 42000.0; // thicker than on Earth, so that it can be seen from far away

const WET_SAND = vec3f(0.094, 0.077, 0.052);
const FOAM = vec3f(0.52, 0.55, 0.54);
// Share of the sun that the moon leaves uncovered, at the point being drawn.
var<private> daylight: f32 = 1.0;


// The last step of every pixel: the grade of the chosen look.
fn grade(seen: vec3f, at: vec2f) -> vec3f {
    let look = g.look[5];
    var c = max(seen, vec3f(0.0)) * look.x;
    let tone = dot(c, vec3f(0.2126, 0.7152, 0.0722));
    c = mix(vec3f(tone), c, look.z);
    // Contrast turns about a middle grey; the darkest tones go to black.
    c = max(0.18 * pow(c / 0.18, vec3f(look.y)) - g.look[2].w, vec3f(0.0));
    // The shade takes one colour and what is lit another. In a look of two
    // inks, those are all the colour there is.
    let lum = dot(c, vec3f(0.2126, 0.7152, 0.0722));
    let lit = smoothstep(g.look[3].w * 0.5, g.look[3].w * 0.5 + 0.5, pow(lum, 0.45));
    let tint = mix(g.look[6].rgb, g.look[7].rgb, lit);
    c = mix(c, vec3f(lum), g.look[6].w) * tint;
    // Grain, as of paper or print.
    let speck = fract(sin(dot(floor(at), vec2f(12.9898, 78.233))) * 43758.5453) - 0.5;
    c *= 1.0 + g.look[1].w * speck * 2.0;
    return c + g.look[6].rgb * look.w;
}

struct Ground {
    @builtin(position) clip: vec4f,
    @location(0) rel: vec3f,
    @location(1) normal: vec3f,
    @location(2) height: f32,
    @location(3) still: vec3f, // where the water would be without waves
    @location(4) crest: f32,   // metres that waves lift the water
    @location(5) tide: f32,    // metres that the sea stands above its average
    @location(6) climate: vec4f,       // warmth at sea level (0 to 1 for -30 to 40 degrees), rain, strangeness, crystal
    @location(7) climate_more: vec2f,  // pocket and kind
};

fn unpack_direction(p: vec2f) -> vec3f {
    var n = vec3f(p, 1.0 - abs(p.x) - abs(p.y));
    let t = max(-n.z, 0.0);
    n.x += select(t, -t, n.x >= 0.0);
    n.y += select(t, -t, n.y >= 0.0);
    return normalize(n);
}

fn random3(p: vec3f) -> vec3f {
    var q = fract(p * vec3f(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yxx) * q.zyx);
}

// Soft random blotches, about one unit across, from 0 to 1.
fn blotches(p: vec3f) -> f32 {
    let i = floor(p) + 500.0;
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2f(0.0, 1.0);
    let x00 = mix(random3(i).x, random3(i + e.yxx).x, u.x);
    let x10 = mix(random3(i + e.xyx).x, random3(i + e.yyx).x, u.x);
    let x01 = mix(random3(i + e.xxy).x, random3(i + e.yxy).x, u.x);
    let x11 = mix(random3(i + e.xyy).x, random3(i + e.yyy).x, u.x);
    return mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z);
}

// Blotches fixed to the ground, `per_metre` (a power of two) to the metre.
// They repeat every 1024 m, too far to notice.
fn ground_blotches(rel: vec3f, per_metre: f32) -> f32 {
    let p = (g.anchor.xyz + rel) * per_metre;
    let period = 1024.0 * per_metre;
    let q = p - floor(p / period) * period;
    let i = floor(q);
    let f = q - i;
    let u = f * f * (3.0 - 2.0 * f);
    var sum = 0.0;
    for (var c = 0u; c < 8u; c++) {
        let o = vec3f(f32(c & 1u), f32((c >> 1u) & 1u), f32(c >> 2u));
        var cell = i + o;
        cell -= floor(cell / period) * period;
        let w = mix(1.0 - u, u, o);
        sum += random3(cell + 0.5).x * w.x * w.y * w.z;
    }
    return sum;
}

// The lacework of foam on water, from 0 to 1.
fn lace(rel: vec3f, pixel: f32) -> f32 {
    let bend = vec3f(ground_blotches(rel, 0.5), ground_blotches(rel + 31.0, 0.5), 0.0) * 1.6;
    let a = 1.0 - abs(2.0 * ground_blotches(rel + bend, 1.0) - 1.0);
    let b = 1.0 - abs(2.0 * ground_blotches(rel - bend.yxz, 4.0) - 1.0);
    let web = a * a * 0.65 + b * b * 0.35;
    // Average it out where it gets too fine to see.
    return mix(smoothstep(0.30, 0.75, web), 0.45, smoothstep(0.15, 0.8, pixel));
}

// Sea ice from 0 to 1. It reaches further where the water is shallow.
// A stand-in until there is a climate.
fn sea_ice(up: vec3f, height: f32) -> f32 {
    let pole = abs(up.y);
    if (pole < 0.84) { return 0.0; }
    var rough = 0.0;
    var size = 7.0;
    var strength = 0.5;
    for (var i = 0; i < 6; i++) {
        rough += (blotches(up * size) - 0.5) * strength;
        size *= 2.7;
        strength *= 0.62;
    }
    let edge = 0.968 - 0.055 * exp(height / 350.0) + rough * 0.16;
    return smoothstep(edge, edge + 0.004, pole);
}

// Height of the tide: every body pulls two bulges, towards it and away from it.
fn tide(up: vec3f) -> f32 {
    var h = 0.0;
    for (var i = 0u; i < u32(g.heights.z); i++) {
        let c = dot(up, g.pulls[i].xyz);
        h += g.pulls[i].w * (1.5 * c * c - 0.5);
    }
    return h;
}

// Share of the sun's disc that the moon's pieces leave uncovered, seen from a point.
fn sun_share(p: vec3f) -> f32 {
    if (g.heights.w < 0.5) { return 1.0; }
    var share = 1.0;
    let sun = g.sun.w;
    for (var i = 0u; i < u32(g.pit.z); i++) {
        let piece = g.pieces[i];
        let middle = normalize(piece.about.xyz - p);
        let to = piece.body.xyz - p;
        let far = length(to);
        let along = dot(to, middle) / far;
        let seen = normalize(middle * along + (to / far - middle * along) * g.pit.w);
        let apart = length(seen - g.sun.xyz);
        let disc = piece.body.w / far * g.pit.w;
        let hidden = clamp((disc + sun - apart) / (2.0 * min(disc, sun)), 0.0, 1.0);
        share *= 1.0 - min(1.0, disc * disc / (sun * sun)) * hidden * hidden * (3.0 - 2.0 * hidden);
    }
    return share;
}

// Moves a point of the sea with the waves. xyz: movement, w: its upward part.
fn wave_shift(rel: vec3f, up: vec3f, depth: f32) -> vec4f {
    var shift = vec3f(0.0);
    var lift = 0.0;
    // Points of ground get further apart with distance; waves that they cannot
    // show are left to the shading.
    let points = max(length(rel) * 0.010, 0.6);
    for (var i = 0u; i < u32(g.sea.x); i++) {
        let w = g.waves[i];
        let keep = smoothstep(4.0, 9.0, w.phase.z / points);
        if (keep <= 0.0) { break; }
        let a = w.k.w * clamp(depth * w.phase.w * 0.8, 0.0, 1.0) * keep;
        let phase = dot(w.k.xyz, rel) + w.phase.x;
        lift += a * sin(phase);
        // Water also swings back and forth, which sharpens the crests.
        shift += w.along.xyz * (a * cos(phase) / w.phase.w);
    }
    return vec4f(shift + up * lift, lift);
}

@vertex
fn vs_ground(
    @location(0) offset: vec3f,
    @location(1) height: f32,
    @location(2) normal: vec2f,
    @location(3) parent_normal: vec2f,
    @location(4) parent: vec4f,
    @location(5) patch_center: vec3f,
    @location(6) morph: vec2f,
    @location(7) fade: f32,
    @location(8) climate: vec4f,
    @location(9) climate_more: vec4f,
) -> Ground {
    var out: Ground;
    let own = patch_center + offset;
    // Slide into the coarser shape with distance, so that detail never pops.
    let far = clamp((length(own) - morph.x) / (morph.y - morph.x), 0.0, 1.0);
    let share = max(far, fade);
    out.rel = own + parent.xyz * share;
    out.normal = mix(unpack_direction(normal), unpack_direction(parent_normal), share);
    let above = height + parent.w * share;
    // The mesh holds the sea at its average level. Move it with the tide, and
    // bare or flood the shore. From here on, heights count from the water.
    let up = normalize(out.rel - g.center.xyz);
    out.tide = tide(up);
    out.climate = climate;
    out.climate_more = climate_more.xy;
    out.rel += up * (max(above, out.tide) - max(above, 0.0));
    out.height = above - out.tide;
    out.still = out.rel;
    out.crest = 0.0;
    if (out.height < 0.0 && length(out.rel) < 30000.0) {
        let moved = wave_shift(out.rel, up, -out.height) * (1.0 - sea_ice(up, out.height));
        out.rel += moved.xyz;
        out.crest = moved.w;
    }
    out.clip = g.view_proj * vec4f(out.rel, 1.0);
    return out;
}

// Light through the air: pale teal by day, embers at the edge of night.
fn air_color(up: vec3f) -> vec3f {
    let s = dot(up, g.sun.xyz);
    let day = smoothstep(-0.05, 0.45, s);
    let dusk = smoothstep(-0.28, -0.02, s) * (1.0 - smoothstep(0.02, 0.38, s));
    return (g.look[2].rgb * day + g.look[3].rgb * dusk) * daylight + g.look[4].rgb;
}

// The weather over a place, given as a direction from the planet's centre.
fn weather_at(dir: vec3f) -> vec2f {
    let across = atan2(-dir.z, dir.x) / 6.2831853;
    let down = 0.5 - asin(clamp(dir.y, -1.0, 1.0)) / 3.1415927;
    return textureSampleLevel(weather_map, weather_look, vec2f(across, down), 0.0).xy;
}

// The wind of the weather over a place, in m/s.
fn weather_wind(dir: vec3f) -> f32 {
    let across = atan2(-dir.z, dir.x) / 6.2831853;
    let down = 0.5 - asin(clamp(dir.y, -1.0, 1.0)) / 3.1415927;
    return textureSampleLevel(weather_map, weather_look, vec2f(across, down), 0.0).z * 40.0;
}

// How much of the sun's light the clouds above a place let through.
fn cloud_light(place: vec3f, up: vec3f, height: f32) -> f32 {
    // Follow the light back up into the clouds.
    let climb = (CLOUD_BASE + 2500.0 - height) / max(dot(up, g.sun.xyz), 0.08);
    if (climb <= 0.0) {
        return 1.0;
    }
    let w = weather_at(normalize(place + g.sun.xyz * climb));
    return 1.0 - w.x * mix(0.45, 0.80, w.y);
}

// Where a line from `origin` (from the planet's centre) along `dir` enters
// and leaves a ball of radius `r` around the centre; x is greater than y if
// it misses.
fn ball_span(origin: vec3f, dir: vec3f, r: f32) -> vec2f {
    let high = length(origin);
    let along = dot(origin, dir);
    let root = along * along - (high - r) * (high + r);
    if (root < 0.0) {
        return vec2f(1.0, -1.0);
    }
    return vec2f(-along - sqrt(root), -along + sqrt(root));
}

// The cloud at a point (from the planet's centre). x: how dense, from 0 to
// 1; y: how high within the cloud, from 0 at its base to 1 at its top.
// `stride` is the length of the steps the view is taking here: it decides
// which shapes can be shown.
fn cloud_at(p: vec3f, stride: f32) -> vec2f {
    let far = length(p);
    let h = far - g.center.w - CLOUD_BASE;
    if (h < 0.0 || h > CLOUD_DEPTH) {
        return vec2f(0.0);
    }
    let w = weather_at(p / far);
    if (w.x < 0.02) {
        return vec2f(0.0);
    }
    // Height by kind. Thin cover floats high, as a thin sheet. Thick cloud
    // has a low base and towers.
    let own = h - mix(3200.0, 0.0, smoothstep(0.0, 0.5, w.y));
    if (own < 0.0) {
        return vec2f(0.0);
    }
    let hn = own / mix(600.0, CLOUD_DEPTH, w.y * w.y);
    if (hn > 1.0) {
        return vec2f(0.0);
    }
    // A flat base and a rounded top.
    let shape = smoothstep(0.0, 0.06, hn) * (1.0 - smoothstep(0.40, 1.0, hn));
    // Where shapes cannot be shown, their average: little under partial
    // cover, which is mostly gaps between puffs, and much under full cover.
    var d = w.x * w.x * 0.6;
    // A shape shows only while the steps are short enough to find it. One
    // that the steps would hit by chance is left out and its average taken:
    // otherwise far cloud breaks into dots.
    let k3 = 1.0 - smoothstep(0.35, 1.0, stride / 3000.0);
    if (k3 > 0.0) {
        let k1 = 1.0 - smoothstep(0.35, 1.0, stride / 1100.0);
        let k4 = 1.0 - smoothstep(0.35, 1.0, stride / 400.0);
        // Lumps drift slowly with the air.
        let drift = p + vec3f(g.ticks.x * 4.0, 0.0, g.ticks.x * 2.0);
        // Many small clouds, not one mass: shapes of three, one and
        // less than half a kilometre.
        var sum = mix(0.5, blotches(drift / 3000.0), k3) * 0.5;
        var small = 0.5;
        if (k1 > 0.0) {
            sum += mix(0.5, blotches(drift / 1100.0), k1) * 0.32;
        } else {
            sum += 0.16;
        }
        if (k4 > 0.0) {
            small = blotches(drift / 400.0);
            sum += mix(0.5, small, k4) * 0.18;
        } else {
            sum += 0.09;
        }
        let lumps = smoothstep(0.28, 0.72, sum);
        // Under partial cover only the tops of the lumps are cloud: puffs.
        // Under full cover all of it is: a deck, denser here than there.
        let puffs = clamp((lumps - (1.0 - w.x)) / max(w.x, 0.05), 0.0, 1.0);
        // Crumbs eat the edges, more so towards the top. Close by they are
        // small enough to give a cloud its size.
        let k150 = 1.0 - smoothstep(0.35, 1.0, stride / 150.0);
        var crumbs = mix(0.5, small, k4);
        if (k150 > 0.0) {
            crumbs = mix(crumbs, blotches(drift / 150.0), k150);
        }
        let eaten = clamp((puffs * 1.5 - (1.0 - crumbs) * mix(0.25, 0.55, hn)) * 1.8, 0.0, 1.0);
        d = mix(d, eaten, k3);
    }
    return vec2f(d * shape, hn);
}

// Clouds along a line of sight that starts at `origin` (from the planet's
// centre) and ends after `reach`. `at_pixel` is the pixel being drawn. The
// result is laid over what lies behind: rgb is the clouds' light, already
// weighed by how much they hide, and a is how much they hide.
fn clouds(origin: vec3f, dir: vec3f, reach: f32, at_pixel: vec2f) -> vec4f {
    let outer = ball_span(origin, dir, g.center.w + CLOUD_BASE + CLOUD_DEPTH);
    if (outer.x > outer.y || outer.y <= 0.0) {
        return vec4f(0.0);
    }
    var t0 = max(outer.x, 0.0);
    var t1 = min(outer.y, reach);
    let inner = ball_span(origin, dir, g.center.w + CLOUD_BASE);
    if (inner.x <= inner.y) {
        if (inner.x > 0.0) {
            // Looking down at the clouds' base: stop there.
            t1 = min(t1, inner.x);
        } else if (inner.y > 0.0) {
            // Below the base: start where the view rises through it.
            t0 = max(t0, inner.y);
        }
    }
    // Along the horizon the way through is very long; only its near part counts.
    t1 = min(t1, t0 + 5.0e5);
    if (t1 <= t0) {
        return vec4f(0.0);
    }
    // Each pixel starts a little differently, so that the steps show as a
    // fine grain and not as bands. The pattern has no rows or lines in it,
    // and shifts with every frame so that the eye averages it away.
    let shifted = floor(at_pixel) + 5.588238 * floor(g.ticks.x * 60.0 % 64.0);
    let grain = fract(52.9829189 * fract(dot(shifted, vec2f(0.06711056, 0.00583715))));
    let sun = g.sun.xyz;
    // Looking towards the sun, thin cloud lights up: the silver lining.
    let lining = 1.0 + 1.6 * pow(max(dot(dir, sun), 0.0), 8.0);
    var through = 1.0;
    var light = vec3f(0.0);
    // Empty air is crossed in long strides. Where the weather map says there
    // may be cloud, the view goes back half a stride and continues in short
    // ones, which can find its shapes. The last few steps take whatever is
    // left of the way in long strides again, so that far cloud is not cut off.
    var t = t0;
    let longest = (t1 - t0) / 8.0;
    var within = 0.0; // short steps still to take before striding out again
    for (var i = 0.0; i < CLOUD_STEPS; i += 1.0) {
        let last = i >= CLOUD_STEPS - 6.0;
        var stride = min(max(300.0, 0.07 * t), longest);
        if (last) {
            stride = max(stride, (t1 - t) / (CLOUD_STEPS - i));
        } else if (within > 0.0) {
            stride = clamp(stride * 0.25, 110.0, 450.0);
        }
        let here = t + grain * stride;
        if (here >= t1) {
            break;
        }
        let p = origin + dir * here;
        if (within <= 0.0 && !last) {
            // Only a look at the map: is there anything here at all?
            if (cloud_at(p, 1.0e6).x > 0.0) {
                within = 3.0;
                t = max(t - 0.5 * stride, t0);
            } else {
                t += stride;
            }
            continue;
        }
        t += stride;
        // Nor can a shape be shown that is smaller than the pixel.
        let c = cloud_at(p, max(stride, here * g.misc.y * 2.0));
        if (c.x <= 0.002) {
            within -= 1.0;
            continue;
        }
        within = 3.0;
        // How much cloud lies between here and the sun decides how bright it is.
        let before = 2.0 * cloud_at(p + sun * 700.0, 1.0e6).x + 5.0 * cloud_at(p + sun * 3500.0, 1.0e6).x;
        // Deep inside, light that has bounced about fills in; at thin edges
        // facing the sun there is less of it than one would think. Low in
        // the cloud less light arrives from the sky around.
        let lit = exp(-before * 0.9) * mix(0.55, 1.0, 1.0 - exp(-c.x * 5.0)) * mix(0.30, 1.0, smoothstep(0.0, 0.55, c.y));
        let up = p / length(p);
        let day = smoothstep(-0.12, 0.25, dot(up, sun)) * daylight;
        let shade = min(lit * lining, 1.6);
        let color = g.look[0].rgb * day * (0.04 + 0.30 * shade)
            + g.look[1].rgb * (1.0 - day) * g.moon.w * 0.4
            + mix(vec3f(0.006, 0.010, 0.017), vec3f(0.035, 0.055, 0.085), day) * (1.2 + 2.0 * c.y);
        // Small clouds are dense: a few hundred metres of one hide what is behind.
        let hides = 1.0 - exp(-c.x * stride * 0.0040);
        light += through * hides * color;
        through *= 1.0 - hides;
        if (through < 0.03) {
            through = 0.0;
            break;
        }
    }
    // Seen from within the air, far clouds sink into the haze.
    if (length(origin) < g.center.w + 2.0e4) {
        let haze = 1.0 - exp(-t0 / 1.4e5);
        light = mix(light, air_color(normalize(origin + dir * t0)) * (1.0 - through), haze * 0.9);
    }
    return vec4f(light, 1.0 - through);
}

// Soft clouds of noise, from 0 to 1.
fn billows(p: vec3f) -> f32 {
    return blotches(p) * 0.5 + blotches(p * 2.03 + 7.1) * 0.3 + blotches(p * 4.1 + 3.3) * 0.2;
}

// Warmth in degrees and rain from 0 to 1. The same as in biome.rs; change both together.
struct Climate {
    warmth: f32,
    rain: f32,
    pocket: f32,
    strange: f32,
    kind: f32,
    crystal: f32,
};

// Light that the ground gives off by itself, for the pixel being drawn.
var<private> ground_glow: vec3f = vec3f(0.0);
// The share of the pixel being drawn that is a pool, and of which liquid.
var<private> pool: f32 = 0.0;
var<private> pool_liquid: u32 = 0u;

// One colour per zone, from arctic to equatorial.
fn by_zone(warmth: f32, arctic: vec3f, boreal: vec3f, temperate: vec3f, subtropical: vec3f, equatorial: vec3f) -> vec3f {
    var c = mix(arctic, boreal, smoothstep(-11.0, -3.0, warmth));
    c = mix(c, temperate, smoothstep(0.0, 8.0, warmth));
    c = mix(c, subtropical, smoothstep(11.0, 19.0, warmth));
    return mix(c, equatorial, smoothstep(19.0, 27.0, warmth));
}

// One row of the table of ground covers, and one of its ranges. The table
// itself (RANGES, LAYERS, ZONED) is written by ground.rs and put in front of
// this file; what the numbers mean is explained there.
struct Range {
    axis: u32,
    at: vec4f, // rises from x to y, falls from z to w
};

// One row of the table of liquids, written by liquid.rs.
struct Liquid {
    body: vec4f, // its own colour; w: how well it mirrors the sky
    how: vec4f,  // x: how lively, from water's 1 towards 0; y: share of its surface that bubbles
    glow: vec4f, // light that its bubbles give off at night
};

struct Layer {
    first: u32,   // its ranges
    count: u32,
    most: f32,
    seat: f32,    // where on the lie of the land it lies, from low to high
    edge: f32,    // its rim: 0 crisp, 1 feathered
    kin: f32,     // how far its colours lean to the ground it lies on
    single: u32,  // if 1, it spreads as single figures of its pattern
    stands: u32,  // 0: nothing stands on it. 1: its figures stand as plants near the camera. 2: as trees, which shade the ground
    pattern: u32,
    size: f32,    // of a figure, in metres
    fill: f32,    // share of a patch that the figures take
    ground: vec4f,
    figure: vec4f,
    accent: vec4f, // colour and share of single squares
    glow: vec4f,   // the same for squares that shine at night
    liquid: u32,   // if its figures are pools: which liquid; 99 if none
};

// A colour from the table: fixed, or one that changes with warmth.
fn ink(i: vec4f, warmth: f32) -> vec3f {
    if (i.w < 0.0) {
        return i.rgb;
    }
    var zoned = ZONED;
    let z = zoned[u32(i.w)];
    return by_zone(warmth, z[0], z[1], z[2], z[3], z[4]) * i.x;
}

// The brightness the eye gives a colour.
fn weight(c: vec3f) -> f32 {
    return max(dot(c, vec3f(0.30, 0.55, 0.15)), 1.0e-4);
}

// A cover's colour as it looks on a given ground: dust and light are shared
// by all that lies together, so its hue leans to the ground's and its
// brightness comes some way towards it.
fn akin(c: vec3f, ground: vec3f, kin: f32) -> vec3f {
    let ratio = weight(c) / weight(ground);
    return mix(c, ground * ratio, kin) * mix(1.0, pow(ratio, -0.55), kin);
}

// How wide the largest shapes of the lie of the land are, in metres.
const LIE = 128.0;

// The lie of the land at a place, from 0 (low, sheltered, damp) to 1 (high,
// exposed, dry): one field for everything that lies on the ground, so that
// covers nest around its hollows and rises and never cut across each other.
// Large shapes with smaller lobes inside, and every value about equally
// common. y is a finer waviness, from -0.5 to 0.5, for rims that feather.
fn lie_of_the_land(still: vec3f) -> vec2f {
    let lobes = vec3f(ground_blotches(still + 91.0, 0.03125), 0.0, ground_blotches(still - 57.0, 0.03125)) - 0.5;
    let crumbs = vec3f(ground_blotches(still + 23.0, 0.125), 0.0, ground_blotches(still - 141.0, 0.125)) - 0.5;
    let bent = still + lobes * 56.0 + crumbs * 10.0;
    return vec2f(even_blotches(bent, 1.0 / LIE), ground_blotches(still + 300.0, 0.0625) - 0.5);
}

// Noise from 0 to 1 in which every value is about equally common, so that
// "below 0.3" really is about three tenths of the ground.
fn even_blotches(rel: vec3f, per_metre: f32) -> f32 {
    return smoothstep(0.15, 0.85, ground_blotches(rel, per_metre));
}

// Round figures on plots `size` wide, on `density` of the plots: x is 1 on a
// figure, y is 1 in its shadow, z says how far towards the sun a point of it lies.
fn crowns(flat: vec2f, size: f32, density: f32, sunward: vec2f, salt: f32) -> vec3f {
    var seen = vec3f(0.0, 0.0, 0.5);
    // Figures do not stand in rows: a second, wider grid of plots, shifted
    // against the first, hides the pattern of either.
    for (var grid = 0u; grid < 2u; grid++) {
        let second = f32(grid);
        let plot = (flat + 37.0 * second) / (size * (1.0 + 0.375 * second)) + salt;
        let lot = random3(vec3f(floor(plot), 7.0 + 4.0 * second));
        let from_mid = fract(plot) - 0.5 - (lot.xz - 0.5) * 0.42;
        let reach = 0.25 + 0.23 * lot.z;
        let stands = step(lot.y + 0.0001, density * (1.0 - 0.2 * second));
        if (stands * step(length(from_mid), reach) > 0.0) {
            seen.x = 1.0;
            seen.z = clamp(0.5 + 1.6 * dot(from_mid, sunward), 0.0, 1.0);
        }
        seen.y = max(seen.y, stands * step(length(from_mid + sunward * 0.22), reach));
    }
    seen.y *= 1.0 - seen.x;
    return seen;
}

// The cover of plants that lies over the earth: from straw to green by
// rain, tinted by warmth. Plants lean to this colour.
fn sward(warmth: f32, rain: f32) -> vec3f {
    let green = smoothstep(0.24, 0.52, rain);
    return mix(ink(vec4f(1.0, 0.0, 0.0, 5.0), warmth), ink(vec4f(1.0, 0.0, 0.0, 3.0), warmth), green);
}

// The earth itself, which lies under everything that grows: darker the
// wetter, darkest under temperate grassland, and paling to sand where it
// is dry. Until geology gives the rock it weathered from and how deep it
// lies, climate alone decides it; this is the one place to change then.
fn earth(warmth: f32, rain: f32) -> vec3f {
    var soil = ink(vec4f(1.0, 0.0, 0.0, 6.0), warmth) * mix(1.25, 0.8, smoothstep(0.2, 0.75, rain));
    let steppe = smoothstep(0.24, 0.32, rain) * (1.0 - smoothstep(0.42, 0.50, rain))
        * smoothstep(0.0, 8.0, warmth) * (1.0 - smoothstep(16.0, 24.0, warmth));
    soil *= mix(1.0, 0.6, steppe);
    return mix(ink(vec4f(1.0, 0.0, 0.0, 4.0), warmth), soil, smoothstep(0.07, 0.30, rain));
}

// How closed the cover of plants over the earth is: more with rain, less
// under trees and on slopes. ground.rs has the same rule.
fn closed_cover(rain: f32, shade: f32, steep: f32) -> f32 {
    return smoothstep(0.10, 0.42, rain) * (1.0 - 0.8 * shade) * (1.0 - smoothstep(0.3, 0.9, steep));
}

// The pattern by which a cover that is not closed breaks up. ground.rs has the same.
fn thatch(rel: vec3f) -> f32 {
    return smoothstep(0.3, 0.7, 0.6 * ground_blotches(rel, 0.125) + 0.4 * ground_blotches(rel + 47.0, 0.5));
}

// The ground's colour. There are no biomes here, no borders, and no rule
// about any single kind of ground. The floor is earth with a thin cover
// of plants over it, which is closed or broken by rain, shade and slope. Over it, every row of the
// table is painted the same way:
//   1. its amount, from its ranges: always smooth;
//   2. how it takes ground: in patches from near, as a share from far;
//   3. its pattern, of a true size in metres, which melts into its average
//      colour before its figures become smaller than the squares.
// `up` points away from the planet, `facing` is the ground's own normal, `still` the place from the camera,
// `footprint` the size of a pixel on the ground, `baked` what was worked out
// once per ground point when the patch was made.
fn land_color(height: f32, up: vec3f, facing: vec3f, steep: f32, still: vec3f, footprint: f32, baked: vec4f, baked_more: vec2f) -> vec3f {
    var at: array<f32, 8>;
    at[0] = baked.x * 70.0 - 30.0 - max(height, 0.0) * 0.0065;
    at[1] = baked.y;
    at[2] = baked.z;
    at[3] = baked.w;
    at[4] = baked_more.x;
    at[5] = baked_more.y;
    at[6] = height;
    at[7] = steep;
    let warmth = at[0];
    let rain = at[1];

    // Squares fixed to the world. So many fit into the height of the picture,
    // whatever its size; they double with distance.
    let square = footprint * g.anchor.w;
    let level = log2(max(square, 0.125));
    let fine = exp2(floor(level));
    let place = g.anchor.xyz + still;
    // They lie on the ground: on the two directions that run most along it.
    // On steep ground that is the slope's own facing, so that they do not
    // stretch into streaks there.
    let lie = abs(mix(up, facing, step(0.8, steep)));
    var flat = place.xz;
    var sunward = g.sun.xz;
    if (lie.x > lie.y && lie.x > lie.z) {
        flat = place.zy;
        sunward = g.sun.zy;
    } else if (lie.z > lie.y) {
        flat = place.xy;
        sunward = g.sun.xy;
    }
    sunward = sunward / max(length(sunward), 0.001);
    let cell = floor(flat / fine);
    let near = random3(vec3f(cell, 1.0));
    let far = random3(vec3f(floor(flat / (2.0 * fine)), 1.0));
    let speck = mix(near.x, far.x, fract(level));
    // Lumps a few squares wide. The noise holds no lumps wider than 256 m.
    let clump = ground_blotches(still, 1.0 / clamp(fine * 4.0, 1.0, 256.0));
    // Single squares are told apart up to this distance.
    let detail = 1.0 - smoothstep(24.0, 96.0, square);

    var layers = LAYERS;
    var ranges = RANGES;
    // 1. The amount of every cover.
    var amounts: array<f32, LAYER_COUNT>;
    var total = 0.0;
    for (var i = 0u; i < LAYER_COUNT; i++) {
        let l = layers[i];
        var amount = l.most;
        for (var k = l.first; k < l.first + l.count; k++) {
            let x = at[ranges[k].axis];
            let r = ranges[k].at;
            amount *= smoothstep(r.x, r.y, x) * (1.0 - smoothstep(r.z, r.w, x));
        }
        amounts[i] = amount;
        if (l.single == 0u) {
            total += amount;
        }
    }
    // The floor: earth, and over it a thin cover of plants. Where the
    // cover is not closed it breaks into patches and the earth shows; far
    // away the two melt into their average.
    var wooded = 0.0;
    for (var i = 0u; i < LAYER_COUNT; i++) {
        if (layers[i].stands == 2u) {
            wooded += amounts[i];
        }
    }
    let dry = 1.0 - smoothstep(0.07, 0.25, rain);
    let soil = earth(warmth, rain);
    let turf = sward(warmth, rain);
    let closed = closed_cover(rain, min(wooded, 1.0), steep);
    let covered = mix(step(thatch(still), closed), closed, smoothstep(1.0, 5.0, footprint));
    var c = mix(soil, turf, covered);
    // The ground that everything here lies on: all colours lean to it.
    let floor_tone = mix(soil, turf, closed);
    var v = speck * 0.65 + clump * 0.35;
    // The drier, the more the wind shapes it: ripples, long dunes, and pebbles.
    let ripples = sin((place.x + place.z) * 0.3927 + clump * 5.0) * (1.0 - smoothstep(4.0, 12.0, square));
    let dunes = sin((place.x - place.z) * 0.0491 + ground_blotches(still, 0.015625) * 6.0);
    v += dry * (0.20 * ripples + 0.22 * dunes - 0.10);
    c = mix(c, c * 0.45, dry * step(0.94, speck) * detail);

    var glow = vec3f(0.0);
    pool = 0.0;

    // 2. They share out the lie of the land in bands, in the order of their
    // seats: those seated low from the low end up, those seated high from the
    // high end down, each as wide as its amount. Open ground keeps the middle.
    let fit = 1.0 / max(total, 1.0);
    var starts: array<f32, LAYER_COUNT>;
    // How feathered each band's two rims are. Two bands that touch share one
    // rim, as feathered as the softer of the two: no gap and no overlap.
    var rims: array<vec2f, LAYER_COUNT>;
    var low_rows = LOW;
    var high_rows = HIGH;
    var edge_low = 0.0;
    var last = 99u;
    for (var k = 0u; k < LOW_COUNT; k++) {
        let i = low_rows[k];
        starts[i] = edge_low;
        if (amounts[i] < 0.002) {
            continue;
        }
        edge_low += amounts[i] * fit;
        rims[i] = vec2f(0.0, layers[i].edge);
        if (last < 99u) {
            let softer = max(layers[i].edge, layers[last].edge);
            rims[last].y = softer;
            rims[i].x = softer;
        }
        last = i;
    }
    var edge_high = 1.0;
    last = 99u;
    for (var k = 0u; k < HIGH_COUNT; k++) {
        let i = high_rows[k];
        if (amounts[i] < 0.002) {
            starts[i] = edge_high;
            continue;
        }
        edge_high -= amounts[i] * fit;
        starts[i] = edge_high;
        rims[i] = vec2f(layers[i].edge, 0.0);
        if (last < 99u) {
            let softer = max(layers[i].edge, layers[last].edge);
            rims[last].x = softer;
            rims[i].y = softer;
        }
        last = i;
    }
    let lay = lie_of_the_land(still);
    // From far, bands melt into their shares.
    let melted = smoothstep(0.5, 2.0, square / (LIE * 0.25));
    var rest = 1.0;

    for (var i = 0u; i < LAYER_COUNT; i++) {
        let l = layers[i];
        let amount = amounts[i];
        if (amount < 0.002) {
            continue;
        }
        // Noise of its own only for the figures inside its ground, never for
        // where it lies.
        let apart = vec3f(f32(i) * 37.0, f32(i) * 11.0, f32(i) * 53.0);
        // 3. The share of this spot that is its own.
        var own = 1.0;
        var density = l.fill;
        // How far across its band this spot lies, from its low rim to its high one.
        let across = (lay.x - starts[i]) / max(amount * fit, 0.001);
        if (l.single == 1u) {
            density = amount;
        } else {
            let width = amount * fit;
            let share = clamp(width / max(rest, 0.001), 0.0, 1.0);
            rest -= width;
            own = share;
            if (melted < 1.0) {
                // A feathered rim wanders; a crisp one keeps to the lie of the land.
                let x = clamp(vec2f(lay.x) + lay.y * rims[i] * 0.22, vec2f(0.0), vec2f(0.9999));
                let inside = step(starts[i], x.x) * step(x.y, starts[i] + width);
                own = mix(inside, share, melted);
            }
            if (own <= 0.0) {
                continue;
            }
        }
        // 3. Its pattern.
        let shows = 1.0 - smoothstep(0.7, 3.0, square / l.size);
        let size = max(l.size, fine);
        var figure = 0.0;
        var average = l.fill;
        var lit = 1.0;
        var shadow = 0.0;
        if (l.pattern == 2u) {
            average = 0.65 * density;
        } else if (l.pattern == 3u) {
            average = 0.28;
        } else if (l.pattern == 4u) {
            average = 0.30;
        } else if (l.pattern == 5u) {
            average = 0.09;
        }
        if (shows > 0.0) {
            if (l.pattern <= 1u) {
                figure = step(even_blotches(still - apart, 1.0 / size) + (speck - 0.5) * 0.10, l.fill);
            } else if (l.pattern == 2u) {
                let seen = crowns(flat, size, density, sunward, f32(i));
                figure = seen.x;
                shadow = seen.y;
                lit = mix(0.62, 1.30, seen.z);
                if (l.stands >= 1u) {
                    // Near the camera these stand as plants; the painted
                    // ones are the same plants seen from far.
                    let painted = smoothstep(0.8 * g.ticks.y, g.ticks.y, length(still));
                    figure *= painted;
                    shadow *= painted;
                }
            } else if (l.pattern == 3u) {
                // Strokes made of squares, all leaning one way.
                figure = step(0.72, fract((cell.x + cell.y * 3.0) * fine / (size * 4.0) + near.x * 0.4));
            } else if (l.pattern == 4u) {
                let plate = abs(fract(cell * fine / (size * 2.0) + (clump - 0.5) * 0.3) - 0.5);
                figure = step(0.42, max(plate.x, plate.y));
            } else {
                // Lines that run with the rim of its own ground, as the
                // shores of a pan that dried in stages: they follow the lie
                // of the land, like everything else here.
                let rings = max(1.0, floor(amount * fit * 9.0));
                figure = step(abs(fract(across * rings + 0.5) - 0.5), 0.045) * step(0.02, across) * step(across, 0.98);
            }
        }
        figure = mix(average, figure, shows);
        if (l.pattern == 1u && l.single == 0u) {
            // A liquid gathers in the low part of its ground, with the rest
            // as its shore: one body, not a scatter of puddles.
            figure = mix(l.fill, step(across, l.fill), 1.0 - melted);
        }
        var under = own;
        if (l.single == 1u) {
            // Under many figures, the ground lies in their shade.
            under = amount * amount * 0.85;
        }
        c = mix(c, akin(ink(l.ground, warmth), floor_tone, l.kin), under);
        c = mix(c, c * 0.45, shadow * shows * own);
        var figure_ink = ink(l.figure, warmth);
        if (l.liquid >= 99u) {
            figure_ink = akin(figure_ink, floor_tone, l.kin);
        }
        c = mix(c, figure_ink * mix(1.0, lit, shows), figure * own);
        // Single squares of another colour: stones, seed heads, crystals.
        // Not on what lies flat and smooth.
        var free = own;
        // What is painted here covers any pool below it.
        pool *= 1.0 - own;
        if (l.pattern == 1u) {
            free *= 1.0 - figure;
            v = mix(v, 0.6, figure * own);
            if (l.liquid < 99u && figure * own > pool) {
                pool = figure * own;
                pool_liquid = l.liquid;
            }
        }
        // They keep together: a few to a lump, none between the lumps.
        c = mix(c, akin(l.accent.rgb, floor_tone, l.kin), mix(l.accent.w, step(1.0 - 2.5 * l.accent.w, near.z) * step(0.6, clump), detail) * free);
        glow = glow * (1.0 - own) + l.glow.rgb * step(1.0 - l.glow.w, near.y) * detail * own;
    }
    ground_glow = glow;
    // The ground's tone drifts with the lie of the land, over tens of kilometres.
    c *= 0.88 + 0.24 * at[4];

    // Four shades, chosen square by square.
    let shade = 0.70 + 0.155 * floor(clamp(v, 0.0, 0.999) * 4.0);
    return c * mix(1.0, shade, detail);
}

// How strongly a wavy surface mirrors a lamp towards the eye.
// `rough` is the average square of the slopes that are too small to see.
fn glitter(n: vec3f, to_eye: vec3f, lamp: vec3f, rough: f32) -> f32 {
    let half_way = normalize(lamp + to_eye);
    let c = max(dot(n, half_way), 1.0e-3);
    let c2 = c * c;
    let spread = exp((c2 - 1.0) / (c2 * rough)) / (3.1416 * rough * c2 * c2);
    let mirror = 0.02 + 0.98 * pow(1.0 - max(dot(lamp, half_way), 0.0), 5.0);
    let grazing = max(max(dot(n, to_eye), dot(n, lamp)), 0.15);
    return min(spread * mirror / (4.0 * grazing), 1.6) * smoothstep(-0.02, 0.08, dot(lamp, n));
}

// The slopes of small ripples, as a vector along the surface: two layers of
// noise that slide across each other, so that no pattern can form. They show
// only near the eye. `lively` is 1 for water and less for thicker liquids,
// which ripple less and more slowly.
fn ripples(still: vec3f, up: vec3f, pixel: f32, lively: f32) -> vec3f {
    let shows = (1.0 - smoothstep(0.05, 0.25, pixel)) * lively;
    if (shows <= 0.0) {
        return vec3f(0.0);
    }
    let east = normalize(cross(vec3f(0.0, 1.0, 0.0), up) + vec3f(1.0e-4, 0.0, 0.0));
    let north = cross(up, east);
    let pace = g.ticks.x * lively;
    let one = still + east * (pace * 0.35) + north * (pace * 0.12);
    let two = still - east * (pace * 0.17) + north * (pace * 0.29);
    let e = 0.12;
    let here = ground_blotches(one, 2.0) + 0.5 * ground_blotches(two, 4.0);
    let to_east = ground_blotches(one + east * e, 2.0) + 0.5 * ground_blotches(two + east * e, 4.0);
    let to_north = ground_blotches(one + north * e, 2.0) + 0.5 * ground_blotches(two + north * e, 4.0);
    return (east * (to_east - here) + north * (to_north - here)) * (0.22 / e) * shows;
}

// How much of the sky a surface mirrors: little from straight above, nearly
// all at a shallow angle, less where it is rough.
fn mirrors(n: vec3f, to_eye: vec3f, rough: f32) -> f32 {
    return 0.02 + 0.98 * pow(1.0 - max(dot(n, to_eye), 0.03), 5.0) / (1.0 + 3.0 * sqrt(rough));
}

// The sky as a surface mirrors it: `back` is where the mirrored line of
// sight points. Brightest near the horizon, with the glow around a low sun.
fn mirrored_sky(up: vec3f, back: vec3f) -> vec3f {
    let lift = clamp(dot(back, up), 0.0, 1.0);
    let glow = vec3f(0.42, 0.26, 0.14) * pow(max(dot(back, g.sun.xyz), 0.0), 12.0) * 0.5
        * smoothstep(-0.20, 0.10, dot(up, g.sun.xyz)) * daylight;
    return air_color(up) * mix(0.92, 0.62, smoothstep(0.0, 0.7, lift)) + glow;
}

// Breaks a smooth glint into squares that flicker, a few bright ones among
// many faint ones, without changing how much light there is in all.
fn sparks(strength: f32, still: vec3f, pixel: f32) -> f32 {
    if (strength <= 0.0) {
        return 0.0;
    }
    let size = exp2(floor(log2(max(pixel * 3.0, 0.03))));
    let place = (g.anchor.xyz + still) / size;
    let r = random3(floor(place) + floor(g.ticks.x * 7.0) * 0.37).x;
    return strength * (0.25 + 3.0 * step(0.75, r));
}

// The surface of a pool of the liquid `kind`: its own colour, the sky
// mirrored, ripples, and bubbles that swell and break.
fn pool_color(kind: u32, still: vec3f, up: vec3f, to_eye: vec3f, pixel: f32, light: SeaLight) -> vec3f {
    var liquids = LIQUIDS;
    let q = liquids[kind];
    let n = normalize(up - ripples(still, up, pixel, q.how.x) * 0.6);
    let lit = light.sun * max(dot(up, g.sun.xyz), 0.0) + light.moon * max(dot(up, g.moon.xyz), 0.0) + light.base;
    var color = q.body.rgb * lit;
    color = mix(color, mirrored_sky(up, reflect(-to_eye, n)), mirrors(n, to_eye, 0.003) * q.body.a);
    color += light.sun * vec3f(1.0, 0.95, 0.88) * sparks(glitter(n, to_eye, g.sun.xyz, 0.006), still, pixel) * 2.0 * q.body.a;
    // Bubbles: the thicker the liquid, the wider and slower. Each swells as
    // a ring and is gone.
    if (q.how.y > 0.0 && pixel < 0.4) {
        let width = mix(1.2, 0.25, q.how.x);
        let spot = (g.anchor.xyz + still) / width;
        let r = random3(floor(spot));
        let age = fract(g.ticks.x * mix(0.15, 1.6, q.how.x) * (0.6 + 0.8 * r.z) + r.y);
        let from_mid = length(fract(spot) - 0.5);
        let ring = step(r.x, q.how.y) * (1.0 - smoothstep(0.0, 0.07, abs(from_mid - 0.38 * age))) * (1.0 - age);
        color = mix(color, color * 1.8 + lit * 0.02, ring);
        ground_glow += q.glow.rgb * ring * 0.5;
    }
    return color;
}

struct SeaLight {
    sun: vec3f,
    moon: vec3f,
    base: vec3f,
};

fn sea_color(in: Ground, up: vec3f, to_eye: vec3f, distance: f32, depth: f32, pull: f32, light: SeaLight) -> vec3f {
    // The wind here: the setting, made stronger or weaker by the weather.
    let wind = g.sea.y * clamp(0.35 + weather_wind(up) / 10.0, 0.35, 3.0);
    // Size of a pixel on the water; it stretches towards the horizon.
    let pixel = distance * g.misc.y / sqrt(max(dot(up, to_eye), 0.02));
    var slope = vec3f(0.0);
    var unseen = 0.0035 + 0.0005 * wind; // ripples too small to be waves of their own
    var steep = 0.0;
    // Short waves in a few directions make a lattice where they cross. Their
    // crests are bent by slow noise, each place a little differently, so
    // that they cannot line up. Long waves stay as the surface moves.
    let bent = in.still + vec3f(ground_blotches(in.still, 0.0625) - 0.5, 0.0, ground_blotches(in.still + 31.0, 0.0625) - 0.5) * 7.0;
    if (distance < 3.0e6) {
        for (var i = 0u; i < u32(g.sea.x); i++) {
            let w = g.waves[i];
            let keep = smoothstep(2.0, 5.0, w.phase.z / pixel);
            let shoal = clamp(depth * w.phase.w * 0.8, 0.0, 1.0);
            if (keep <= 0.0) {
                // This wave and all shorter ones are too small to see.
                unseen += w.along.w * shoal * shoal;
                break;
            }
            unseen += w.phase.y * shoal * shoal * (1.0 - keep * keep);
            let a = w.k.w * shoal * keep;
            let phase = dot(w.k.xyz, mix(bent, in.still, smoothstep(6.0, 40.0, w.phase.z))) + w.phase.x;
            slope += w.along.xyz * (a * cos(phase));
            // Only real waves break; ripples riding on them do not.
            steep += a * w.phase.w * sin(phase) * smoothstep(2.0, 7.0, w.phase.z);
        }
    } else {
        unseen += 0.0045 * wind;
    }
    unseen *= mix(0.5, 1.8, smoothstep(2.0, 22.0, wind));
    let n = normalize(up - slope - ripples(in.still, up, pixel, 1.0) * smoothstep(0.5, 6.0, wind));

    // Light that enters the water and returns: dark at sea, bright over sand.
    let lit = light.sun * max(dot(up, g.sun.xyz), 0.0) + light.moon * max(dot(up, g.moon.xyz), 0.0) + light.base;
    let shelf = exp(-depth / 420.0);
    let deep = mix(vec3f(0.004, 0.012, 0.018), vec3f(0.010, 0.050, 0.050), shelf);
    let through = exp(-depth * vec3f(0.55, 0.13, 0.12));
    var color = lit * (deep * (1.0 - through) + WET_SAND * through);
    // Thin crests let light through.
    let thin = clamp(in.crest / (0.12 * wind * wind / 9.81 + 0.3), 0.0, 1.0);
    color += lit * vec3f(0.006, 0.050, 0.045) * thin * thin * (1.0 - max(dot(up, to_eye), 0.0));

    // The sky mirrored in the water.
    color = mix(color, mirrored_sky(up, reflect(-to_eye, n)), mirrors(n, to_eye, unseen));
    color += light.sun * vec3f(1.0, 0.95, 0.88) * sparks(glitter(n, to_eye, g.sun.xyz, unseen), in.still, pixel) * 2.2;
    color += light.moon * sparks(glitter(n, to_eye, g.moon.xyz, unseen), in.still, pixel) * 3.0;

    // Foam: on crests that become too steep, and in lines that roll ashore.
    let limit = mix(0.42, 0.10, smoothstep(4.0, 26.0, wind));
    var caps = smoothstep(limit, limit + 0.20, steep) * smoothstep(5.0, 11.0, wind);
    let bend = 0.10 * sin(dot(g.anchor.xyz + in.still, vec3f(0.092, 0.110, 0.0798)));
    let p = fract(depth * 0.42 + g.sea.z + bend);
    let sharp = 1.0 - smoothstep(0.15, 0.5, fwidth(depth) * 0.42);
    var surf = smoothstep(0.60, 0.68, p) * (1.0 - smoothstep(0.68, 1.0, p))
        * (1.0 - smoothstep(1.2, 4.2, depth)) * sharp * smoothstep(0.5, 4.0, wind);
    // The rim where water meets sand: thick while it advances, thin while it retreats.
    var edge = (1.0 - smoothstep(0.0, mix(0.085, 0.035, pull), depth)) * sharp;
    // Foam that the last line of surf left floating in the shallows.
    var apron = (1.0 - smoothstep(0.10, 0.95, depth)) * sharp * smoothstep(0.5, 4.0, wind);
    if (caps + surf + edge + apron > 0.01) {
        // Dense where it forms, torn open as it fades.
        let web = lace(in.still, pixel);
        caps = smoothstep(0.05, 0.65, caps * (0.25 + web));
        surf = smoothstep(0.0, 0.55, surf * (0.35 + web) - 0.10);
        edge = smoothstep(0.22, 0.70, edge * (0.12 + 1.15 * web));
        apron *= 0.55 * smoothstep(0.42, 0.88, web);
    }
    let foam = clamp(max(max(caps * 0.9, apron), max(surf, edge)), 0.0, 1.0);
    return mix(color, FOAM * lit, foam);
}

@fragment
fn fs_ground(in: Ground) -> @location(0) vec4f {
    let up = normalize(in.rel - g.center.xyz);
    let distance = length(in.rel);
    let to_eye = -in.rel / max(distance, 1e-3);
    let sun = g.sun.xyz;
    daylight = sun_share(in.rel);
    let day = smoothstep(-0.12, 0.25, dot(up, sun));
    // Clouds between here and the sun dim it.
    let clear = cloud_light(in.rel - g.center.xyz, up, in.height);
    let light = SeaLight(
        g.look[0].rgb * day * daylight * clear,
        g.look[1].rgb * (1.0 - day * daylight) * g.moon.w,
        mix(vec3f(0.006, 0.010, 0.017), vec3f(0.035, 0.055, 0.085), day * daylight),
    );
    // Water runs up the beach and back, in tongues: further here than there,
    // and not everywhere at the same moment.
    var shore = 0.10;  // height of the waterline now
    var top = 0.10;    // the highest it gets here
    var pull = 0.0;    // 1 while the water retreats
    let at_shore = distance < 900.0 && in.height > -8.0 && in.height < 1.2;
    if (at_shore) {
        let reach = smoothstep(0.5, 4.0, g.sea.y) * (1.0 - smoothstep(300.0, 900.0, distance));
        let tongues = ground_blotches(in.still, 0.0625) + 0.5 * ground_blotches(in.still, 0.25);
        let phase = g.sea.w + tongues * 4.2;
        let lean = 0.05 * (tongues - 0.75);
        shore += (0.09 * sin(phase) + lean) * reach;
        top += (0.09 + lean) * reach;
        pull = smoothstep(0.15, -0.45, cos(phase)) * reach;
    }
    // Real slopes vanish at this distance, so relief is drawn steeper from
    // far away, as on a printed map.
    let relief = mix(1.0, 14.0, smoothstep(1.0e5, 4.0e6, distance));
    let real = normalize(in.normal);
    let n = normalize(up + (real - up) * relief);
    let lamps = light.sun * max(dot(n, sun), 0.0) + light.moon * max(dot(n, g.moon.xyz), 0.0) + light.base;

    var color: vec3f;
    if (in.height < shore) {
        color = sea_color(in, up, to_eye, distance, shore - in.height, pull, light);
        let ice = sea_ice(up, min(in.height, 0.0));
        if (ice > 0.0) {
            let floes = 0.72 + 0.28 * blotches(up * 900.0) + 0.2 * (blotches(up * 160.0) - 0.5);
            let flat = light.sun * max(dot(up, sun), 0.0) + light.moon * max(dot(up, g.moon.xyz), 0.0) + light.base;
            color = mix(color, vec3f(0.42, 0.47, 0.47) * floes * flat, ice);
        }
    } else {
        let slope = 1.0 - clamp(dot(real, up), 0.0, 1.0);
        let steep = max(smoothstep(0.05, 0.20, slope), 0.5 * (1.0 - clamp(dot(n, up), 0.0, 1.0)));
        let footprint = distance * g.misc.y / sqrt(max(dot(up, to_eye), 0.05));
        // For the biome, only the slope of the ground counts, as in biome.rs.
        ground_glow = vec3f(0.0);
        var land = land_color(in.height, up, real, smoothstep(0.05, 0.20, slope), in.still, footprint, in.climate, in.climate_more);
        // Sand along the coast, dark where the water has just been.
        let sand = (1.0 - smoothstep(2.0, 7.0, in.height)) * (1.0 - smoothstep(5000.0, 20000.0, distance));
        land = mix(land, vec3f(0.185, 0.150, 0.100), sand * (1.0 - steep) * (1.0 - smoothstep(0.80, 0.9, abs(up.y))));
        // Sand that the water reaches stays dark, and dries further up.
        land = mix(land, WET_SAND, sand * (1.0 - smoothstep(top + 0.02, top + 0.30, in.height)));
        // Up to the high-water mark the sand stays damp, with dark weed low down.
        let mark = g.heights.x * 0.8 - in.tide;
        let damp = sand * (1.0 - steep) * (1.0 - smoothstep(mark - 0.05, mark + 0.12, in.height));
        land = mix(land, mix(WET_SAND * 1.35, vec3f(0.030, 0.042, 0.026), 0.35 * ground_blotches(in.still, 0.6)), damp * 0.8);
        // What glows by itself shows when it is dark.
        color = land * lamps;
        if (pool > 0.0) {
            // Pools are liquid: the same surface as the sea's, by their kind.
            color = mix(color, pool_color(pool_liquid, in.still, up, to_eye, footprint, light), pool * (1.0 - smoothstep(0.8, 3.0, footprint)));
        }
        color += ground_glow * (1.0 - day * daylight);
        if (at_shore && in.height < top + 0.05) {
            // Just above the water the sand is a mirror, like the water beside it.
            let above = in.height - shore;
            let gloss = 1.0 - smoothstep(0.0, 0.16, above);
            let mirror = (0.02 + 0.98 * pow(1.0 - max(dot(up, to_eye), 0.04), 5.0)) * 0.55;
            let back = reflect(-to_eye, up);
            let sky = air_color(up) * mix(0.95, 0.40, clamp(dot(back, up) * 1.6, 0.0, 1.0));
            color = mix(color, sky, mirror * gloss);
            // Retreating water leaves torn streaks of foam, which soon vanish.
            let pixel = distance * g.misc.y / sqrt(max(dot(up, to_eye), 0.02));
            let web = lace(in.still, pixel);
            let left = pull * (1.0 - smoothstep(0.0, 0.13, above)) * smoothstep(0.38, 0.80, web);
            color = mix(color, FOAM * lamps, left * 0.85);
        }
    }

    return vec4f(through_air(color, up, to_eye, distance, in.height, in.clip.xy), 1.0);
}

// What the air between does to the colour of something on the ground:
// mist, the blue of distance, clouds in the way, and the look's grading.
// The same for the ground and for all that stands on it.
fn through_air(seen: vec3f, up: vec3f, to_eye: vec3f, distance: f32, height: f32, at_pixel: vec2f) -> vec3f {
    var color = seen;
    // Mist lies in the lowest air and thickens towards the horizon.
    let h0 = max(g.misc.x, 0.0) / MIST_HEIGHT;
    let h1 = max(height, 0.0) / MIST_HEIGHT;
    let rise = h1 - h0;
    var density = exp(-h0);
    if (abs(rise) > 0.001) { density = (exp(-h0) - exp(-h1)) / rise; }
    let mist = 1.0 - exp(-distance * max(density, 0.0) / 26000.0 * g.look[0].w);
    color = mix(color, air_color(up) * 0.9, mist * 0.92);

    // Looking through more air towards the planet's edge.
    let slant = 1.0 / max(dot(up, to_eye), 0.06);
    let air = 1.0 - exp(-0.028 * slant * (1.0 - exp(-distance / AIR_HEIGHT)));
    color = mix(color, air_color(up), air);
    // Clouds between the eye and the ground.
    let cloud = clouds(-g.center.xyz, -to_eye, distance, at_pixel);
    color = color * (1.0 - cloud.a) + cloud.rgb;
    return grade(color, at_pixel);
}

// ---- Plants that stand on the ground. See flora.rs.

// Where the patch lies whose plants are being drawn, from the camera.
struct PatchPlace {
    center: vec4f,
};
@group(2) @binding(0) var<uniform> planted: PatchPlace;
// Four pictures of foliage, drawn by flora.rs: red is how light a spot of a
// leaf is, alpha whether there is leaf there at all.
@group(2) @binding(1) var leaves: texture_2d<f32>;
@group(2) @binding(2) var leaves_look: sampler;

struct Plant {
    // Worked out the same way to the last digit in both passes, so that
    // the second finds exactly the depth that the first left.
    @invariant @builtin(position) clip: vec4f,
    @location(0) rel: vec3f,
    @location(1) part: f32,   // 0: wood. 1 to 2: a solid mass. 3 to 4: a card of foliage. 5 to 6: of blossom. 7 to 8: of a climber. The fraction tells one from the next
    @location(6) on_card: vec2f, // where in the leaf texture
    @location(7) tint: vec3f,    // wood and blossom: its colour, or below zero for the colour of its ground. Foliage: a tint on its cover's colour
    @location(2) hues: vec4f, // warmth, rain, row of the ground table (255: open ground), tint
    @location(3) own: vec3f,  // the place within the plant, one unit tall
    @location(4) @interpolate(flat) across: vec3f, // the plant's own sideways direction, in the world
    @location(5) @interpolate(flat) upward: vec3f, // and its upward one
    @location(8) @interpolate(flat) tall: f32,     // metres
};

// Moss, lichen and whatever else takes to a damp surface: how much of a
// spot it covers, from 0 to 1, with hard edges. It grows as it does in
// nature: more the wetter the climate and not in hard frost; thickest near
// the ground, where splash and damp reach; on the side away from the sun,
// which is the side towards the nearer pole, and the more so the further
// from the equator; and on upper sides, where water sits. `n` is the
// surface's direction, `up` away from the planet, `above` metres over the
// ground, `spot` a place on the surface in metres, for its patches. Nothing
// here is about trees: rocks are to use the same rule.
fn moss(n: vec3f, up: vec3f, above: f32, spot: vec3f, warmth: f32, rain: f32) -> f32 {
    let damp = smoothstep(0.38, 0.75, rain) * smoothstep(-10.0, 0.0, warmth);
    // The planet turns about its y axis.
    let axis = vec3f(0.0, 1.0, 0.0);
    var poleward = axis - up * up.y;
    poleward = normalize(poleward + vec3f(1.0e-5, 0.0, 0.0)) * sign(up.y);
    let shaded = 0.5 + 0.5 * dot(n, poleward);
    let side = mix(0.5, shaded, smoothstep(0.08, 0.5, abs(up.y)));
    let low = exp(-max(above, 0.0) / 1.3);
    let top = max(dot(n, up), 0.0);
    let grows = damp * (0.9 * low + 0.7 * top + 0.75 * side - 0.45);
    // Patches the size of a hand to an arm, in two sizes.
    let coarse = random3(floor(spot * 3.0)).x;
    let fine = random3(floor(spot * 12.0) + 31.0).y;
    return step(0.35 * coarse + 0.65 * fine, grows);
}

// How far the wind moves one corner of a plant, in metres. A plant bends
// from its foot: the higher a corner, the further it goes, and nothing
// slides over the ground. Gusts roll over the land with the weather's own
// wind, and every plant flutters a little by itself. Low plants give way
// altogether, bushes half, the foliage of trees a little; a trunk stands,
// and branches stir only when the wind is strong. See docs/research/grass.md.
fn sway(foot: vec3f, up: vec3f, corner: vec4f, tall: f32, own: f32) -> vec3f {
    let speed = g.breeze.w;
    var along = g.breeze.xyz / max(speed, 0.01);
    if (speed < 0.01) {
        along = normalize(cross(up, vec3f(0.0, 1.0, 0.0)) + vec3f(1.0e-4, 0.0, 0.0));
    }
    let strong = smoothstep(0.0, 18.0, speed);
    // The clock repeats, so everything turns a whole number of times in it.
    let t = g.ticks.x * (6.2831853 / 4096.0);
    // Gusts: waves 64 m and 16 m long that travel downwind. Lengths divide
    // the 1024 m after which places repeat.
    let spot = g.anchor.xyz + foot;
    let heading = sign(along + vec3f(1.0e-4));
    let roll = dot(spot * heading, vec3f(1.0)) * (6.2831853 / 64.0);
    let gust = 0.5 + 0.35 * sin(roll - t * 391.0 + 1.3 * sin(roll * 0.37 + t * 97.0))
        + 0.15 * sin(roll * 4.0 - t * 1103.0 + own);
    let flutter = sin(t * 1630.0 + own * 7.0) * 0.6 + sin(t * 2609.0 + own * 3.0) * 0.4;
    // How readily it gives way: grass wholly, a tall tree hardly.
    var gives = clamp(1.2 / max(tall, 0.1), 0.03, 1.0);
    if (corner.w < 0.5) {
        // Wood: the trunk stands; what reaches out from it stirs in strong wind.
        gives *= smoothstep(0.03, 0.25, length(corner.xz)) * smoothstep(7.0, 20.0, speed);
    }
    let high = corner.y * corner.y;
    let lean = (0.05 + 0.40 * strong * gust) + flutter * (0.02 + 0.05 * strong);
    let side = cross(up, along);
    let moved = (along * lean + side * flutter * 0.025) * high * tall * gives;
    // What leans over also comes down a little, and does not grow longer.
    return moved - up * dot(moved, moved) / max(2.0 * corner.y * tall, 0.05);
}

@vertex
fn vs_plant(@location(0) corner: vec4f, @location(1) place: vec4f, @location(2) more: vec4f, @location(5) kept: vec2f, @location(3) on_card: vec2f, @location(4) tint: vec3f) -> Plant {
    var out: Plant;
    let foot = planted.center.xyz + place.xyz;
    let up = normalize(foot - g.center.xyz);
    var east = cross(up, vec3f(0.0, 1.0, 0.0));
    if (dot(east, east) < 1.0e-4) {
        east = cross(up, vec3f(1.0, 0.0, 0.0));
    }
    east = normalize(east);
    let north = cross(up, east);
    // Turned about its own axis.
    let x = east * cos(more.x) + north * sin(more.x);
    let z = cross(x, up);
    // Towards the end of their range plants sink into the ground, where the
    // painted ones take over.
    // Each as far as its kind is drawn: herbs near, bushes further, trees furthest.
    let far = g.ticks.y * kept.x;
    let away = length(foot);
    var grown = 1.0 - smoothstep(0.8 * far, far, away);
    // Low plants are fewer and wider the further off they stand: half of
    // them give up over the outer part of their range, and those that stay
    // spread to fill the room. Nobody can tell them apart from there.
    var wide = 1.0;
    if (kept.x < 0.3) {
        let lot = fract(more.x * 0.159155 * 7.0);
        grown = 1.0 - smoothstep(0.8, 1.0, away / (far * mix(0.55, 1.0, lot)));
        wide = mix(1.0, 1.45, smoothstep(0.35, 0.9, away / far));
    }
    if (kept.y > 1.5) {
        // The far layer of grass: one wide tuft where near ones stood
        // sixteen to the cell. It grows in as they give up.
        wide = 3.6;
        grown *= smoothstep(0.10, 0.19, away / g.ticks.y);
    }
    // A climber's leaves are there only on a plant that carries one.
    if (corner.w >= 6.5 && kept.y < 0.5) {
        grown = 0.0;
    }
    let tall = place.w * grown;
    // The foot goes a little into the ground, which is not level.
    out.rel = foot - up * min(0.25, place.w * 0.08) + (x * corner.x * wide + up * corner.y + z * corner.z * wide) * tall;
    out.rel += sway(foot, up, corner, place.w, more.x) * grown;
    out.part = corner.w;
    out.on_card = on_card;
    out.tint = tint;
    out.hues = vec4f(more.y, more.z, floor(more.w), fract(more.w));
    out.own = corner.xyz;
    out.across = x;
    out.upward = up;
    out.tall = place.w;
    out.clip = g.view_proj * vec4f(out.rel, 1.0);
    return out;
}

// The first pass over plants: only where they are. A card is not there
// between its leaves. Nothing is coloured.
@fragment
fn fs_plant_outline(in: Plant) -> @location(0) vec4f {
    if (in.part >= 2.5 && textureSample(leaves, leaves_look, in.on_card).a < 0.5) {
        discard;
    }
    return vec4f(0.0);
}

// The second pass: colours, for the pixels where a plant is the nearest
// thing. The first pass has cut the holes, so nothing is thrown away here
// and the card can skip hidden pixels before any of this is worked out.
@fragment
fn fs_plant(in: Plant) -> @location(0) vec4f {
    let up = normalize(in.rel - g.center.xyz);
    let distance = length(in.rel);
    let to_eye = -in.rel / max(distance, 1e-3);
    let sun = g.sun.xyz;
    daylight = sun_share(in.rel);
    let day = smoothstep(-0.12, 0.25, dot(up, sun));
    let height = length(in.rel - g.center.xyz) - g.center.w;
    let clear = cloud_light(in.rel - g.center.xyz, up, height);
    let light = SeaLight(
        g.look[0].rgb * day * daylight * clear,
        g.look[1].rgb * (1.0 - day * daylight) * g.moon.w,
        mix(vec3f(0.006, 0.010, 0.017), vec3f(0.035, 0.055, 0.085), day * daylight),
    );
    // A card shows a picture of leaves.
    let card = in.part >= 2.5;
    let leaf = textureSample(leaves, leaves_look, in.on_card);
    // Flat faces, as cut: each takes the light as a whole. The face's
    // direction is found within the plant, where numbers are small and
    // exact, and then turned into the world.
    let sideways = cross(in.across, in.upward);
    let within = normalize(cross(dpdx(in.own), dpdy(in.own)));
    var n = normalize(in.across * within.x + in.upward * within.y + sideways * within.z);
    if (dot(n, to_eye) < 0.0) {
        n = -n;
    }
    // A plant of open ground has no row of the table.
    let open = in.hues.z > 200.0;
    var layers = LAYERS;
    let l = layers[u32(select(in.hues.z, 0.0, open))];
    let warmth = in.hues.x;
    let floor_tone = sward(warmth, in.hues.y);
    var c: vec3f;
    var wrap = 0.0;
    var through = vec3f(0.0);
    if (in.part < 0.5) {
        // Wood, in its kind's own colour, or the stem of something that
        // takes the colour of its ground.
        c = in.tint;
        if (in.tint.r < 0.0) {
            c = ink(l.ground, warmth) * 1.9;
        }
        c = akin(c, floor_tone, 0.3);
        // Darker towards the foot, where little light gets.
        c *= mix(0.75, 1.1, smoothstep(0.0, 0.5, in.own.y));
        if (in.tint.r >= 0.0) {
            // Moss, in the green of the ground of its climate.
            let mossy = moss(n, up, in.own.y * in.tall, in.own * in.tall, warmth, in.hues.y);
            c = mix(c, sward(warmth, 0.8) * vec3f(0.62, 0.80, 0.42), mossy);
        }
    } else {
        // Foliage, in the colour its cover has from far; no two sprays and
        // no two plants quite alike, and darker inside the crown.
        // Where a cover's figures are its plants, they give the colour;
        // elsewhere its ground does. Plants of open ground and climbers
        // take the open ground's own colour, so that the floor does not
        // change colour where they end.
        var leaf_ink = ink(l.ground, warmth);
        if (l.pattern == 2u) {
            leaf_ink = ink(l.figure, warmth);
        }
        c = akin(leaf_ink * in.tint, floor_tone, l.kin);
        if (open || in.part >= 6.5) {
            c = floor_tone * in.tint;
        }
        if (in.part >= 4.5 && in.part < 6.5) {
            // Blossom keeps its own colour, a little of the ground's in it.
            c = akin(in.tint * 0.68, floor_tone, 0.15);
        }
        c *= (0.80 + 0.40 * fract(in.part)) * (0.86 + 0.28 * in.hues.w) * mix(0.72, 1.12, in.own.y);
        wrap = 0.35;
        let low = in.tall < 3.0 && in.part < 6.5;
        if (low) {
            // Low plants are the cover that the ground is painted with, and
            // are to look it: as bright as the paint, seen from the side as
            // from above. Measured against the painted ground on pictures.
            c *= 0.80 / mix(0.72, 1.12, in.own.y) * mix(0.90, 1.04, in.own.y);
        }
        if (card) {
            c *= 0.55 + 0.75 * leaf.r;
            // A crown takes the light as one body: a spray is lit by where
            // in the crown it hangs more than by how it happens to lie.
            let from_heart = in.own - vec3f(0.0, 0.72, 0.0);
            let body = normalize(in.across * from_heart.x + in.upward * from_heart.y + sideways * from_heart.z);
            // Light from behind comes through the leaves, yellower.
            through = light.sun * max(dot(-n, sun), 0.0) * 0.55 * vec3f(1.25, 1.15, 0.55);
            n = normalize(mix(n, body, 0.65));
            wrap = 0.5;
            if (low) {
                // Low plants take the light as the ground they cover does.
                n = normalize(mix(n, up, 0.85));
                wrap = 0.12;
                // And little light comes through them: against the sun a
                // meadow would turn yellow where the paint stays green.
                through *= 0.3;
            } else if (in.part >= 6.5) {
                // A climber is no part of the crown: it takes the light as
                // the trunk it covers.
                n = normalize(mix(in.across * within.x + in.upward * within.y + sideways * within.z, up, 0.5));
                if (dot(n, to_eye) < 0.0) {
                    n = reflect(n, up) * -1.0;
                }
            }
        }
    }
    // Leaves let light around their edges; wood does not.
    let lamps = light.sun * max((dot(n, sun) + wrap) / (1.0 + wrap), 0.0) + through
        + light.moon * max((dot(n, g.moon.xyz) + wrap) / (1.0 + wrap), 0.0)
        + light.base * (1.0 + 0.6 * max(dot(n, up), 0.0));
    return vec4f(through_air(c * lamps, up, to_eye, distance, height, in.clip.xy), 1.0);
}

struct SkyOut {
    @builtin(position) clip: vec4f,
    @location(0) dir: vec3f,
};

@vertex
fn vs_sky(@builtin(vertex_index) i: u32) -> SkyOut {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    var out: SkyOut;
    out.clip = vec4f(p, 0.0, 1.0); // depth 0 is infinitely far away
    out.dir = g.cam_z.xyz + g.cam_x.xyz * p.x + g.cam_y.xyz * p.y;
    return out;
}

fn stars(dir: vec3f, pixel: f32) -> vec3f {
    let grid = dir * 90.0;
    let cell = floor(grid);
    let r = random3(cell + 200.0);
    if (r.x < 0.982) { return vec3f(0.0); }
    let star = normalize(cell + 0.25 + 0.5 * r.yzx);
    // At least a pixel wide, so that stars do not flicker as the camera turns.
    let size = clamp(0.0006, pixel * 0.6, pixel * 1.8);
    let away = length(dir - star) / size;
    let bright = pow(fract(r.y * 7.31), 5.0) * 0.9 + 0.05;
    return mix(vec3f(0.80, 0.88, 1.0), vec3f(1.0, 0.84, 0.66), r.z) * bright * exp(-away * away);
}

// The same with fine detail, for coasts and edges.
fn ragged(p: vec3f) -> f32 {
    // Each finer layer is turned, so that the grid of the noise does not show.
    let turn = mat3x3f(0.00, 0.80, 0.60, -0.80, 0.36, -0.48, -0.60, -0.48, 0.64);
    let a = turn * p * 2.1;
    let b = turn * a * 2.1;
    let c = turn * b * 2.1;
    let d = turn * c * 2.1;
    let e = turn * d * 2.1;
    return blotches(p) * 0.44 + blotches(a + 7.1) * 0.25 + blotches(b + 3.3) * 0.14
        + blotches(c + 1.7) * 0.09 + blotches(d + 5.2) * 0.05 + blotches(e + 2.9) * 0.03;
}

// Above zero in the emptiness of the pit that the beam left. `q` is in the
// unbroken moon's own frame, where the beam struck at +z.
fn carve(q: vec3f) -> f32 {
    let across = dot(q.xy, q.xy);
    let radius = g.moon_at.w;
    let width = g.pit.y;
    return q.z - sqrt(max(radius * radius - across, 0.0)) + g.pit.x * exp(-across / (width * width));
}

// Water on the moon: dark where deep, pale in the shallows, and thick with
// algae that the currents draw out into swirls. `bloom` is how much, 0 to 1.
fn moon_water(p: vec3f, depth: f32, bloom: f32) -> vec3f {
    let water = mix(vec3f(0.018, 0.066, 0.062), vec3f(0.007, 0.022, 0.040), smoothstep(0.0, 0.05, depth));
    let drawn = p * 4.2 + 1.5 * vec3f(billows(p * 2.9 + 1.0), billows(p * 2.9 + 9.0), billows(p * 2.9 + 17.0));
    let swirl = ragged(drawn);
    let thick = smoothstep(0.62 - 0.26 * bloom, 0.70 - 0.16 * bloom, swirl);
    var c = mix(water, vec3f(0.020, 0.105, 0.048), thick * 0.9);
    // Bright threads where the bloom is densest, and along its edges.
    let threads = smoothstep(0.035, 0.0, abs(swirl - (0.66 - 0.20 * bloom))) + smoothstep(0.70, 0.80, swirl);
    c += vec3f(0.050, 0.150, 0.095) * threads * (0.35 + 0.65 * bloom);
    return c;
}

// The rock that was laid bare: the moon's layers, down to its core.
// `depth` is the share of the moon's radius below the old ground.
fn moon_rock(q: vec3f, depth: f32, glass: f32) -> vec3f {
    let grain = blotches(q / g.moon_at.w * 40.0);
    // Layers follow the moon's roundness, with some waviness.
    let layer = depth + (grain - 0.5) * 0.014 + (blotches(q / g.moon_at.w * 7.0) - 0.5) * 0.03;
    var c = vec3f(0.105, 0.095, 0.085);                                        // crust
    c = mix(c, vec3f(0.060, 0.048, 0.042), smoothstep(0.030, 0.040, layer));   // upper mantle
    c = mix(c, vec3f(0.085, 0.052, 0.036), smoothstep(0.110, 0.125, layer));   // a rust-coloured band
    c = mix(c, vec3f(0.038, 0.036, 0.042), smoothstep(0.200, 0.225, layer));   // deep rock
    c = mix(c, vec3f(0.078, 0.056, 0.040), smoothstep(0.500, 0.520, layer));   // lower mantle
    c = mix(c, vec3f(0.120, 0.110, 0.095), smoothstep(0.770, 0.785, layer));   // the small iron core
    // Thin beds within the layers, and cracks running through them.
    c *= 0.72 + 0.34 * fract(layer * 48.0 + grain * 0.6) * smoothstep(0.02, 0.05, layer) + 0.30 * grain;
    c *= 1.0 - 0.55 * smoothstep(0.045, 0.0, abs(ragged(q / g.moon_at.w * 6.0) - 0.5));
    // Glass where the rock melted and ran together.
    return mix(c, vec3f(0.022, 0.020, 0.026) * (0.6 + 0.9 * grain), glass);
}

// Where a line of sight meets one piece of the moon.
struct Hit {
    far: f32,   // distance; negative: no hit
    q: vec3f,   // the place, in the unbroken moon's frame
    n: vec3f,   // which way the ground faces there, in the same frame
    kind: i32,  // 1: old ground, 2: a cut face, 3: the pit
    edge: f32,  // how fully the pixel is covered at the round edge
};

fn trace_piece(i: u32, seen: vec3f, seen_pixel: f32) -> Hit {
    var hit: Hit;
    hit.far = -1.0;
    let piece = g.pieces[i];
    let radius = g.moon_at.w;
    // Drawn larger than life: look where a view that much closer to the
    // middle of the group would look.
    let middle = normalize(piece.about.xyz);
    let forward = dot(seen, middle);
    if (forward <= 0.0) { return hit; }
    let dir = normalize(middle * forward + (seen - middle * forward) / g.pit.w);
    let along = dot(dir, piece.origin.xyz);
    // From the centre of the unbroken moon to the point of the line nearest to it.
    let nearest = dir * along - piece.origin.xyz;
    let miss = dot(nearest, nearest);
    if (along <= 0.0 || miss >= radius * radius) { return hit; }
    let half = sqrt(radius * radius - miss);
    // Into the piece's own frame.
    let o = vec3f(dot(nearest, piece.ax.xyz), dot(nearest, piece.ay.xyz), dot(nearest, piece.az.xyz));
    let v = vec3f(dot(dir, piece.ax.xyz), dot(dir, piece.ay.xyz), dot(dir, piece.az.xyz));
    let point = vec3f(piece.ax.w, piece.ay.w, piece.az.w);
    var t0 = -half;
    var t1 = half;
    var face = vec3f(0.0);
    hit.kind = 1;
    // The piece is what the flat fractures leave of the ball.
    for (var j = 0u; j < u32(g.pit.z); j++) {
        if (j == i) { continue; }
        let other = g.pieces[j];
        let d = vec3f(other.ax.w, other.ay.w, other.az.w) - point;
        let a = 2.0 * dot(v, d);
        let b = 2.0 * dot(o, d) - (other.origin.w - piece.origin.w);
        if (abs(a) < 1.0e-6 * length(d)) {
            if (b > 0.0) { return hit; }
            continue;
        }
        let t = -b / a;
        if (a > 0.0) {
            t1 = min(t1, t);
        } else if (t > t0) {
            t0 = t;
            face = normalize(d);
            hit.kind = 2;
        }
        if (t0 >= t1) { return hit; }
    }
    var q = o + v * t0;
    var n = face;
    if (hit.kind == 1) { n = q / radius; }
    if (carve(q) > radius * 0.0005) {
        // The line enters through the pit. Follow it until it meets rock or
        // leaves the piece: then the sky shows through.
        let step = (t1 - t0) / 24.0;
        var before = t0;
        var s = t0;
        var found = false;
        for (var k = 0; k < 24; k++) {
            s += step;
            if (carve(o + v * s) <= 0.0) { found = true; break; }
            before = s;
        }
        if (!found) { return hit; }
        for (var k = 0; k < 6; k++) {
            let m = (before + s) * 0.5;
            if (carve(o + v * m) <= 0.0) { s = m; } else { before = m; }
        }
        t0 = s;
        q = o + v * s;
        let across = dot(q.xy, q.xy);
        let width = g.pit.y;
        let deep = g.pit.x * exp(-across / (width * width));
        let floor_height = sqrt(max(radius * radius - across, 1.0));
        n = normalize(vec3f(q.xy * (1.0 / floor_height - 2.0 * deep / (width * width)), 1.0));
        hit.kind = 3;
    }
    hit.far = along + t0;
    hit.q = q;
    hit.n = n;
    hit.edge = clamp((radius - sqrt(miss)) / max(seen_pixel / g.pit.w * along, 1.0), 0.0, 1.0);
    return hit;
}

// Colour of a place on a piece of the moon, without light.
fn moon_ground(i: u32, hit: Hit) -> vec4f {
    let piece = g.pieces[i];
    let radius = g.moon_at.w;
    let q = hit.q;
    let p = normalize(q);
    let lush = ragged(p * 3.1 + 4.0);
    let sea_level = piece.about.w;
    // Water settles around the piece's own centre of gravity.
    let to_center = piece.body.xyz - piece.origin.xyz;
    let center = vec3f(dot(to_center, piece.ax.xyz), dot(to_center, piece.ay.xyz), dot(to_center, piece.az.xyz));
    let level = (length(q - center) - sea_level) / radius;
    let old_sea = ragged(p * 1.7 + 11.0);
    let across = length(q.xy) / g.pit.y;
    if (hit.kind == 3) {
        let melted = (1.0 - smoothstep(0.25, 0.60, across)) * smoothstep(0.5, 0.9, (radius - length(q)) / g.pit.x);
        return vec4f(moon_rock(q, 1.0 - length(q) / radius, melted), 0.0);
    }
    if (hit.kind == 2) {
        var rock = moon_rock(q, 1.0 - length(q) / radius, 0.0);
        if (sea_level <= 0.0) { return vec4f(rock, 0.0); }
        // A young, round sea on the cut face, where the piece is thinnest.
        let h = level + (billows(q / radius * 9.0) - 0.5) * 0.035;
        // Moss and algae creep up the rock around it.
        rock = mix(rock, vec3f(0.030, 0.075, 0.035), (1.0 - smoothstep(0.0, 0.07, h)) * (0.35 + 0.5 * lush));
        return vec4f(mix(rock, moon_water(q / radius * 1.6, -h, 1.0), smoothstep(0.004, -0.004, h)), 0.0);
    }
    // The old ground.
    if (sea_level <= 0.0) {
        // A shard: no air, no water. Dead soil, and salt where the sea was.
        let soil = mix(vec3f(0.075, 0.064, 0.054), vec3f(0.130, 0.105, 0.080), lush);
        return vec4f(mix(soil, vec3f(0.17, 0.165, 0.15), smoothstep(0.47, 0.44, old_sea) * 0.7), 0.0);
    }
    let h = level + (old_sea - 0.47) * 0.42;
    // Green near the water, scrub further off, sand and rock at the dry rims.
    var c = mix(vec3f(0.016, 0.050, 0.026), vec3f(0.058, 0.102, 0.040), lush);
    let dryness = smoothstep(0.12, 0.50, h + (ragged(p * 2.3 + 21.0) - 0.5) * 0.30);
    let scrub = smoothstep(0.25, 0.60, dryness + (blotches(p * 46.0) - 0.5) * 0.25);
    c = mix(c, vec3f(0.100, 0.100, 0.048), scrub * 0.85);
    let dunes = 0.80 + 0.40 * blotches(p * 60.0 + 9.0) * blotches(p * 23.0);
    c = mix(c, vec3f(0.215, 0.140, 0.075) * dunes, smoothstep(0.62, 0.90, dryness));
    // Where the old seas ran dry: pale beds of salt.
    let bed = smoothstep(0.455, 0.43, old_sea) * smoothstep(0.02, 0.07, h);
    c = mix(c, vec3f(0.21, 0.195, 0.165) * (0.85 + 0.3 * blotches(p * 90.0)), bed * 0.6 * smoothstep(0.3, 0.8, dryness));
    // Ash thrown out around the pit, in rays.
    let rays = 0.5 + 0.5 * sin(atan2(p.y, p.x) * 23.0 + lush * 9.0);
    let ash = exp(-pow((across - 2.0) / 0.5, 2.0)) * (0.30 + 0.55 * rays) * step(0.0, p.z);
    c = mix(c, vec3f(0.20, 0.185, 0.165), ash * 0.75);
    let sea = smoothstep(0.004, -0.004, h);
    c = mix(c, moon_water(p, -h, 0.45 + 0.4 * smoothstep(0.06, 0.0, -h)), sea);
    // w: 1 where air lies over the ground.
    return vec4f(c, 1.0);
}

// The moon's pieces along a line of sight: colour, and how much they hide.
fn moon_seen(seen: vec3f, pixel: f32) -> vec4f {
    // Nothing of the moon is anywhere near most of the sky.
    var close = false;
    for (var i = 0u; i < u32(g.pit.z); i++) {
        let about = g.pieces[i].about.xyz;
        let far = length(about);
        close = close || dot(seen, about) > far * cos(min(8.0 * g.moon_at.w / far * g.pit.w, 1.5));
    }
    if (!close) { return vec4f(0.0); }
    var best: Hit;
    best.far = -1.0;
    var which = 0u;
    for (var i = 0u; i < u32(g.pit.z); i++) {
        let hit = trace_piece(i, seen, pixel);
        if (hit.far > 0.0 && (best.far < 0.0 || hit.far < best.far)) {
            best = hit;
            which = i;
        }
    }
    if (best.far < 0.0) { return vec4f(0.0); }
    let piece = g.pieces[which];
    let radius = g.moon_at.w;
    let ground = moon_ground(which, best);
    var color = ground.rgb;
    let air = ground.w;
    let p = normalize(best.q);
    // Clouds drift over the pieces that still hold air.
    let drift = vec3f(g.heights.y, 0.0, g.heights.y * 0.6);
    let cloud = smoothstep(0.56, 0.72, ragged(p * vec3f(3.4, 3.4, 5.6) + drift));
    color = mix(color, vec3f(0.46, 0.48, 0.48), cloud * 0.65 * air);

    let facing = piece.ax.xyz * best.n.x + piece.ay.xyz * best.n.y + piece.az.xyz * best.n.z;
    // Sunlight, unless the pit's own wall is in the way, or the planet.
    let sun_here = vec3f(dot(g.sun.xyz, piece.ax.xyz), dot(g.sun.xyz, piece.ay.xyz), dot(g.sun.xyz, piece.az.xyz));
    var wall = 1.0;
    if (best.kind == 3) {
        let reach = max(g.pit.x, g.pit.y * 0.25) * 0.10;
        for (var k = 1; k <= 14; k++) {
            if (carve(best.q + sun_here * (reach * f32(k))) < -reach * 0.3) { wall = 0.0; break; }
        }
    }
    let at = piece.origin.xyz + piece.ax.xyz * best.q.x + piece.ay.xyz * best.q.y + piece.az.xyz * best.q.z;
    let from_planet = at - g.center.xyz;
    let behind = -dot(from_planet, g.sun.xyz);
    let beside = length(from_planet + g.sun.xyz * behind);
    var shadow = 1.0;
    if (behind > 0.0) {
        let soft = behind * g.sun.w / g.pit.w;
        shadow = smoothstep(g.center.w - soft, g.center.w + soft, beside);
    }
    let sunlit = max(dot(facing, g.sun.xyz), 0.0) * wall;
    // The night side is faintly lit by the planet, and an eclipsed moon by
    // the red light that the planet's air bends around it.
    let planet_shine = vec3f(0.030, 0.042, 0.060) * max(dot(facing, -normalize(from_planet)), 0.0);
    color *= vec3f(2.3, 2.2, 2.0) * sunlit * shadow + planet_shine + vec3f(0.012, 0.014, 0.018)
        + vec3f(0.30, 0.055, 0.02) * sunlit * (1.0 - shadow);
    // A thin skin of air along the edge of the old ground.
    let rim = pow(1.0 - max(dot(facing, -seen), 0.0), 4.0);
    color += vec3f(0.09, 0.20, 0.22) * rim * (0.15 + sunlit) * shadow * air;
    return vec4f(color, select(1.0, best.edge, best.kind == 1));
}

// Dust and rocks along the moon's path: what the strike left behind.
// One description at two scales: a glow from far, and single points of light.
fn debris(dir: vec3f, pixel: f32) -> vec3f {
    let axis = g.ring.xyz;
    let height = dot(dir, axis);
    if (abs(height) > 0.30) { return vec3f(0.0); }
    let lat = asin(height);
    let moon = g.pulls[0].xyz;
    let e1 = normalize(moon - axis * dot(moon, axis));
    let e2 = cross(axis, e1);
    // Angle along the path: zero at the moon, growing the way it travels.
    let lon = atan2(dot(dir, e2), dot(dir, e1));
    let round = vec3f(cos(lon), sin(lon), 0.0);
    // Thick near the pieces and in trails before and behind them; clumped.
    let near = exp(-abs(lon) / 0.55);
    let clumps = 0.35 + 1.3 * blotches(round * 5.0 + 3.0) * blotches(round * 13.0);
    let thick = 0.030 + 0.050 * near;
    let band = exp(-pow(lat / thick, 2.0));
    let dust = band * (0.12 + 0.88 * near) * clumps;
    // Dust shines most when lit from behind.
    let lit = 0.45 + 0.55 * (0.5 + 0.5 * dot(dir, g.sun.xyz));
    var c = vec3f(0.30, 0.27, 0.23) * dust * 0.05 * lit;
    // Rocks: three rings. Those nearer the planet circle faster (Kepler).
    let cells = vec2f(900.0, 1.0 / 0.007);
    for (var s = 0; s < 3; s++) {
        let pace = array<f32, 3>(0.17, 0.0, -0.16)[s];
        let around = fract((lon - pace * g.ring.w) / 6.2831853 + 1.0) * cells.x;
        let uv = vec2f(around, lat * cells.y + 64.0);
        let cell = floor(uv);
        let r = random3(vec3f(cell, f32(s) * 17.0 + 3.0));
        if (r.x > 0.07) { continue; }
        let off = (uv - cell - (0.2 + 0.6 * r.yz)) / cells * vec2f(6.2831853 * cos(lat), 1.0);
        let size = clamp(0.0005, pixel * 0.6, pixel * 1.6);
        let away = length(off) / size;
        let bright = pow(fract(r.x * 137.7), 6.0) * 0.8 + 0.04;
        c += vec3f(0.95, 0.88, 0.78) * bright * exp(-away * away) * min(dust * 2.2, 1.0) * lit;
    }
    return c;
}

@fragment
fn fs_sky(in: SkyOut) -> @location(0) vec4f {
    let dir = normalize(in.dir);
    let c = g.center.xyz;
    let radius = g.center.w;
    let ahead = dot(dir, c); // distance along the view to the point closest to the planet
    let nearest = dir * max(ahead, 0.0) - c;
    let up = normalize(nearest);

    // How much air the view passes through.
    let low = select(g.misc.x, length(nearest) - radius, ahead > 0.0);
    var path = 0.5 + 0.5 * smoothstep(0.0, 0.05, ahead / radius);
    if (ahead < 0.0) { path = 0.5 / (1.0 - 6.0 * ahead / length(c)); }
    let air = 1.0 - exp(-2.2 * path * exp(-max(low, 0.0) / AIR_HEIGHT));

    daylight = sun_share(vec3f(0.0));
    let pixel = fwidth(in.dir.x) + fwidth(in.dir.y);
    let sun = dot(dir, g.sun.xyz);
    let from_sun = length(dir - g.sun.xyz);
    let body = moon_seen(dir, pixel);
    let disc = (1.0 - smoothstep(g.sun.w - pixel, g.sun.w + pixel, from_sun)) * (1.0 - body.a);
    // The glow around the sun stays when the moon covers it.
    let glare = vec3f(1.0, 0.86, 0.66) * (disc * 6.0 + pow(max(sun, 0.0), 900.0) * mix(0.25, 0.5, daylight));
    // The stars stand still while the planet turns under them.
    let fixed = vec3f(dir.x * g.misc.z + dir.z * g.misc.w, dir.y, dir.z * g.misc.z - dir.x * g.misc.w);
    let space = (stars(fixed, pixel) + debris(dir, pixel) + vec3f(0.0022, 0.0020, 0.0042)) * (1.0 - body.a);
    // By day, the lit air outshines the stars, and the moon turns pale.
    let here = normalize(-c);
    let lit = min(1.45 * smoothstep(-0.20, 0.10, dot(here, g.sun.xyz)) * exp(-max(g.misc.x, 0.0) / AIR_HEIGHT) * smoothstep(0.0, 0.2, daylight), 1.0);
    let glow = vec3f(0.42, 0.26, 0.14) * pow(max(sun, 0.0), 12.0) * lit * 0.5;
    let seen = space * (1.0 - lit) + body.rgb * body.a * (1.0 - 0.4 * lit) + glare;
    var color = seen * (1.0 - air) + air_color(up) * air + glow;
    // Clouds against the sky.
    let cloud = clouds(-c, dir, 1.0e9, in.clip.xy);
    color = color * (1.0 - cloud.a) + cloud.rgb;
    return vec4f(grade(color, in.clip.xy), 1.0);
}
