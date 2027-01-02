// Mist on the ground, shafts of light, and darkness in corners. Joined to
// `planet.wgsl`; see mist.rs.
//
// All three are worked out in a picture of half the size, from the finished
// scene and how far away each of its points is, which the scene's alpha
// holds. Each pixel of a square of 4 by 4 starts its walk a little further
// on; the next step takes the average of such a square, so that neither dots
// nor bands are left.

@group(2) @binding(3) var scene: texture_2d<f32>;
@group(2) @binding(4) var air_drawn: texture_2d<f32>;
@group(2) @binding(5) var corners_drawn: texture_2d<f32>;

// Distances as they are kept in alpha: 1 at the eye, 0 for the sky.
fn keep_far(distance: f32) -> f32 {
    return 1.0 / (1.0 + distance * 0.05);
}
fn far_kept(a: f32) -> f32 {
    return select((1.0 / max(a, 1.0e-6) - 1.0) * 20.0, 1.0e9, a < 1.0e-6);
}

struct Mist {
    @location(0) air: vec4f,     // light the mist adds; a: what it lets through
    @location(1) corners: vec4f, // share of light that reaches a corner
};

const MIST_REACH = 1100.0;
const MIST_STEPS = 26;

// How strongly mist throws light on in its own direction.
fn onwards(c: f32, k: f32) -> f32 {
    let d = 1.0 + k * k - 2.0 * k * c;
    return 0.0796 * (1.0 - k * k) / (d * sqrt(d));
}

// How dark the corners around a point are, from the points around it.
fn corner_at(px: vec2i, size: vec2i, far: f32, turn: f32) -> f32 {
    if (far > 260.0 || shades.which.w <= 0.0) { return 1.0; }
    let here = scene_point(px, size);
    let right = scene_point(px + vec2i(2, 0), size) - here;
    let left = here - scene_point(px - vec2i(2, 0), size);
    let below = scene_point(px + vec2i(0, 2), size) - here;
    let above = here - scene_point(px - vec2i(0, 2), size);
    let across = select(left, right, dot(right, right) < dot(left, left));
    let down = select(above, below, dot(below, below) < dot(above, above));
    let n = normalize(cross(down, across));
    let wide = clamp(far * 0.07, 0.7, 7.0);
    let pixels = clamp(wide / (far * g.misc.y), 3.0, 90.0);
    var dark = 0.0;
    for (var i = 0; i < 12; i++) {
        let r = sqrt((f32(i) + 0.5) / 12.0) * pixels;
        let a = f32(i) * 2.39996 + turn * 6.2832;
        let v = scene_point(px + vec2i(vec2f(cos(a), sin(a)) * r), size) - here;
        let d2 = dot(v, v);
        dark += max(dot(v, n) - 0.012 * far * 0.5 - 0.02, 0.0) / (d2 + 0.05) * (1.0 - smoothstep(0.5, 1.0, d2 / (wide * wide))) * wide;
    }
    let open = clamp(1.0 - dark / 12.0 * 1.1 * shades.which.w, 0.35, 1.0);
    return mix(open, 1.0, smoothstep(120.0, 260.0, far));
}

fn scene_point(px: vec2i, size: vec2i) -> vec3f {
    let at = clamp(px, vec2i(0), size - 1);
    let p = (vec2f(at) + 0.5) / vec2f(size) * 2.0 - 1.0;
    let dir = normalize(g.cam_z.xyz + g.cam_x.xyz * p.x - g.cam_y.xyz * p.y);
    return dir * min(far_kept(textureLoad(scene, at, 0).a), 4000.0);
}

// Straight ahead, level with the ground.
fn dir_flat(up: vec3f) -> vec3f {
    let ahead = g.cam_z.xyz - up * dot(g.cam_z.xyz, up);
    return ahead / max(length(ahead), 1.0e-3);
}

const SPRAY_STEPS = 18;

