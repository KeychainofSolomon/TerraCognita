// What falls from the clouds: rain, snow, and lightning. Joined to `planet.wgsl`.
//
// Where it falls is not decided here: the weather map says how hard, in its
// last channel (see weather.wgsl). Whether it is rain or snow follows from how
// warm it is at the camera. The same rain is told at three distances: single
// drops near the eye, a grey curtain further off, and wet ground below.

const RAIN_FALLS = 9.0;  // m/s, on Earth: see `world_falls` in gravity.wgsl
const SNOW_FALLS = 1.3;
const RAIN_CLOUD = 3000.0; // rain falls from about this height
const ASH_FALLS = 0.9;
const ASH = vec3f(0.19, 0.18, 0.17); // the colour of ash that lies

// Ash from a volcano. It is told for the place of the camera alone, so from
// high up it is let go: a whole world must not turn grey.
fn ash_near() -> vec2f {
    return g.ticks.zw * (1.0 - smoothstep(8.0e3, 2.5e4, g.misc.x));
}

// How hard it falls over a place, from 0 to 1. Within a wet region it falls in
// showers some kilometres wide; in the heart of a storm everywhere.
fn falls_at(up: vec3f) -> f32 {
    if (g.fall.x <= 0.0) { return 0.0; }
    let much = weather_read(up).w;
    if (much <= 0.0) { return 0.0; }
    let p = up * (g.center.w / 7000.0) + g.heights.y * 90.0;
    let shower = smoothstep(0.38, 0.66, blotches(p) * 0.7 + blotches(p * 2.7 + 9.0) * 0.3);
    return clamp(much * mix(shower, 1.0, smoothstep(0.55, 0.95, much)) * g.fall.x, 0.0, 1.0);
}

// 0 for rain, 1 for snow, between them for sleet.
fn snowy() -> f32 {
    return 1.0 - smoothstep(-0.5, 2.0, g.fall.z);
}

// ---- What has fallen stays.
//
// Ground is not dry the moment a shower has passed, nor snow gone when it
// stops falling. The map of what has fallen answers one question four
// times over: of all that fell here, how much would be left now if it went
// in so many hours (`LASTS`)? How many hours it takes here follows from
// what takes it: warmth, wind and sun dry the wet, and thaw melts the snow.
// The numbers are those of `lingers.rs`, and a test there holds the two
// together.

// Hours to dry at ten degrees in still air under cloud; the degrees that
// halve it; the wind in m/s that halves it; the share full sun takes off.
const DRIES = vec4f(12.0, 10.0, 4.0, 0.6);
// Hours to melt at one degree; hours that snow lies in frost.
const MELTS = vec2f(48.0, 960.0);
// Hours of hard rain that wet the ground through, and of hard snow that
// cover it.
const SOAKS = vec2f(0.5, 3.0);
// The four numbers of hours that the map answers for.
const LASTS = vec4f(1.5, 6.0, 30.0, 300.0);

fn dries_in(warmth: f32, wind: f32, sun: f32) -> f32 {
    if (warmth <= 0.0) { return MELTS.y; }
    return DRIES.x * exp2(-(warmth - DRIES.y) / DRIES.y) / (1.0 + max(wind, 0.0) / DRIES.z)
        * (1.0 - DRIES.w * clamp(sun, 0.0, 1.0));
}

fn melts_in(warmth: f32) -> f32 {
    if (warmth <= 0.0) { return MELTS.y; }
    return min(MELTS.x / warmth, MELTS.y);
}

// Hours of hard fall that are left of all that fell, if it goes in `lasts`
// hours: read between the map's four answers.
fn left_of(past: vec4f, lasts: f32) -> f32 {
    var share = past.x;
    if (lasts > LASTS.z) {
        share = mix(past.z, past.w, clamp(log(lasts / LASTS.z) / log(LASTS.w / LASTS.z), 0.0, 1.0));
    } else if (lasts > LASTS.y) {
        share = mix(past.y, past.z, log(lasts / LASTS.y) / log(LASTS.z / LASTS.y));
    } else if (lasts > LASTS.x) {
        share = mix(past.x, past.y, log(lasts / LASTS.x) / log(LASTS.y / LASTS.x));
    }
    return share * lasts;
}

// What has fallen over a place: the map's four answers. A weather that was asked
// for has been so for as long as anyone remembers.
fn past_read(up: vec3f) -> vec4f {
    let across = atan2(-up.z, up.x) / 6.2831853;
    let down = 0.5 - asin(clamp(up.y, -1.0, 1.0)) / 3.1415927;
    let own = textureSampleLevel(weather_past, weather_look, vec2f(across, down), 0.0);
    if (g.fall.y < 0.5 || g.fall.y > 4.5) { return own; }
    let near = dot(up, normalize(-g.center.xyz));
    return mix(own, vec4f(weather_read(up).w), smoothstep(0.9988, 0.9997, near));
}

// What lies on the ground at a place: x how wet it is, y how much snow
// lies, each from 0 to 1. `falls` is how hard it falls there now.
fn lies_at(up: vec3f, falls: f32) -> vec2f {
    if (g.fall.x <= 0.0) { return vec2f(0.0); }
    let past = past_read(up) * g.fall.x;
    let snow = snowy();
    if (falls <= 0.0 && max(max(past.x, past.y), max(past.z, past.w)) <= 0.002) { return vec2f(0.0); }
    let weather = weather_read(up);
    // The sun dries only where it shines: by day, between the clouds.
    let sun = smoothstep(0.0, 0.3, dot(up, g.sun.xyz)) * (1.0 - weather.x);
    let wet = 1.0 - exp(-left_of(past, dries_in(g.fall.z, weather.z * 40.0, sun)) / SOAKS.x);
    let lain = 1.0 - exp(-left_of(past, melts_in(g.fall.z)) / SOAKS.y);
    return vec2f(max(falls, wet) * (1.0 - snow), max(falls, lain) * snow);
}

// Light on what falls: from the whole sky, dimmed by the clouds above it.
fn grey_light(up: vec3f, dir: vec3f) -> vec3f {
    let day = day_at(dot(up, g.sun.xyz));
    let low = 1.0 - smoothstep(-0.10, 0.05, dot(up, g.sun.xyz));
    return (g.look[0].rgb * day.sun * 0.030 + day.sky * 0.26) * daylight
        + g.look[4].rgb * 1.5 + g.look[1].rgb * g.moon.w * 0.06 * low;
}

// Rain and snow along a line of sight, as a curtain: its light, already
// weighed, and how much it hides.
fn rain_curtain(dir: vec3f, reach: f32) -> vec4f {
    if (g.fall.x <= 0.0 || g.misc.x > 9000.0) { return vec4f(0.0); }
    let from_center = -g.center.xyz;
    // Steps that grow with distance.
    var before = 0.0;
    var thick = 0.0;
    for (var i = 0; i < 6; i++) {
        let after = min(320.0 * pow(2.35, f32(i)), reach);
        if (after <= before) { break; }
        let p = from_center + dir * (before + after) * 0.5;
        let far = length(p);
        // Rain hangs from the clouds; above them there is none.
        let below = 1.0 - smoothstep(RAIN_CLOUD * 0.75, RAIN_CLOUD * 1.25, far - g.center.w);
        if (below > 0.0) { thick += falls_at(p / far) * below * (after - before); }
        before = after;
    }
    let hides = (1.0 - exp(-thick / mix(6500.0, 1500.0, snowy()))) * 0.94;
    if (hides <= 0.0) { return vec4f(0.0); }
    let up = normalize(from_center);
    return vec4f(grey_light(up, dir) * mix(1.0, 1.35, snowy()) * hides, hides);
}

const LAVA = vec3f(13.0, 2.9, 0.35); // the light of molten rock

// One stretch of smoke along a straight middle line, for a line of sight.
// `start` is from the camera. Its section is `wide` at the start and grows by
// `grows` for each metre along; it is `flat` times less high than wide.
// `thins` says how fast it gets thinner as it spreads; `fades` is how thin it
// already is at the start and at the end, each from 0 to 1.
// x of the result: how much of it lies in the way, in metres of thick smoke.
// y: how much of that is on the side the sun shines on. z: how far along the
// middle line the smoke that is seen lies, taken over all of it.
fn smoke_stretch(dir: vec3f, reach: f32, start: vec3f, axis: vec3f, long: f32, wide: f32, grows: f32,
                 flat: f32, up: vec3f, thins: f32, fades: vec2f, drift: vec3f) -> vec3f {
    if (long <= 0.0) { return vec3f(0.0); }
    let along = dot(dir, axis);
    let s = clamp((dot(axis, -start) - along * dot(dir, -start)) / max(1.0 - along * along, 1.0e-4), 0.0, long);
    let nearest = dot(start + axis * s, dir);
    let here = wide + grows * s;
    let miss = length(start + axis * s - dir * nearest);
    if (nearest < -2.7 * here || nearest - 2.7 * here > reach || miss > 2.7 * here) { return vec3f(0.0, 0.0, s); }
    var thick = 0.0;
    var lit = 0.0;
    var weighed = 0.0;
    var seen = 1.0;
    let span = 2.5 * here;
    var where_sum = 0.0;
    // How many of its own billows' lengths the smoke has gone.
    let churn = length(drift) / (0.75 * wide);
    for (var i = 0; i < 10; i++) {
        let t = nearest + ((f32(i) + 0.5) / 10.0 * 2.0 - 1.0) * span;
        if (t < 0.0 || t > reach) { continue; }
        let p = dir * t - start;
        let a = dot(p, axis);
        // A little past either end, so that stretches join without a seam.
        if (a < -0.5 * wide || a > long + 0.5 * here) { continue; }
        let r = wide + grows * clamp(a, 0.0, long);
        // No plume keeps to a line: gusts push it about, slowly, and by up
        // to its own width. So its middle wanders.
        let along_it = (start - g.vent.xyz + axis * a) / (5.0 * r) + g.ticks.x * 0.004;
        let sway = (vec3f(blotches(along_it), blotches(along_it + 5.3), blotches(along_it + 9.1)) - 0.5) * r * 1.1;
        let off = p - axis * a - (sway - axis * dot(sway, axis));
        let rise = dot(off, up);
        let side = length(off - up * rise);
        let d = sqrt(side * side + rise * rise * flat * flat) / r;
        if (d > 1.5) { continue; }
        // Smoke is no tube: it is heaps of billows, large with smaller ones
        // on them, and its edge is where a billow ends. They go with it.
        let q = (p + start - g.vent.xyz - drift) / (0.75 * r);
        let rough = smoke_heaps(q, churn);
        let billows = clamp(0.5 + (rough - 0.5) * 2.8, 0.0, 1.0);
        // A billow reaches out, the gap beside it reaches in.
        let body = (1.0 - smoothstep(0.45, 0.95, d + (0.5 - billows) * 0.8)) * (0.55 + 0.9 * billows);
        // In a gap between billows there is nothing to light.
        if (body <= 0.0) { continue; }
        let end = mix(fades.x, 1.0, smoothstep(0.0, 0.25, a / long)) * mix(1.0, fades.y, smoothstep(0.35, 1.0, a / long));
        let piece = body * pow(wide / r, thins) * end * span / 5.0;
        thick += piece;
        where_sum += piece * clamp(a, 0.0, long);
        // The side towards the sun is bright, the far side and the underside
        // dim; and a billow is dark in the cleft behind its neighbour.
        let behind = (q + g.sun.xyz * 0.8);
        let theirs = smoke_heaps(behind, churn);
        let clefts = clamp(0.5 + (rough - theirs) * 4.5, 0.0, 1.0);
        let face = 0.5 + 0.5 * dot(off / max(length(off), 1.0), g.sun.xyz);
        lit += piece * seen * (0.6 * clefts + 0.4 * face) * (0.6 + 0.8 * billows);
        weighed += piece * seen;
        seen *= exp(-piece / 45.0);
    }
    if (thick > 0.0) { return vec3f(thick, thick * lit / max(weighed, 1.0e-3), where_sum / thick); }
    return vec3f(0.0, 0.0, s);
}

