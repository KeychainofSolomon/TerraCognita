// The told sky. Joined to `planet.wgsl`; see docs/research/light-and-mood.md.
//
// How bright the air is follows from the physics in air.wgsl. Its hue, if the
// look asks for it, is chosen: one colour high up and one low down, for day,
// dusk and night. A look without a mood keeps the natural colours.

// How much it is day, dusk and night, for the sine of the sun's height.
fn hour_of(s: f32) -> vec3f {
    let day = smoothstep(0.04, 0.42, s);
    let night = 1.0 - smoothstep(-0.24, -0.06, s);
    return vec3f(day, (1.0 - day) * (1.0 - night), night);
}

fn weigh(c: vec3f) -> f32 {
    return max(dot(c, vec3f(0.2126, 0.7152, 0.0722)), 1.0e-5);
}

// The chosen colour of the sky at a height, given by its sine.
fn hue_at(lift: f32, hour: vec3f) -> vec3f {
    let low = pow(clamp(1.0 - max(lift, 0.0), 0.0, 1.0), 3.2);
    let day = mix(g.look[8].rgb, g.look[9].rgb, low);
    let dusk = mix(g.look[10].rgb, g.look[11].rgb, low);
    let night = mix(g.look[12].rgb, g.look[13].rgb, low);
    return day / weigh(day) * hour.x + dusk / weigh(dusk) * hour.y + night / weigh(night) * hour.z;
}

// Light of the air, told: as bright as before, in the hue of its hour. Close
// to the sun its fire stays. Away from the sun it is darker, which parts a
// sunny side of the world from a shaded one.
fn told(light: vec3f, lift: f32, dir: vec3f, up: vec3f) -> vec3f {
    let mood = g.look[8].w;
    if (mood <= 0.0) { return light; }
    let hour = hour_of(dot(up, g.sun.xyz));
    let towards = dot(dir, g.sun.xyz) * 0.5 + 0.5;
    let fire = pow(towards, 10.0) * 0.75;
    let away = mix(1.0, mix(0.50, 1.12, towards), mood * (1.0 - 0.6 * hour.x));
    return mix(light, hue_at(lift, hour) * weigh(light), mood * (1.0 - fire)) * away;
}

// Light that the night sky gives off by itself, if the look tells of one.
fn night_glow(lift: f32, up: vec3f) -> vec3f {
    if (g.look[8].w <= 0.0) { return g.look[4].rgb; }
    let night = 1.0 - smoothstep(-0.26, 0.02, dot(up, g.sun.xyz));
    let low = pow(clamp(1.0 - max(lift, 0.0), 0.0, 1.0), 3.2);
    return g.look[4].rgb + mix(g.look[12].rgb, g.look[13].rgb, low) * night;
}

// Sky light on whatever is on the ground: shade has a colour of its own.
fn shade_hue(base: vec3f) -> vec3f {
    let tint = g.look[14].rgb;
    return mix(base, tint / weigh(tint) * weigh(base), g.look[14].w);
}

// How a star's light shakes on its way down, for each colour. Air of uneven
// warmth bends it this way and that: the more air, the more. So low stars
// flash, and in colours, for each colour takes a way of its own; high ones
// hardly stir. No beat is heard in it: three swings that never fall together.
// (Seen from above the air nothing shakes.)
fn shaken(own: vec3f, lift: f32) -> vec3f {
    let air = pow(clamp(1.0 - lift, 0.0, 1.0), 2.5) * exp(-max(g.misc.x, 0.0) / 9000.0);
    let much = mix(0.10, 0.62, air) * select(1.0, 0.0, g.skip.y > 0.0 || g.misc.x > 6.0e4);
    let t = g.ticks.x * (1.0 + 0.5 * own.z) + own.x * 170.0;
    let apart = vec3f(-1.0, 0.0, 1.0) * (0.15 + 1.0 * air);
    let swings = sin(t * 5.3 + apart) * 0.45 + sin(t * 8.9 + own.y * 40.0 + apart * 1.6) * 0.33
        + sin(t * 2.17 + own.z * 60.0) * 0.22;
    return max(vec3f(1.0) + swings * much, vec3f(0.05));
}

// Three numbers from 0 to 1 for a cell, by whole numbers only: so `heavens/stars.rs`,
// which makes the same sums, knows of every star here where it stands and what
// it is called. **They must stay alike**, and so must what follows from them for
// the first grid below: `lot` and `star_in` there.
fn star_lot(cell: vec3i, salt: u32) -> vec3f {
    var v = bitcast<vec3u>(cell) + vec3u(salt * 747796405u, salt * 2891336453u, salt);
    v = v * 1664525u + 1013904223u;
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    v ^= v >> vec3u(16u);
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    return vec3f(v >> vec3u(8u)) / 16777216.0;
}

