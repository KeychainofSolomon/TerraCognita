// The mouth of a gate: a ball in which the far place is seen, its light bent
// as `gate.rs` in the world generator works it out. The table of how far a
// line of sight swings round comes with every picture; here it is looked up.
// The far place is the real one, painted from its own gate (`passage.rs`), as
// soon as that is ready. From far off, and until then, it is a made one: its
// true sun and the true place of what stands in its sky, over plain ground.
// Read together with planet.wgsl.

struct Mouth {
    at: vec4f,     // its middle from the camera; w: the angle of its rim
    east: vec4f,   // the near place's bearings; w of the first: how the lines
    up: vec4f,     // of the table crowd; of the second: how many there are;
    north: vec4f,  // of the third: 0 for a made-up moon, 1 for a made-up world,
                   // 2 if the far place itself has been painted
    sun: vec4f,    // where the far place's sun stands, in its own bearings;
                   // w: the angle out to which light is bent
    home: vec4f,   // on a moon, where the world hangs; w: its angle
    ground: vec4f, // colour of the far ground; w: metres that the mouth hangs over it
    lines: array<vec4f, 200>, // the swing of each line: first those that go
                              // through, then those that stay
}
@group(2) @binding(9) var<uniform> mouth: Mouth;

@group(2) @binding(10) var behind: texture_2d<f32>;
@group(2) @binding(11) var beyond: texture_2d_array<f32>;

// The far place as it is: which of its six pictures, and where in it. `x` is
// east there, `y` up and `z` north. The order is that of `Behind::WAYS`.
fn far_seen(dir: vec3f) -> vec3f {
    let lie = abs(dir);
    var side = 0;
    var forward = lie.x;
    // What lies to the right of the picture's middle, and what over it.
    var at = vec2f(0.0);
    if (lie.x >= lie.y && lie.x >= lie.z) {
        side = select(1, 0, dir.x > 0.0);
        at = vec2f(select(1.0, -1.0, dir.x > 0.0) * dir.z, dir.y);
    } else if (lie.y >= lie.z) {
        forward = lie.y;
        side = select(3, 2, dir.y > 0.0);
        at = vec2f(select(1.0, -1.0, dir.y > 0.0) * dir.x, dir.z);
    } else {
        forward = lie.z;
        side = select(5, 4, dir.z > 0.0);
        at = vec2f(select(-1.0, 1.0, dir.z > 0.0) * dir.x, dir.y);
    }
    // (Never past the middle of its last dots, or two sides would mix.)
    let inset = 0.5 / f32(textureDimensions(beyond).x);
    let uv = clamp(at / forward * vec2f(0.5, -0.5) + 0.5, vec2f(inset), vec2f(1.0 - inset));
    return textureSampleLevel(beyond, weather_look, uv, side, 0.0).rgb;
}

// The picture as it stands, kept to be looked at while it is drawn over.
@fragment
fn fs_keep(in: SkyOut) -> @location(0) vec4f {
    return textureLoad(behind, vec2i(in.clip.xy), 0);
}

// Read from one half of the table: the lines that go through, then those that
// stay. `share` is 1 far from the rim and 0 at it.
fn read_line(share: f32, half: u32) -> f32 {
    let last = mouth.up.w - 1.0;
    let place = clamp(-log(max(share, 1e-7)) / mouth.east.w * last, 0.0, last - 1e-3);
    let i = u32(place) + half * u32(mouth.up.w);
    let a = mouth.lines[i >> 2u][i & 3u];
    let b = mouth.lines[(i + 1u) >> 2u][(i + 1u) & 3u];
    return mix(a, b, fract(place));
}

fn swing_at(aim: f32) -> f32 {
    return read_line(1.0 - aim / mouth.at.w, 0u);
}

fn far_sun(dir: vec3f) -> vec3f {
    let size = max(g.sun.w, 0.004);
    return g.look[0].rgb * 30.0 * (1.0 - smoothstep(size * 0.9, size * 1.1, length(dir - mouth.sun.xyz)));
}

// Craters of one size: a bowl with its far wall lit, and a rim with its near
// side lit.
fn dust_bowls(p: vec2f, size: f32) -> f32 {
    let cell = floor(p / size);
    let r = random3(vec3f(cell, size));
    if (r.x < 0.35) { return 1.0; }
    let wide = 0.16 + 0.24 * r.y;
    let off = p / size - cell - 0.5 - (r.yz - 0.5) * (0.9 - 2.0 * wide);
    let out = length(off) / wide;
    let facing = dot(off / max(length(off), 1e-4), mouth.sun.xz);
    let bowl = facing * smoothstep(0.15, 0.80, out) * (1.0 - smoothstep(0.86, 1.0, out));
    let rim = -facing * smoothstep(0.90, 1.05, out) * (1.0 - smoothstep(1.05, 1.24, out));
    return clamp(1.0 + 0.75 * bowl - 0.6 * rim, 0.15, 1.8);
}

