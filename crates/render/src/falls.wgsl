// Falling water. (Its spray is a part of the mist: mist.wgsl.) The shapes come from the world
// generator: where each strip of the water flies, how long it has been
// falling and how far the air has torn it. Here it is given its threads.
// Read together with planet.wgsl.

struct Falling {
    @builtin(position) clip: vec4f,
    @location(0) rel: vec3f,
    // Metres across, seconds since the edge, metres of its way, how white.
    @location(1) on: vec4f,
    @location(2) @interpolate(flat) layer: f32,
    @location(3) much: f32,
};

@vertex
fn vs_fall(@location(0) at: vec3f, @location(1) on: vec4f, @location(2) much: vec2f, @location(3) place: vec4f) -> Falling {
    var out: Falling;
    out.rel = at + place.xyz;
    out.clip = g.view_proj * vec4f(out.rel, 1.0);
    out.on = on;
    out.layer = much.y;
    out.much = much.x;
    return out;
}

// How much water there is at a place of the sheet, from 0 to 1. What goes
// over the edge at one moment comes down together: so the threads are asked
// for by the moment at which they left.
fn threads(across: f32, left: f32, layer: f32) -> vec3f {
    let own = layer * 37.0;
    // Curtains some metres wide, ropes in them, and single threads. Each is
    // broken along its fall as well, or one would not see it come down: so
    // many to a second, close together where it still goes slowly and drawn
    // out ever longer as it gains speed.
    let curtain = washes(vec2f(across * 0.21 + 0.17 * left, left * 1.5) + own, 31.0);
    let rope = washes(vec2f(across * 0.95 + (curtain.y - 0.5) * 1.4, left * 4.0) + own, 32.0);
    let thread = washes(vec2f(across * 3.7 + (rope.y - 0.5) * 1.8, left * 8.5) + own, 33.0);
    return vec3f(curtain.x, rope.x, thread.x);
}

@fragment
fn fs_fall(in: Falling) -> @location(0) vec4f {
    let up = normalize(in.rel - g.center.xyz);
    let distance = length(in.rel);
    let to_eye = -in.rel / max(distance, 1e-3);
    let sun = g.sun.xyz;
    if (in.much < 0.02) { discard; }
    var n = normalize(cross(dpdx(in.rel), dpdy(in.rel)));
    if (dot(n, to_eye) < 0.0) { n = -n; }
    // In the squares that all the world has: here across the river and down
    // the water's way.
    let pixel = grain(distance, dot(n, to_eye));
    let mark = dab_on(vec3f(in.on.x, in.on.z, 0.0), vec3f(0.0, 0.0, 1.0), pixel, DAB);
    let across = mark.at.x;
    // (Seconds change slowly along a square: by its speed there.)
    let speed = max(length(vec2f(dpdx(in.on.z), dpdy(in.on.z))) / max(length(vec2f(dpdx(in.on.y), dpdy(in.on.y))), 1.0e-5), 1.0);
    let since = in.on.y + (mark.at.y - in.on.z) / speed;
    let left = since - g.ticks.x;
    let t = threads(across, left, in.layer);
    let white = in.on.w;
    // Whole where it goes over; further down the air opens it from its thin
    // places on, and in the end only ropes and threads are left.
    // (What is blended lies about the middle: drawn apart again.)
    // And what is finer than the squares are is left out: it would only
    // flicker.
    let w = vec3f(0.44, 0.40 * (1.0 - smoothstep(0.35, 0.9, pixel)), 0.24 * (1.0 - smoothstep(0.10, 0.28, pixel)));
    let mean = dot(t, w) / (w.x + w.y + w.z);
    let holds = clamp((mean - 0.5) * 2.4 + 0.5, 0.0, 1.0);
    let near = 1.0 - smoothstep(0.35, 1.4, pixel);
    let gone = mix(-0.05, 0.46, white) + 0.30 * (1.0 - clamp(in.much, 0.0, 1.0)) + 0.06 * in.layer;
    // (Its body, behind, has no holes: there one looks into water.)
    let behind = in.layer > 1.5;
    if (!behind && mix(0.5, holds, max(near, 0.7)) < gone) { discard; }
    daylight = sun_share(in.rel);
    let height = length(in.rel - g.center.xyz) - g.center.w;
    let clear = cloud_light(in.rel - g.center.xyz, up, height);
    // A shadow on falling water is a pale one: the light goes about among
    // its drops, and what lies in shade is lit by what does not.
    let open = lamps_at(up, clear);
    var lamps = shaded(open, in.rel, height_of(in.rel), n, false, false);
    let pale = 0.35 + 0.35 * in.on.w;
    lamps.sun = mix(lamps.sun, open.sun, pale);
    lamps.moon = mix(lamps.moon, open.moon, pale);
    // It is lumpy: each rope has a lit side and one in shade.
    let side = normalize(cross(up, n));
    let bump = washes(vec2f((across + 0.25) * 0.95 + (t.x - 0.5) * 1.4, left * 4.0) + in.layer * 37.0, 32.0).x - t.y;
    let m = normalize(n + side * bump * 1.6 + up * 0.25);
    let turned_to = max(dot(m, sun), 0.0);
    // Light goes on through torn water: what is lit from behind glows.
    let through = max(-dot(n, sun), 0.0) * 0.45;
    let all = lamps.sun * (turned_to * 0.80 + 0.12 + through) + lamps.moon * (max(dot(m, g.moon.xyz), 0.0) + 0.1) + lamps.base * (0.62 + 0.3 * dot(m, up)) + lamp_light(in.rel, m, 0.4);
    // Six tones of white, from the blue of its folds to the light on its
    // ropes.
    let body = (mix(0.5, t.y, w.y * 2.5) * 0.45 + mix(0.5, t.z, w.z * 4.16) * 0.35 + holds * 0.20 - 0.5) * 1.9 + 0.5;
    let tone = floor(clamp(body, 0.0, 0.999) * 6.0) / 5.0;
    let torn = mix(vec3f(0.085, 0.120, 0.140), vec3f(0.50, 0.53, 0.52), tone) * all;
    // Whole water is glass: green where light goes through it, and the sky on
    // it where it is seen along.
    let glass = vec3f(0.040, 0.098, 0.082) * (0.55 + 0.9 * t.y) * (lamps.sun * (0.35 + 0.9 * through + 0.5 * turned_to) + lamps.base)
        + mirrored_sky(up, reflect(-to_eye, m)) * mirrors(m, to_eye, 0.02);
    // Between the two it is streaked.
    let share = smoothstep(0.25, 0.65, white + (t.z - 0.5) * w.z * 2.0 + (t.x - 0.5) * 0.3);
    var color = mix(glass, torn, share);
    if (behind) { color = mix(glass, torn, smoothstep(0.15, 0.7, white)) * 0.62; }
    return vec4f(through_air(color, up, to_eye, distance, height), keep_far(distance));
}