// Stars far away: points, and never discs. What tells how deep the sky is, is
// how many faint ones stand behind each bright one: for every step in
// brightness there are three times as many. Only the few brightest have a
// glare about them, which is the eye's. Each world has its own (`turns.w`).
fn storybook(fixed: vec3f, pixel: f32) -> vec3f {
    let much = g.look[9].w;
    var c = vec3f(0.0);
    // Back from the sky that stands still to the one that is seen.
    let dir = vec3f(fixed.x * g.misc.z - fixed.z * g.misc.w, fixed.y, fixed.x * g.misc.w + fixed.z * g.misc.z);
    let up = normalize(-g.center.xyz);
    let lift = max(dot(dir, up), 0.0);
    if (much > 0.0) {
        for (var layer = 0; layer < 3; layer++) {
            let salt = u32(g.turns.w) * 8u + u32(layer) * 2u;
            let dense = array<f32, 3>(33.5, 60.5, 107.5)[layer];
            let grid = fixed * dense;
            let cell = floor(grid);
            let own = star_lot(vec3i(cell), salt);
            if (own.x < array<f32, 3>(0.78, 0.82, 0.84)[layer]) { continue; }
            let star = normalize(cell + 0.25 + 0.5 * star_lot(vec3i(cell), salt + 1u));
            // Where it is seen it must lie well within this very cell, or part
            // of it would not be drawn.
            let part = star * dense - cell;
            if (any(part < vec3f(0.08)) || any(part > vec3f(0.92))) { continue; }
            // The first layer has the bright ones, the last only faint ones.
            let least = array<f32, 3>(0.19, 0.075, 0.028)[layer];
            let bright = min(least * pow(max(own.y, 0.004), -0.84), array<f32, 3>(5.0, 1.2, 0.30)[layer]);
            // (The brightest a little wider: they are what one steers by.)
            let size = max(0.00095, pixel * 0.46) * (1.0 + 0.30 * smoothstep(2.0, 5.0, bright));
            let away = length(fixed - star) / size;
            if (away > 22.0) { continue; }
            // By its warmth, from blue-white to orange; most are near white.
            var hue = mix(vec3f(0.74, 0.84, 1.0), vec3f(1.0, 0.97, 0.92), smoothstep(0.0, 0.55, own.z));
            hue = mix(hue, vec3f(1.0, 0.72, 0.46), smoothstep(0.72, 1.0, own.z));
            // Its glare ends softly at the sides of its cell.
            let side = min(grid - cell, vec3f(1.0) - (grid - cell));
            let glare = smoothstep(1.0, 4.0, bright) * smoothstep(0.0, 0.12, min(side.x, min(side.y, side.z)))
                * (0.055 * exp(-away * 0.75) + 0.010 * exp(-away * 0.22));
            // In a coarse picture a point is a wide dot. The faint ones pay for that in
            // light, or the many would drown the few that one steers by.
            let coarse = mix(min(pow(0.00135 / max(size, 1.0e-5), 1.5), 1.0), 1.0, smoothstep(1.5, 4.0, bright));
            c += hue * shaken(own, lift) * bright * coarse * (exp(-away * away) + glare);
        }
        // Low down there is ten times as much air in the way: they grow dim, and redder.
        // (From above the air there is none.)
        let thick = (1.0 / (lift + 0.07) - 1.0) * exp(-max(g.misc.x, 0.0) / 9000.0);
        c *= exp(-max(thick, 0.0) * vec3f(0.045, 0.075, 0.13)) * much;
        c += moonglow(dir);
    }
    // One light that stands in no chart (`cam_x.w` to `cam_z.w`; see `heavens/stranger.rs`).
    // It is near: it does not shimmer, and hardly any air dims it.
    let alone = vec3f(g.cam_x.w, g.cam_y.w, g.cam_z.w);
    let shines = length(alone);
    if (shines > 0.0) {
        let wide = 0.9 * max(0.0021, pixel * 0.95);
        let off = length(dir - alone / shines) / wide;
        if (off < 30.0) {
            // (No brighter than a colour can be and stay one: all above goes white in the
            // eye. So it is wide rather than bright, and has more of a glow about it.)
            c += vec3f(0.006, 0.050, 0.30) * shines * (0.85 * exp(-off * off) + 0.14 * exp(-off * 0.62) + 0.022 * exp(-off * 0.18));
        }
    }
    let cloud = g.look[10].w;
    if (cloud > 0.0) {
        let bend = vec3f(puffs(fixed * 2.3), puffs(fixed * 2.3 + 9.0), puffs(fixed * 2.3 + 21.0));
        let drift = heaps(fixed * 3.1 + bend * 1.8);
        let veil = smoothstep(0.44, 0.78, drift);
        let heart = smoothstep(0.62, 0.86, heaps(fixed * 4.6 + bend * 2.4 + 5.0));
        c += (g.look[13].rgb * veil * 1.1 + g.look[11].rgb * heart * veil * 0.10) * cloud;
    }
    return c;
}

// The glow that thin damp air hangs close about each moon: bright at its rim,
// gone some ten widths off, so that the stars beside it stay. In the moon's own
// colour, as strong as so much of its face is lit.
fn moonglow(dir: vec3f) -> vec3f {
    var sum = vec3f(0.0);
    for (var i = 0u; i < u32(g.moon_count.x); i++) {
        let m = g.moons[i];
        let far = length(m.at.xyz);
        let wide = m.at.w / far * g.moon_count.y;
        let off = length(dir - m.at.xyz / far);
        if (off > 0.60 || dot(dir, m.at.xyz) <= 0.0) { continue; }
        let past = max(off - wide, 0.0);
        // (With air and seas it is green, and dry and hot it is of rust.)
        let hue = mix(mix(vec3f(0.92, 0.90, 0.86), vec3f(1.0, 0.62, 0.40), clamp(m.more.x, 0.0, 1.0)), vec3f(0.62, 0.95, 0.80), smoothstep(0.02, 0.15, m.ax.w));
        // Larger moons fill more air with light.
        let much = clamp(wide / 0.018, 0.15, 1.4) * (0.15 + 0.85 * m.more.z);
        sum += hue * much * (0.095 * exp(-past / 0.014) + 0.048 * exp(-past / 0.050) + 0.014 * exp(-past / 0.16));
    }
    return sum;
}

// Soft clouds of light, from 0 to 1.
fn heaps(p: vec3f) -> f32 {
    return puffs(p) * 0.5 + puffs(p * 2.03 + 7.1) * 0.3 + puffs(p * 4.1 + 3.3) * 0.2;
}