// A moon: black sky with the world in it, over grey dust.
fn far_moon(dir: vec3f) -> vec3f {
    let sun = mouth.sun.xyz;
    let light = g.look[0].rgb * day_at(1.0).sun;
    let around = normalize(dir.xz + vec2f(1e-5, 0.0));
    // Hills at the edge of sight, and lower ones before them.
    let far_hill = 0.02 + 0.13 * blotches(vec3f(around * 2.1, 5.0)) + 0.03 * blotches(vec3f(around * 9.0, 2.0));
    let near_hill = -0.02 + 0.08 * blotches(vec3f(around * 3.3, 14.0));
    let dim = vec3f(0.004, 0.005, 0.008);
    if (dir.y < far_hill) {
        var c = mouth.ground.rgb * (light * max(sun.y, 0.0) + dim);
        if (dir.y >= near_hill) {
            // The side that is turned to the sun is lit, the other hardly.
            let slope = blotches(vec3f(around * 9.0, dir.y * 26.0)) - 0.5;
            return c * (0.72 + 0.35 * dot(around, -sun.xz) + 0.9 * slope);
        }
        if (dir.y >= 0.0) {
            return c * (0.95 + 0.4 * (blotches(vec3f(around * 14.0, dir.y * 40.0)) - 0.5));
        }
        let p = dir.xz * (mouth.ground.w / max(-dir.y, 4e-3));
        c *= 0.70 + 0.30 * blotches(vec3f(p * 0.9, 3.0)) + 0.34 * blotches(vec3f(p * 0.07, 9.0));
        return c * dust_bowls(p, 26.0) * dust_bowls(p + 7.3, 7.0) * dust_bowls(p - 3.1, 2.1);
    }
    let off = dir - mouth.home.xyz;
    let size = mouth.home.w;
    let out = length(off) / size;
    if (out < 1.0) {
        // The world: sea, land and cloud, lit from where its sun stands.
        let n = normalize(off / size - mouth.home.xyz * sqrt(1.0 - out * out));
        let land = smoothstep(0.50, 0.56, blotches(n * 2.2 + 7.0));
        let cloud = smoothstep(0.48, 0.72, blotches(n * vec3f(3.0, 7.0, 3.0) + 21.0));
        let c = mix(mix(vec3f(0.012, 0.035, 0.085), vec3f(0.075, 0.085, 0.040), land), vec3f(0.55), cloud);
        return c * light * max(dot(n, sun), 0.0);
    }
    return stars(dir, g.misc.y * 6.0) + far_sun(dir);
}

// The world: its day or its night, over the ground that lies round its gate.
fn far_world(dir: vec3f) -> vec3f {
    let sun = mouth.sun.xyz;
    let here = day_at(sun.y);
    let night = vec3f(0.006, 0.010, 0.017);
    let hazy = here.sky * 1.15 + night;
    if (dir.y < 0.0) {
        let far = mouth.ground.w / max(-dir.y, 2e-3);
        let p = dir.xz * far;
        let grown = 0.60 + 0.45 * blotches(vec3f(p * 1.7, 3.0)) + 0.35 * blotches(vec3f(p * 0.11, 9.0));
        let c = mouth.ground.rgb * grown * (g.look[0].rgb * here.sun * max(sun.y, 0.0) + here.sky + night);
        return mix(c, hazy, 1.0 - exp(-far / 260.0));
    }
    var c = mix(hazy, here.sky * 0.62 + night * 0.7, smoothstep(0.0, 0.7, dir.y));
    c += far_sun(dir) * step(0.0, sun.y) + stars(dir, g.misc.y * 6.0) * (1.0 - smoothstep(-0.2, 0.0, sun.y));
    let q = dir.xz / (dir.y + 0.12);
    let cloud = smoothstep(0.52, 0.74, blotches(vec3f(q * 1.3, 4.0))) * smoothstep(0.02, 0.2, dir.y);
    return mix(c, g.look[0].rgb * here.sun * 0.20 + here.sky * 0.9 + night, cloud * 0.8);
}

fn far_place(dir: vec3f) -> vec3f {
    if (mouth.north.w > 1.5) { return far_seen(dir); }
    if (mouth.north.w > 0.0) { return far_world(dir); }
    return far_moon(dir);
}

