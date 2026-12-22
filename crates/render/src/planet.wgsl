// A planet and its sky. Positions are relative to the camera, in metres.
// Colours are a first sketch; climate decides them from Phase 3.

struct Globals {
    view_proj: mat4x4f,
    cam_x: vec4f,
    cam_y: vec4f,
    cam_z: vec4f,
    sun: vec4f,
    center: vec4f, // planet centre; w is the radius
    misc: vec4f,   // x: camera height above sea level, y: angle of one pixel
    moon: vec4f,
    sea: vec4f,    // number of waves, wind in m/s, surf and swash phase
    anchor: vec4f, // camera position on the planet, repeating every 1024 m
    waves: array<Wave, 72>,
};

// One of the waves that together make the sea. See waves.rs.
struct Wave {
    k: vec4f,     // direction times 2 pi / length; w is the height of the crest
    phase: vec4f, // at the camera: moving, standing still
};
@group(0) @binding(0) var<uniform> g: Globals;

const MIST_HEIGHT = 900.0;
const AIR_HEIGHT = 42000.0; // thicker than on Earth, so that it can be seen from far away

const SUNLIGHT = vec3f(2.05, 1.78, 1.42);
const WET_SAND = vec3f(0.094, 0.077, 0.052);
const FOAM = vec3f(0.52, 0.55, 0.54);
const MOONLIGHT = vec3f(0.085, 0.110, 0.150);