// The billows of smoke, large with smaller ones on them. The large ones are
// carried along whole; the smaller roll and re-form on them as they go, the
// smallest fastest, as eddies do: an eddy turns over in the time the flow
// takes to pass its own size. `churn` counts the large billows' lengths gone.
fn smoke_heaps(q: vec3f, churn: f32) -> f32 {
    return 0.58 * blotches(q)
        + 0.28 * blotches(q * 2.3 + 7.0 + vec3f(0.36, -0.48, 0.80) * (0.6 * churn))
        + 0.14 * blotches(q * 5.1 + 13.0 + vec3f(-0.64, 0.60, -0.48) * (1.4 * churn));
}

// The heaps of a cloud of ash, large with smaller ones on them.
fn ash_heaps(q: vec3f) -> f32 {
    return 0.60 * blotches(q * 0.3) + 0.29 * blotches(q * 0.8 + 7.0) + 0.11 * blotches(q * 2.2 + 13.0);
}

// The cap of a great column: a lens of cloud lying level, thick in its
// middle where the column pushes a dome up through it, thin at its rim,
// heaped above and ragged below. Its thickness along a line of sight, and
// how much of that is lit.
//
// What gives such a cloud its look is not its outline but its skin: heap
// beside heap like a cauliflower, each bright on its sunward side and dark
// in the cleft behind. So the light is that of the skin that is seen first,
// and each place asks whether the heap towards the sun stands higher.
fn smoke_cap(dir: vec3f, reach: f32, middle: vec3f, up: vec3f, deep: f32, wide: f32, drift: vec3f) -> vec2f {
    // The stretch of the line that passes through the ball around it.
    let along = dot(middle, dir);
    let miss2 = dot(middle, middle) - along * along;
    let ball = 1.15 * wide;
    if (miss2 > ball * ball) { return vec2f(0.0); }
    let half = sqrt(ball * ball - miss2);
    var t0 = max(along - half, 0.0);
    var t1 = min(along + half, reach);
    // And of that, what lies between its floor and its roof. Both follow
    // the round of the world: a cap is hundreds of kilometres wide, and
    // over that width the ground falls away by tens.
    let eye = -g.center.xyz;
    let level = length(middle + eye);
    let outer = ball_span(eye, dir, level + 2.6 * deep);
    if (outer.x > outer.y) { return vec2f(0.0); }
    t0 = max(t0, outer.x);
    t1 = min(t1, outer.y);
    let inner = ball_span(eye, dir, level - 1.4 * deep);
    if (inner.x <= inner.y && inner.y > 0.0) {
        if (inner.x > t0) { t1 = min(t1, inner.x); } else { t0 = max(t0, inner.y); }
    }
    if (t1 <= t0) { return vec2f(0.0); }
    let step = (t1 - t0) / 20.0;
    let sun = g.sun.xyz;
    var thick = 0.0;
    var lit = 0.0;
    var weighed = 0.0;
    var seen = 1.0;
    for (var i = 0; i < 20; i++) {
        let p = dir * (t0 + (f32(i) + 0.5) * step) - middle;
        let out_there = p + middle + eye;
        let rise = length(out_there) - level;
        let flat = p - up * dot(p, up);
        let q = (p + middle - g.vent.xyz - drift) / (0.5 * deep);
        let rough = ash_heaps(q);
        // Its rim is lobed, and each lobe is heaped.
        let d = level * acos(clamp(dot(out_there / length(out_there), up), -1.0, 1.0)) / (wide * (0.8 + 0.4 * blotches(flat / (0.6 * wide) + 3.0))) + (0.5 - rough) * 0.22;
        if (d > 1.0) { continue; }
        // Thinning to the rim; a dome over the column.
        let lens = sqrt(1.0 - max(d, 0.0) * max(d, 0.0));
        let roof = deep * (0.25 + 0.75 * lens) * (0.3 + 1.4 * rough) + 1.4 * deep * exp(-d * d * 40.0);
        let floor = -deep * (0.2 + 0.8 * lens) * (0.3 + 1.4 * blotches(q * 0.8 + 21.0));
        let inside = smoothstep(floor - 0.1 * deep, floor + 0.1 * deep, rise) * (1.0 - smoothstep(roof - 0.15 * deep, roof + 0.03 * deep, rise));
        if (inside <= 0.0) { continue; }
        let piece = inside * (0.4 + 0.6 * lens) * step * 0.12;
        thick += piece;
        // Does the heap towards the sun stand higher than this place?
        let clefts = clamp(0.5 + (rough - ash_heaps(q + sun * 1.6)) * 4.0, 0.0, 1.0);
        let out = normalize(up * (rise / deep) + flat / wide);
        let face = 0.5 + 0.5 * dot(out, sun);
        lit += piece * seen * (0.7 * clefts + 0.3 * face) * (0.55 + 0.9 * rough);
        weighed += piece * seen;
        seen *= exp(-piece / 45.0);
    }
    return vec2f(thick, thick * lit / max(weighed, 1.0e-3));
}

// How fast the plume leaves the vent, in m/s. Steam drifts up at a few
// metres a second; an eruption shoots. A great one climbs its whole height
// in a few minutes.
fn plume_rises() -> f32 {
    return mix(5.0, 45.0 + 0.006 * g.vent_more.z, g.vent_more.w);
}

// Metres from the plume's middle to its edge where it leaves the vent. A
// great column is hundreds of metres thick there.
fn plume_foot() -> f32 {
    return max(max(abs(g.vent.w) * 0.5, 25.0), 0.012 * g.vent_more.z * g.vent_more.w);
}

// The shares of its height at which the plume's bow is bent.
const PLUME_SHARES = array<f32, 5>(0.0, 0.22, 0.48, 0.76, 1.0);

// The bow of the plume as five points from the vent to its top: it climbs
// steeply at first and flatter as it slows, the wind pushing it along.
fn plume_knots() -> array<vec3f, 5> {
    let vent = g.vent.xyz;
    let up = normalize(vent - g.center.xyz);
    let rises = plume_rises();
    // The wind at the volcano: at its foot, and at the height the plume
    // reaches. They differ in strength and in course, and the plume goes
    // with each on its way up: that bows it and turns it.
    let wind_low = g.vent_wind.xyz - up * dot(g.vent_wind.xyz, up);
    let wind = g.vent_high.xyz - up * dot(g.vent_high.xyz, up);
    let high = g.vent_more.z;
    var knots: array<vec3f, 5>;
    knots[0] = vent;
    for (var k = 0; k < 4; k++) {
        let from_high = PLUME_SHARES[k] * high;
        let to_high = PLUME_SHARES[k + 1] * high;
        // It slows as it climbs, so the wind has ever more time to push it;
        // and the wind is that of the height it is passing.
        let part = 0.5 * (from_high + to_high) / high;
        let climbs = rises * mix(1.0, 0.35, part);
        let here = mix(wind_low, wind, sqrt(part));
        let push = here * ((to_high - from_high) / climbs);
        knots[k + 1] = knots[k] + up * (to_high - from_high)
            + push * min(1.0, 1.2 * (to_high - from_high) / max(length(push), 1.0));
    }
    return knots;
}

// The middle of the plume at a share of its height, from the camera, and in
// w the metres from there to its edge.
fn plume_at(share: f32) -> vec4f {
    let knots = plume_knots();
    let t = clamp(share, 0.0, 1.0);
    var k = 0;
    for (var j = 1; j < 4; j++) {
        if (t > PLUME_SHARES[j]) { k = j; }
    }
    let within = (t - PLUME_SHARES[k]) / (PLUME_SHARES[k + 1] - PLUME_SHARES[k]);
    return vec4f(mix(knots[k], knots[k + 1], within), plume_foot() + 0.17 * t * g.vent_more.z);
}

// The parts of a plume above its bow, told once: the drawing reads them, and
// so does its shadow.
struct Plume {
    top: vec3f,     // the top of the bow, from the camera
    up: vec3f,
    lee: vec3f,     // the way the wind at its height blows
    blows: f32,     // and how hard, in m/s
    // A great column's flat cloud: its middle and the tongue's, and metres
    // from the tongue's middle to where the veil carried on from it ends.
    cap: vec3f,
    tongue: vec3f,
    veil: f32,
    // A lesser plume's smoke, carried off from its top: how wide it starts.
    trail: f32,
}

fn plume_parts() -> Plume {
    var out: Plume;
    let knots = plume_knots();
    out.top = knots[4];
    out.up = normalize(g.vent.xyz - g.center.xyz);
    let wind = g.vent_high.xyz - out.up * dot(g.vent_high.xyz, out.up);
    out.blows = length(wind);
    out.lee = wind / max(out.blows, 1.0e-3);
    let high = g.vent_more.z;
    let crown = g.vent_high.w;
    // The wind pushes the cap off its middle, the more the harder it blows.
    let off = out.lee * crown * 0.55 * min(out.blows / 25.0, 1.0);
    let reach_out = min(g.vent_wind.w, 1.2 * crown) * min(out.blows / 15.0, 1.0);
    out.cap = out.top - out.up * (0.2 * high) + off;
    out.tongue = out.top - out.up * (0.22 * high) + off + out.lee * reach_out;
    // What the wind has had time to carry further than the tongue.
    out.veil = max(g.vent_wind.w - reach_out - crown, 0.0);
    let foot = plume_foot();
    out.trail = 0.9 * (foot + 0.17 * high + (0.9 * foot + 0.12 * high) * g.vent_more.w);
    return out;
}

// Where a lesser plume's trail bends: metres along it before the bend (all
// of it if there is none); how wide it is there; how much thinner than at
// its start, as it has spread; and 1 if it bends, else 0.
fn trail_bend(wide: f32) -> vec4f {
    let all = g.vent_wind.w;
    let turned = g.vent_was.w;
    if (turned <= 0.0 || turned >= all) { return vec4f(all, wide, 1.0, 0.0); }
    let there = wide + 0.13 * turned;
    return vec4f(turned, there, pow(wide / there, 1.5), 1.0);
}

