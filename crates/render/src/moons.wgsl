// The moons. All four are drawn by the same code; what sets them apart are the
// numbers of their row in heavens.rs: air, water, ice, and heat from inside.

const RUST_GLOW = vec3f(3.2, 0.62, 0.09);

// What lies on a moon's ground at one place.
struct MoonGround {
    color: vec3f,
    tilt: vec3f, // how the ground leans: added to the way it faces
    glow: vec3f, // light of its own
    cloud: f32,
};

// Fine detail from 0 to 1, as `ragged`, that leaves out what a pixel of the
// width `pixel` (in moon radii) could not show.
fn moon_detail(p: vec3f, pixel: f32) -> f32 {
    let turn = mat3x3f(0.00, 0.80, 0.60, -0.80, 0.36, -0.48, -0.60, -0.48, 0.64);
    var q = p;
    var sum = 0.0;
    var weight = 0.5;
    var finest = pixel * 2.0;
    for (var i = 0; i < 6; i++) {
        let keep = 1.0 - smoothstep(0.35, 0.9, finest);
        if (keep <= 0.0) { break; }
        sum += (blotches(q + f32(i) * 3.7) - 0.5) * weight * keep;
        weight *= 0.55;
        q = turn * q * 2.1;
        finest *= 2.1;
    }
    return sum + 0.5;
}

// Craters of about one size. xyz: how the ground leans, w: bright (above 0)
// where rock was thrown out, dark (below) on the floors.
fn craters(p: vec3f, per_radius: f32, seed: f32, pixel: f32) -> vec4f {
    let keep = 1.0 - smoothstep(0.12, 0.35, pixel * per_radius);
    if (keep <= 0.0) { return vec4f(0.0); }
    let q = p * per_radius;
    let base = floor(q - 0.5);
    var lean = vec3f(0.0);
    var tone = 0.0;
    for (var c = 0u; c < 8u; c++) {
        let cell = base + vec3f(f32(c & 1u), f32((c >> 1u) & 1u), f32(c >> 2u));
        let r = random3(cell + 300.0 + seed);
        let size = 0.07 + 0.33 * r.x * r.x * r.x;
        // The middle of a crater lies on the ground, not in the rock below.
        let middle = normalize(cell + 0.5 + (r - 0.5) * 0.5) * per_radius;
        let off = q - middle;
        let away = length(off) / size;
        if (away > 2.0) { continue; }
        // A bowl inside, a raised rim, and a slope that runs out.
        let slope = away * (1.0 - smoothstep(0.80, 1.0, away))
            - 0.9 * smoothstep(0.88, 1.05, away) * (1.0 - smoothstep(1.05, 1.7, away));
        lean -= normalize(off + vec3f(1.0e-5)) * slope;
        let young = step(0.80, r.z);
        tone += young * 0.6 * (1.0 - smoothstep(0.7, 1.9, away)) - 0.16 * (1.0 - smoothstep(0.6, 1.0, away));
    }
    return vec4f(lean, tone) * keep;
}

// Where the great volcanoes of a moon stand.
fn vent(i: i32, seed: f32) -> vec4f {
    let r = random3(vec3f(f32(i) * 7.3 + 1.0, seed, 41.0 + f32(i)));
    let z = r.x * 1.5 - 0.75;
    let a = r.y * 6.2831853;
    let s = sqrt(1.0 - z * z);
    return vec4f(s * cos(a), z, s * sin(a), 0.5 + 0.5 * r.z);
}

// Water: dark where deep, pale in the shallows, and thick with algae that the
// currents draw out into swirls.
fn moon_water(p: vec3f, depth: f32, pixel: f32) -> vec3f {
    let water = mix(vec3f(0.016, 0.088, 0.082), vec3f(0.006, 0.026, 0.044), smoothstep(0.0, 0.10, depth));
    let drawn = p * 3.4 + 1.6 * vec3f(blotches(p * 2.9 + 1.0), blotches(p * 2.9 + 9.0), blotches(p * 2.9 + 17.0));
    let swirl = moon_detail(drawn, pixel * 5.0);
    let thick = smoothstep(0.44, 0.62, swirl);
    // Drawn out along the currents into streaks.
    let streaks = smoothstep(0.35, 0.75, blotches(vec3f(swirl * 22.0, drawn.xy * 1.3)));
    return mix(water, vec3f(0.026, 0.135, 0.060), thick * (0.45 + 0.50 * streaks));
}