struct Ground {
    @builtin(position) clip: vec4f,
    @location(0) rel: vec3f,
    @location(1) normal: vec3f,
    @location(2) height: f32,
    @location(3) still: vec3f, // where the water would be without waves
    @location(4) crest: f32,   // metres that waves lift the water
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

// How much of a wave runs along the surface here, and with the wind.
fn wave_weight(k: vec3f, along: vec3f, up: vec3f) -> f32 {
    let flat = length(along);
    let t = clamp((flat / length(k) - 0.65) / 0.25, 0.0, 1.0);
    let east = cross(vec3f(0.0, 1.0, 0.0), up);
    let wind = east / (length(east) + 1.0e-4);
    return t * t * (3.0 - 2.0 * t) * pow(max(dot(along, wind) / max(flat, 1.0e-6), 0.0), 2.0);
}

// Moves a point of the sea with the waves. xyz: movement, w: its upward part.
fn wave_shift(rel: vec3f, up: vec3f, depth: f32) -> vec4f {
    let distance = length(rel);
    var shift = vec3f(0.0);
    var lift = 0.0;
    // Points of ground get further apart with distance; waves that they cannot
    // show are left to the shading.
    let points = max(distance * 0.010, 0.6);
    for (var i = 0u; i < u32(g.sea.x); i++) {
        let w = g.waves[i];
        let size = length(w.k.xyz);
        let keep = smoothstep(4.0, 9.0, 6.2832 / size / points);
        if (keep <= 0.0) { continue; }
        let along = w.k.xyz - up * dot(w.k.xyz, up);
        let a = w.k.w * wave_weight(w.k.xyz, along, up) * clamp(depth * size * 0.8, 0.0, 1.0) * keep;
        let phase = dot(w.k.xyz, rel) + w.phase.x;
        lift += a * sin(phase);
        // Water also swings back and forth, which sharpens the crests.
        shift += along / size * a * cos(phase);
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
) -> Ground {
    var out: Ground;
    let own = patch_center + offset;
    // Slide into the coarser shape with distance, so that detail never pops.
    let far = clamp((length(own) - morph.x) / (morph.y - morph.x), 0.0, 1.0);
    let share = max(far, fade);
    out.rel = own + parent.xyz * share;
    out.normal = mix(unpack_direction(normal), unpack_direction(parent_normal), share);
    out.height = height + parent.w * share;
    out.still = out.rel;
    out.crest = 0.0;
    if (out.height < 0.0 && length(out.rel) < 30000.0) {
        let up = normalize(out.rel - g.center.xyz);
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
    return vec3f(0.16, 0.30, 0.34) * day + vec3f(0.42, 0.13, 0.09) * dusk + vec3f(0.006, 0.009, 0.018);
}

fn land_color(height: f32, up: vec3f, steep: f32) -> vec3f {
    let moss = vec3f(0.020, 0.052, 0.034);
    let heath = vec3f(0.105, 0.078, 0.044);
    let stone = vec3f(0.135, 0.125, 0.120);
    let snow = vec3f(0.56, 0.57, 0.54);
    let pole = abs(up.y);
    var c = mix(moss, heath, smoothstep(250.0, 1500.0, height));
    c = mix(c, stone, smoothstep(1500.0, 3000.0, height));
    // Dry belts either side of the equator, pale northern plains.
    let dry = smoothstep(0.22, 0.38, pole) * (1.0 - smoothstep(0.48, 0.66, pole));
    c = mix(c, vec3f(0.20, 0.135, 0.070), dry * 0.6 * (1.0 - smoothstep(1200.0, 2600.0, height)));
    let snow_line = mix(5600.0, -700.0, smoothstep(0.25, 0.95, pole));
    c = mix(c, snow, smoothstep(snow_line, snow_line + 900.0, height));
    return mix(c, stone * 0.62, steep);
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

struct SeaLight {
    sun: vec3f,
    moon: vec3f,
    base: vec3f,
};

fn sea_color(in: Ground, up: vec3f, to_eye: vec3f, distance: f32, depth: f32, pull: f32, light: SeaLight) -> vec3f {
    let wind = g.sea.y;
    // Size of a pixel on the water; it stretches towards the horizon.
    let pixel = distance * g.misc.y / sqrt(max(dot(up, to_eye), 0.02));
    var slope = vec3f(0.0);
    var unseen = 0.0035 + 0.0005 * wind; // ripples too small to be waves of their own
    var steep = 0.0;
    if (distance < 3.0e6) {
        for (var i = 0u; i < u32(g.sea.x); i++) {
            let w = g.waves[i];
            let size = length(w.k.xyz);
            let along = w.k.xyz - up * dot(w.k.xyz, up);
            let share = wave_weight(w.k.xyz, along, up);
            let a = w.k.w * share * clamp(depth * size * 0.8, 0.0, 1.0);
            let keep = smoothstep(2.0, 5.0, 6.2832 / size / pixel);
            let flat = dot(along, along);
            unseen += a * a * flat * 0.5 * (1.0 - keep * keep);
            if (keep <= 0.0) { continue; }
            let phase = dot(w.k.xyz, in.still);
            slope += along * (a * cos(phase + w.phase.x) * keep);
            // Only real waves break; ripples riding on them do not.
            steep += a * sqrt(flat) * sin(phase + w.phase.x) * keep * smoothstep(2.0, 7.0, 6.2832 / size);
        }
    } else {
        unseen += 0.0045 * wind;
    }
    let n = normalize(up - slope);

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
    let mirror = 0.02 + 0.98 * pow(1.0 - max(dot(n, to_eye), 0.04), 5.0) * (1.0 / (1.0 + 9.0 * sqrt(unseen)));
    let back = reflect(-to_eye, n);
    let sky = air_color(up) * mix(0.95, 0.40, clamp(dot(back, up) * 1.6, 0.0, 1.0));
    color = mix(color, sky, mirror);
    color += light.sun * vec3f(1.0, 0.86, 0.66) * glitter(n, to_eye, g.sun.xyz, unseen) * 2.2;
    color += light.moon * glitter(n, to_eye, g.moon.xyz, unseen) * 3.0;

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
    let day = smoothstep(-0.12, 0.25, dot(up, sun));
    let light = SeaLight(
        SUNLIGHT * day,
        MOONLIGHT * (1.0 - day),
        mix(vec3f(0.006, 0.010, 0.017), vec3f(0.035, 0.055, 0.085), day),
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
        var land = land_color(in.height, up, steep);
        // Sand along the coast, dark where the water has just been.
        let sand = (1.0 - smoothstep(2.0, 7.0, in.height)) * (1.0 - smoothstep(5000.0, 20000.0, distance));
        land = mix(land, vec3f(0.185, 0.150, 0.100), sand * (1.0 - steep) * (1.0 - smoothstep(0.80, 0.9, abs(up.y))));
        // Sand that the water reaches stays dark, and dries further up.
        land = mix(land, WET_SAND, sand * (1.0 - smoothstep(top + 0.02, top + 0.30, in.height)));
        color = land * lamps;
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

    // Mist lies in the lowest air and thickens towards the horizon.
    let h0 = max(g.misc.x, 0.0) / MIST_HEIGHT;
    let h1 = max(in.height, 0.0) / MIST_HEIGHT;
    let rise = h1 - h0;
    var density = exp(-h0);
    if (abs(rise) > 0.001) { density = (exp(-h0) - exp(-h1)) / rise; }
    let mist = 1.0 - exp(-distance * max(density, 0.0) / 26000.0);
    color = mix(color, air_color(up) * 0.9, mist * 0.92);

    // Looking through more air towards the planet's edge.
    let slant = 1.0 / max(dot(up, to_eye), 0.06);
    let air = 1.0 - exp(-0.028 * slant * (1.0 - exp(-distance / AIR_HEIGHT)));
    return vec4f(mix(color, air_color(up), air), 1.0);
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
    let size = max(pixel * 0.6, 0.0006);
    let away = length(dir - star) / size;
    let bright = pow(fract(r.y * 7.31), 5.0) * 0.9 + 0.05;
    return mix(vec3f(0.80, 0.88, 1.0), vec3f(1.0, 0.84, 0.66), r.z) * bright * exp(-away * away);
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

    let sun = dot(dir, g.sun.xyz);
    let disc = smoothstep(0.99985, 0.99992, sun) * 6.0 + pow(max(sun, 0.0), 900.0) * 0.5;
    var space = stars(dir, fwidth(in.dir.x) + fwidth(in.dir.y)) + vec3f(1.0, 0.86, 0.66) * disc;
    space += vec3f(0.0022, 0.0020, 0.0042);
    // The moon, drawn larger than life, with darker plains.
    let to_moon = length(dir - g.moon.xyz);
    if (to_moon < 0.2) {
        let face = 1.0 - smoothstep(0.0150, 0.0156, to_moon);
        let plains = 0.62 + 0.55 * blotches(dir * 210.0) * blotches(dir * 90.0 + 7.0);
        let halo = 0.020 * exp(-to_moon * 28.0);
        space = mix(space, vec3f(0.80, 0.84, 0.82) * plains, face) + vec3f(0.55, 0.75, 0.80) * halo;
    }
    // By day, the lit air outshines the stars.
    let here = normalize(-c);
    let lit = 1.45 * smoothstep(-0.20, 0.10, dot(here, g.sun.xyz)) * exp(-max(g.misc.x, 0.0) / AIR_HEIGHT);
    let glare = vec3f(1.0, 0.86, 0.66) * disc;
    let glow = vec3f(0.42, 0.26, 0.14) * pow(max(sun, 0.0), 12.0) * min(lit, 1.0) * 0.5;
    let seen = (space - glare) * (1.0 - min(lit, 1.0)) + glare;
    return vec4f(seen * (1.0 - air) + air_color(up) * air + glow, 1.0);
}
