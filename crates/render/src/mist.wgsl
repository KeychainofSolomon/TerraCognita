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
            sum += through * hides * (sun * lit + sky);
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
    if ((much <= 0.0 && g.sprays[2].w <= 0.0) || g.misc.x > 12000.0) { return out; }

    let dir = normalize(in.dir);
    daylight = sun_share(vec3f(0.0));
    let up = normalize(-g.center.xyz);
    let s = dot(up, g.sun.xyz);
    let hour = hour_of(s);
    let light = lamps_at(up, cloud_light(-g.center.xyz, up, g.misc.x));
    let c_sun = dot(dir, g.sun.xyz);
    let c_moon = dot(dir, g.moon.xyz);
    let from_sun = light.sun * (onwards(c_sun, 0.62) * 0.75 + 0.03);
    let from_moon = light.moon * (onwards(c_moon, 0.62) * 0.9 + 0.05);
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
        sum += through * (all * hides + lamp * lit * dust * step * exp(-above / 60.0 - t / 70.0) * g.look[11].w * 24.0);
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
    // (Deep in a cave there is no mist, and no sunbeam in it.)
    let air = mix(textureSampleLevel(air_drawn, evenly, uv, 0.0), vec4f(0.0, 0.0, 0.0, 1.0), g.drifts[0].w);
    let corner = textureSampleLevel(corners_drawn, evenly, uv, 0.0).r;
    return vec4f(high_sun(seen.rgb * corner * air.a + air.rgb), 1.0);
}

// ---- Small lamps: things near by that glow. See `Conditions::lights`.

fn lamp_light(rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
    var sum = vec3f(0.0);
    for (var i = 0u; i < u32(g.sun_counts.z); i++) {
        let to = g.lights[i * 2u].xyz - rel;
        let d2 = dot(to, to);
        let reach = g.lights[i * 2u].w;
        if (d2 > reach * reach) { continue; }
        let fades = 1.0 - d2 / (reach * reach);
        sum += g.lights[i * 2u + 1u].rgb * max((dot(n, to) / sqrt(d2 + 0.01) + wrap) / (1.0 + wrap), 0.0) * fades * fades / (d2 + 1.5);
    }
    return sum;
}

// The glow that each hangs in the mist around itself.
fn halos(dir: vec3f, reach: f32) -> vec3f {
    var sum = vec3f(0.0);
    for (var i = 0u; i < u32(g.sun_counts.z); i++) {
        let to = g.lights[i * 2u].xyz;
        let along = dot(to, dir);
        let miss = sqrt(max(dot(to, to) - along * along, 0.0)) + 0.35;
        // Light gathered along the way to `reach`, in closed form.
        let seen = (atan((reach - along) / miss) + atan(along / miss)) / miss;
        sum += g.lights[i * 2u + 1u].rgb * max(seen, 0.0) * 0.011 * exp(-miss / 5.0);
    }
    return sum * shades.reach.z;
}
