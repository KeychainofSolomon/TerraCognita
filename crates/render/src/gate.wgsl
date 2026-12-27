// The mouth of a gate: a ball in which the far place is seen, its light bent
// as `gate.rs` in the world generator works it out. The table of how far a
// line of sight swings round comes with every picture; here it is looked up.
// The far place is a made one, not the real land there: its true sun and the
// true place of what stands in its sky, over plain ground.
// Read together with planet.wgsl.

struct Mouth {
    at: vec4f,     // its middle from the camera; w: the angle of its rim
    east: vec4f,   // the near place's bearings; w of the first: how the lines
    up: vec4f,     // of the table crowd; of the second: how many there are;
    north: vec4f,  // of the third: above 0 if the far place is the world
    sun: vec4f,    // where the far place's sun stands, in its own bearings
    home: vec4f,   // on a moon, where the world hangs; w: its angle
    ground: vec4f, // colour of the far ground; w: metres that the mouth hangs over it
    lines: array<vec4f, 100>, // the swing of each line
}
@group(2) @binding(9) var<uniform> mouth: Mouth;

struct MouthOut {
    @builtin(position) clip: vec4f,
    @location(0) rel: vec3f,
}

@vertex
fn vs_mouth(@builtin(vertex_index) i: u32) -> MouthOut {
    let far = length(mouth.at.xyz);
    let ahead = mouth.at.xyz / far;
    let side = normalize(cross(ahead, mouth.up.xyz + mouth.east.xyz * 1e-3));
    let over = cross(side, ahead);
    let corner = vec2f(f32(i & 1u), f32((0x34u >> i) & 1u)) * 2.0 - 1.0;
    let wide = far * tan(min(mouth.at.w, 1.45)) * 1.02;
    var out: MouthOut;
    out.rel = mouth.at.xyz + (side * corner.x + over * corner.y) * wide;
    out.clip = g.view_proj * vec4f(out.rel, 1.0);
    return out;
}

fn swing_at(aim: f32) -> f32 {
    let last = mouth.up.w - 1.0;
    let place = clamp(-log(max(1.0 - aim / mouth.at.w, 1e-7)) / mouth.east.w * last, 0.0, last - 1e-3);
    let i = u32(place);
    let a = mouth.lines[i >> 2u][i & 3u];
    let b = mouth.lines[(i + 1u) >> 2u][(i + 1u) & 3u];
    return mix(a, b, fract(place));
}

fn far_sun(dir: vec3f) -> vec3f {
    let size = max(g.sun.w, 0.004);
    return g.look[0].rgb * 30.0 * (1.0 - smoothstep(size * 0.9, size * 1.1, length(dir - mouth.sun.xyz)));
}

// A moon: black sky with the world in it, over grey dust.
fn far_moon(dir: vec3f) -> vec3f {
    let sun = mouth.sun.xyz;
    let light = g.look[0].rgb * day_at(1.0).sun;
    if (dir.y < 0.0) {
        let p = dir.xz * (mouth.ground.w / max(-dir.y, 2e-3));
        let dust = 0.62 + 0.40 * blotches(vec3f(p * 0.9, 3.0)) + 0.34 * blotches(vec3f(p * 0.07, 9.0));
        return mouth.ground.rgb * dust * (light * max(sun.y, 0.0) + vec3f(0.004, 0.005, 0.008));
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
    if (mouth.north.w > 0.0) { return far_world(dir); }
    return far_moon(dir);
}

@fragment
fn fs_mouth(in: MouthOut) -> @location(0) vec4f {
    let dir = normalize(in.rel);
    let far = length(mouth.at.xyz);
    let ahead = mouth.at.xyz / far;
    let along = dot(ahead, dir);
    let aim = atan2(length(cross(ahead, dir)), along);
    if (aim >= mouth.at.w) { discard; }
    daylight = 1.0;
    let across = normalize(dir - ahead * along + mouth.up.xyz * 1e-6);
    // Near the rim one dot takes in whole turns of the far sky: there four
    // lines are looked along, and then one even colour is laid down.
    let dot_wide = g.misc.y;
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
    let up = normalize(in.rel - g.center.xyz);
    let height = length(in.rel - g.center.xyz) - g.center.w;
    return vec4f(through_air(c, up, -dir, far, height), keep_far(far));
}
