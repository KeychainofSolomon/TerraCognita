// Clouds as painted sheets. Joined to `planet.wgsl`.
//
// Three thin sheets lie above each other: low heaps, a middle deck, and a high
// veil. Each is a soft drawing, not a body, and the view meets each just once.
// So there are no steps that could show as bands, and nothing to hide with
// dots. Because the sheets lie at different heights they slide past each other
// as one moves, and that reads as depth.
//
// Where cloud is, and how thick, is not decided here: the weather map says.
// Belts, fronts and storms are those of weather.wgsl.
//
// What it costs: for each sheet, two looks at the map and some eight at noise.

// A number from 0 to 1 for a cell of a grid, by whole numbers only. Decimal
// sums may be put in another order by a graphics card's driver, and then two
// neighbouring cells disagree about the corner they share: that showed as slabs
// of cloud with straight edges. Whole numbers come out the same on every card.
// (After Jarzynski and Olano, "Hash Functions for GPU Rendering", 2020.)
fn cell_chance(cell: vec3i) -> f32 {
    var v = bitcast<vec3u>(cell) * 1664525u + 1013904223u;
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    v ^= v >> vec3u(16u);
    v.x += v.y * v.z;
    return f32(v.x >> 8u) / 16777216.0;
}

// Soft random blotches, about one unit across, from 0 to 1: as `blotches` in
// planet.wgsl, but safe from the above.
fn puffs(p: vec3f) -> f32 {
    let whole = floor(p);
    let i = vec3i(whole);
    let f = p - whole;
    let u = f * f * (3.0 - 2.0 * f);
    let x00 = mix(cell_chance(i), cell_chance(i + vec3i(1, 0, 0)), u.x);
    let x10 = mix(cell_chance(i + vec3i(0, 1, 0)), cell_chance(i + vec3i(1, 1, 0)), u.x);
    let x01 = mix(cell_chance(i + vec3i(0, 0, 1)), cell_chance(i + vec3i(1, 0, 1)), u.x);
    let x11 = mix(cell_chance(i + vec3i(0, 1, 1)), cell_chance(i + vec3i(1, 1, 1)), u.x);
    return mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z);
}

struct Sheet {
    height: f32,  // metres above the sea
    size: f32,    // width of its lumps, in metres
    hides: f32,   // how much its thickest parts hide
    stretch: f32, // above 1: drawn out into streaks
};
const SHEETS = array<Sheet, 3>(
    Sheet(1700.0, 1100.0, 0.96, 1.0),
    Sheet(3900.0, 3200.0, 0.80, 1.5),
    Sheet(8800.0, 21000.0, 0.42, 3.2),
);

// Where the weather ends is the world's own: `world_weather_top()` in gravity.wgsl.

// Height of a sheet above the sea, as seen by an eye at height `eye`. Cloud
// forms at a height above the ground, not above the sea: over a plateau the
// sheets ride up. They are squeezed under the top of the weather, so the low
// one rises nearly as much as the ground and the veil hardly, and none ever
// crosses another. The ground is that under the camera, broadly taken (see
// `WeatherView::lift`, handed over in `g.sun_counts.w`); from far above no one
// place counts, and none is taken.
fn sheet_height(base: f32, eye: f32) -> f32 {
    // The sheets' own heights are Earth's; on another world they stand as
    // much higher or lower as all its air does.
    let own = base * world_reach();
    let lift = min(g.sun_counts.w, world_weather_top() * 0.75) * (1.0 - smoothstep(2.0e4, 2.0e5, eye));
    return own + lift * (1.0 - own / world_weather_top());
}

// Lumps in lumps, about 0.5 on average. What is smaller than `foot`, the size
// of a pixel out there, is left out and its average taken.
fn lumps(p: vec3f, size: f32, foot: f32, fine: bool) -> f32 {
    var sum = 0.5;
    var wide = size * 5.0;
    var share = 0.30;
    let layers = select(3, 5, fine);
    for (var i = 0; i < layers; i++) {
        let shows = 1.0 - smoothstep(0.22, 0.60, foot / wide);
        if (shows <= 0.0) { break; }
        sum += (puffs(p / wide + f32(i) * 7.3) - 0.5) * share * shows;
        wide *= select(0.43, 0.20, i == 0);
        share = select(share * 0.52, 0.62, i == 0);
    }
    return sum;
}