// How flat the veil of a great column lies: so many times as wide as deep.
fn veil_flat() -> f32 {
    return 0.6 * g.vent_high.w / max(0.07 * g.vent_more.z, 1.0);
}

// How much the smoke along a line dims what lies behind, for the thickness
// that the line passes through: one rule for the eye's line and the sun's.
fn smoke_dims(thick: f32) -> f32 {
    return exp(-thick * g.vent_more.x / mix(170.0, 110.0, g.vent_more.w));
}

// What smoke does to the colour of light that comes through it, given how
// much of it comes through: it takes the blue first and the red last, so a
// sun or a moon behind smoke is orange and then red, and the light under it
// is the colour of copper. Steam takes all colours alike.
fn smoke_reddens(through: f32) -> vec3f {
    let t = clamp(through, 0.0, 1.0);
    return pow(vec3f(t), mix(vec3f(1.0), vec3f(0.7, 1.15, 2.4), g.vent_more.w));
}

// What one level sheet of the plume adds to the thickness along the sun's
// way down to a place: a lens `wide` across and `deep` thick about `middle`.
// `to` is the place, from the camera, and `way` leads from it to the light.
fn lens_shades(to: vec3f, way: vec3f, up: vec3f, middle: vec3f, wide: f32, deep: f32) -> f32 {
    let steep = max(dot(way, up), 0.1);
    let t = dot(middle - to, up) / steep;
    if (t <= 0.0) { return 0.0; }
    let off = to + way * t - middle;
    let d = length(off - up * dot(off, up)) / wide;
    if (d >= 1.0) { return 0.0; }
    let lens = sqrt(1.0 - d * d);
    // As `smoke_cap` fills it: between a floor and a roof that both swell
    // to the middle, thinner to the rim.
    return 0.12 * (0.4 + 0.6 * lens) * deep * (0.45 + 1.55 * lens) / steep;
}

// The same for a stretch of smoke along `axis` from `start`: `wide` at its
// start and wider by `grows` a metre, `flat` times as wide as deep.
fn stretch_shades(to: vec3f, sun: vec3f, start: vec3f, axis: vec3f, long: f32, wide: f32, grows: f32,
                  flat: f32, thins: f32, fades: vec2f) -> f32 {
    if (long <= 0.0) { return 0.0; }
    // Where the sun's way and the stretch pass each other nearest.
    let w = to - start;
    let b = dot(sun, axis);
    let lies = max(1.0 - b * b, 1.0e-3);
    let s = clamp((dot(w, axis) - b * dot(w, sun)) / lies, 0.0, long);
    let t = dot(start + axis * s - to, sun);
    if (t <= 0.0) { return 0.0; }
    let r = wide + grows * s;
    let miss = to + sun * t - (start + axis * s);
    let d = length(miss) / r;
    if (d >= 1.0) { return 0.0; }
    let body = 1.0 - smoothstep(0.45, 0.95, d);
    let end = mix(fades.x, 1.0, smoothstep(0.0, 0.25, s / long)) * mix(1.0, fades.y, smoothstep(0.35, 1.0, s / long));
    let chord = 2.0 * r / flat * sqrt(1.0 - d * d) / sqrt(lies);
    return body * pow(wide / r, thins) * end * chord;
}

// How much smoke lies between a place and a light, as thickness: from the
// shapes of the plume's parts, without their billows; the ground is taken
// as level about the volcano. `to` is the place, from the camera, and `way`
// leads from it to the light.
fn smoke_between(to: vec3f, way: vec3f) -> f32 {
    if (g.vent_more.x <= 0.0 || g.skip.w > 0.0) { return 0.0; }
    let high = g.vent_more.z;
    let crown = g.vent_high.w;
    // Nothing of it is near: the common case, and told before anything of
    // the plume is worked out. This is asked for every pixel of ground and
    // at every step through the clouds.
    let up = normalize(g.vent.xyz - g.center.xyz);
    let aside = to - g.vent.xyz;
    if (length(aside - up * dot(aside, up)) > 2.5 * crown + g.vent_wind.w + 3.0 * high + 4000.0) { return 0.0; }
    if (dot(way, up) <= 0.0) { return 0.0; }
    let parts = plume_parts();
    let ash = g.vent_more.w;
    let foot = plume_foot();
    var thick = 0.0;
    let knots = plume_knots();
    for (var k = 0; k < 4; k++) {
        let from_high = PLUME_SHARES[k] * high;
        let long = length(knots[k + 1] - knots[k]);
        thick += stretch_shades(to, way, knots[k], (knots[k + 1] - knots[k]) / long, long, foot + 0.17 * from_high,
            0.17 * (PLUME_SHARES[k + 1] * high - from_high) / long, 1.0, mix(0.8, 0.2, ash), vec2f(1.0, 1.0));
    }
    if (crown > 0.0) {
        thick += lens_shades(to, way, parts.up, parts.cap, crown, 0.14 * high);
        if (parts.blows > 0.3) {
            thick += 0.6 * lens_shades(to, way, parts.up, parts.tongue, 1.15 * crown, 0.09 * high);
            thick += 0.5 * stretch_shades(to, way, parts.tongue, parts.lee, parts.veil, 0.6 * crown, 0.10, veil_flat(), 1.5, vec2f(0.0, 0.0));
        }
    } else if (parts.blows > 0.3 && g.vent_wind.w > 0.0) {
        let bend = trail_bend(parts.trail);
        thick += 0.6 * stretch_shades(to, way, parts.top, parts.lee, bend.x, parts.trail, 0.13, mix(3.0, 5.5, ash), 1.5, vec2f(1.0, bend.w));
        if (bend.w > 0.0) {
            thick += 0.6 * bend.z * stretch_shades(to, way, parts.top + parts.lee * bend.x, g.vent_was.xyz, g.vent_wind.w - bend.x, bend.y, 0.13, mix(3.0, 5.5, ash), 1.5, vec2f(1.0, 0.0));
        }
    }
    return thick;
}

// How much of the sun's light the plume over a place lets through, from 0
// to 1: its shadow on the world.
fn smoke_shade(to: vec3f) -> f32 {
    return smoke_dims(smoke_between(to, g.sun.xyz));
}

// How much of a volcano's fine ash and gas hangs over a place, from 0 to 1,
// by day and by night: what the weather's clouds under it are changed by.
// Ash counts in full; a plume of steam and gas for a third.
fn ash_above(to: vec3f) -> f32 {
    if (g.vent_more.x <= 0.0) { return 0.0; }
    let up = normalize(to - g.center.xyz);
    return (1.0 - smoke_dims(smoke_between(to, up))) * mix(0.33, 1.0, g.vent_more.w);
}

// The plume over a volcano, along a line of sight: its light, already
// weighed, and how much it hides.
//
// As it is with real ones. Hot gas and ash rise because they are lighter
// than the air, mixing air in and widening as they go, until they are no
// lighter than the air around them: that height follows from how much rock
// comes out each second (see `Mount::column`). All the while the wind
// pushes them along, so the plume climbs in a bow, steep at first and
// flatter as it slows: the way downwind goes with the height to the power
// of three halves. At its height it stops rising and is carried off level,
// spreading sideways far more than up and down, thinning to a veil. A weak
// plume in a strong wind lies over from the vent on; a strong one stands
// nearly straight and spreads at its top.
fn smoke(dir: vec3f, reach: f32) -> vec4f {
    let much = g.vent_more.x;
    if (much <= 0.0 || g.skip.w > 0.0) { return vec4f(0.0); }
    let vent = g.vent.xyz;
    let up = normalize(vent - g.center.xyz);
    let ash = g.vent_more.w;
    let rises = plume_rises();
    // The wind at the height the plume reaches carries off what it brings up.
    let wind = g.vent_high.xyz - up * dot(g.vent_high.xyz, up);
    let blows = length(wind);
    let lee = wind / max(blows, 1.0e-3);
    let high = g.vent_more.z;
    let crown = g.vent_high.w;
    let foot = plume_foot();
    let time = g.ticks.x;
    var sum = vec3f(0.0);
    // How much of the smoke that is seen the fire below lights: each part
    // by how high over the vent it hangs.
    var fired = 0.0;
    // The bow, in four straight pieces.
    let knots = plume_knots();
    var from_high = 0.0;
    var a = vent;
    for (var k = 0; k < 4; k++) {
        let to_high = PLUME_SHARES[k + 1] * high;
        let b = knots[k + 1];
        let long = length(b - a);
        let axis = (b - a) / long;
        let wide = foot + 0.17 * from_high;
        // At its top an eruption's column spreads into a cap.
        let grows = (0.17 * (to_high - from_high) + select(0.0, 0.9 * foot + 0.12 * high, k == 3 && crown <= 0.0) * ash) / long;
        let piece = smoke_stretch(dir, reach, a, axis, long, wide, grows, 1.0, up, mix(0.8, 0.2, ash),
            vec2f(1.0, 1.0), axis * (time * rises * 0.5));
        sum += vec3f(piece.xy, 0.0);
        fired += piece.x * exp(-(from_high + piece.z) / (4.0 * foot));
        from_high = to_high;
        a = b;
    }
    // Where a great column can rise no further it spreads flat to all sides,
    // into the wind too: the cap of the mushroom, many times as wide as the
    // column. The wind pushes it off its middle, the more the harder it blows.
    let parts = plume_parts();
    if (crown > 0.0) {
        let cap = smoke_cap(dir, reach, parts.cap, up, 0.14 * high, crown, lee * (time * blows * 0.2));
        sum += vec3f(cap, 0.0);
        // Downwind the cap is drawn out into a long, thinner tongue.
        if (blows > 0.3) {
            let tongue = smoke_cap(dir, reach, parts.tongue, up, 0.09 * high, 1.15 * crown,
                lee * (time * blows * 0.2) + 40.0);
            sum += vec3f(tongue, 0.0) * 0.6;
            // And from the tongue the wind carries it on, for as long as
            // the column has stood: a veil, wide and shallow, ever thinner.
            let veil = smoke_stretch(dir, reach, parts.tongue, lee, parts.veil, 0.6 * crown, 0.10,
                veil_flat(), up, 1.5, vec2f(0.0, 0.0), lee * (time * blows * 0.5));
            sum += vec3f(veil.xy, 0.0) * 0.5;
        }
    }
    // What the wind carries off from its top: wide, shallow, and soon a veil.
    if (blows > 0.3 && g.vent_wind.w > 0.0 && crown <= 0.0) {
        // Seen from the side, a cloud that spreads thins by as much as it
        // widens: the same smoke over more room.
        // It fans out as it goes, far wider than it is deep, and is a veil
        // long before it ends.
        // The smoke of the last hours lies the way the wind blows now; what
        // is older lies the way the wind went that carried it. So a long
        // trail has a bend.
        let bend = trail_bend(parts.trail);
        let piece = smoke_stretch(dir, reach, a, lee, bend.x, parts.trail, 0.13,
            mix(3.0, 5.5, ash), up, 1.5, vec2f(1.0, bend.w), lee * (time * blows * 0.5));
        sum += vec3f(piece.xy, 0.0) * 0.6;
        if (bend.w > 0.0) {
            let rest = smoke_stretch(dir, reach, a + lee * bend.x, g.vent_was.xyz, g.vent_wind.w - bend.x, bend.y, 0.13,
                mix(3.0, 5.5, ash), up, 1.5, vec2f(1.0, 0.0), g.vent_was.xyz * (time * blows * 0.5));
            sum += vec3f(rest.xy, 0.0) * 0.6 * bend.z;
        }
    }
    let hides = (1.0 - smoke_dims(sum.x)) * 0.96;
    if (hides <= 0.0) { return vec4f(0.0); }
    let here = normalize(-g.center.xyz);
    let sunny = sum.y / max(sum.x, 1.0e-3);
    var light = grey_light(here, dir) * mix(vec3f(3.4), vec3f(0.20, 0.18, 0.165), ash) * mix(0.22, 1.9, sunny);
    // Lit from below by the fire.
    // (A glow below nought is a fire's: flames under the smoke, and no
    // molten rock: `lava_floor` shows none.)
    light += LAVA * abs(g.vent_more.y) * 0.03 * fired / max(sum.x, 1.0e-3);
    // The air between the eye and the plume pales it as it pales the
    // mountain under it: mist low down, and the blue of distance.
    let away = max(dot(vent + up * (0.5 * high), dir), 0.0);
    if (away > 2000.0) {
        let h0 = max(g.misc.x - g.look[7].w, 0.0) / MIST_HEIGHT;
        let h1 = max(length(dir * away - g.center.xyz) - g.center.w - g.look[7].w, 0.0) / MIST_HEIGHT;
        var density = exp(-h0);
        if (abs(h1 - h0) > 0.001) { density = (exp(-h0) - exp(-h1)) / (h1 - h0); }
        let mist = 1.0 - exp(-away * max(density, 0.0) / 26000.0 * g.look[0].w);
        light = mix(light, haze_color(here, dir), mist * 0.92);
        let veil = air_seen(-g.center.xyz, dir, away, 3);
        light = light * veil.through + told(veil.light, 0.0, dir, here);
    }
    return vec4f(light * hides, hides);
}

