// Fire that burns (`tc_worldgen::burns`). Where it burns the program sets
// out flames (`crates/app/src/fires.rs`); here they are moved and given
// their colours. Read together with planet.wgsl and falls.wgsl (the corners
// are laid out as a waterfall's).
//
// What the owner refused, in turn: flames painted on sheets ("extremely
// cheap and 2d"); sheets one behind the other ("literally 2d", "use 3d
// topology"); bodies that stood and were stretched and bent ("like a
// bouncing jello"). And what was asked for, by a pattern of fire as it is
// made for cartoons: "emulate this style if you can, through an approach
// of our own, with our desired colour values".
//
// So a flame is a stream. It is made of a few small bodies of flat faces,
// and none of them stays: each is born at the foot, small and white-hot;
// rises, ever faster; swells, and is drawn out the way it goes; is leant by
// the wind and carried from side to side by the bends that climb a flame;
// cools from yellow through orange to red; is eaten into, square by square,
// from where it is thinnest; and is gone a little over the flame's height,
// to be born anew at the foot. Several of them out of step are one flame,
// and no moment of it is like another. Its colours are few, with clean
// steps: the world's own fire colours (`lava_fire`).

// Arcs of a circle, one up and the next down, a pair to every 2 of `x`:
// rounder than a sine, as a flame's bends are.
fn arcs(x: f32) -> f32 {
    let a = fract(x) * 2.0 - 1.0;
    let arc = sqrt(max(1.0 - a * a, 0.0));
    return select(-arc, arc, fract(x * 0.5) < 0.5);
}

