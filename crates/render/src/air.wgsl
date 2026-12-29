// The air. Joined to `planet.wgsl`. The formulas are those of air.rs, which
// explains and tests them; its numbers arrive in `g.air` and `g.day`.
//
// What it costs: a few steps along the line of sight, each a handful of sums.
// No pictures are looked up. The sky takes 14 steps, the ground 2 near by and 5 far away.

// The sun's strength, on the scale where sunlit white paper is about 2.
const SUN_STRENGTH = 7.0;
const SKY_STEPS = 14;
// Light scattered more than once is bluer. The same as in air.rs.
const AGAIN = vec3f(0.0127, 0.0239, 0.0446);

/// Which way a flat face looks, from how a place on it changes between
/// neighbouring dots. A face seen on its edge, or one smaller than a dot, does
/// not say: dividing by its nought would give "not a number", which the glow then
/// spreads to a black square on the screen. Then it is `otherwise`.
fn facet(at: vec3f, otherwise: vec3f) -> vec3f {
    let n = cross(dpdx(at), dpdy(at));
    let most = max(max(abs(n.x), abs(n.y)), abs(n.z));
    // (Turned about, so that what is no number fails too.)
    if (!(most > 1.0e-30)) {
        return otherwise;
    }
    return normalize(n / most);
}

struct Veil {
    light: vec3f,   // what the air adds
    through: vec3f, // how much of what lies behind is left
};

// Sunlight and sky light on level ground, for `s`, the sine of the sun's height.
struct Day {
    sun: vec3f,
    sky: vec3f,
};

fn day_at(s: f32) -> Day {
    let x = select(0.3 * (1.0 - sqrt(clamp(-s / 0.35, 0.0, 1.0))), 0.3 + 0.7 * sqrt(clamp(s, 0.0, 1.0)), s >= 0.0) * 31.0;
    let i = min(u32(x), 30u);
    let f = x - f32(i);
    // Under the ash of a volcano the day is dim and brown, and the sun, if
    // it shows at all, is a red disc. Told for the camera's place alone.
    let ash = g.ticks.z * (1.0 - smoothstep(8.0e3, 2.5e4, g.misc.x));
    // Under the cap of a great column no sun comes through: noon is night.
    let dark = under_the_cap();
    return Day(
        mix(g.day[i].rgb, g.day[i + 1u].rgb, f) * mix(vec3f(1.0), vec3f(0.34, 0.29, 0.24), ash) * (1.0 - 0.97 * dark),
        mix(g.day[i + 32u].rgb, g.day[i + 33u].rgb, f) * SUN_STRENGTH / 3.1416 * g.air_tint.rgb
            * mix(vec3f(1.0), vec3f(0.15, 0.085, 0.045), ash) * (1.0 - 0.93 * dark),
    );
}

// How much air lies along a ray towards the sun, for a layer that thins over
// `thins` metres. `r` is the distance from the planet's centre.
fn air_along(thins: f32, r: f32, up: f32) -> f32 {
    let c = sqrt(1.5708 * r / thins);
    let rising = exp(min((g.center.w - r) / thins, 12.0)) * c / ((c - 1.0) * abs(up) + 1.0);
    if (up >= 0.0) { return rising; }
    let low = r * sqrt(max(1.0 - up * up, 0.0));
    let deepest = 2.0 * exp(min((g.center.w - low) / thins, 12.0)) * sqrt(1.5708 * low / thins);
    return max(deepest - rising, rising);
}

// Share of the ozone, a layer high up, that lies above a height.
fn ozone_above(high: f32) -> f32 {
    let x = clamp((high - g.air[2].z) / g.air[2].w, -1.0, 1.0);
    return 0.5 - x * (1.0 - 0.5 * abs(x));
}

