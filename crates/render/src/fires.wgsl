// Fire that burns (`tc_worldgen::burns`). Where its front stands the program
// hangs slices through the body of its flames: along the front, one behind
// the other, and across it. Here they are given their flames. Read together
// with planet.wgsl and falls.wgsl (the corners are a waterfall's: `vs_fall`).
//
// The owner: "i'd like the fire to be fluidic", and of flames painted on
// three sheets: "extremely cheap and 2d". So no flame has a shape of its own,
// and none lies on a sheet. All of it is one flow in the room that the fire
// takes up, which rises: what burns at the foot is carried up, drawn out,
// bent aside by the eddies it meets, and torn off where it thins. A slice
// shows what of that flow is where the slice is; so a tongue stands before
// another and behind a third, and goes by them as one walks. Its colours are
// few, with clean steps between: white where it is hottest, then yellow,
// orange, red, and a dark red rim.

// How hot the flow is at a place: `rel` from the camera, `part` of the
// flames' height `tall` (metres), `deep` from 0 at the front to 1 at the back
// of what flames.
fn flame_flow(rel: vec3f, up: vec3f, part: f32, tall: f32, deep: f32) -> f32 {
    let t = g.ticks.x;
    // It rises faster than it is tall in a second; great flames more slowly
    // for their size. (In whole waves of the pattern, which repeats.)
    let rise = 1.6 + 1.1 * sqrt(tall);
    let grain = 1.0 / (0.55 + 0.20 * sqrt(tall));
    // The place in the flow that is here now: it came up from below.
    let p = rel - up * (rise * t);
    // Eddies carry it aside as it goes, slowly below and ever more above.
    let e = vec3f(
        ground_blotches(p, 0.42 * grain),
        ground_blotches(p + 37.0, 0.42 * grain),
        ground_blotches(p + 71.0, 0.42 * grain),
    ) - 0.5;
    let q = p + e * (0.5 + 2.2 * part) / grain;
    let body = ground_blotches(q, grain) * 0.6 + ground_blotches(q + 13.0, 2.3 * grain) * 0.4;
    // Tongues: here it stands high, beside it low, and that wanders.
    let tongue = ground_blotches(rel - up * dot(rel, up) + up * (0.6 * t), 0.36 * grain);
    let reach = 0.25 + 1.1 * tongue * tongue;
    let high = part / reach;
    // Hottest a little behind its front, and out at its back.
    let within = smoothstep(0.0, 0.10, deep) * (1.0 - smoothstep(0.30, 1.0, deep));
    // Hot at the foot, thin above; where it thins the flow tears it, and
    // what is torn off goes up by itself a little way.
    return body * 1.9 + (1.0 - high) * 0.75 * (0.35 + 0.65 * within) - 1.02 - 0.40 * high * high - 0.35 * (1.0 - within);
}

@fragment
fn fs_flame(in: Falling) -> @location(0) vec4f {
    let up = normalize(in.rel - g.center.xyz);
    let distance = length(in.rel);
    let to_eye = -in.rel / max(distance, 1e-3);
    var n = normalize(cross(dpdx(in.rel), dpdy(in.rel)));
    if (dot(n, to_eye) < 0.0) { n = -n; }
    // A slice seen along itself shows nothing: the others do.
    if (abs(dot(n, to_eye)) < 0.12) { discard; }
    // In the squares that all the world has: of the place, not of the slice.
    let tall = max(in.on.z, 0.2);
    let pixel = grain(distance, dot(n, to_eye));
    let mark = dab_on(g.anchor.xyz + in.rel, n, pixel, DAB);
    let heat = flame_flow(mark.at - g.anchor.xyz, up, in.on.y, tall, in.on.w) + 0.25 * (in.much - 0.5);
    if (heat < 0.10) { discard; }
    // Five tones, from the dark rim to the white heart.
    let tone = floor(clamp((heat - 0.10) / 0.75, 0.0, 0.999) * 5.0) / 4.0;
    let fire = lava_fire(0.42 + 0.58 * tone) * (1.6 + 2.4 * tone);
    let height = length(in.rel - g.center.xyz) - g.center.w;
    return vec4f(through_air(fire, up, to_eye, distance, height), keep_far(distance));
}