fn moon_ground(m: Moon, p: vec3f, pixel: f32) -> MoonGround {
    let air = smoothstep(0.02, 0.15, m.ax.w);
    let fire = m.more.x;
    let seed = m.more.y;
    let high = moon_detail(p * 1.7 + seed, pixel * 1.7);
    let fine = moon_detail(p * 5.3 + seed + 19.0, pixel * 5.3);
    var out: MoonGround;

    // Bare ground: pale dust, with old dark plains of lava, full of craters.
    let plains = smoothstep(0.53, 0.60, high + (fine - 0.5) * 0.10);
    var bare = mix(vec3f(0.150, 0.138, 0.122), vec3f(0.066, 0.062, 0.060), plains) * (0.72 + 0.56 * fine);
    let old = 1.0 - max(air, smoothstep(0.1, 0.4, fire));
    if (old > 0.0) {
        // Ice flows, and heals; it keeps fewer craters than dust.
        let kept = old * (1.0 - 0.7 * m.az.w);
        let large = craters(p, 3.0, seed, pixel);
        let small = craters(p, 8.0, seed + 5.0, pixel);
        out.tilt = (large.xyz * (1.0 - 0.5 * plains) + small.xyz * 0.7) * 0.55 * kept;
        bare *= max(1.0 + (large.w + small.w * 0.8) * kept, 0.4);
    }

    // Under air: forests near the water, scrub further off, sand and rock in
    // the dry heart of the land.
    let level = 0.5 + (m.ay.w - 0.5) * 0.36;
    let h = high - level;
    if (air > 0.0) {
        let dry = smoothstep(0.02, 0.17, h + (fine - 0.5) * 0.16);
        var land = mix(vec3f(0.014, 0.058, 0.022), vec3f(0.036, 0.094, 0.032), smoothstep(0.40, 0.62, fine));
        land = mix(land, vec3f(0.112, 0.112, 0.050), smoothstep(0.25, 0.60, dry));
        land = mix(land, vec3f(0.235, 0.150, 0.080) * (0.75 + 0.5 * fine), smoothstep(0.60, 0.95, dry));
        let shore = max(0.006, pixel * 0.25);
        if (m.ay.w > 0.0) { land = mix(land, moon_water(p + seed, -h, pixel), smoothstep(shore, -shore, h)); }
        bare = mix(bare, land, air);
        let drift = vec3f(g.heights.y, 0.0, g.heights.y * 0.6);
        out.cloud = smoothstep(0.54, 0.68, moon_detail(p * vec3f(2.6, 4.4, 2.6) + seed + 50.0 + drift, pixel * 4.0)) * air;
    }

    // Heat from inside: plains of sulphur, frost of sulphur on the high ground,
    // and dark lakes and flows of lava around the great volcanoes.
    if (fire > 0.02) {
        let hot = smoothstep(0.02, 0.30, fire);
        var sulphur = mix(vec3f(0.290, 0.205, 0.062), vec3f(0.225, 0.110, 0.038), smoothstep(0.42, 0.60, high));
        sulphur = mix(sulphur, vec3f(0.345, 0.325, 0.235), smoothstep(0.52, 0.66, fine) * 0.8);
        sulphur = mix(sulphur, vec3f(0.115, 0.050, 0.026), smoothstep(0.50, 0.85, abs(p.y) + (fine - 0.5) * 0.5));
        for (var i = 0; i < 9; i++) {
            let v = vent(i, seed);
            let size = 0.10 + 0.15 * v.w * v.w;
            let away = length(p - v.xyz) / size + (fine - 0.5) * 1.6;
            // A ring of red where the plume falls back.
            let ring = exp(-pow((away - 2.0) / 0.45, 2.0)) * step(0.72, v.w);
            sulphur = mix(sulphur, vec3f(0.260, 0.055, 0.022), ring * 0.8);
            let flow = 1.0 - smoothstep(0.75, 1.15, away);
            sulphur = mix(sulphur, vec3f(0.026, 0.020, 0.018), flow * 0.92);
            // Molten in the middle, and in cracks through the crust.
            let cracks = smoothstep(0.045, 0.0, abs(fine - 0.5)) * 0.35;
            out.glow += RUST_GLOW * flow * max(1.0 - smoothstep(0.05, 0.45, away), cracks) * fire * v.w;
        }
        bare = mix(bare, sulphur, hot);
    }

    // Ice: caps at the poles where there is little of it, everywhere but in
    // some dark places where there is much.
    if (m.az.w > 0.0) {
        let much = smoothstep(0.2, 0.6, m.az.w);
        let score = mix(abs(p.y) + (fine - 0.5) * 0.22, clamp((high - 0.5) * 2.6 + 0.5, 0.0, 1.0), much);
        let iced = smoothstep(-0.03, 0.03, score - (1.0 - m.az.w));
        // Long cracks where the ice was pulled apart, stained by what welled up
        // in them. Each runs along a circle around the moon, bent a little.
        var stain = 0.0;
        if (much > 0.0) {
            let width = max(0.010, pixel * 1.2);
            for (var i = 0; i < 14; i++) {
                let r = random3(vec3f(f32(i) * 3.1 + 11.0, seed + 2.0, 7.0));
                let across = normalize(r * 2.0 - 1.0);
                let line = abs(dot(p, across) - (r.x - 0.5) * 0.9 + (high - 0.5) * 0.22 + (fine - 0.5) * 0.05);
                let part = smoothstep(0.40, 0.60, blotches(p * 1.6 + f32(i) * 9.0));
                let wide = width * (0.6 + 1.4 * r.y);
                stain = max(stain, (1.0 - smoothstep(0.0, wide, line)) * part * 0.010 / width);
            }
        }
        var ice = vec3f(0.235, 0.265, 0.290) * (0.70 + 0.60 * fine);
        ice = mix(ice, vec3f(0.150, 0.092, 0.062), stain * 0.8 * much);
        // Old ice is stained too, in broad stretches.
        ice = mix(ice, vec3f(0.190, 0.165, 0.135), smoothstep(0.50, 0.40, high) * 0.7 * much);
        bare = mix(bare, ice, iced * (1.0 - 0.3 * fire));
    }
    out.color = mix(bare, vec3f(0.44, 0.47, 0.45), out.cloud * 0.75);
    return out;
}