// Where a place lies over the line at which a fall strikes: metres aside
// from it, metres over it, and metres before it, the way the spray is thrown.
fn over_the_foot(p: vec3f, k: i32, up: vec3f) -> vec3f {
    var best = vec3f(1.0e9);
    for (var i = 0; i < 3; i++) {
        let a = g.sprays[k * 5 + i].xyz;
        let b = g.sprays[k * 5 + i + 1].xyz - a;
        let t = clamp(dot(p - a, b) / max(dot(b, b), 1.0e-3), 0.0, 1.0);
        let q = p - a - b * t;
        let high = dot(q, up);
        let aside = length(q - up * high);
        if (aside < best.x) { best = vec3f(aside, high, dot(q, g.sprays[k * 5 + 4].xyz)); }
    }
    return best;
}

// How thick the spray of a fall is at a place. It boils up from where the
// water strikes, is thrown forwards, spreads, and is carried off by the wind.
fn spray_at(p: vec3f, k: i32, up: vec3f) -> f32 {
    let wide = g.sprays[k * 5].w;
    let tall = g.sprays[k * 5 + 1].w;
    let rough = max(dot(p - g.sprays[k * 5 + 1].xyz, up), 0.0);
    let at = over_the_foot(p - g.breeze.xyz * (rough / tall) * 0.7, k, up);
    let h = at.y / tall;
    // (Behind the curtain there is little of it.)
    let spread = wide * (0.40 + 0.75 * max(h, 0.0)) * select(1.0, 0.45, at.z < 0.0);
    let aside = at.x / spread;
    let shape = exp(-aside * aside) * exp(-max(h, 0.0) * 2.1) * smoothstep(-0.12, 0.02, h) * (1.0 - smoothstep(1.0, 1.5, h));
    if (shape < 0.004) { return 0.0; }
    // Billows: great ones that roll slowly, small ones that shoot up.
    let rises = up * g.ticks.x;
    let great = ground_blotches(p - rises * 2.0, 0.125);
    let small = ground_blotches(p - rises * 4.0 + 31.0, 0.5);
    let billow = smoothstep(0.30, 0.72, great * 0.62 + small * 0.38 + 0.20 * (1.0 - min(h * 2.0, 1.0)));
    return g.sprays[k * 5 + 2].w * shape * (0.10 + 1.25 * billow);
}

// The spray of the falls near by along a line of sight: the light it adds,
// and what it lets through.
fn sprays_along(dir: vec3f, far: f32, turn: f32, sun: vec3f, sky: vec3f) -> vec4f {
    var sum = vec3f(0.0);
    var through = 1.0;
    for (var k = 0; k < 4; k++) {
        let thick = g.sprays[k * 5 + 2].w;
        if (thick <= 0.0) { continue; }
        let wide = g.sprays[k * 5].w;
        let tall = g.sprays[k * 5 + 1].w;
        let a = g.sprays[k * 5].xyz;
        let b = g.sprays[k * 5 + 3].xyz;
        let middle = (a + b + g.sprays[k * 5 + 1].xyz + g.sprays[k * 5 + 2].xyz) * 0.25;
        let up = normalize(middle - g.center.xyz);
        let round = length(a - b) * 0.55 + wide * 1.6 + tall * 0.6;
        let near = dot(middle, dir);
        let off = dot(middle, middle) - near * near;
        if (off > round * round) { continue; }
        let half = sqrt(round * round - off);
        let first = max(near - half, 0.0);
        let to = min(near + half, far);
        if (to <= first) { continue; }
        let step = (to - first) / f32(SPRAY_STEPS);
        for (var i = 0; i < SPRAY_STEPS; i++) {
            let p = dir * (first + (f32(i) + turn) * step);
            let much = spray_at(p, k, up);
            if (much <= 0.0) { continue; }
            // It stands in its own shade.
            let behind = spray_at(p + shades.lamp.xyz * wide * 0.30, k, up) * wide * 0.45;
            let lit = 0.16 + 0.84 * exp(-behind);
            let hides = 1.0 - exp(-much * step);
            // (Thin smoke is bluish against what is dark behind it: its
            // grains are small and throw blue light about most.)
            let hue = mix(vec3f(1.0), vec3f(0.55, 0.66, 0.88), g.sprays[k * 5 + 4].w);
            sum += through * hides * (sun * lit + sky) * hue;
            through *= 1.0 - hides;
        }
    }
    return vec4f(sum, through);
}

