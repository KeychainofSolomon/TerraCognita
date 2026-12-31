// Fire that burns (`tc_worldgen::burns`). Where its front stands the program
// hangs sheets, one behind the other, as tall as the flames are there; here
// they are given their flames. Read together with planet.wgsl and falls.wgsl
// (the corners are a waterfall's: `vs_fall`).
//
// The owner: "i'd like the fire to be fluidic". So no flame has a shape of its
// own. All of it is one flow that rises: what burns at the foot is carried
// up, drawn out, bent aside by the eddies it meets and by the wind, and torn
// off where it thins. A flame is where that flow is hot enough to be seen.
// Its colours are few, with clean steps between: white where it is hottest,
// then yellow, orange, red, and a dark red rim.

// How hot the flow is at a place of a sheet: `along` metres along the front,
// `high` metres over the ground, of flames `tall` metres high.
fn flame_flow(along: f32, high: f32, tall: f32, own: f32) -> f32 {
    let t = g.ticks.x;
    // It rises faster than it is tall in a second; great flames more slowly
    // for their size.
    let rise = 1.6 + 1.1 * sqrt(tall);
    let wide = 0.55 + 0.20 * sqrt(tall);
    // The place in the flow that is here now: it came up from below.
    let p = vec2f(along / wide, (high - rise * t) / (wide * 1.7)) + own * 7.3;
    // Eddies carry it aside as it goes, slowly below and ever more above.
    let part = clamp(high / max(tall, 0.1), 0.0, 1.0);
    let eddy = washes(p * 0.45 + vec2f(0.0, 0.31 * t), 51.0).xy - 0.5;
    let small = washes(p * 1.3 + eddy * 2.0, 52.0).xy - 0.5;
    let q = p + (eddy * 1.5 + small * 0.6) * (0.35 + 1.4 * part);
    let body = washes(q, 53.0).x * 0.62 + washes(q * 2.2 + 3.1, 54.0).x * 0.38;
    // Tongues: here it stands high, beside it low, and that wanders.
    let tongue = washes(vec2f(along / (wide * 2.6) + own * 3.0, 0.23 * t), 55.0).x;
    let reach = 0.45 + 0.75 * tongue;
    let up = part / reach;
    // Hot at the foot, thin above; where it thins the flow tears it.
    return body * 1.15 + (1.0 - up) * 1.05 - 0.62 - 0.55 * up * up;
}

@fragment
fn fs_flame(in: Falling) -> @location(0) vec4f {
    let up = normalize(in.rel - g.center.xyz);
    let distance = length(in.rel);
    let to_eye = -in.rel / max(distance, 1e-3);
    var n = normalize(cross(dpdx(in.rel), dpdy(in.rel)));
    if (dot(n, to_eye) < 0.0) { n = -n; }
    // In the squares that all the world has.
    let tall = max(in.on.z, 0.2);
    let pixel = grain(distance, dot(n, to_eye));
    let mark = dab_on(vec3f(in.on.x, in.on.y * tall, 0.0), vec3f(0.0, 0.0, 1.0), pixel, DAB);
    let heat = flame_flow(mark.at.x, mark.at.y, tall, in.on.w + in.layer * 0.37) + 0.25 * (in.much - 0.5);
    if (heat < 0.10) { discard; }
    // Five tones, from the dark rim to the white heart.
    let tone = floor(clamp((heat - 0.10) / 0.75, 0.0, 0.999) * 5.0) / 4.0;
    let fire = lava_fire(0.42 + 0.58 * tone) * (1.6 + 2.4 * tone);
    let height = length(in.rel - g.center.xyz) - g.center.w;
    return vec4f(through_air(fire, up, to_eye, distance, height), keep_far(distance));
}
