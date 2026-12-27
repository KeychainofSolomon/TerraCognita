// Creatures, people, and the hands of the one who looks. Joined to
// `planet.wgsl`: they take their light, the shadows on them, the clouds over
// them and the air before them from the same functions as the plants do.

@group(2) @binding(8) var figure_skin: texture_2d<f32>;

struct FigureCorner {
    @location(0) rel: vec3f,   // from the eye, in metres, along the world's axes
    @location(1) normal: vec3f,
    @location(2) on: vec2f,    // on its skin, in dots
    @location(3) near: f32,    // 1 for one's own hands: before all else
};

struct Figure {
    @builtin(position) clip: vec4f,
    @location(0) rel: vec3f,
    @location(1) @interpolate(flat) normal: vec3f,
    @location(2) on: vec2f,
};

@vertex
fn vs_figure(in: FigureCorner) -> Figure {
    var out: Figure;
    out.clip = g.view_proj * vec4f(in.rel, 1.0);
    // Depth is 1 at the eye. One's hands keep their order among themselves in
    // a layer before the world, and reach into no wall.
    if (in.near > 0.5) {
        out.clip.z = out.clip.w * (0.90 + 0.10 * out.clip.z / max(out.clip.w, 1.0e-4));
    }
    out.rel = in.rel;
    out.normal = in.normal;
    out.on = in.on;
    return out;
}

@fragment
fn fs_figure(in: Figure) -> @location(0) vec4f {
    let up = normalize(in.rel - g.center.xyz);
    let distance = length(in.rel);
    let to_eye = -in.rel / max(distance, 1.0e-3);
    let sun = g.sun.xyz;
    daylight = sun_share(in.rel);
    let height = length(in.rel - g.center.xyz) - g.center.w;
    let clear = cloud_light(in.rel - g.center.xyz, up, height);
    // Its faces are flat, and a dot of its skin is a dot.
    var n = normalize(in.normal);
    if (dot(n, to_eye) < 0.0) { n = -n; }
    let size = vec2i(textureDimensions(figure_skin));
    let c = textureLoad(figure_skin, clamp(vec2i(in.on), vec2i(0), size - 1), 0).rgb;
    var light = shaded(lamps_at(up, clear), in.rel, height_of(in.rel), n, false, false);
    // In a cave there is no sky over it.
    let lit = 1.0 - g.drifts[0].w;
    light.sun *= lit * lit;
    light.moon *= lit * lit;
    light.base *= lit * lit;
    let wrap = 0.18;
    let edge = pow(1.0 - max(dot(n, to_eye), 0.0), 3.0) * 0.35;
    let lamps = light.sun * max((dot(n, sun) + wrap) / (1.0 + wrap), 0.0)
        + light.moon * max((dot(n, g.moon.xyz) + wrap) / (1.0 + wrap), 0.0)
        + light.base * (1.0 + 0.6 * max(dot(n, up), 0.0))
        + (light.sun * max(-dot(to_eye, sun), 0.0) + light.moon * max(-dot(to_eye, g.moon.xyz), 0.0)) * edge
        + lamp_light(in.rel, n, 0.4);
    // Skins are painted for a dim room: in the open they take more light.
    let color = c * 1.7 * lamps;
    return vec4f(through_air(color, up, to_eye, distance, height), 1.0);
}