@fragment
fn fs_mist(in: SkyOut) -> Mist {
    var out: Mist;
    let size = vec2i(textureDimensions(scene));
    let px = vec2i(in.clip.xy) * 2;
    let far = far_kept(textureLoad(scene, min(px, size - 1), 0).a);
    let cell = vec2u(in.clip.xy) % 4u;
    // The order in which a square of 4 by 4 is filled: far apart, one after the other.
    let order = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
    let turn = (order[cell.y * 4u + cell.x] + 0.5) / 16.0;
    out.corners = vec4f(corner_at(px, size, far, turn));
    out.air = vec4f(0.0, 0.0, 0.0, 1.0);
    let much = shades.reach.z;
    // In a cave the air is that of the cave.
    if (much > 0.0 && g.drifts[0].w > 0.98) {
        out.air = cave_air(normalize(in.dir), far, turn, much);
        return out;
    }
    // (Where a fall's spray stands there is something to draw without mist.)
    if ((much <= 0.0 && g.sprays[2].w <= 0.0) || g.misc.x > 6000.0) { return out; }

    let dir = normalize(in.dir);
    daylight = sun_share(vec3f(0.0));
    let up = normalize(-g.center.xyz);
    let s = dot(up, g.sun.xyz);
    let hour = hour_of(s);
    let light = lamps_at(up, cloud_light(-g.center.xyz, up, g.misc.x));
    let c_sun = dot(dir, g.sun.xyz);
    let c_moon = dot(dir, g.moon.xyz);
    let from_sun = light.sun * (onwards(c_sun, 0.62) * 0.75 + 0.03);
    let from_moon = light.moon * (onwards(c_moon, 0.62) * 0.40 + 0.05);
    let from_sky = told(light.base, 0.1, dir, up) * 0.42 + night_glow(0.0, up) * 0.55;
    let shafts = 1.0 + 1.6 * g.look[11].w;
    // (Drops throw most light on forwards, and a cloud of them some all round.)
    let one = light.sun * (0.24 + 1.3 * onwards(c_sun, 0.7)) + light.moon * 0.4;
    let spray = sprays_along(dir, far, turn, one, light.base * 1.5);
    if (much <= 0.0 || g.misc.x > 6000.0) {
        out.air = spray;
        return out;
    }
    // Thickest where the sun is low, and at night; at noon it has burnt off.
    let thick = much * (0.0018 * hour.x + 0.0085 * hour.y + 0.0070 * hour.z) * g.look[0].w * 0.5;
    let dust = much * 0.00055 * g.look[0].w;
    // Its told light is for shafts, and they stand where leaves or rock let the
    // light in by gaps. Under an open sky nothing parts light from shade, and it
    // lay before the whole sky as a veil that put out the stars round a moon.
    // One number for the whole picture, so that it has no edges.
    let shut = 1.0 - (overhead(up * 0.5, 4) + overhead(g.cam_x.xyz * 9.0, 4) + overhead(g.cam_x.xyz * -9.0, 4)
        + overhead(dir_flat(up) * 14.0, 4)) * 0.25;
    let told_dust = 24.0 * mix(0.10, 1.0, smoothstep(0.05, 0.50, shut));

    // Shadows of the land change slowly along the way: five looks are enough.
    let reach = min(far, MIST_REACH);
    var land: array<f32, 5>;
    for (var i = 0; i < 5; i++) {
        let p = dir * reach * pow(f32(i) / 4.0, 2.0);
        land[i] = select(1.0, land_shade(p, height_of(p), shades.lamp.xyz, 9), shades.lamp.w > 0.0);
    }
    var through = 1.0;
    var sum = vec3f(0.0);
    var before = 0.0;
    for (var i = 1; i <= MIST_STEPS; i++) {
        let u = (f32(i) - 1.0 + turn) / f32(MIST_STEPS);
        let next = f32(i) / f32(MIST_STEPS);
        let t = reach * u * u;
        let step = reach * next * next - before;
        before = reach * next * next;
        let p = dir * t;
        let ground = land_at(p, 0);
        let above = max(height_of(p) - max(ground.x, 0.0), 0.0);
        // It lies in banks that drift, and sends up wisps.
        let bank = ground_blotches(p + vec3f(g.ticks.x * 0.35, 0.0, g.ticks.x * 0.2), 0.015625);
        let wisp = ground_blotches(p - vec3f(g.ticks.x * 0.2, g.ticks.x * 0.1, 0.0), 0.125);
        let tall = 1.2 + 9.0 * bank * bank + 3.0 * wisp;
        let mist = thick * smoothstep(0.25, 0.75, bank * 0.75 + wisp * 0.25) * exp(-above / tall)
            * smoothstep(1.0, 7.0, t);
        let k = pow(u, 1.0) * 4.0;
        let j = min(i32(k), 3);
        let open = mix(land[j], land[j + 1], fract(k)) * plant_shade_quick(p);
        let lit = mix(1.0, open, shades.lamp.w);
        var lamp = from_sun;
        var other = from_moon;
        if (shades.which.x > 0.5) { lamp = from_moon; other = from_sun; }
        let all = lamp * lit * shafts + other + from_sky;
        let density = mist + dust * exp(-above / 60.0);
        let hides = 1.0 - exp(-density * step);
        // What shines onto dust is all it adds: dust itself hides nothing.
        sum += through * (all * hides + lamp * lit * dust * step * exp(-above / 60.0 - t / 70.0) * g.look[11].w * told_dust);
        through *= 1.0 - hides * (mist / max(density, 1.0e-6));
    }
    let mist_light = min(sum + halos(dir, reach), vec3f(30.0));
    out.air = vec4f(spray.rgb + mist_light * mix(1.0, spray.a, 0.5), through * spray.a);
    return out;
}