// The near place where a line of sight ends that was bent: taken from the
// picture as it was drawn without the gate. What lies outside the picture is
// not known; there its nearest edge is turned over, as in a mirror.
// What is told besides is 1, or 0 if what is there does not lie behind the gate,
// as its own stones do not.
fn near_place(dir: vec3f, beyond: f32) -> vec4f {
    let clip = g.view_proj * vec4f(dir * 1000.0, 1.0);
    let w = select(-1.0, 1.0, clip.w >= 0.0) * max(abs(clip.w), 1.0);
    var uv = clip.xy / w * vec2f(0.5, -0.5) + 0.5;
    uv = 1.0 - abs(1.0 - abs(uv - 2.0 * floor(uv * 0.5)));
    let size = vec2f(textureDimensions(behind));
    let seen = textureLoad(behind, vec2i(clamp(uv, vec2f(0.0), vec2f(0.9999)) * size), 0);
    return vec4f(seen.rgb, 1.0) * step(beyond, far_kept(seen.a));
}

@fragment
fn fs_mouth(in: SkyOut) -> @location(0) vec4f {
    let dir = normalize(in.dir);
    let far = length(mouth.at.xyz);
    let ahead = mouth.at.xyz / far;
    let along = dot(ahead, dir);
    let aim = atan2(length(cross(ahead, dir)), along);
    let rim = mouth.at.w;
    let reach = mouth.sun.w;
    if (aim >= reach) { discard; }
    daylight = 1.0;
    let here = textureLoad(behind, vec2i(in.clip.xy), 0);
    let stands = far_kept(here.a);
    // Where this line of sight meets the ball. What stands before it stays.
    let ball = far * sin(rim);
    let meets = far * along - sqrt(max(ball * ball - far * far * (1.0 - along * along), 0.0));
    let across = normalize(dir - ahead * along + mouth.up.xyz * 1e-6);
    let dot_wide = g.misc.y;
    if (aim >= rim) {
        // Beside the mouth: this place's own light, bent. It is let go bit by
        // bit, so that outside the arch all is as it was.
        let bends = (1.0 - smoothstep(0.55, 1.0, (aim - rim) / (reach - rim)))
            * smoothstep(far - ball, far + ball * 0.5, stands);
        if (bends <= 0.0) { discard; }
        // Close to the rim one dot takes in much of the place: there it is
        // looked at in more spots, spread wider, so that nothing glitters.
        let own = 3.14159265 - read_line((aim - rim) / (3.14159265 - rim), 1u);
        let next = 3.14159265 - read_line((aim + dot_wide - rim) / (3.14159265 - rim), 1u);
        let takes = min(abs(next - own), 1.2);
        let beyond = far + ball * 0.6;
        let side = cross(ahead, across);
        var all = vec4f(0.0);
        for (var k = 0; k < 12; k++) {
            let part = (f32(k) + 0.5) / 12.0 - 0.5;
            let to = mix(aim, own, bends) + part * max(takes, dot_wide);
            // And a little to both sides, by turns.
            let turn = (fract(f32(k) * 0.618034) - 0.5) * takes * 0.6;
            let out = across * cos(turn) + side * sin(turn);
            all += near_place(ahead * cos(to) + out * sin(to), beyond);
        }
        return vec4f(mix(here.rgb, all.rgb / max(all.a, 1.0), min(all.a, 1.0)), here.a);
    }
    if (stands < meets) { discard; }
    // Near the rim one dot takes in whole turns of the far sky: there four
    // lines are looked along, and then one even colour is laid down.
    var all = vec3f(0.0);
    for (var k = 0; k < 4; k++) {
        let swing = swing_at(clamp(aim + (f32(k) - 1.5) * 0.25 * dot_wide, 0.0, mouth.at.w * 0.999999));
        let out = across * sin(swing) - ahead * cos(swing);
        // Through a gate that stands on the ground the line through it turns
        // about and all else stays: so it is upright on both sides.
        all += far_place(normalize(vec3f(dot(out, mouth.east.xyz), dot(out, mouth.up.xyz), -dot(out, mouth.north.xyz))));
    }
    let takes = abs(swing_at(min(aim + dot_wide * 0.5, mouth.at.w * 0.999999)) - swing_at(max(aim - dot_wide * 0.5, 0.0)));
    let even = 0.25 * (far_place(vec3f(0.6, 0.8, 0.0)) + far_place(vec3f(-0.6, 0.8, 0.0)) + far_place(vec3f(0.6, -0.8, 0.0)) + far_place(vec3f(0.0, -0.8, 0.6)));
    var c = mix(all * 0.25, even, smoothstep(0.8, 3.0, takes));
    c = min(c, vec3f(60.0));
    // And the air between here and the mouth, as over all else.
    let rel = dir * meets;
    let up = normalize(rel - g.center.xyz);
    let height = length(rel - g.center.xyz) - g.center.w;
    return vec4f(through_air(c, up, -dir, meets, height), keep_far(meets));
}
