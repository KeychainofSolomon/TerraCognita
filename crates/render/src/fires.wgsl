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
    let leans = floor(on.w) / 64.0 * 6.2831853;
    let when = fract(on.w) / 0.99;
    // Hot gas rises the faster the taller the flame: a small one lives a
    // third of a second, a great one a second and more. Gusts hurry it.
    let spot = g.anchor.xyz + born;
    let gust = 0.5 + 0.5 * sin(spot.x * 0.2086 + spot.z * 0.1718 + t * 1.9) * sin(spot.y * 0.3988 - spot.x * 0.5277 + t * 3.1);
    var pace = (1.45 / sqrt(max(size, 0.05))) * (0.8 + 0.4 * fract(when * 7.0 + number * 3.0));
    if (spark) { pace = 0.35 + 0.3 * fract(when * 7.0); }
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
    let high = rise + on.y * size * grows * drawn;
    // Towards its end it is a tongue: drawn thin, and thinnest at its own
    // top, so that a flame ends in points that lick and not in lumps.
    var thin = 1.0;
    if (!spark) { thin = (1.0 - 0.55 * smoothstep(0.35, 1.0, life)) * (1.0 - 0.6 * clamp(on.y, 0.0, 1.0) * smoothstep(0.2, 0.9, life)); }
    var moved = born + up * high + (one * on.x + two * on.z) * (size * grows * thin);
    // The wind leans it: the more the higher.
    moved += (one * cos(leans) + two * sin(leans)) * (0.30 * high);
    // The bends that climb a flame: arcs to one side and the other, the
    // wider the higher, each flame its own way and in its own time.
    let way = number * 6.2831853 * 3.0;
    let bends = one * cos(way) + two * sin(way);
    let other = cross(up, bends);
    let far = high / max(size, 0.05);
    let climbs = far * 0.42 - t * (1.1 + 0.8 * fract(number * 5.0)) + number * 7.0;
    moved += bends * (0.12 * high * arcs(climbs));
    moved += other * (0.06 * high * arcs(climbs * 0.71 + 0.37));
    out.rel = moved;
    out.clip = g.view_proj * vec4f(moved, 1.0);
    out.on = vec4f(on.y, life, when, much.x);
    out.layer = number;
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
    // (Its own top goes first: the tip of a tongue is torn.)
    let eaten = life * 1.6 - 1.05 + 0.22 * clamp(in.on.x, 0.0, 1.0) * life;
    if (!spark && blotch < eaten) { discard; }
    // White-hot when it is born and low in itself, cooler as it ages and
    // at its top; a face that looks down at what burns is hotter than one
    // that looks at the sky, and the sides differ among themselves.
    let side = dot(n, normalize(cross(up, vec3f(0.31, 0.74, 0.59))));
    // (By how far up its flame it is, before all: so that a flame is white
    // and yellow at its foot, orange in its body and red at its tips, and
    // is one flame to the eye though many bodies.)
    // (Its tips are orange and go out; they are not dark lumps over it.)
    var heat = 1.14 - 0.80 * life - 0.10 * clamp(in.on.x, 0.0, 1.0);
    heat += -0.06 * dot(n, up) + 0.06 * side + 0.05 * (mark.tone - 0.5) + 0.15 * (in.much - 0.5);
    // What is nearly eaten through glows dull.
    heat -= 0.12 * (1.0 - smoothstep(0.0, 0.18, blotch - eaten));
    // (A spark glows until it is gone: it dwindles, it does not darken.)
    if (spark) { heat = 0.98 - 0.35 * life; }
    // Five tones, from the dark red of what goes out to the white heart.
    let tone = floor(clamp(heat, 0.0, 0.999) * 5.0) / 4.0;
    let fire = lava_fire(0.42 + 0.58 * tone) * (1.5 + 2.1 * tone);
    let height = length(in.rel - g.center.xyz) - g.center.w;
    return vec4f(through_air(fire, up, to_eye, distance, height), keep_far(distance));
}