// Averages squares of 4 by 4, but not across the edges of things.
@fragment
fn fs_smooth(in: SkyOut) -> Mist {
    var out: Mist;
    let size = vec2i(textureDimensions(air_drawn));
    let full = vec2i(textureDimensions(scene));
    let px = vec2i(in.clip.xy);
    let own = textureLoad(scene, min(px * 2, full - 1), 0).a;
    var air = vec4f(0.0);
    var corner = 0.0;
    var all = 0.0;
    for (var y = -2; y < 2; y++) {
        for (var x = -2; x < 2; x++) {
            let at = clamp(px + vec2i(x, y), vec2i(0), size - 1);
            let a = textureLoad(scene, min(at * 2, full - 1), 0).a;
            let w = exp(-abs(a - own) / (0.08 * own + 0.0004)) + 1.0e-3;
            air += textureLoad(air_drawn, at, 0) * w;
            corner += textureLoad(corners_drawn, at, 0).r * w;
            all += w;
        }
    }
    out.air = air / all;
    out.corners = vec4f(corner / all);
    return out;
}

// The great glow belongs to sunrise and sunset. While the sun stands higher
// its glare is held back, before the glow is worked out: a small bright sun in
// a sky that keeps its colours, and not a white hole.
fn high_sun(c: vec3f) -> vec3f {
    const CALM = 0.40; // brightness up to which nothing changes
    const ROOM = 0.58; // all that is brighter is fitted into this much above it
    let s = dot(normalize(-g.center.xyz), g.sun.xyz);
    // Nothing to some 8 degrees up, full from 18. From orbit it does not apply.
    let held = g.look[8].w * smoothstep(0.14, 0.31, s) * (1.0 - smoothstep(2.0e4, 2.0e5, g.misc.x));
    let light = weigh(c);
    if (held <= 0.0 || light <= CALM) { return c; }
    let over = light - CALM;
    let kept = CALM + over / (1.0 + over / ROOM);
    return c / light * mix(light, kept, held);
}

// Lays them over the scene.
@fragment
fn fs_whole(in: SkyOut) -> @location(0) vec4f {
    let seen = textureLoad(scene, vec2i(in.clip.xy), 0);
    let uv = in.clip.xy / vec2f(textureDimensions(scene));
    // (On the way into a cave the mist from outside ends, and there its own begins.)
    let inside = g.drifts[0].w;
    let air = mix(textureSampleLevel(air_drawn, evenly, uv, 0.0), vec4f(0.0, 0.0, 0.0, 1.0), select(inside, 1.0 - smoothstep(0.98, 1.0, inside), inside > 0.98));
    let corner = textureSampleLevel(corners_drawn, evenly, uv, 0.0).r;
    return vec4f(high_sun(seen.rgb * corner * air.a + air.rgb), 1.0);
}

// ---- Small lamps: things near by that glow. See `Conditions::lights`.

fn lamp_light(rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
    return lamps_on(rel, n, wrap, true);
}