// Molten rock in a volcano's crater. A lake of it (the width is above 0): a
// dark skin in plates that drift, fire in the seams between them, and
// brightest along the shore where the skin is torn. Or a mound of stiff
// lava (the width is below 0): dark blocks, with fire deep in a few cracks.
fn lava_floor(color: vec3f, rel: vec3f, still: vec3f) -> vec3f {
    let glow = g.vent_more.y;
    let wide = abs(g.vent.w);
    if (glow <= 0.0 || wide <= 0.0) { return color; }
    let up = normalize(g.vent.xyz - g.center.xyz);
    let there = rel - g.vent.xyz;
    let high = dot(there, up);
    let off = length(there - up * high) / wide;
    let slow = g.ticks.x * 0.008;
    if (g.vent.w > 0.0) {
        if (off > 1.0 || abs(high) > 0.15 * wide + 6.0) { return color; }
        let share = 1.0 - smoothstep(0.94, 1.0, off);
        let plates = abs(ground_blotches(still + slow, 0.03125) - 0.5) + 0.35 * abs(ground_blotches(still - slow + 17.0, 0.125) - 0.5);
        let seams = 1.0 - smoothstep(0.012, 0.035 + 0.05 * glow, plates);
        let shore = smoothstep(0.80, 0.97, off + 0.12 * (ground_blotches(still, 0.0625) - 0.5)) * 0.6;
        let skin = mix(color, vec3f(0.014, 0.011, 0.010), share);
        return skin + LAVA * max(seams, shore) * share * (0.15 + 0.5 * glow);
    }
    if (off > 1.0 || abs(high) > wide) { return color; }
    let share = 1.0 - smoothstep(0.7, 1.0, off);
    let blocks = abs(ground_blotches(still, 0.125) - 0.5) + 0.5 * abs(ground_blotches(still + 31.0, 0.5) - 0.5);
    let cracks = (1.0 - smoothstep(0.004, 0.012 + 0.03 * glow, blocks)) * smoothstep(0.35, 0.6, ground_blotches(still + slow + 5.0, 0.03125));
    return mix(color, color * 0.45, share) + LAVA * cracks * share * 0.35 * glow;
}

// How far under the cap of a great column the eye stands, from 0 to 1.
fn under_the_cap() -> f32 {
    let crown = g.vent_high.w;
    if (crown <= 0.0 || g.vent_more.x <= 0.0) { return 0.0; }
    let up = normalize(g.vent.xyz - g.center.xyz);
    let high = dot(g.vent.xyz, up);
    // Not for an eye above it.
    if (high + 0.8 * g.vent_more.z < 0.0) { return 0.0; }
    let aside = length(g.vent.xyz - up * high);
    return 1.0 - smoothstep(0.7, 1.0, aside / crown);
}

// An eye below the weather sees the clouds before a volcano's plume, which
// stands far higher than they do; one above them sees the plume first.
fn under_the_clouds() -> bool {
    return g.misc.x < 9000.0;
}

// What molten rock gives off by how hot it is, from 0 to 1: nothing, then
// dull red, orange, yellow, and far brighter the hotter.
fn lava_fire(heat: f32) -> vec3f {
    let red = vec3f(0.60, 0.035, 0.004);
    let orange = vec3f(1.0, 0.27, 0.03);
    let yellow = vec3f(1.0, 0.70, 0.26);
    let hue = mix(mix(red, orange, smoothstep(0.35, 0.65, heat)), yellow, smoothstep(0.72, 1.0, heat));
    return hue * heat * heat * heat;
}

// What lava shows when it is drawn out along one level direction: how
// bright its open fire is (x), how far a spot is from a seam between
// plates (y), and the backs and troughs of its ropes (z). `runs` is how
// far along that direction it runs, with its sign; `state` as below.
fn lava_drawn(still: vec3f, axis: vec3f, runs: f32, lean: f32, state: f32) -> vec3f {
    // (From the ground's own marks, and not from the camera, with which it would slide.)
    let along = dot(g.anchor.xyz + still, axis);
    // Drawn out four times along the flow.
    let drawn = still - axis * along * 0.75 * lean;
    // Bent into swirls: a slow waviness moves every spot aside.
    let aside = vec3f(ground_blotches(drawn, 0.11) - 0.5, 0.0, ground_blotches(drawn + 31.0, 0.11) - 0.5);
    let bent = drawn + aside * 5.0;
    // Open fire: bands that slide downhill, and the first rags of skin.
    let moved = bent - axis * runs * g.ticks.x * 0.07 * 0.25 * lean;
    let bands = 0.55 * ground_blotches(moved, 0.30) + 0.30 * ground_blotches(moved + 7.0, 0.9)
        + 0.15 * ground_blotches(moved - 3.0, 2.6);
    let rags = smoothstep(0.56, 0.70, ground_blotches(moved + 11.0, 1.3)) * (1.0 - smoothstep(0.86, 1.0, state));
    // Plates, long ones broken into shorter, that creep while what is
    // under them is hot.
    let creep = axis * runs * g.ticks.x * 0.0015 * smoothstep(0.45, 0.80, state) * lean;
    let plates = abs(ground_blotches(bent - creep, 0.0625) - 0.5)
        + 0.40 * abs(ground_blotches(bent - creep + 17.0, 0.25) - 0.5)
        + 0.12 * abs(ground_blotches(bent + 5.0, 1.5) - 0.5);
    // Ropes: folds across the flow, a wide set carrying a fine one some
    // five times as close, both bowed by the same waviness.
    let bow = (ground_blotches(still, 0.22) - 0.5) * 9.0;
    let lay = along + bow;
    let ropes = 0.5 + 0.30 * sin(lay * 9.0) + 0.20 * sin(lay * 45.0 + 2.0 * bow);
    return vec3f((0.74 + 0.26 * bands) * (1.0 - 0.8 * rags), plates, ropes);
}

// Lava by its state, one number from its temperatures (1 to 0): open and
// all fire; then under a dark skin in plates with fire in the seams, which
// narrow and redden as it cools; then stone, nearly cold. One rule of fire
// and one pattern of plates serve all three, so each turns into the next
// without a jump. It asks only for the state, the place, which way is up
// and which way is downhill (`fall`: the part of the ground's normal that
// lies level, which points down the slope), not for what surface it is
// drawn on.
//
// Lava is thick: nothing on it is a round blot. Everything is drawn out
// along the way it runs, bent into swirls, and its skin is pushed into
// ropes that lie across the flow.
//
// The way it runs turns sharply at every crest and crease of the ground,
// and a pattern laid along it would tear there. So the pattern is laid
// twice, along two level directions that never change, and the two are
// mixed by how much of the flow goes along each. Where the flow turns
// right about, as over a crest, the mix is the same on both sides.
fn lava_glow(color: vec3f, state: f32, still: vec3f, up: vec3f, fall: vec3f) -> vec3f {
    if (state <= 0.004) { return color; }
    let open = smoothstep(0.76, 0.90, state);
    let cold = 1.0 - smoothstep(0.12, 0.45, state);

    // The way it runs, and how surely: on level ground it has no one way.
    let steep = length(fall);
    let lean = smoothstep(0.008, 0.05, steep);
    let down = fall / max(steep, 1.0e-5);
    var east = cross(vec3f(0.0, 1.0, 0.0), up);
    if (dot(east, east) < 1.0e-4) { east = cross(vec3f(1.0, 0.0, 0.0), up); }
    east = normalize(east);
    let north = cross(up, east);
    let by_east = dot(down, east);
    let by_north = dot(down, north);
    // Mostly the one laying or the other shows; only where the flow runs
    // nearly midway between the two are both seen at once, since two
    // layings seen through each other make bands that cross.
    let share = smoothstep(0.36, 0.64, by_east * by_east / max(by_east * by_east + by_north * by_north, 1.0e-6));
    let seen = mix(lava_drawn(still, north, by_north, lean, state), lava_drawn(still, east, by_east, lean, state), share);

    let bare = lava_fire(seen.x);
    let wide = smoothstep(0.10, 0.80, state);
    let seams = (1.0 - smoothstep(0.003 + 0.05 * wide, 0.010 + 0.22 * wide, seen.y)) * (1.0 - cold * cold);
    // Ropes come in patches, where the skin was pushed together.
    let roped = smoothstep(0.38, 0.62, ground_blotches(still + 41.0, 0.045));
    let ropes = mix(0.5, seen.z, roped);
    // The skin is darker than any cold rock while fire shows through it,
    // with a dull shine on the backs of its ropes; nearly cold, it is the
    // rock's own colour.
    let dark = vec3f(0.011, 0.010, 0.010) + vec3f(0.020, 0.019, 0.021) * ropes * ropes;
    let skin = mix(dark, color * (0.72 + 0.40 * ropes), cold);
    let crusted = skin * (1.0 - seams) + LAVA.r * 0.36 * lava_fire(clamp(state + 0.12, 0.0, 0.86)) * seams;

    return mix(crusted, LAVA.r * 0.24 * bare, open);
}

