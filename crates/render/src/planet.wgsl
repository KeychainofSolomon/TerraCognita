// A planet and its sky. Positions are relative to the camera, in metres.
// Colours are a first sketch; climate decides them from Phase 3.

struct Globals {
    view_proj: mat4x4f,
    cam_x: vec4f,
    cam_y: vec4f,
    cam_z: vec4f,
    sun: vec4f,
    center: vec4f, // planet centre; w is the radius
    misc: vec4f,   // x: camera height above sea level
};
@group(0) @binding(0) var<uniform> g: Globals;

const MIST_HEIGHT = 900.0;
const AIR_HEIGHT = 42000.0; // thicker than on Earth, so that it can be seen from far away

struct Ground {
    @builtin(position) clip: vec4f,
    @location(0) rel: vec3f,
    @location(1) normal: vec3f,
    @location(2) height: f32,
};

fn unpack_direction(p: vec2f) -> vec3f {
    var n = vec3f(p, 1.0 - abs(p.x) - abs(p.y));
    let t = max(-n.z, 0.0);
    n.x += select(t, -t, n.x >= 0.0);
    n.y += select(t, -t, n.y >= 0.0);
    return normalize(n);
}

@vertex
fn vs_ground(
    @location(0) offset: vec3f,
    @location(1) height: f32,
    @location(2) normal: vec2f,
    @location(3) parent_normal: vec2f,
    @location(4) parent: vec4f,
    @location(5) patch_center: vec3f,
    @location(6) morph: vec2f,
    @location(7) fade: f32,
) -> Ground {
    var out: Ground;
    let own = patch_center + offset;
    // Slide into the coarser shape with distance, so that detail never pops.
    let far = clamp((length(own) - morph.x) / (morph.y - morph.x), 0.0, 1.0);
    let share = max(far, fade);
    out.rel = own + parent.xyz * share;
    out.clip = g.view_proj * vec4f(out.rel, 1.0);
    out.normal = mix(unpack_direction(normal), unpack_direction(parent_normal), share);
    out.height = height + parent.w * share;
    return out;
}

// Light through the air: pale teal by day, embers at the edge of night.
fn air_color(up: vec3f) -> vec3f {
    let s = dot(up, g.sun.xyz);
    let day = smoothstep(-0.05, 0.45, s);
    let dusk = smoothstep(-0.28, -0.02, s) * (1.0 - smoothstep(0.02, 0.38, s));
    return vec3f(0.16, 0.30, 0.34) * day + vec3f(0.42, 0.13, 0.09) * dusk + vec3f(0.006, 0.009, 0.018);
}

fn land_color(height: f32, up: vec3f, steep: f32) -> vec3f {
    let moss = vec3f(0.020, 0.052, 0.034);
    let heath = vec3f(0.105, 0.078, 0.044);
    let stone = vec3f(0.135, 0.125, 0.120);
    let snow = vec3f(0.56, 0.57, 0.54);
    let pole = abs(up.y);
    var c = mix(moss, heath, smoothstep(250.0, 1500.0, height));
    c = mix(c, stone, smoothstep(1500.0, 3000.0, height));
    // Dry belts either side of the equator, pale northern plains.
    let dry = smoothstep(0.22, 0.38, pole) * (1.0 - smoothstep(0.48, 0.66, pole));
    c = mix(c, vec3f(0.20, 0.135, 0.070), dry * 0.6 * (1.0 - smoothstep(1200.0, 2600.0, height)));
    let snow_line = mix(5600.0, -700.0, smoothstep(0.25, 0.95, pole));
    c = mix(c, snow, smoothstep(snow_line, snow_line + 900.0, height));
    return mix(c, stone * 0.62, steep);
}