// `shaded`: whether anything can stand in the torch's way.
fn lamps_on(rel: vec3f, n: vec3f, wrap: f32, shaded: bool) -> vec3f {
    var sum = vec3f(0.0);
    let count = u32(g.sun_counts.z);
    for (var i = 0u; i < count; i++) {
        let to = g.lights[i * 2u].xyz - rel;
        let d2 = dot(to, to);
        let reach = g.lights[i * 2u].w;
        if (d2 > reach * reach) { continue; }
        let fades = 1.0 - d2 / (reach * reach);
        let falls = max((dot(n, to) / sqrt(d2 + 0.01) + wrap) / (1.0 + wrap), 0.0);
        if (falls <= 0.0) { continue; }
        // The last is the torch, if there is one, and throws shadows.
        var share = 1.0;
        if (shaded && i + 1u == count) { share = torch_share(rel, n, sqrt(d2)); }
        sum += g.lights[i * 2u + 1u].rgb * falls * share * fades * fades / (d2 + 1.5);
    }
    return sum;
}

// The glow that each hangs in the mist around itself.
fn halos(dir: vec3f, reach: f32) -> vec3f {
    var sum = vec3f(0.0);
    // (But for a torch in the hand: held beside the eye, its own would veil all.)
    let count = u32(g.sun_counts.z) - select(0u, 1u, shades.reach.w > 0.0);
    for (var i = 0u; i < count; i++) {
        let to = g.lights[i * 2u].xyz;
        let along = dot(to, dir);
        let miss = sqrt(max(dot(to, to) - along * along, 0.0)) + 0.35;
        // Light gathered along the way to `reach`, in closed form.
        let seen = (atan((reach - along) / miss) + atan(along / miss)) / miss;
        sum += g.lights[i * 2u + 1u].rgb * max(seen, 0.0) * 0.011 * exp(-miss / 5.0);
    }
    return sum * shades.reach.z;
}

// ---- What a lake in a cave does with their light.

// A net of light that wanders: what ripples gather and scatter. Its mean is 1.
fn net_of_light(on: vec3f, high: f32) -> f32 {
    let t = g.ticks.x;
    let fine = 0.03 + 0.012 * high;
    let one = lace(on + vec3f(0.19, 0.07, 0.13) * t, fine);
    let two = lace(on * 1.31 - vec3f(0.11, 0.16, 0.08) * t + 19.0, fine);
    return 0.35 + 0.65 * (one * two) / 0.21;
}

// The same net on the bed of shallow water under the sky, as many times as bright
// as flat water would leave it; its mean is 1. Close under the face it has not
// come together yet, and some metres down it has run apart again.
fn net_on_bed(still: vec3f, up: vec3f, to_eye: vec3f, deep: f32, pixel: f32) -> f32 {
    let sharp = 1.0 - smoothstep(0.10, 0.32, pixel);
    if (deep > 9.0 || deep < 0.05 || sharp <= 0.0) { return 1.0; }
    // Where the line of sight, bent at the face, meets the bed.
    let flat = to_eye - up * dot(to_eye, up);
    let on = still - flat * (deep * 0.75 / sqrt(max(1.0 - 0.56 * dot(flat, flat), 0.1)));
    let much = (1.0 - exp(-1.4 * deep * deep)) * exp(-deep / 4.0) * sharp;
    return mix(1.0, net_of_light(on, 0.0), much);
}