// All that hangs in the air along a line of sight: rain and snow, and over
// them the ash of a volcano, which is brown-grey and lets little light by.
// `plume`: the smoke of a volcano, which stands behind the rain that is near;
// nothing for an eye below the clouds, where it was laid in behind them already.
fn curtain(dir: vec3f, reach: f32, plume: vec4f) -> vec4f {
    var out = plume;
    let rain = rain_curtain(dir, reach);
    out = vec4f(out.rgb * (1.0 - rain.a) + rain.rgb, 1.0 - (1.0 - out.a) * (1.0 - rain.a));
    let ash = ash_near().x;
    if (ash > 0.0) {
        let veil = (1.0 - exp(-min(reach, 6.0e4) * ash / 2600.0)) * 0.93;
        let light = grey_light(normalize(-g.center.xyz), dir) * vec3f(0.26, 0.23, 0.20) * mix(1.0, 0.45, ash);
        out = vec4f(out.rgb * (1.0 - veil) + light * veil, 1.0 - (1.0 - out.a) * (1.0 - veil));
    }
    return out;
}

// Ash that lies: on what is flat first, in patches. Under plants hardly
// less: it drifts in, and bare soil left in every shadow looked like stains.
fn ashen(land: vec3f, rel: vec3f, still: vec3f, flat: f32) -> vec3f {
    let lies = ash_near().y;
    if (lies <= 0.0) { return land; }
    let open = overhead(rel, 4);
    let cover = smoothstep(0.10, 0.50, lies * 1.15 + ground_blotches(still, 0.5) * 0.30 - 0.12)
        * (0.35 + 0.65 * flat) * mix(0.85, 1.0, open);
    return mix(land, ASH * (0.8 + 0.4 * ground_blotches(still + 3.0, 2.0)), cover * 0.92);
}

// Ground where it rains: dark and wet, with puddles that mirror the sky.
// Where it snows, a thin cover on what is flat.
fn wet_ground(land: vec3f, rel: vec3f, still: vec3f, up: vec3f, flat: f32) -> vec3f {
    return ashen(wet_only(land, rel, still, up, flat), rel, still, flat);
}

// Metres of the snow that lies, more or less, by the wind: long drifts that
// lie along it with bare ground between, and more of it wherever something
// takes the wind off the ground.
//
// The drifts may not swim when the wind turns or the eye moves. So they are
// drawn along the three axes of the world, which stay where they are, and
// the wind says only how much of each is seen.
fn drifts(rel: vec3f, still: vec3f) -> f32 {
    let way = g.breeze.xyz / max(g.breeze.w, 0.01);
    var share = way * way;
    share = share * share;
    share /= share.x + share.y + share.z;
    var laid = 0.0;
    if (share.x > 0.04) { laid += share.x * long_blotches(still, vec3f(0.0625, 0.5, 0.5)); }
    if (share.y > 0.04) { laid += share.y * long_blotches(still, vec3f(0.5, 0.0625, 0.5)); }
    if (share.z > 0.04) { laid += share.z * long_blotches(still, vec3f(0.5, 0.5, 0.0625)); }
    let shelter = clamp(1.0 - length(wind_at(rel)) / g.breeze.w, 0.0, 1.0);
    return (laid - 0.5) * 2.2 - 0.42 + 0.8 * shelter;
}

fn wet_only(land: vec3f, rel: vec3f, still: vec3f, up: vec3f, flat: f32) -> vec3f {
    let lain = lies_at(up, falls_at(up));
    if (max(lain.x, lain.y) <= 0.0) { return land; }
    // Under trees it stays drier, and little snow comes down.
    let open = overhead(rel, 4);
    let wet = smoothstep(0.02, 0.30, lain.x) * mix(0.45, 1.0, open);
    // The wind heaps it (`lingers::heaps`).
    var drift = 0.0;
    let heaped = smoothstep(4.0, 13.0, g.breeze.w);
    if (heaped > 0.0 && lain.y > 0.0) { drift = drifts(rel, still) * heaped; }
    let lies = smoothstep(0.42, 0.62, lain.y * 0.95 + ground_blotches(still, 0.5) * 0.35 + drift) * step(0.001, lain.y) * mix(0.15, 1.0, open);
    return mix(land * (1.0 - 0.42 * wet), vec3f(0.62, 0.66, 0.70), lies * (0.25 + 0.75 * flat) * 0.92);
}

fn puddles(color: vec3f, rel: vec3f, still: vec3f, up: vec3f, to_eye: vec3f, flat: f32, distance: f32) -> vec3f {
    if (distance > 400.0) { return color; }
    let falls = falls_at(up);
    let lain = lies_at(up, falls);
    if (lain.x <= 0.0) { return color; }
    let wet = smoothstep(0.10, 0.45, lain.x);
    let lies = ground_blotches(still, 0.25) * 0.65 + ground_blotches(still + 7.0, 1.0) * 0.35;
    let pool = smoothstep(0.60, 0.66, lies) * flat * wet * (1.0 - smoothstep(150.0, 400.0, distance));
    if (pool <= 0.0) { return color; }
    // Rings where drops strike: one cell of ground, one ring at a time.
    let place = (g.anchor.xyz + still) * 4.0;
    let cell = floor(place);
    let r = random3(ground_cell(still, 0.25) + 40.0);
    let age = fract(g.ticks.x * (1.2 + r.x) + r.y);
    let away = length(place - cell - 0.5);
    // Only while it rains.
    let ring = smoothstep(0.10, 0.0, abs(away - age * 0.55)) * (1.0 - age) * (1.0 - smoothstep(12.0, 40.0, distance))
        * smoothstep(0.05, 0.25, falls);
    let slant = max(dot(up, to_eye), 0.04);
    let mirror = 0.08 + 0.80 * pow(1.0 - slant, 4.0);
    // Under trees a puddle mirrors leaves, not sky.
    let open = overhead(rel, 6);
    let seen = grey_light(up, to_eye) * (1.3 + 1.2 * ring) * mix(0.16, 1.0, open * open);
    return mix(color, mix(color * 0.55, seen, mirror), pool);
}

// A plant's colour in the weather: dark when wet, white where snow finds hold.
// `own`, 0 to 1, differs from spray to spray, so that snow comes in patches and
// no two plants whiten at the same moment. a: how much of it is under snow,
// where no light comes through.
fn on_plant(c: vec3f, rel: vec3f, n: vec3f, up: vec3f, own: f32, leafy: bool) -> vec4f {
    let wet = wet_plant(c, rel, n, up, own, leafy);
    let ash = ash_near().y;
    if (ash <= 0.0) { return wet; }
    // Ash lies as snow does, on what faces the sky, and is as dark as it is.
    let hold = smoothstep(select(0.30, -0.10, leafy), select(0.75, 0.70, leafy), dot(n, up));
    let lies = smoothstep(own * 0.5, own * 0.5 + 0.30, ash * hold * mix(0.3, 1.0, overhead(rel, 3)));
    return vec4f(mix(wet.rgb, ASH, lies * 0.86), max(wet.a, lies * 0.8));
}

fn wet_plant(c: vec3f, rel: vec3f, n: vec3f, up: vec3f, own: f32, leafy: bool) -> vec4f {
    let lain = lies_at(up, falls_at(up));
    if (max(lain.x, lain.y) <= 0.0) { return vec4f(c, 0.0); }
    let open = overhead(rel, 3);
    let wet = smoothstep(0.02, 0.30, lain.x) * mix(0.3, 1.0, open);
    // On what faces the sky; leaves hold it on more of a slope than wood.
    let faces = dot(n, up);
    let hold = smoothstep(select(0.30, -0.10, leafy), select(0.75, 0.70, leafy), faces);
    let lies = smoothstep(own * 0.55, own * 0.55 + 0.28, lain.y * hold * mix(0.25, 1.0, open)) * step(0.001, lain.y);
    return vec4f(mix(c * (1.0 - 0.28 * wet), vec3f(0.62, 0.66, 0.70), lies * 0.88), lies);
}

// Whether plants hang over a place.
fn covered(rel: vec3f) -> bool {
    let at = on_map(2, rel);
    if (shades.which.y <= 0.0 || max(abs(at.x - 0.5), abs(at.y - 0.5)) > 0.49) { return false; }
    return textureSampleCompareLevel(plant_maps, plant_test, at.xy, 2, at.z) < 0.5;
}

// ---- Drops and flakes near the eye.

const FULL_TURN = 6.2831853;

struct Drop {
    @builtin(position) clip: vec4f,
    @location(0) at: vec2f,
    @location(1) color: vec4f,
    @location(2) @interpolate(flat) snow: f32,
    @location(3) @interpolate(flat) own: vec4f, // four numbers that are this flake's alone
    @location(4) @interpolate(flat) middle: vec3f, // where it is, from the camera
};