// Light that the sun still sends to a place near a moon, past the planet:
// x for white light, y for the red that the planet's air bends into its shadow.
fn planet_shadow(at: vec3f) -> vec2f {
    let from_planet = at - g.center.xyz;
    let behind = -dot(from_planet, g.sun.xyz);
    if (behind <= 0.0) { return vec2f(1.0, 0.0); }
    let beside = length(from_planet + g.sun.xyz * behind);
    let soft = behind * g.sun.w / g.moon_count.y;
    let light = smoothstep(g.center.w - soft, g.center.w + soft, beside);
    return vec2f(light, 1.0 - light);
}

// One moon along a line of sight: colour, already weighed by how much of what
// lies behind it is hidden, and that share.
fn moon_seen(m: Moon, seen: vec3f, seen_pixel: f32) -> vec4f {
    let radius = m.at.w;
    let far = length(m.at.xyz);
    let middle = m.at.xyz / far;
    let forward = dot(seen, middle);
    let larger = g.moon_count.y;
    // Air and plumes reach a little beyond the ground.
    let reach = radius * 1.35;
    if (forward <= 0.0 || length(seen - middle * forward) > reach / far * larger * 1.2) { return vec4f(0.0); }
    // Drawn larger than life: look where a view that much closer to its
    // middle would look.
    let dir = normalize(middle * forward + (seen - middle * forward) / larger);
    let along = dot(dir, m.at.xyz);
    let nearest = (dir * along - m.at.xyz) / radius;
    let miss = length(nearest);
    let pixel = max(seen_pixel / larger * far / radius, 1.0e-4);
    let sun = g.sun.xyz;
    let shadow = planet_shadow(m.at.xyz + nearest * radius);
    let sunlight = vec3f(2.3, 2.2, 2.0) * shadow.x + vec3f(0.30, 0.055, 0.02) * shadow.y;
    let air = m.ax.w;
    var color = vec3f(0.0);
    var cover = 0.0;

    // The ground.
    let edge = clamp((1.0 - miss) / pixel + 0.5, 0.0, 1.0);
    if (edge > 0.0) {
        let n = normalize(nearest - dir * sqrt(max(1.0 - miss * miss, 0.0)));
        let p = vec3f(dot(n, m.ax.xyz), dot(n, m.ay.xyz), dot(n, m.az.xyz));
        let slant = max(dot(n, -dir), 0.0);
        // Towards the edge a pixel covers more ground.
        let ground = moon_ground(m, p, pixel / max(slant, 0.25));
        let lean = m.ax.xyz * ground.tilt.x + m.ay.xyz * ground.tilt.y + m.az.xyz * ground.tilt.z;
        let facing = normalize(n + lean);
        let sun_flat = dot(n, sun);
        // Dust throws light back the way it came, so that a full moon is as
        // bright at its edge as in its middle. Seas and forests do not.
        let sun_up = max(dot(facing, sun), 0.0) * smoothstep(-0.02, 0.06, sun_flat);
        let dusty = sun_up * 1.5 / (sun_up + slant + 0.10);
        let thick = smoothstep(0.02, 0.15, air);
        let lit = mix(dusty, sun_up, thick);
        // The night side is faintly lit by the planet.
        let to_planet = normalize(g.center.xyz - m.at.xyz);
        let planet_shine = vec3f(0.030, 0.042, 0.060) * max(dot(n, to_planet), 0.0) + vec3f(0.008, 0.010, 0.013);
        color = ground.color * (sunlight * lit + planet_shine) + ground.glow;
        // Its own air: thicker the more slanted the look through it. Haze is lit
        // a good way past the line between day and night.
        if (air > 0.001) {
            let haze = 1.0 - exp(-air * 1.0 / (slant + 0.22));
            let day = smoothstep(-0.22, 0.45, sun_flat);
            let dusk = exp(-pow((sun_flat - 0.02) / 0.13, 2.0));
            let tint = vec3f(0.115, 0.190, 0.148) * day + vec3f(0.150, 0.062, 0.030) * dusk * 0.7;
            color = mix(color, tint * sunlight, haze);
        }
        color *= edge;
        cover = edge;
    }
    if (miss > 1.0 - pixel) {
        let up = nearest / max(miss, 1.0e-4);
        let above = max(miss - 1.0, 0.0);
        let sun_flat = dot(up, sun);
        // The haze of its air, seen from the side against the dark. It throws
        // light forwards: a moon with the sun behind it wears a ring.
        if (air > 0.001) {
            // Its weak pull lets the air reach high.
            let deep = (0.55 * exp(-above / 0.022) + 0.30 * exp(-above / 0.075)) * (1.0 - exp(-air * 8.0))
                * (1.0 - smoothstep(0.22, 0.34, above)) * (1.0 - edge);
            let ahead = pow(max(dot(dir, sun), 0.0), 12.0);
            let day = max(smoothstep(-0.25, 0.45, sun_flat), ahead);
            color += vec3f(0.105, 0.180, 0.145) * sunlight * day * deep * (1.0 + 2.5 * ahead);
            cover = max(cover, deep * 0.6);
        }
        // Plumes of the volcanoes at the edge: fountains that fall back.
        if (m.more.x > 0.02) {
            let p = vec3f(dot(up, m.ax.xyz), dot(up, m.ay.xyz), dot(up, m.az.xyz));
            for (var i = 0; i < 9; i++) {
                let v = vent(i, m.more.y);
                if (v.w < 0.62) { continue; }
                let tall = 0.24 * v.w * sqrt(m.more.x * 2.0);
                let aside = length(p - v.xyz) / (tall * 1.15);
                if (aside > 1.0) { continue; }
                let roof = tall * (1.0 - aside * aside);
                let shell = exp(-pow((above - roof * 0.85) / (tall * 0.20), 2.0)) * (1.0 - aside);
                let inside = (1.0 - smoothstep(roof * 0.4, roof * 1.05, above)) * 0.45;
                let stem = exp(-aside * aside * 22.0) * (1.0 - smoothstep(0.0, roof * 0.9, above));
                let dust = (shell + inside + stem) * (1.0 - edge);
                let day = smoothstep(-0.30, 0.10, sun_flat);
                color += dust * (vec3f(0.115, 0.120, 0.150) * sunlight * day
                    + RUST_GLOW * 0.10 * stem);
            }
        }
    }
    return vec4f(color, cover);
}