// The light that lamps throw at a place on the rock by way of the lake: each is
// asked for again where its image stands, as far under the water as it is over it.
fn thrown_up(rel: vec3f, n: vec3f) -> vec3f {
    if (g.lake.w <= 0.0) { return vec3f(0.0); }
    let up = normalize(-g.center.xyz);
    let high = dot(rel - g.lake.xyz, up);
    if (high < 0.03) { return vec3f(0.0); }
    var sum = vec3f(0.0);
    let count = u32(g.sun_counts.z);
    for (var i = 0u; i < count; i++) {
        let lamp = g.lights[i * 2u].xyz;
        let reach = g.lights[i * 2u].w;
        let over = dot(lamp - g.lake.xyz, up);
        if (over <= 0.0) { continue; }
        let to = lamp - up * (2.0 * over) - rel;
        let d2 = dot(to, to);
        if (d2 > reach * reach) { continue; }
        let far = sqrt(d2);
        let falls = max(dot(n, to) / far + 0.15, 0.0) / 1.15;
        let on = rel + to * (high / (high + over));
        let inside = 1.0 - smoothstep(0.86, 1.0, length(on - g.lake.xyz) / g.lake.w);
        if (falls * inside <= 0.0) { continue; }
        // What a still face throws back, more the lower the light comes in. An eye
        // used to the dark sees a net far better than so little light would let
        // one think (`cave-light.md`): so three times as much.
        let back = 0.04 + 0.96 * pow(1.0 - (high + over) / far, 5.0);
        var net = 1.0;
        if (i + 1u == count) { net = net_of_light(on, high); }
        let fades = 1.0 - d2 / (reach * reach);
        sum += g.lights[i * 2u + 1u].rgb * (falls * inside * min(3.0 * back, 1.0) * net * fades * fades / (d2 + 1.5));
    }
    return sum;
}

// The share of the sun's light that the sea throws up at a rock over it: the net
// that wanders under arches and along cliffs. Told from the rock: down to where
// the sun's image would lie, and there must be water (as the maps of the land have
// it, to some eight metres).
fn sun_off_water(rel: vec3f, n: vec3f, up: vec3f, high: f32, distance: f32) -> f32 {
    if (distance > 260.0 || high < 0.15 || high > 22.0 || shades.which.z <= 0.0) { return 0.0; }
    let s = dot(up, g.sun.xyz);
    if (s < 0.10) { return 0.0; }
    let down = normalize(g.sun.xyz - up * s) * sqrt(1.0 - s * s) - up * s;
    let falls = dot(n, down);
    if (falls <= 0.0) { return 0.0; }
    let on = rel + down * (high / s);
    let land = land_at(on, 0);
    // (The sea counts as nought on them.)
    if (land.y <= 0.0 || land.x > 0.3) { return 0.0; }
    let back = min(3.0 * (0.02 + 0.98 * pow(1.0 - s, 5.0)), 1.0);
    let sharp = (1.0 - exp(-1.5 * high * high)) * (1.0 - smoothstep(90.0, 260.0, distance));
    return falls * back * mix(1.0, net_of_light(on, high), sharp) * exp(-high / 10.0);
}

// The room as the lake mirrors it: its walls are taken for a dome as wide as the
// lake and lit by the same lamps.
fn room_in_water(rel: vec3f, way: vec3f) -> vec3f {
    let up = normalize(-g.center.xyz);
    let off = rel - g.lake.xyz;
    let rises = max(dot(way, up), 0.02);
    // Measured so that the dome is a ball of 1.
    let wide = 1.0 / (1.12 * g.lake.w);
    let tall = 1.0 / (0.75 * g.lake.w);
    let a = (way - up * dot(way, up)) * wide + up * (rises * tall);
    let b = (off - up * dot(off, up)) * wide;
    let aa = dot(a, a);
    let ab = dot(a, b);
    let t = (-ab + sqrt(max(ab * ab + aa * (1.0 - dot(b, b)), 0.0))) / aa;
    let hit = rel + way * t;
    let inward = normalize(g.lake.xyz - hit);
    let rock = vec3f(0.115, 0.098, 0.078) * (0.55 + 0.9 * ground_blotches(hit, 0.25));
    // (The dome lies behind the real walls: these must not shade it.)
    return rock * lamps_on(hit, inward, 0.35, false);
}

// The face of the water from under it. Whatever is over it lies in a round window
// as wide as 97 degrees, for light bends as it leaves (by 1.33); past its rim the
// face is a mirror and shows the dark below. The ripples tear both.
fn water_from_below(rel: vec3f, n: vec3f, to_eye: vec3f, around: vec3f, deep: f32) -> vec3f {
    let way = -to_eye;
    let c = max(dot(way, n), 0.0);
    let k = 1.0 - 1.777 * (1.0 - c * c);
    let below = around * vec3f(0.012, 0.030, 0.036) + deep_air(reflect(way, n) * 30.0, deep) * 0.4;
    if (k <= 0.0) { return below; }
    let out_of_it = way * 1.333 + n * (sqrt(k) - 1.333 * c);
    var over = deep_air(out_of_it * 60.0, deep);
    if (g.lake.w > 0.0) { over += room_in_water(rel, out_of_it) + lamps_in_water(rel, out_of_it) * 0.5; }
    // Next to the rim more and more stays inside.
    let stays = 0.02 + 0.98 * pow(1.0 - min(sqrt(k), 1.0), 5.0);
    return mix(over, below, stays);
}