fn clouds(origin: vec3f, dir: vec3f, reach: f32) -> vec4f {
    if (g.skip.x > 0.0) { return vec4f(0.0); }
    var sheets = SHEETS;
    let eye = length(origin) - g.center.w;
    let sun = g.sun.xyz;
    let towards = max(dot(dir, sun), 0.0);
    // Nearest first: upwards from the ground, downwards from above.
    let falling = dot(dir, origin) < 0.0 && eye > sheet_height(sheets[0].height, eye);
    var light = vec3f(0.0);
    var through = 1.0;
    for (var k = 0; k < 3; k++) {
        var s = sheets[select(k, 2 - k, falling)];
        s.height = sheet_height(s.height, eye);
        let span = ball_span(origin, dir, g.center.w + s.height);
        if (span.x > span.y) { continue; }
        let t = select(span.y, span.x, span.x > 0.0);
        if (t <= 0.0 || t >= reach) { continue; }
        let p = origin + dir * t;
        let up = p / length(p);
        let map = weather_read(up);
        // Where it rains hard the two lower sheets are closed, and dark from below.
        let heavy = smoothstep(0.10, 0.75, map.w * min(g.fall.x, 1.0));
        // Low heaps need thick cloud; the veil runs ahead of it and lies thin.
        var amount = map.x * mix(0.46, 1.0, map.y);
        if (s.stretch > 1.0) { amount = map.x * mix(0.50, 0.84, map.y); }
        // Fair weather is seldom an empty sky: between the masses drift loose
        // heaps and a thin veil, more here than there, too small for the map.
        // From orbit they are left out, as they would only grey the lands.
        // (Seldom, and not everywhere at once: with a least amount on all three
        // sheets together no hour of any day had an open sky.)
        let here_and_there = puffs(up * 34.0 + f32(k) * 9.0 + g.heights.y * 40.0);
        let loose = (0.08 + 0.38 * smoothstep(0.25, 0.85, here_and_there))
            * min(g.sun_counts.y, 1.3) * select(1.0, 0.45, g.fall.y == 1.0) * (1.0 - smoothstep(2.0e4, 2.0e5, eye));
        amount = max(amount, loose);
        // The weather tells how much of the sky is covered, by all three sheets
        // together. If each covered that much, half a sky of cloud would be
        // nearly a whole one. (Not from orbit, where one sheet hides the next.)
        amount = mix(1.0 - sqrt(1.0 - min(amount, 1.0)), amount, max(heavy, smoothstep(2.0e4, 2.0e5, eye)));
        // Under a volcano's ash and gas the weather's clouds change, as has
        // been measured (docs/research/ash-and-clouds.md): what it sends up
        // gives a cloud many more and smaller drops, so cloud that is there
        // is brighter, closes up and lasts; and after eruptions rich in ash
        // there is more thin ice cloud high up, the ash being what ice forms on.
        let ashen = ash_above(p - origin);
        if (ashen > 0.0) {
            if (s.stretch > 2.0) {
                // The high veil: only below where the plume itself stands.
                let stands = length(g.vent.xyz - g.center.xyz) - g.center.w + g.vent_more.z;
                amount = max(amount, 0.5 * ashen * g.vent_more.w * step(s.height, stands));
            } else {
                amount = min(amount * (1.0 + 0.6 * ashen), 1.0);
            }
        }
        if (amount < 0.02) { continue; }

        // Each sheet goes with the wind at its own height: the way that
        // wind has carried it is summed frame by frame (`drifts`). Streaks
        // run from west to east.
        let east = normalize(cross(vec3f(0.0, 1.0, 0.0), up) + vec3f(1.0e-4, 0.0, 0.0));
        var q = p - g.drifts[select(k, 2 - k, falling)].xyz;
        q -= east * dot(q, east) * (1.0 - 1.0 / s.stretch);
        let slant = max(abs(dot(dir, up)), 0.03);
        let foot = t * g.misc.y * 2.0 / sqrt(slant);
        // Bent by wide, slow noise, so that no lump is round.
        let bend = (puffs(q / (s.size * 1.6) + 31.0) - 0.5) * s.size * 0.7;
        q += east * bend + cross(up, east) * bend;
        let n = lumps(q, s.size, foot, true);
        let edge = 0.5 + (0.5 - amount) * 0.66;
        // Where the lumps are too small to be seen, half a sky of cloud must
        // look half covered, and not turn from none to full.
        let blur = 0.24 * smoothstep(0.15, 0.60, foot / s.size);
        var d = smoothstep(edge - 0.10 - blur, edge + 0.17 + blur, n) * smoothstep(0.02, 0.20, amount);
        // No hard line where a mountain stands in the sheet, and none where
        // the eye passes through it.
        d *= smoothstep(0.0, 1200.0, reach - t) * smoothstep(30.0, 500.0, abs(eye - s.height));
        if (s.stretch < 2.0) { d = max(d, heavy * smoothstep(0.0, 1200.0, reach - t) * smoothstep(30.0, 500.0, abs(eye - s.height))); }
        if (d <= 0.004) { continue; }

        // Light, as a painter sets it: bright on the side where the cloud
        // thins towards the sun, dark in the middle of its belly.
        let level = normalize(sun - up * dot(sun, up) + east * 1.0e-3);
        let here = lumps(q, s.size, foot, false);
        let beyond = lumps(q + level * s.size * 0.22, s.size, foot, false);
        let lit = clamp(0.55 + 3.4 * (here - beyond), 0.0, 1.25);
        let belly = smoothstep(edge + 0.02, edge + 0.30, n) * mix(0.35, 1.0, map.y) * s.hides;
        // Up here the sun rises earlier and sets later than on the ground.
        let day = day_at(dot(up, sun) + 0.03);
        // By a low sun the told sky lays its warm colour over their bright sides.
        let hour = hour_of(dot(up, sun));
        let blush = g.look[11].rgb / weigh(g.look[11].rgb);
        // A plume that stands over the cloud takes its sun, as it takes the land's;
        // and cloud with many small drops throws more of the light back.
        let sunlight = g.look[0].rgb * day.sun * daylight * smoke_shade(p - origin) * (1.0 + 0.25 * ashen)
            * mix(vec3f(1.0), blush, 0.45 * g.look[8].w * (hour.y + 0.10 * hour.x));
        // High in the day a cloud is white, whatever gold lies on the land.
        let plain = mix(sunlight, weigh(sunlight) * vec3f(1.03, 1.0, 0.97), 0.55 * g.look[8].w * hour.x);
        let skylight = told(day.sky * daylight, 0.75, dir, up);
        var color: vec3f;
        if (eye < s.height) {
            let rim = (1.0 - belly) * (0.30 * pow(towards, 6.0) + 0.55 * pow(towards, 40.0));
            color = plain * (0.07 + 0.30 * lit * (1.0 - 0.72 * belly) + rim) + skylight * (0.62 - 0.30 * belly);
        } else {
            // Seen from above, thick cloud stands high and bright, thin cloud lies low.
            color = (plain * (0.10 + 0.32 * lit) + skylight * 0.45) * mix(0.62, 1.0, smoothstep(0.0, 0.7, map.y));
        }
        // Torn undersides, so that a closed sky is not a blank one.
        if (eye < s.height) { color *= 1.0 - heavy * (0.58 + 0.34 * smoothstep(0.42, 0.66, n)); }
        let night = 1.0 - smoothstep(-0.12, 0.10, dot(up, sun));
        color += shade_hue(g.look[1].rgb) * night * g.moon.w * 0.10 * (1.0 - 0.8 * heavy) + night_glow(0.35, up) * 1.1 * (1.0 - 0.5 * heavy);
        // Before a moon a thin cloud shines, and a thick one has a bright rim.
        if (night > 0.0 && eye < s.height && g.look[9].w > 0.0) {
            color += moonglow(dir) * night * (1.4 - 1.2 * belly) * (1.0 - heavy);
        }
        // Far cloud sinks into the haze.
        if (eye < 2.0e4) {
            let veil = air_seen(origin, dir, t, 3);
            color = color * veil.through + told(veil.light, 0.12, dir, normalize(origin));
        }
        // Rain cloud lets no star through.
        let hides = d * mix(s.hides, 1.0, heavy);
        light += color * hides * through;
        through *= 1.0 - hides;
        if (through < 0.03) { break; }
    }
    return vec4f(light, 1.0 - through);
}
