// Fire that burns (`tc_worldgen::burns`). Where its front stands the program
// sets up flames as bodies: each tongue a solid of few flat faces with a
// place of its own on the burning ground, as a rock or a trunk has. Here
// they are moved and given their colours. Read together with planet.wgsl
// and falls.wgsl (the corners are laid out as a waterfall's).
//
// The owner, of flames painted on sheets, and then on sheets one behind the
// other: "extremely cheap and 2d", "literally 2d", "use 3d topology". What
// tells a body from a picture of one: its faces differ by where they look,
// one body stands before another, and they go by each other as one walks.
// So a flame is a body. It flows as fire does: it is drawn up and sinks
// back, its upper part swings about its foot, and what tears off at its tip
// rises alone and goes out. Its colours are few, with clean steps: a white
// heart low down, then yellow, orange, red, and dark red at the tip.

// A corner: where it stands when still; `on`: how far up its flame it is
// (0 the foot, 1 the tip), how tall that flame is (metres), a number of the
// flame's own, and one of the corner's own; `much`: how fierce the fire is, and 1 for a piece
// torn off.
@vertex
fn vs_flame(@location(0) at: vec3f, @location(1) on: vec4f, @location(2) much: vec2f, @location(3) place: vec4f) -> Falling {
    var out: Falling;
    let still = at + place.xyz;
    let up = normalize(still - g.center.xyz);
    let one = normalize(cross(up, vec3f(0.31, 0.74, 0.59)));
    let two = cross(up, one);
    let t = g.ticks.x;
    let own = on.z;
    let tall = on.y;
    var part = on.x;
    var moved = still;
    var life = 0.0;
    if (much.y > 0.5) {
        // Torn off: it rises from the tip, and is gone before it is back.
        life = fract(t * (0.7 + 0.5 * fract(own * 7.0)) + own * 13.0);
        moved += up * (life * tall * 0.55);
        part = 1.0 + life;
    }
    // It roils: gusts go through the field, and where one is the flames
    // leap, and sink again behind it. (Waves of the place, that come round
    // with the squares the ground is painted in.)
    let spot = g.anchor.xyz + still;
    let gust = 0.30 * sin(spot.x * 0.2086 + spot.z * 0.1718 + t * 1.9)
        + 0.22 * sin(spot.y * 0.3988 - spot.x * 0.5277 + t * 3.1)
        + 0.16 * sin(spot.z * 0.9265 + spot.y * 0.7118 - t * 4.7);
    moved += up * (part * tall * gust);
    // Drawn up and sinking back; and swinging about its foot, the more the
    // higher.
    moved += up * (part * tall * (0.13 * sin(t * 5.3 + own * 40.0) + 0.05 * part * sin(t * 13.0 + own * 90.0)));
    let swing = part * part * tall * 0.13;
    moved += one * (swing * sin(t * 3.1 + own * 6.3 + part * 4.0));
    moved += two * (swing * sin(t * 2.3 + own * 11.0 + part * 3.0));
    // And every corner goes its own way besides: so its shape boils, and
    // is never twice the same.
    let alone = on.w * 6.2831853;
    let boils = tall * (0.03 + 0.09 * min(part, 1.0));
    moved += one * (boils * sin(t * 4.1 + alone));
    moved += two * (boils * sin(t * 3.3 + alone * 1.7));
    moved += up * (boils * 0.8 * sin(t * 5.9 + alone * 2.3));
    out.rel = moved;
    out.clip = g.view_proj * vec4f(moved, 1.0);
    out.on = vec4f(on.x, tall, own, life);
    out.layer = much.y;
    out.much = much.x;
    return out;
}

@fragment
fn fs_flame(in: Falling) -> @location(0) vec4f {
    let up = normalize(in.rel - g.center.xyz);
    let distance = length(in.rel);
    let to_eye = -in.rel / max(distance, 1e-3);
    // Its faces are flat: each looks one way.
    var n = normalize(cross(dpdx(in.rel), dpdy(in.rel)));
    if (dot(n, to_eye) < 0.0) { n = -n; }
    let pixel = grain(distance, dot(n, to_eye));
    let mark = dab_on(g.anchor.xyz + in.rel, n, pixel, DAB);
    // Hot at the foot and cooler up to the tip; a face that looks down at
    // what burns is hotter than one that looks at the sky, and the sides
    // differ among themselves.
    var heat = 1.05 - 0.9 * pow(in.on.x, 1.6);
    if (in.layer > 0.5) {
        if (in.on.w > 0.8) { discard; }
        heat = 0.85 - 0.75 * in.on.w;
    }
    let side = dot(n, normalize(cross(up, vec3f(0.31, 0.74, 0.59))));
    heat += -0.16 * dot(n, up) + 0.14 * side + 0.10 * (mark.tone - 0.5) + 0.2 * (in.much - 0.5);
    // Five tones, from the dark tip to the white heart.
    let tone = floor(clamp(heat, 0.0, 0.999) * 5.0) / 4.0;
    let fire = lava_fire(0.42 + 0.58 * tone) * (1.6 + 2.4 * tone);
    let height = length(in.rel - g.center.xyz) - g.center.w;
    return vec4f(through_air(fire, up, to_eye, distance, height), keep_far(distance));
}