// And the lamps themselves, drawn out by the ripples.
fn lamps_in_water(rel: vec3f, way: vec3f) -> vec3f {
    var sum = vec3f(0.0);
    for (var i = 0u; i < u32(g.sun_counts.z); i++) {
        let to = g.lights[i * 2u].xyz - rel;
        let d2 = dot(to, to);
        let hits = max(dot(to, way) / sqrt(d2 + 0.0001), 0.0);
        sum += g.lights[i * 2u + 1u].rgb * ((pow(hits, 1400.0) * 0.9 + pow(hits, 160.0) * 0.12) / (1.0 + 0.02 * d2));
    }
    return sum;
}

// ---- The air of a cave.

// Whether the torch is seen from a place in the air: one look at its map.
fn torch_seen(rel: vec3f) -> f32 {
    let seen = shades.plants[3] * vec4f(rel, 1.0);
    if (shades.reach.w <= 0.0 || seen.w < 2.0 * TORCH_NEAR) { return 1.0; }
    let at = seen.xy / seen.w;
    if (max(abs(at.x), abs(at.y)) > 0.99) { return 1.0; }
    return textureSampleCompareLevel(plant_maps, plant_test, at * vec2f(0.5, -0.5) + 0.5, 3, seen.z / seen.w);
}

// The light that drops hang in the air on the way to `far`, and what they let
// through. A gram of them to a cubic metre takes a fifth of the light on each
// metre or so. They lie over warm water and stream off it; and whatever stands
// between them and the torch throws a shadow through them.
fn cave_air(dir: vec3f, far: f32, turn: f32, much: f32) -> vec4f {
    let reach = min(far, 42.0);
    let count = u32(g.sun_counts.z);
    var through = 1.0;
    var sum = vec3f(0.0);
    var before = 0.0;
    const STEPS = 16;
    for (var i = 1; i <= STEPS; i++) {
        let u = (f32(i) - 1.0 + turn) / f32(STEPS);
        let p = dir * (reach * u * u);
        let next = reach * pow(f32(i) / f32(STEPS), 2.0);
        let step = next - before;
        before = next;
        // (There is always a little dust.)
        var drops = g.damp.z + 0.003;
        if (g.lake.w > 0.0 && g.damp.y > 0.0) {
            let over = height_of(p) - g.drowned.z;
            let aside = length(p - g.lake.xyz) / g.lake.w;
            if (over > 0.0 && aside < 1.3) {
                let drift = vec3f(0.12, 0.05, 0.09) * g.ticks.x;
                let bank = ground_blotches(p + drift, 0.25) * 0.65 + ground_blotches(p * 1.0 - drift * 1.7, 1.0) * 0.35;
                let tall = 0.25 + 2.2 * bank * bank;
                drops += g.damp.y * smoothstep(0.30, 0.68, bank) * exp(-over / tall) * (1.0 - smoothstep(0.9, 1.3, aside));
            }
        }
        let density = 0.20 * drops * much;
        if (density <= 1.0e-5) { continue; }
        let hides = 1.0 - exp(-density * step);
        var light = vec3f(0.0);
        for (var k = 0u; k < count; k++) {
            let to = g.lights[k * 2u].xyz - p;
            let reaches = g.lights[k * 2u].w;
            let d2 = dot(to, to);
            if (d2 > reaches * reaches) { continue; }
            let fades = 1.0 - d2 / (reaches * reaches);
            var share = 1.0;
            if (k + 1u == count) { share = torch_seen(p); }
            // (Drops throw light on, more than back.)
            let c = dot(dir, to) / sqrt(d2 + 0.0001);
            light += g.lights[k * 2u + 1u].rgb * (share * fades * fades / (d2 + 1.5) * (0.06 + onwards(c, 0.45)));
        }
        sum += through * hides * light * 2.2;
        through *= 1.0 - hides;
    }
    return vec4f(min(sum + halos(dir, reach), vec3f(30.0)), through);
}