// How much of that layer a ray towards the sun meets.
fn ozone_along(r: f32, up: f32) -> f32 {
    let low = r * sqrt(max(1.0 - up * up, 0.0));
    let above = ozone_above(r - g.center.w);
    let met = select(2.0 * ozone_above(low - g.center.w) - above, above, up >= 0.0);
    let flat = low / (g.center.w + g.air[2].z);
    return met / sqrt(max(1.0 - flat * flat, g.air[2].w / g.center.w));
}

// Share of sunlight that arrives at a distance `r` from the planet's centre.
fn sun_through(r: f32, up: f32) -> vec3f {
    return exp(-g.air[0].rgb * air_along(g.air[0].w, r, up)
        - g.air[1].rgb * ozone_along(r, up)
        - g.air[2].x * 1.1 * air_along(g.air[1].w, r, up));
}

// The air along a line of sight that starts at `origin` (from the planet's
// centre) and ends after `reach`.
fn air_seen(origin: vec3f, dir: vec3f, reach: f32, steps: i32) -> Veil {
    var out: Veil;
    out.light = vec3f(0.0);
    out.through = vec3f(1.0);
    if (g.skip.y > 0.0) { return out; }
    let span = ball_span(origin, dir, g.center.w + 7.0 * g.air[0].w);
    let t0 = max(span.x, 0.0);
    let t1 = min(span.y, reach);
    if (span.x > span.y || t1 <= t0) { return out; }
    let c = dot(dir, g.sun.xyz);
    let ahead = g.air[2].y;
    let round = 0.0597 * (1.0 + c * c);
    let spread = 1.0 + ahead * ahead - 2.0 * ahead * c;
    let forward = 0.0796 * (1.0 - ahead * ahead) / (spread * sqrt(spread));
    let inside = span.x < 0.0;
    var lost = vec3f(0.0);
    var before = 0.0;
    for (var i = 1; i <= steps; i++) {
        var u = f32(i) / f32(steps);
        // Steps crowd where the air is thickest: near an eye within it, near
        // the ground for an eye above it.
        if (inside) { u = u * u; } else if (reach < span.y) { u = 1.0 - (1.0 - u) * (1.0 - u); }
        let step = (u - before) * (t1 - t0);
        let p = origin + dir * (t0 + (u + before) * 0.5 * (t1 - t0));
        before = u;
        let far = length(p);
        let high = max(far - g.center.w, 0.0);
        let thin = exp(-high / g.air[0].w) / g.air[0].w;
        let dust = exp(-high / g.air[1].w) / g.air[1].w * g.air[2].x;
        let layer = max(1.0 - abs(high - g.air[2].z) / g.air[2].w, 0.0) / g.air[2].w;
        let away = (g.air[0].rgb * thin + g.air[1].rgb * layer + dust * 1.1) * step;
        let direct = sun_through(max(far, g.center.w), dot(p, g.sun.xyz) / far);
        let again = pow(direct, vec3f(0.45)) * AGAIN;
        out.light += (g.air[0].rgb * thin * (direct * round + again) + (direct * forward + again) * dust)
            * exp(-lost - away * 0.5) * step;
        lost += away;
    }
    out.through = exp(-lost);
    // At night the air has a faint light of its own.
    out.light = out.light * SUN_STRENGTH * daylight * g.air_tint.rgb + g.look[4].rgb * (1.0 - out.through.b);
    return out;
}

// The haze that lies on the ground, seen along `dir`: lit by sun and sky,
// brighter towards the sun.
fn haze_color(up: vec3f, dir: vec3f) -> vec3f {
    let day = day_at(dot(up, g.sun.xyz));
    let c = max(dot(dir, g.sun.xyz), 0.0);
    let towards = 0.055 + 0.16 * pow(c, 6.0) + 0.45 * pow(c, 48.0);
    return told((g.look[0].rgb * day.sun * towards + day.sky * 0.80) * daylight, 0.0, dir, up)
        + night_glow(0.0, up) + shade_hue(g.look[1].rgb) * g.moon.w * 0.03 * (1.0 - smoothstep(-0.1, 0.05, dot(up, g.sun.xyz)));
}
