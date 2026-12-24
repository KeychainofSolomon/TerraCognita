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

// Stars as a child would draw them, over a sky with clouds of its own:
// large, many, and a few of them very bright.
fn storybook(fixed: vec3f, pixel: f32) -> vec3f {
    let much = g.look[9].w;
    var c = vec3f(0.0);
    if (much > 0.0) {
        for (var layer = 0; layer < 2; layer++) {
            let grid = fixed * select(34.0, 61.0, layer == 1) + f32(layer) * 17.0;
            let cell = floor(grid);
            let r = random3(cell + 300.0);
            // Only cells that the sky passes through hold a star one can see.
            let at = cell + 0.25 + 0.5 * r.yzx;
            let star = normalize(at - f32(layer) * 17.0);
            if (r.x < mix(0.80, 0.90, f32(layer)) || abs(length(at - f32(layer) * 17.0) - select(34.0, 61.0, layer == 1)) > 0.5) { continue; }
            let big = pow(fract(r.y * 9.7), 5.0);
            let size = max(mix(0.0010, 0.0034, big), pixel * 0.5);
            let away = length(fixed - star) / size;
            let twinkle = 0.75 + 0.25 * sin(g.ticks.x * (2.0 + 3.0 * r.z) + r.x * 90.0);
            c += mix(vec3f(0.78, 0.80, 1.0), vec3f(1.0, 0.86, 0.70), step(0.72, r.z))
                * mix(0.20, 1.8, big) * twinkle * exp(-away * away * 0.8);
        }
        c *= much;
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

// Soft clouds of light, from 0 to 1.
fn heaps(p: vec3f) -> f32 {
    return puffs(p) * 0.5 + puffs(p * 2.03 + 7.1) * 0.3 + puffs(p * 4.1 + 3.3) * 0.2;
}