@fragment
fn fs_ground(in: Ground) -> @location(0) vec4f {
    let up = normalize(in.rel - g.center.xyz);
    let distance = length(in.rel);
    let to_eye = -in.rel / max(distance, 1e-3);
    let sun = g.sun.xyz;
    let day = smoothstep(-0.12, 0.25, dot(up, sun));

    var color: vec3f;
    if (in.height < 0.0) {
        let shallow = exp(in.height / 500.0);
        let water = mix(vec3f(0.005, 0.014, 0.022), vec3f(0.020, 0.095, 0.095), shallow);
        let half_way = max(dot(normalize(sun + to_eye), up), 0.0);
        let glint = 0.10 * pow(half_way, 40.0) + 0.16 * pow(half_way, 400.0);
        let mirror = pow(1.0 - max(dot(up, to_eye), 0.0), 5.0);
        color = water * (0.06 + 1.25 * max(dot(up, sun), 0.0) * day) + vec3f(0.55, 0.40, 0.25) * glint * day
            + air_color(up) * mirror * 0.35;
        // Sea ice at the poles.
        color = mix(color, vec3f(0.40, 0.44, 0.43) * (0.05 + max(dot(up, sun), 0.0)), smoothstep(0.955, 0.985, abs(up.y)));
    } else {
        // Real slopes vanish at this distance, so relief is drawn steeper from
        // far away, as on a printed map.
        let relief = mix(1.0, 14.0, smoothstep(1.0e5, 4.0e6, distance));
        let n = normalize(up + (normalize(in.normal) - up) * relief);
        let slope = 1.0 - clamp(dot(normalize(in.normal), up), 0.0, 1.0);
        let steep = max(smoothstep(0.05, 0.20, slope), 0.5 * (1.0 - clamp(dot(n, up), 0.0, 1.0)));
        let light = max(dot(n, sun), 0.0) * day;
        color = land_color(in.height, up, steep) * (light * vec3f(2.05, 1.78, 1.42) + vec3f(0.035, 0.055, 0.085));
    }

    // Mist lies in the lowest air and thickens towards the horizon.
    let h0 = max(g.misc.x, 0.0) / MIST_HEIGHT;
    let h1 = max(in.height, 0.0) / MIST_HEIGHT;
    let rise = h1 - h0;
    var density = exp(-h0);
    if (abs(rise) > 0.001) { density = (exp(-h0) - exp(-h1)) / rise; }
    let mist = 1.0 - exp(-distance * max(density, 0.0) / 26000.0);
    color = mix(color, air_color(up) * 0.9, mist * 0.92);

    // Looking through more air towards the planet's edge.
    let slant = 1.0 / max(dot(up, to_eye), 0.06);
    let air = 1.0 - exp(-0.028 * slant * (1.0 - exp(-distance / AIR_HEIGHT)));
    return vec4f(mix(color, air_color(up), air), 1.0);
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

fn random3(p: vec3f) -> vec3f {
    var q = fract(p * vec3f(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yxx) * q.zyx);
}

fn stars(dir: vec3f, pixel: f32) -> vec3f {
    let grid = dir * 90.0;
    let cell = floor(grid);
    let r = random3(cell + 200.0);
    if (r.x < 0.982) { return vec3f(0.0); }
    let star = normalize(cell + 0.25 + 0.5 * r.yzx);
    // At least a pixel wide, so that stars do not flicker as the camera turns.
    let size = max(pixel * 0.6, 0.0006);
    let away = length(dir - star) / size;
    let bright = pow(fract(r.y * 7.31), 5.0) * 0.9 + 0.05;
    return mix(vec3f(0.80, 0.88, 1.0), vec3f(1.0, 0.84, 0.66), r.z) * bright * exp(-away * away);
}

@fragment
fn fs_sky(in: SkyOut) -> @location(0) vec4f {
    let dir = normalize(in.dir);
    let c = g.center.xyz;
    let radius = g.center.w;
    let ahead = dot(dir, c); // distance along the view to the point closest to the planet
    let nearest = dir * max(ahead, 0.0) - c;
    let up = normalize(nearest);

    // How much air the view passes through.
    let low = select(g.misc.x, length(nearest) - radius, ahead > 0.0);
    var path = 0.5 + 0.5 * smoothstep(0.0, 0.05, ahead / radius);
    if (ahead < 0.0) { path = 0.5 / (1.0 - 6.0 * ahead / length(c)); }
    let air = 1.0 - exp(-2.2 * path * exp(-max(low, 0.0) / AIR_HEIGHT));

    let sun = dot(dir, g.sun.xyz);
    let disc = smoothstep(0.99985, 0.99992, sun) * 6.0 + pow(max(sun, 0.0), 900.0) * 0.5;
    var space = stars(dir, fwidth(in.dir.x) + fwidth(in.dir.y)) + vec3f(1.0, 0.86, 0.66) * disc;
    space += vec3f(0.0022, 0.0020, 0.0042);
    // By day, the lit air outshines the stars.
    let here = normalize(-c);
    let lit = 1.45 * smoothstep(-0.20, 0.10, dot(here, g.sun.xyz)) * exp(-max(g.misc.x, 0.0) / AIR_HEIGHT);
    let glare = vec3f(1.0, 0.86, 0.66) * disc;
    let glow = vec3f(0.42, 0.26, 0.14) * pow(max(sun, 0.0), 12.0) * min(lit, 1.0) * 0.5;
    let seen = (space - glare) * (1.0 - min(lit, 1.0)) + glare;
    return vec4f(seen * (1.0 - air) + air_color(up) * air + glow, 1.0);
}