// All moons along a line of sight, the nearer ones in front.
fn moons_seen(dir: vec3f, pixel: f32) -> vec4f {
    var out = vec4f(0.0);
    var nearest = 0.0;
    for (var i = 0u; i < u32(g.moon_count.x); i++) {
        let one = moon_seen(g.moons[i], dir, pixel);
        if (one.a <= 0.0 && one.g <= 0.0) { continue; }
        let far = length(g.moons[i].at.xyz);
        if (far < nearest || nearest == 0.0) {
            out = one + out * (1.0 - one.a);
            nearest = far;
        } else {
            out += one * (1.0 - out.a);
        }
    }
    return out;
}

// Share of the sun's disc that the moons leave uncovered, seen from a point.
fn sun_share(p: vec3f) -> f32 {
    if (g.heights.w < 0.5) { return 1.0; }
    var share = 1.0;
    let sun = g.sun.w;
    for (var i = 0u; i < u32(g.moon_count.x); i++) {
        let to = g.moons[i].at.xyz - p;
        let far = length(to);
        let apart = length(to / far - g.sun.xyz);
        let disc = g.moons[i].at.w / far * g.moon_count.y;
        let hidden = clamp((disc + sun - apart) / (2.0 * min(disc, sun)), 0.0, 1.0);
        share *= 1.0 - min(1.0, disc * disc / (sun * sun)) * hidden * hidden * (3.0 - 2.0 * hidden);
    }
    return share;
}

