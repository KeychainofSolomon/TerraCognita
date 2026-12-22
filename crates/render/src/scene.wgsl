// Everything here is relative to the camera. No planet-sized numbers reach this file.

struct Globals {
    view_proj: mat4x4f,
    // Camera axes, for the sky: right * tan * aspect, up * tan, forward.
    cam_x: vec4f,
    cam_y: vec4f,
    cam_z: vec4f,
    // Ground axes. up.w is the camera's height above the ground.
    east: vec4f,
    north: vec4f,
    up: vec4f,
    sun: vec4f,
    // Camera position on the ground, wrapped to each grid spacing (1 m, 10 m, ...).
    grid: array<vec4f, 7>,
};
@group(0) @binding(0) var<uniform> g: Globals;

struct Lit {
    @builtin(position) clip: vec4f,
    @location(0) rel: vec3f,
    @location(1) normal: vec3f,
    @location(2) color: vec3f,
};

fn rotate(q: vec4f, v: vec3f) -> vec3f {
    return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

@vertex
fn vs_object(
    @location(0) pos: vec3f,
    @location(1) normal: vec3f,
    @location(2) offset: vec3f,
    @location(3) rotation: vec4f,
    @location(4) scale: vec3f,
    @location(5) color: vec3f,
) -> Lit {
    var out: Lit;
    out.rel = offset + rotate(rotation, pos * scale);
    out.clip = g.view_proj * vec4f(out.rel, 1.0);
    out.normal = rotate(rotation, normal / scale);
    out.color = color;
    return out;
}

// Positions already converted on the processor. Used by the precision demonstration.
@vertex
fn vs_baked(@location(0) rel: vec3f, @location(1) normal: vec3f, @location(2) color: vec3f) -> Lit {
    var out: Lit;
    out.rel = rel;
    out.clip = g.view_proj * vec4f(rel, 1.0);
    out.normal = normal;
    out.color = color;
    return out;
}

fn sky(dir: vec3f) -> vec3f {
    let h = dot(dir, g.up.xyz);
    let thin = exp(-max(g.up.w, 0.0) / 20000.0); // darkens as the camera climbs
    let horizon = vec3f(0.17, 0.14, 0.19);
    let zenith = vec3f(0.012, 0.022, 0.045);
    let base = mix(horizon, zenith, smoothstep(-0.02, 0.5, h));
    let glow = pow(max(dot(dir, g.sun.xyz), 0.0), 64.0) * vec3f(0.75, 0.42, 0.20);
    return (base + glow) * mix(0.04, 1.0, thin);
}

fn haze(color: vec3f, rel: vec3f) -> vec3f {
    let d = length(rel);
    let dir = rel / max(d, 1e-4);
    // Haze only fills the lowest air, so looking down from above stays clear.
    let climb = abs(dot(dir, g.up.xyz)) * d;
    let air = d * (1.0 - exp(-climb / 8000.0)) / max(climb / 8000.0, 1e-3);
    let low = exp(-max(g.up.w, 0.0) / 8000.0);
    let amount = 1.0 - exp(-air * low / 25000.0);
    // Flat ground has no curved horizon; fade its far edge out instead.
    let edge = smoothstep(1.0e6, 4.5e6, d);
    return mix(color, sky(dir), max(amount, edge));
}

fn light(normal: vec3f) -> f32 {
    let n = normalize(normal);
    return 0.85 * max(dot(n, g.sun.xyz), 0.0) + 0.16 + 0.10 * dot(n, g.up.xyz);
}

@fragment
fn fs_object(in: Lit) -> @location(0) vec4f {
    return vec4f(haze(in.color * light(in.normal), in.rel), 1.0);
}

@fragment
fn fs_ground(in: Lit) -> @location(0) vec4f {
    let uv = vec2f(dot(in.rel, g.east.xyz), dot(in.rel, g.north.xyz));
    var line = 0.0;
    var spacing = 1.0;
    for (var i = 0; i < 7; i++) {
        let c = (uv + g.grid[i].xy) / spacing;
        let w = max(fwidth(uv) / spacing, vec2f(1e-12));
        // Not fract(): adding 0.5 would round away small distances on wide grids.
        let near = abs(c - round(c)) / w;
        let strength = 1.0 - min(min(near.x, near.y) / 1.2, 1.0);
        // Fade a grid out before its lines get too dense to draw.
        let fade = 1.0 - smoothstep(0.05, 0.3, max(w.x, w.y));
        line = max(line, strength * fade * (0.35 + 0.1 * f32(i)));
        spacing *= 10.0;
    }
    let ground = vec3f(0.020, 0.032, 0.030) * (0.5 + light(g.up.xyz));
    return vec4f(haze(mix(ground, vec3f(0.10, 0.36, 0.33), line), in.rel), 1.0);
}

struct SkyOut {
    @builtin(position) clip: vec4f,
    @location(0) dir: vec3f,
};

@vertex
fn vs_sky(@builtin(vertex_index) i: u32) -> SkyOut {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    var out: SkyOut;
    out.clip = vec4f(p, 0.0, 1.0); // depth 0 is infinitely far away
    out.dir = g.cam_z.xyz + g.cam_x.xyz * p.x + g.cam_y.xyz * p.y;
    return out;
}

@fragment
fn fs_sky(in: SkyOut) -> @location(0) vec4f {
    return vec4f(sky(normalize(in.dir)), 1.0);
}