// A corner of a body. `at`: where the body is born. `on`: the corner's
// place in the body, which is as wide as it is tall at 1 (across, up,
// across); then, packed, which way the wind leans the flame (its whole
// part, of 64 to a turn) and when in its life the body is at time 0 (its
// share). `much`: the body's size in metres; then, packed, the flame's own
// number (whole part, of 64) and how fierce the fire is (share).
@vertex
fn vs_flame(@location(0) at: vec3f, @location(1) on: vec4f, @location(2) much: vec2f, @location(3) place: vec4f) -> Falling {
    var out: Falling;
    let born = at + place.xyz;
    let up = normalize(born - g.center.xyz);
    let one = normalize(cross(up, vec3f(0.31, 0.74, 0.59)));
    let two = cross(up, one);
    let t = g.ticks.x;
    // (A size below nought: a spark.)
    let spark = much.x < 0.0;
    let size = abs(much.x);
    let number = floor(much.y) / 64.0;
    // (From 64 on: a billow of smoke.)
    let smoke = on.w >= 64.0;
    let leans = (floor(on.w) - select(0.0, 64.0, smoke)) / 64.0 * 6.2831853;
    let when = fract(on.w) / 0.99;
    // Hot gas rises the faster the taller the flame: a small one lives a
    // third of a second, a great one a second and more. Gusts hurry it.
    let spot = g.anchor.xyz + born;
    let gust = 0.5 + 0.5 * sin(spot.x * 0.2086 + spot.z * 0.1718 + t * 1.9) * sin(spot.y * 0.3988 - spot.x * 0.5277 + t * 3.1);
    var pace = (1.45 / sqrt(max(size, 0.05))) * (0.8 + 0.4 * fract(when * 7.0 + number * 3.0));
    if (spark) { pace = 0.35 + 0.3 * fract(when * 7.0); }
    // (Smoke is slow: some ten seconds from the flames until it is gone.)
    if (smoke) { pace = 0.075 + 0.05 * fract(when * 7.0); }
    let life = fract(t * pace + when + number * 5.0);
    // Ever faster; swelling as it gains speed, then drawn in as it burns
    // out; drawn out the way it goes.
    var rise = size * (2.8 + 1.2 * gust) * life * (0.45 + 0.55 * life);
    // (At its end it is a wisp, not a thing with holes in it.)
    var grows = (0.40 + 0.60 * smoothstep(0.0, 0.22, life)) * (1.0 - 0.86 * life * life);
    var drawn = 1.0 + 1.3 * life;
    if (spark) {
        // A spark goes up many times its own size, steadily, and dwindles.
        rise = size * 45.0 * life;
        grows = 1.0 - 0.8 * life;
        drawn = 1.0;
    }
    var leaning = 0.30;
    var swings = 1.0;
    if (smoke) {
        // It goes up many times its size, fast at first and ever slower,
        // widens all the while, and the wind has it.
        rise = size * 14.0 * pow(life, 0.7);
        grows = 0.8 + 2.4 * life;
        drawn = 1.0;
        leaning = 1.1;
        swings = 0.35;
    }
    let high = rise + on.y * size * grows * drawn;
    var moved = born + up * high + (one * on.x + two * on.z) * (size * grows);
    // The wind leans it: the more the higher.
    moved += (one * cos(leans) + two * sin(leans)) * (leaning * high);
    // The bends that climb a flame: arcs to one side and the other, the
    // wider the higher, each flame its own way and in its own time.
    let way = number * 6.2831853 * 3.0;
    let bends = one * cos(way) + two * sin(way);
    let other = cross(up, bends);
    let far = high / max(size, 0.05);
    let climbs = far * 0.42 - t * (1.1 + 0.8 * fract(number * 5.0)) + number * 7.0;
    moved += bends * (0.12 * swings * high * arcs(climbs));
    moved += other * (0.06 * swings * high * arcs(climbs * 0.71 + 0.37));
    out.rel = moved;
    out.clip = g.view_proj * vec4f(moved, 1.0);
    out.on = vec4f(on.y, life, when, much.x);
    out.layer = number + select(0.0, 2.0, smoke);
    out.much = fract(much.y) / 0.99;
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
    let life = in.on.y;
    let spark = in.on.w < 0.0;
    let size = max(abs(in.on.w), 0.06);
    // Eaten away as it rises, square by square: by blotches of its own size
    // that go up with it, first where they are thinnest, at last all of it.
    let per = exp2(ceil(-log2(size * 0.9)));
    let here = mark.at - g.anchor.xyz - up * (g.ticks.x * size * 1.3);
    let blotch = ground_blotches(here, per) * 0.65 + ground_blotches(here + 19.0, per * 2.0) * 0.35;
    if (!spark && blotch < life * 1.6 - 1.05) { discard; }
    if (in.layer >= 2.0) {
        // Smoke. It thins as it goes, square by square, and is gone. Dark
        // and brown where it leaves the flames, grey and ever paler above;
        // its faces in three tones by how they stand to the sun; and by
        // night, what looks down at the fire is lit by it from below.
        if (blotch < life * 1.25 - 0.22) { discard; }
        let sunward = dot(n, g.sun.xyz);
        let lit = floor(clamp(0.5 + 0.5 * sunward, 0.0, 0.999) * 3.0) / 2.0;
        let pale = smoothstep(0.0, 0.6, life);
        let grey = mix(vec3f(0.010, 0.008, 0.007), vec3f(0.050, 0.051, 0.054), pale);
        let day = lamps_at(up, 1.0);
        var shown = grey * (day.sun * (0.35 + 0.65 * lit) + day.moon * 0.5 + day.base * 0.6);
        let under = max(-dot(n, up), 0.0) * (1.0 - smoothstep(0.0, 0.5, life));
        // (By day that is little beside the sun.)
        let by_day = clamp(dot(up, g.sun.xyz) * 3.0, 0.0, 1.0);
        shown += lava_fire(0.55) * (0.5 + in.much) * under * (0.9 - 0.6 * by_day);
        let high_up = length(in.rel - g.center.xyz) - g.center.w;
        return vec4f(through_air(shown, up, to_eye, distance, high_up), keep_far(distance));
    }
    // White-hot when it is born and low in itself, cooler as it ages and
    // at its top; a face that looks down at what burns is hotter than one
    // that looks at the sky, and the sides differ among themselves.
    let side = dot(n, normalize(cross(up, vec3f(0.31, 0.74, 0.59))));
    // (By how far up its flame it is, before all: so that a flame is white
    // and yellow at its foot, orange in its body and red at its tips, and
    // is one flame to the eye though many bodies.)
    var heat = 1.14 - 0.98 * life - 0.10 * clamp(in.on.x, 0.0, 1.0);
    heat += -0.06 * dot(n, up) + 0.06 * side + 0.05 * (mark.tone - 0.5) + 0.15 * (in.much - 0.5);
    // What is nearly eaten through glows dull.
    heat -= 0.25 * (1.0 - smoothstep(0.0, 0.18, blotch - (life * 1.6 - 1.05)));
    if (spark) { heat = 0.95 - 0.7 * life; }
    // Five tones, from the dark red of what goes out to the white heart.
    let tone = floor(clamp(heat, 0.0, 0.999) * 5.0) / 4.0;
    let fire = lava_fire(0.42 + 0.58 * tone) * (1.5 + 2.1 * tone);
    let height = length(in.rel - g.center.xyz) - g.center.w;
    return vec4f(through_air(fire, up, to_eye, distance, height), keep_far(distance));
}