// The last of the rubble from the old moon: a belt of dust and rocks along the
// path of the greatest. One description at two scales: a glow from far, and
// single points of light.
fn debris(dir: vec3f, pixel: f32) -> vec3f {
    let axis = g.ring.xyz;
    let height = dot(dir, axis);
    if (abs(height) > 0.16) { return vec3f(0.0); }
    let lat = asin(height);
    let start = normalize(cross(axis, vec3f(0.31, 0.02, 0.95)));
    let lon = atan2(dot(dir, cross(axis, start)), dot(dir, start));
    let round = vec3f(cos(lon), sin(lon), 0.0);
    // Ancient, so spread all the way around, but torn into clumps and streaks.
    let clumps = 0.35 + 1.3 * blotches(round * 5.0 + 3.0) * (0.35 + 1.3 * blotches(round * 17.0 + 8.0));
    // Three lanes with darker gaps, each a little out of line with the others.
    var dust = 0.0;
    for (var k = 0; k < 3; k++) {
        let lane = array<vec3f, 3>(vec3f(-0.030, 0.011, 0.55), vec3f(0.001, 0.016, 1.0), vec3f(0.034, 0.008, 0.45))[k];
        let bent = lane.x + 0.006 * sin(lon * 2.0 + f32(k) * 2.1);
        let grain = 0.55 + 0.9 * blotches(vec3f(round.xy * 22.0, lat * 260.0) + f32(k) * 13.0);
        dust += exp(-pow((lat - bent) / lane.y, 2.0)) * lane.z * grain;
    }
    dust *= clumps;
    let haze = exp(-pow(lat / 0.055, 2.0)) * clumps;
    // Dust shines most when lit from behind.
    let lit = 0.45 + 0.55 * (0.5 + 0.5 * dot(dir, g.sun.xyz));
    var c = vec3f(0.30, 0.26, 0.21) * (dust * 0.050 + haze * 0.012) * lit;
    // Rocks, fine and coarse. Those nearer the planet circle faster (Kepler).
    for (var s = 0; s < 4; s++) {
        let coarse = s == 3;
        let cells = select(vec2f(1100.0, 170.0), vec2f(260.0, 42.0), coarse);
        let pace = array<f32, 4>(1.17, 1.0, 0.84, 1.0)[s];
        let around = fract((lon - pace * g.ring.w) / 6.2831853 + 1.0) * cells.x;
        let uv = vec2f(around, lat * cells.y + 64.0);
        let cell = floor(uv);
        let r = random3(vec3f(cell, f32(s) * 17.0 + 3.0));
        if (r.x > select(0.045, 0.06, coarse)) { continue; }
        let off = (uv - cell - (0.25 + 0.5 * r.yz)) / cells * vec2f(6.2831853 * cos(lat), 1.0);
        let size = clamp(select(0.0004, 0.0012, coarse), pixel * 0.35, pixel * 1.8);
        let away = length(off) / size;
        // Great ones tumble, and glint as their flat sides pass.
        let tumble = select(1.0, 0.45 + 0.55 * abs(sin(g.ring.w * 60.0 + r.y * 40.0)), coarse);
        let bright = (pow(fract(r.x * 137.7), 5.0) * 0.45 + 0.04) * select(1.0, 1.5, coarse) * tumble;
        c += vec3f(0.95, 0.86, 0.74) * bright * exp(-away * away) * min(dust * 1.2 + haze * 0.25, 1.2) * lit;
    }
    return c;
}