// Two triangles for each. They fill a box around the eye that repeats: what
// leaves it on one side comes back on the other. Half fill a small box densely,
// half a wide one.
@vertex
fn vs_drop(@builtin(vertex_index) corner: u32, @builtin(instance_index) i: u32) -> Drop {
    var out: Drop;
    out.clip = vec4f(2.0, 2.0, 2.0, 1.0); // out of the picture
    let up = normalize(-g.center.xyz);
    let falls = falls_at(up) * (1.0 - smoothstep(RAIN_CLOUD * 0.8, RAIN_CLOUD * 1.2, g.misc.x));
    let r = random3(vec3f(f32(i % 97u), f32(i / 97u), 5.0));
    let more = random3(vec3f(f32(i / 89u), f32(i % 89u), 23.0));
    let ash = ash_near().x;
    let both = max(falls, ash);
    if (more.x > sqrt(both) * 1.05 || both <= 0.0) { return out; }
    // Which of them this one is. Ash comes down as a flake does.
    let ashen = fract(more.z * 7.13) < ash / (ash + falls + 1.0e-5);
    let snow = select(step(more.y, snowy()), 1.0, ashen);
    let box = select(16.0, 64.0, i % 5u > 2u);
    let speed = world_falls(select(mix(RAIN_FALLS, SNOW_FALLS, snow), ASH_FALLS, ashen)) * (0.8 + 0.4 * more.z);
    // All this in the frame that stands still on the planet, so that walking
    // moves the eye through the rain and does not drag the rain along.
    var p = r * box - up * (speed * g.ticks.x) - g.anchor.xyz;
    p = (fract(p / box + 0.5) - 0.5) * box;
    // Wind: further along the lower it has come. Told by height and not by
    // time, so that a change of wind bends the paths and makes nothing jump.
    let wind = wind_at(p) * mix(0.75, 0.9, snow);
    let high = dot(p, up);
    p += wind * clamp(-high / speed, -14.0, 14.0);
    if (snow > 0.5) {
        let sway = g.ticks.x * 1.7 + r.x * 40.0;
        p += (g.cam_x.xyz * sin(sway) + g.cam_z.xyz * cos(sway * 0.8)) * 0.10;
    }
    let far = length(p);
    // Gone before the edge of the box, and none in the eye itself.
    let shows = (1.0 - smoothstep(0.36, 0.50, far / box)) * smoothstep(0.5, mix(1.5, 1.9, snow), far);
    if (shows <= 0.0) { return out; }
    let to_eye = -p / far;
    let pixel = far * g.misc.y;
    let along = normalize(wind - up * speed);
    var side = normalize(cross(along, to_eye));
    // At least about a pixel wide; the wider that makes it, the fainter.
    let real = mix(0.006, 0.030 + 0.022 * (1.0 - smoothstep(2.0, 6.0, far)), snow) * (0.7 + 0.6 * r.y) * select(1.0, 0.55, ashen);
    let half_wide = max(real, pixel * mix(0.42, 0.62, snow));
    var length_axis = along * mix(0.22 + 0.012 * box, 0.0, snow);
    if (snow > 0.5) {
        // Flakes are dots that face the eye.
        // They turn and tumble as they come: seen aslant, a flake is narrower.
        let turn = r.z * FULL_TURN + g.ticks.x * (more.z - 0.5) * 2.4;
        let level = normalize(cross(up, to_eye));
        let steep = cross(to_eye, level);
        side = level * cos(turn) + steep * sin(turn);
        length_axis = (steep * cos(turn) - level * sin(turn)) * half_wide
            * (0.55 + 0.45 * abs(cos(g.ticks.x * (0.6 + more.y) + r.x * FULL_TURN)));
    }
    let corners = array<vec2f, 6>(
        vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0),
        vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0),
    );
    let c = corners[corner];
    daylight = sun_share(vec3f(0.0));
    out.clip = g.view_proj * vec4f(p + side * half_wide * c.x + length_axis * c.y, 1.0);
    out.at = c;
    let faint = clamp(sqrt(real / half_wide) * 1.5, 0.25, 1.0);
    out.color = vec4f(grey_light(up, -to_eye) * mix(2.3, 3.6, snow), shows * faint * mix(0.42, 0.95, snow));
    if (ashen) { out.color = vec4f(out.color.rgb * vec3f(0.42, 0.39, 0.36), out.color.a); }
    // 2 for ash: a flake without arms.
    out.snow = select(snow, 2.0, ashen);
    let last = random3(vec3f(f32(i % 83u), f32(i / 83u), 61.0));
    out.own = vec4f(last, more.z);
    out.middle = p;
    return out;
}

// A snow crystal: one arm with three pairs of twigs around a small plate,
// mirrored and turned six times. Where the twigs stand, how long they are and
// how wide the plate is come from four numbers, so no two are alike.
fn crystal(at: vec2f, own: vec4f) -> f32 {
    let r = length(at);
    // Sixths of a turn, each folded in half: x along the arm, y beside it.
    let sixth = FULL_TURN / 6.0;
    let turn = abs(fract(atan2(at.y, at.x) / sixth + 0.5) - 0.5) * sixth;
    let q = r * vec2f(cos(turn), sin(turn));
    var gap = min(max(q.y, q.x - 0.94), q.x - mix(0.10, 0.42, own.x * own.x));
    for (var k = 0; k < 3; k++) {
        let twig = fract(own.yzw * (3.7 + 5.3 * f32(k)) + own.wxy);
        let p = q - vec2f(0.24 + 0.22 * f32(k) + 0.14 * twig.x, 0.0);
        // Twigs leave the arm at sixty degrees, as ice does.
        let along = clamp(dot(p, vec2f(0.5, 0.866)), 0.0, mix(0.06, 0.40, twig.y) * (1.0 - 0.22 * f32(k)));
        gap = min(gap, length(p - along * vec2f(0.5, 0.866)));
    }
    let line = mix(0.045, 0.085, own.y);
    let pixel = fwidth(at.x) + fwidth(at.y);
    return 1.0 - smoothstep(line - 0.5 * pixel, line + 0.5 * pixel, gap);
}

@fragment
fn fs_drop(in: Drop) -> @location(0) vec4f {
    // Nothing falls where something stands overhead: the same map that
    // darkens the ground under trees tells. Through a thin roof fewer come,
    // and what light they catch is dimmer. Asked here and not in `vs_drop`:
    // there Direct3D 12 lost the card over it.
    let open = overhead(in.middle, 6);
    if (covered(in.middle) || in.own.w > 0.12 + open) { discard; }
    // A streak fades towards both ends, a flake towards its rim.
    let streak = 1.0 - in.at.y * in.at.y;
    // Too small to see its arms, it is a soft dot: no wider to the eye than the
    // ice of a crystal, or far flakes would look heavier than near ones. Only
    // where it is about a pixel does it fill its whole square.
    let pixel = fwidth(in.at.x) + fwidth(in.at.y);
    let near = 1.0 - smoothstep(0.30, 0.55, pixel);
    let tiny = smoothstep(0.7, 1.6, pixel);
    let round = (1.0 - smoothstep(0.10, mix(0.62, 1.0, tiny), length(in.at))) * mix(0.75, 1.0, tiny);
    let flake = mix(round, crystal(in.at, in.own), near * step(in.snow, 1.5));
    return vec4f(in.color.rgb * mix(0.20, 1.0, open), in.color.a * mix(streak, flake, min(in.snow, 1.0)));
}

// ---- Lightning.

const STRIKE_CELL = 8000.0; // metres
const STRIKE_EVERY = 6.0;    // seconds

struct Strike {
    at: vec3f,   // where it meets the ground, from the camera
    up: vec3f,
    light: f32,  // how bright now; 0 if there is none
    r: vec3f,
    first: f32,  // the light of the first stroke alone: only it shows the twigs
    ground: f32, // 1 if it reaches the ground, 0 if it stays in the cloud
    head: vec3f, // where it begins, from the camera: its path runs from here to `at`
    veiled: f32, // 1 if its head lies in cloud, which hides the uppermost part
    clear: f32,  // how much of its bolt shows through what lies before it: 1 in clear air
};

// Lightning is made by ice: soft hail and ice crystals strike each other
// among droplets colder than freezing, between about 0 and 40 degrees below.
// How much of that zone lies inside the cloud over a place, from 0 to 1.
// Rain from a shallow cloud does not flash, however hard it falls.
// (docs/research/lightning.md. The cloud's top is a stand-in: thick cloud
// stands tall, up to the top of the weather.)
fn ice_zone(up: vec3f) -> f32 {
    let base = sheet_height(SHEETS[0].height, g.misc.x);
    let top = mix(base + 1500.0 * world_reach(), world_weather_top(), weather_read(up).y);
    return ice_share(base, top);
}

// How much of the zone between freezing and forty below lies between two
// heights above the sea, from 0 to 1: inside a cloud, or inside a volcano's
// column. How fast it cools with height is the world's own.
fn ice_share(base: f32, top: f32) -> f32 {
    let freezing = g.sun_counts.w + max(g.fall.z, 0.0) / world_cools();
    let depth = min(freezing + 40.0 / world_cools(), top) - max(freezing, base);
    return smoothstep(800.0 * world_reach(), 4200.0 * world_reach(), depth);
}

// The lightning of one of the 27 cells around the camera. Which cells flash,
// and when, follows from the cell and the clock alone.
fn strike(i: u32) -> Strike {
    var out: Strike;
    let warm = smoothstep(4.0, 12.0, g.fall.z);
    if (warm <= 0.0 || g.fall.x <= 0.0) { return out; }
    let here = -g.center.xyz;
    // Four to a cell: a flash and its second foot, and the same again for
    // the flashes that only a strong storm adds, half a beat later.
    let n = i % 27u;
    let foot = (i / 27u) % 2u;
    let surge = f32(i / 54u);
    let cell = floor(here / STRIKE_CELL) + vec3f(f32(n % 3u), f32((n / 3u) % 3u), f32(n / 9u)) - 1.0;
    let own = random3(cell + 700.0);
    let time = g.ticks.x / STRIKE_EVERY + own.x + 0.5 * surge;
    let r = random3(cell + 700.0 + vec3f(floor(time) * 0.71, floor(time) * 1.37, 3.0 + 17.0 * surge));
    let age = fract(time) * STRIKE_EVERY;
    if (age > 0.9) { return out; }
    let p = (cell + 0.15 + 0.7 * random3(cell + 900.0 + floor(time) * 0.53 + 29.0 * surge)) * STRIKE_CELL;
    var up = normalize(p);
    // Only cells that the ground runs through.
    if (abs(length(p) - g.center.w) > STRIKE_CELL * 0.5) { return out; }
    let storm = smoothstep(0.62, 0.92, falls_at(up));
    let charged = storm * ice_zone(up);
    // How often a storm flashes goes with its ice and its updraught: where
    // both are great, flashes crowd.
    if (r.x > charged * 0.75 * mix(1.0, smoothstep(0.55, 0.9, charged), surge)) { return out; }
    let more = random3(cell + 300.0 + vec3f(floor(time) * 0.91, 5.0 + 3.0 * surge, floor(time) * 0.37));
    // Strength is spread as currents are: most are modest, a few many times
    // stronger. About a tenth to ten times the middle one.
    let strength = exp((more.y + r.y + r.z - 1.5) * 1.5);
    // All of these stay in the cloud. Those that come to ground are the
    // program's to say (`told_strike`), for each does something where it
    // stands, and the program cannot know where these stand. (One in four
    // of these came to ground, `more.x < 0.25`, and did nothing there.)
    out.ground = 0.0;
    // A first stroke, and one or two more down the same path. The strongest
    // are one stroke alone.
    let again = age - 0.16 - 0.10 * r.y;
    let third = again - 0.12 - 0.15 * r.z;
    let single = strength > 3.0;
    let first = exp(-age * 14.0) * strength;
    let second = strength * select(0.0, 0.8 * exp(-again * 11.0), again > 0.0 && !single);
    let later = second + strength * select(0.0, 0.6 * exp(-third * 8.0), third > 0.0 && r.z > 0.4 && !single);
    // One in five keeps a current flowing: it stays lit and does not flicker.
    let lasting = select(0.0, 0.22 * strength * exp(-age * 3.5), more.z > 0.8);
    // Half of the flashes with later strokes come to ground in a second
    // place: a later stroke leaves the old path and finds a foot of its own,
    // up to some kilometres off.
    let forked = out.ground > 0.5 && !single && fract(more.x * 37.0) < 0.5;
    var path = r;
    if (foot == 0u) {
        out.first = first;
        out.light = first + lasting + select(later, 0.0, forked);
    } else {
        if (!forked) { return out; }
        out.first = second;
        out.light = later;
        let aside = normalize(cross(up, random3(cell + 40.0 + floor(time)) - 0.5));
        let off = 500.0 + 3800.0 * more.y * more.y;
        up = normalize(up * g.center.w + aside * off);
        path = fract(r + 0.37);
    }
    out.at = up * g.center.w + g.center.xyz;
    out.up = up;
    out.r = path;
    // A storm's flash begins in the cloud above its foot.
    out.head = out.at + up * bolt_top();
    out.veiled = 1.0;
    out.clear = 1.0;
    return out;
}

struct Bolt {
    @builtin(position) clip: vec4f,
    @location(0) at: vec2f,
    @location(1) light: vec3f,
    @location(2) @interpolate(flat) round: f32,
};

const TRUNK = 26u;
// Pieces to a twig, twigs to a bolt, and pieces to the lesser twig that each
// twig bears. A leader forks again and again on its way down, each fork
// thinner and fainter than what bore it.
const TWIG = 7u;
const TWIGS = 9u;
const LESSER = 4u;

// Where its path begins: some way inside the low sheet, which rides up over
// high land. A bolt has no upper end to be seen: it comes out of the cloud,
// and the cloud glows where it does. So the uppermost part fades (`vs_bolt`).
fn bolt_top() -> f32 {
    return sheet_height(SHEETS[0].height, g.misc.x) + 500.0;
}

// A point of the bolt's path, `t` from 0 at the cloud to 1 at the ground.
// The way a flash runs, from its head to its foot.
fn bolt_along(s: Strike) -> vec3f {
    return normalize(s.at - s.head);
}

// How large a flash is against a storm's bolt from cloud to ground: its
// bends and its twigs are as much smaller as it is shorter.
fn bolt_size(s: Strike) -> f32 {
    return length(s.at - s.head) / bolt_top();
}

fn bolt_path(s: Strike, t: f32, twig: f32) -> vec3f {
    // Two directions across the way it runs.
    let along = bolt_along(s);
    let east = normalize(cross(along, vec3f(0.0, 1.0, 0.0)) + vec3f(1.0e-4, 0.0, 0.0));
    let north = cross(east, along);
    let k = t * f32(TRUNK);
    let wide = random3(vec3f(floor(k / 6.0), twig, 60.0) + s.r * 31.0) - 0.5;
    let next = random3(vec3f(floor(k / 6.0) + 1.0, twig, 60.0) + s.r * 31.0) - 0.5;
    let small = random3(vec3f(floor(k), twig, 90.0) + s.r * 57.0) - 0.5;
    let bend = mix(wide, next, fract(k / 6.0)) * 420.0 + small * 95.0;
    // It ends where it meets the ground (`s.at`), where its light falls
    // and where it may have lit something: over its last sixth the bends
    // run out. (They left its foot up to some 250 m aside.)
    let ends = min((1.0 - t) * 6.0, 1.0);
    return mix(s.head, s.at, t) + (east * bend.x + north * bend.y) * bolt_size(s) * ends;
}

// A point of a twig: `step` pieces from where it leaves the trunk. Twigs lean
// away from the trunk and downwards, the way the leader was going; some are
// short, a few run far.
fn twig_point(s: Strike, twig: f32, step: f32) -> vec3f {
    let r = random3(vec3f(twig, 12.0, 4.0) + s.r * 11.0);
    let from_t = 0.08 + 0.80 * (twig + r.x) / f32(TWIGS);
    let root = bolt_path(s, floor(from_t * f32(TRUNK)) / f32(TRUNK), 0.0);
    let long = mix(0.5, 2.4, r.y * r.y);
    let lean = (r - 0.5) * 2.0;
    let along = bolt_along(s);
    let sideways = normalize(lean - along * dot(lean, along) + vec3f(1.0e-3, 0.0, 0.0));
    let kink = (random3(vec3f(step, twig, 71.0) + s.r * 13.0) - 0.5) * 70.0 * min(step, 1.0);
    return root + ((sideways * 62.0 + along * 48.0) * step + kink) * long * bolt_size(s);
}

// How long a twig is, against the usual: as in `twig_point`.
fn twig_long(s: Strike, twig: f32) -> f32 {
    let r = random3(vec3f(twig, 12.0, 4.0) + s.r * 11.0);
    return mix(0.5, 2.4, r.y * r.y);
}

// One instance for each flash: a glow in the cloud, a trunk, its twigs, and
// a lesser twig on each.
@vertex
fn vs_bolt(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> Bolt {
    var out: Bolt;
    out.clip = vec4f(2.0, 2.0, 2.0, 1.0);
    let s = flash(i);
    // A storm's bolts are not drawn from far above; a column's are, as the
    // column is.
    if (s.light <= 0.0 || (g.misc.x > 3.0e4 && s.veiled > 0.5)) { return out; }
    let corners = array<vec2f, 6>(
        vec2f(-1.0, 0.0), vec2f(1.0, 0.0), vec2f(1.0, 1.0),
        vec2f(-1.0, 0.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0),
    );
    let c = corners[v % 6u];
    let part = v / 6u;
    // The rain between dims a storm's.
    let far = length(s.at);
    let dimmed = mix(1.0, exp(-far / 14000.0), s.veiled);
    // The light is white. What colour reaches the eye is the air's doing,
    // by the same rule that reddens a low sun.
    let seen = mix(s.head, s.at, 0.5);
    let air = air_seen(-g.center.xyz, normalize(seen), length(seen), 3).through;
    if (part == 0u) {
        // The glow in the cloud: higher and wider where the flash stays in it.
        // A column has no sheet of cloud to glow: its flashes light the
        // smoke and the land around them instead (`flash_on`).
        if (s.veiled < 0.5) { return out; }
        let small = min(bolt_size(s), 1.0);
        let within = mix(1600.0, -150.0, s.ground) * small;
        let middle = s.head - bolt_along(s) * within;
        let wide = mix(6500.0, 4200.0, s.ground) * small;
        let off = g.cam_x.xyz / length(g.cam_x.xyz) * c.x + g.cam_y.xyz / length(g.cam_y.xyz) * (c.y * 2.0 - 1.0);
        out.clip = g.view_proj * vec4f(middle + off * wide, 1.0);
        out.at = vec2f(c.x, c.y * 2.0 - 1.0);
        // Seen through the cloud it is a soft light, never a white disc.
        out.light = vec3f(0.36, 0.38, 0.46) * air * min(s.light, mix(1.2, 2.5, s.ground)) * mix(0.45, 1.0, s.ground) * dimmed * sqrt(s.clear);
        out.round = 1.0;
        return out;
    }
    if (s.ground < 0.5) { return out; }
    var a: vec3f;
    var b: vec3f;
    var thin = 1.0;
    // The part inside the cloud is hidden by it, the more the deeper.
    var hidden = 1.0;
    if (part <= TRUNK) {
        hidden = mix(1.0, smoothstep(0.03, 0.24, (f32(part - 1u) + c.y) / f32(TRUNK)), s.veiled);
        a = bolt_path(s, f32(part - 1u) / f32(TRUNK), 0.0);
        b = bolt_path(s, f32(part) / f32(TRUNK), 0.0);
    } else if (part <= TRUNK + TWIGS * TWIG) {
        // Twigs leave the trunk and lean away from it.
        let k = part - 1u - TRUNK;
        let twig = f32(k / TWIG);
        let step = f32(k % TWIG);
        a = twig_point(s, twig, step);
        b = twig_point(s, twig, step + 1.0);
        thin = (0.50 * (1.0 - step / f32(TWIG)) + 0.1) * mix(0.55, 1.0, twig_long(s, twig) / 2.4);
    } else {
        // Each twig bears a lesser one, part-way along, leaning its own way.
        let k = part - 1u - TRUNK - TWIGS * TWIG;
        let twig = f32(k / LESSER);
        let step = f32(k % LESSER);
        let r = random3(vec3f(twig, 33.0, 8.0) + s.r * 19.0);
        let root = twig_point(s, twig, 2.0 + floor(r.x * 3.0));
        let lean = (r - 0.5) * 2.0;
        let along = bolt_along(s);
        let sideways = normalize(lean - along * dot(lean, along) + vec3f(1.0e-3, 0.0, 0.0));
        let way = (sideways * 44.0 + along * 36.0) * twig_long(s, twig) * 0.7 * bolt_size(s);
        let one = (random3(vec3f(step, twig, 55.0) + s.r * 23.0) - 0.5) * 40.0 * min(step, 1.0);
        let two = (random3(vec3f(step + 1.0, twig, 55.0) + s.r * 23.0) - 0.5) * 40.0;
        a = root + way * step + one * bolt_size(s);
        b = root + way * (step + 1.0) + two * bolt_size(s);
        thin = 0.20 * (1.0 - 0.6 * step / f32(LESSER));
    }
    let mid = mix(a, b, c.y);
    let side = normalize(cross(b - a, mid));
    // (Four metres at the least from afar, so that it is seen; close by,
    // where a stroke that lights a fire can stand, no wider than it looks
    // from a third of a kilometre.)
    let wide = max(min(4.0, length(mid) * 0.012) * thin, length(mid) * g.misc.y * mix(0.5, 0.8, thin));
    out.clip = g.view_proj * vec4f(mid + side * wide * c.x, 1.0);
    out.at = vec2f(c.x, 0.0);
    // Twigs are the leader's dead ends: the first stroke lights them, the
    // later ones run down the trunk alone.
    let lit = select(s.light, s.first, part > TRUNK);
    out.light = vec3f(10.5, 11.0, 13.0) * air * lit * dimmed * thin * hidden * s.clear;
    out.round = 0.0;
    return out;
}

@fragment
fn fs_bolt(in: Bolt) -> @location(0) vec4f {
    let glow = pow(max(1.0 - length(in.at), 0.0), 2.0);
    let line = 1.0 - smoothstep(0.3, 1.0, abs(in.at.x));
    return vec4f(in.light * mix(line, glow, in.round), 0.0);
}

// Everything lights up for a moment: what is in the picture is made brighter
// by as much, which keeps its own colours and its darkness.
struct Flash {
    @builtin(position) clip: vec4f,
    // What a flash's light is worth here, as a colour to a strength of one.
    @location(0) @interpolate(flat) light: vec3f,
    // The way this pixel looks.
    @location(1) dir: vec3f,
    // The three strongest flashes: where their light comes from, and how
    // strong. And the sum of the lesser ones, as it falls at the camera.
    @location(2) @interpolate(flat) lamp_a: vec4f,
    @location(3) @interpolate(flat) lamp_b: vec4f,
    @location(4) @interpolate(flat) lamp_c: vec4f,
    @location(5) @interpolate(flat) rest: f32,
};

// ---- Lightning in a volcano's column.
//
// As it is with real ones (docs/research/volcanic-lightning.md). Ash charges
// itself low down, where rock breaks and grains rub: that gives a glitter of
// sparks at the vent of a fast jet, and short bolts in and beside the lower
// column, the more the more comes out. High up a column charges as a storm
// does, by ice, if it reaches freezing air: that gives the long bolts.
// Steam alone makes none.

// Flashes of the column: twelve near the vent, twelve of the column, two of
// sparks.
const VENT_NEAR = 12u;
const VENT_HIGH = 12u;
const VENT_FLASHES = 26u;

// A direction across `up`, by a dice.
fn across(up: vec3f, dice: vec3f) -> vec3f {
    let lean = (dice - 0.5) * 2.0;
    return normalize(lean - up * dot(lean, up) + vec3f(1.0e-3, 0.0, 0.0));
}

fn vent_strike(i: u32) -> Strike {
    var out: Strike;
    out.light = 0.0;
    out.first = 0.0;
    out.ground = 1.0;
    out.veiled = 0.0;
    out.clear = 1.0;
    let much = g.vent_more.x;
    let ash = g.vent_more.w;
    let high = g.vent_more.z;
    if (much <= 0.0 || ash <= 0.05 || high <= 0.0) { return out; }
    let vent = g.vent.xyz;
    let up = normalize(vent - g.center.xyz);
    out.up = up;
    let sparks = i >= VENT_NEAR + VENT_HIGH;
    let near = i < VENT_NEAR;
    // Sparks come thick and are gone at once; a bolt near the vent comes
    // oftener than one of the column.
    let every = select(select(STRIKE_EVERY, 3.0, near), 0.22, sparks);
    let own = random3(vec3f(f32(i) * 3.1, 17.0, 251.0));
    let time = g.ticks.x / every + own.x;
    let age = fract(time) * every;
    let r = random3(vec3f(f32(i) * 1.7, floor(time) * 0.71, 5.0 + floor(time) * 1.37));
    let more = random3(vec3f(f32(i) * 2.3 + 9.0, floor(time) * 0.37, 3.0 + floor(time) * 0.91));
    out.r = r;
    var chance = 0.0;
    var from_share = 0.0;
    var to_share = 0.0;
    var strength = 1.0;
    if (sparks) {
        // Only a sudden jet rich in ash sparks at its vent: above 55 m/s in
        // the plumes that were measured. They belong to the first seconds of
        // each blast; there are no blasts yet, so they come in bursts.
        let burst = smoothstep(0.55, 0.75, puffs(vec3f(g.ticks.x / 9.0, f32(i), 4.0)));
        chance = much * smoothstep(0.6, 0.9, ash) * smoothstep(50.0, 60.0, plume_rises()) * burst;
        to_share = 2.5 * plume_foot() / high;
        strength = 0.3;
    } else if (near) {
        // The more comes out, the more of them; a column's height tells how
        // much does.
        chance = much * ash * smoothstep(500.0, 5000.0, high);
        from_share = 0.02 + 0.33 * r.x;
        let long = min(mix(60.0, 0.22 * high, r.y * r.y), 3000.0);
        to_share = from_share + long / high * select(1.0, -1.0, more.x < 0.4);
        strength = 0.35 * exp((more.y + r.z - 1.0) * 1.2);
    } else {
        // By ice, as in a storm: by how much of the freezing zone lies in
        // the column. The warmth at the volcano is taken to be the camera's.
        let foot_high = length(vent - g.center.xyz) - g.center.w;
        chance = much * ash * ice_share(foot_high, foot_high + high);
        from_share = 0.35 + 0.6 * r.x;
        to_share = from_share + mix(0.12, 0.5, r.y) * select(1.0, -1.0, more.x < 0.5);
        strength = exp((more.y + r.y + r.z - 1.5) * 1.5);
    }
    if (more.z > chance) { return out; }
    let to_within = clamp(to_share, 0.0, 1.0);
    let a = plume_at(from_share);
    let b = plume_at(to_within);
    // Somewhere within the column's width, each end by itself.
    out.head = a.xyz + across(up, r.zxy) * a.w * 0.85 * sqrt(r.z);
    out.at = b.xyz + across(up, more.yzx) * b.w * 0.85 * sqrt(more.y);
    // A quarter of those near the vent come down beside the crater. (At the
    // height of its floor: the cone's own slope is not known here.)
    if (near && more.x > 0.75) {
        out.at = vent + across(up, more.zxy) * abs(g.vent.w) * (1.2 + 2.0 * r.z);
    }
    // A first stroke, and for most a second down the same path.
    let again = age - 0.14 - 0.10 * r.y;
    out.first = exp(-age * 14.0) * strength;
    out.light = out.first + strength * select(0.0, 0.7 * exp(-again * 11.0), again > 0.0 && r.x > 0.3);
    if (sparks) {
        // No bolt: a flicker of light on the jet and the crater.
        out.ground = 0.0;
        out.first = 0.0;
        out.light = strength * exp(-age * 9.0);
    }
    // Hidden by the ash before it: by how deep in the column it lies, as
    // seen from the eye. One on the near side shows clear; one in the middle
    // or behind is a glow in the smoke.
    let middle = plume_at(0.5 * (from_share + to_within));
    let off = mix(out.head, out.at, 0.5) - middle.xyz;
    let to_eye = -middle.xyz;
    let level = normalize(to_eye - up * dot(to_eye, up) + vec3f(1.0e-3, 0.0, 0.0));
    let deep = max(middle.w - dot(off, level), 0.0);
    out.clear = exp(-deep * much / (2.0 * mix(170.0, 110.0, ash)));
    return out;
}

// A stroke that the program tells of (`g.struck`): every one that comes
// to ground, each of which lights or scorches what stands there. Drawn as a
// storm's own: from the cloud above its foot, a first stroke, a second
// down the same path a fifth of a second later, and a current that lasts.
fn told_strike(k: u32) -> Strike {
    var out: Strike;
    let age = g.struck[k].w;
    if (age < 0.0 || age > 1.4) { return out; }
    let at = g.struck[k].xyz;
    let up = normalize(at - g.center.xyz);
    let r = random3(floor((at - g.center.xyz) / 7.0) + 51.0);
    let again = age - 0.16 - 0.10 * r.y;
    out.first = exp(-age * 14.0) * 1.6;
    out.light = out.first + 1.6 * (select(0.0, 0.8 * exp(-again * 11.0), again > 0.0) + 0.22 * exp(-age * 3.5));
    out.ground = 1.0;
    out.at = at;
    out.up = up;
    out.r = r;
    out.head = at + up * bolt_top();
    out.veiled = 1.0;
    out.clear = 1.0;
    return out;
}

// Every flash there is: the storms', the column's, and the one told of.
fn flash(i: u32) -> Strike {
    if (i < 108u) { return strike(i); }
    if (i < 108u + VENT_FLASHES) { return vent_strike(i - 108u); }
    return told_strike(i - 108u - VENT_FLASHES);
}

// How strong a flash's light is where it leaves: what stays in the cloud, or
// lies deep in ash, is hidden for the most part.
fn flash_strong(s: Strike) -> f32 {
    if (s.light <= 0.0) { return 0.0; }
    return min(s.light, 6.0) * mix(0.35, 1.0, s.ground) * sqrt(s.clear);
}

// How much of a flash's light arrives so far from it: the one rule by which
// lightning lights land, smoke and cloud.
fn flash_falls(far: f32) -> f32 {
    let f = far / 5500.0;
    return 1.0 / (1.0 + f * f);
}

// The light of one of the three strongest on what a pixel shows. Where the
// pixel is land, it is the land there that is lit: the ground taken as level
// at the height it has under the camera, the picture's own depth not being
// to hand here. Where it is sky, it is what hangs in the air nearest the
// flash on that line of sight: the column's smoke, the cloud around a bolt.
// (Nothing throws a shadow in this light yet: a mountain's far side is lit
// as its near side is.)
fn flash_on(lamp: vec4f, dir: vec3f) -> f32 {
    if (lamp.w <= 0.0) { return 0.0; }
    let nearest = dir * max(dot(lamp.xyz, dir), 0.0);
    var lit = nearest;
    let ground = g.center.w + g.sun_counts.w;
    let along = dot(g.center.xyz, dir);
    let inside = ground * ground - (dot(g.center.xyz, g.center.xyz) - along * along);
    if (inside > 0.0 && along > 0.0) {
        let land = dir * max(along - sqrt(inside), 0.0);
        // Whatever stands before the land, and nearer the flash, is what is seen.
        if (length(land) < length(nearest) || dot(lamp.xyz, dir) <= 0.0) { lit = land; }
    }
    return lamp.w * flash_falls(length(lit - lamp.xyz));
}

@vertex
fn vs_flash(@builtin(vertex_index) v: u32) -> Flash {
    var out: Flash;
    out.clip = vec4f(2.0, 2.0, 2.0, 1.0);
    // Every flash there is at this moment, the storms' and the column's
    // alike. The three strongest light what lies around them; the lesser
    // ones are summed as they fall at the camera.
    var a = vec4f(0.0);
    var b = vec4f(0.0);
    var c = vec4f(0.0);
    var all = 0.0;
    for (var i = 0u; i < 108u + VENT_FLASHES + 4u; i++) {
        let s = flash(i);
        let strong = flash_strong(s);
        if (strong <= 0.0) { continue; }
        all += strong * flash_falls(length(s.at));
        var one = vec4f(mix(s.head, s.at, 0.5), strong);
        if (one.w > a.w) { let t = a; a = one; one = t; }
        if (one.w > b.w) { let t = b; b = one; one = t; }
        if (one.w > c.w) { let t = c; c = one; one = t; }
    }
    let high = 1.0 - smoothstep(4.0e3, 1.2e4, g.misc.x);
    // From far above, only the light at the flash itself is left to see.
    let seen = max(all * high, a.w * 0.2);
    if (seen < 0.01) { return out; }
    out.rest = (all - a.w * flash_falls(length(a.xyz)) - b.w * flash_falls(length(b.xyz))
        - c.w * flash_falls(length(c.xyz))) * high;
    out.lamp_a = a;
    out.lamp_b = b;
    out.lamp_c = c;
    // By day the sun outshines it.
    let night = 1.0 - smoothstep(-0.15, 0.20, dot(normalize(-g.center.xyz), g.sun.xyz));
    let p = vec2f(f32((v << 1u) & 2u), f32(v & 2u)) * 2.0 - 1.0;
    out.clip = vec4f(p, 1.0, 1.0);
    out.dir = g.cam_z.xyz + g.cam_x.xyz * p.x + g.cam_y.xyz * p.y;
    out.light = vec3f(0.85, 0.92, 1.20) * mix(0.45, 3.2, night);
    return out;
}

@fragment
fn fs_flash(in: Flash) -> @location(0) vec4f {
    let dir = normalize(in.dir);
    let sum = in.rest + flash_on(in.lamp_a, dir) + flash_on(in.lamp_b, dir) + flash_on(in.lamp_c, dir);
    return vec4f(in.light * sum, 0.0);
}
