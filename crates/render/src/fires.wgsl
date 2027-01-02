// Fire that burns (`tc_worldgen::burns`). Where it burns the program sets
// out flames (`crates/app/src/fires.rs`); here they are drawn. Read together
// with planet.wgsl and falls.wgsl (the corners are laid out as a
// waterfall's).
//
// The make of a flame, as the owner chose it from mock-ups ("yes very good
// babe, modular"), is that of fire effects in games of now, taken apart
// from a free one (`docs/research/fire.md`) and done over here:
//
// No flame has a shape or a motion of its own. The fire's shape is ONE
// pattern that lies in the world and streams upward: cells, dark in their
// middles and bright on the ridges between, bent out of shape as they go.
// What is sent here are only windows onto it: round patches that face the
// eye, rise from where it burns ever faster, and live a second or so. What
// is seen of a patch is the world's pattern times the patch's own round
// fullness, cut crisp at a threshold. Since all patches show the same
// pattern, those side by side fit and are one fire, and a torch, a camp
// fire, a wall of fire and a tree alight are the same thing with other
// windows. A patch's age gives its colour and thins it: young, bright and
// whole in its middle; old, deep red, dim, and eaten by the pattern to
// wisps. One more patch at the foot, which does not rise, keeps the fire's
// heart steady.
//
// What went before and was refused, so that nobody tries it again: flames
// painted on sheets; sheets one behind the other; bodies that stood and
// were bent ("a bouncing jello"); streams of small bodies that rose and
// were eaten (arrowheads and shards); the same with a particle effect's
// numbers; one outline to a tongue on squares ("i dont want it looking
// blocky"). Fire is the one thing here that is not drawn on squares.

// Between 0 and 1, for a cell.
fn flame_lot(cell: vec2f, which: f32) -> f32 {
    return fract(sin(cell.x * 127.1 + cell.y * 311.7 + which * 74.7) * 43758.5453);
}

// How far, squared, a place is from the point that lies in the cell beside
// its own by `by`.
fn flame_cell(p: vec2f, by: vec2f) -> f32 {
    let cell = floor(p) + by;
    let at = cell + vec2f(flame_lot(cell, 1.0), flame_lot(cell, 2.0));
    let d = p - at;
    return dot(d, d);
}

// The pattern: cells, 0 in their middles and towards 1 on the ridges
// between. (Written out, not looped: see the rule for the card.)
fn flame_cells(p: vec2f) -> f32 {
    var near = flame_cell(p, vec2f(-1.0, -1.0));
    near = min(near, flame_cell(p, vec2f(0.0, -1.0)));
    near = min(near, flame_cell(p, vec2f(1.0, -1.0)));
    near = min(near, flame_cell(p, vec2f(-1.0, 0.0)));
    near = min(near, flame_cell(p, vec2f(0.0, 0.0)));
    near = min(near, flame_cell(p, vec2f(1.0, 0.0)));
    near = min(near, flame_cell(p, vec2f(-1.0, 1.0)));
    near = min(near, flame_cell(p, vec2f(0.0, 1.0)));
    near = min(near, flame_cell(p, vec2f(1.0, 1.0)));
    return clamp(sqrt(near) * 1.45, 0.0, 1.0);
}

// The pattern at a place on an upright plane through the world, `across`
// metres along it and `high` metres up; `wide`: metres to a cell. It
// streams upward four and a half cells a second, and is bent as it goes.
fn flame_pattern(across: f32, high: f32, wide: f32, t: f32) -> f32 {
    let x = across / wide;
    let y = high / wide;
    let bent = vec2f(
        1.1 * sin(y * 0.45 - t * 1.3 + x * 0.3) + 0.6 * sin(y * 1.1 - t * 2.9 + 2.0),
        0.7 * sin(x * 0.6 + t * 0.7));
    return flame_cells(vec2f(x, (y - t * 4.5) * 0.7) + bent);
}

// A corner of a patch. `at`: where the patch is born. `on`: the corner on
// the patch (across and up, each -1 or 1); when in its turn the patch is
// born (0 to 1); and, packed, which way the wind leans the fire (whole
// part, of 64 to a turn) and the patch's own lot (share). `much`: metres
// the patch is across (below nought: the patch at the foot, which does not
// rise); and, packed, metres to a cell of the fire's pattern in 64ths
// (whole part) and how fierce the fire is (share).
@vertex
fn vs_flame(@location(0) at: vec3f, @location(1) on: vec4f, @location(2) much: vec2f, @location(3) place: vec4f) -> Falling {
    var out: Falling;
    let born = at + place.xyz;
    let up = normalize(born - g.center.xyz);
    let one = normalize(cross(up, vec3f(0.31, 0.74, 0.59)));
    let two = cross(up, one);
    let heart = much.x < 0.0;
    let size = abs(much.x);
    // (A patch under 13 cm is a spark: it shows no pattern, goes far up
    // and wide, is slowed as it goes, and glows until it is gone.)
    let spark = !heart && size < 0.13;
    let leans = floor(on.w) / 64.0 * 6.2831853;
    let lot = fract(on.w) / 0.99;
    let hot = fract(much.y) / 0.99;
    // The larger, the slower: a patch lives as many seconds as the root of
    // its metres, a little more or less, each for itself.
    let lasts = select(sqrt(max(size, 0.2)) * (0.8 + 0.4 * lot), 1.8 + 1.4 * lot, spark);
    var age = fract(g.ticks.x / lasts + on.z);
    var rise = 0.0;
    if (heart) {
        age = 0.0;
    } else {
        // Ever faster, up to a limit: so it leaves its foot slowly and its
        // top is drawn out.
        let a = age * (0.8 + 0.4 * lot);
        rise = size * 1.5 * select(2.0 * a - 0.5, 2.0 * a * a, a < 0.5) * (0.8 + 0.4 * hot);
    }
    if (spark) { rise = (2.0 + 5.0 * lot) * (0.6 + 0.8 * hot) * age * (2.0 - age); }
    // It drifts aside for itself, and goes with the wind the more the
    // higher it has got.
    let aside = lot * 6.2831853 * 7.0;
    var middle = born + up * (rise + 0.18 * size)
        + (one * cos(aside) + two * sin(aside)) * (select(0.18 * size * age, 0.35 * rise, spark))
        + (one * cos(leans) + two * sin(leans)) * (0.30 * rise);
    // It faces the eye; and the younger stands before the older, so that
    // the bright is seen before the dim wherever patches lie over one
    // another, whichever is drawn first.
    let fore = normalize(-middle);
    var right = cross(up, fore);
    if (dot(right, right) < 1.0e-4) { right = one; }
    right = normalize(right);
    let top = cross(fore, right);
    middle += fore * (0.25 * size * (1.0 - age) + select(0.0, 0.3 * size, heart));
    // (Taller than broad: fire is drawn upward.)
    let moved = middle + (right * on.x + top * (on.y * select(1.5, 1.0, heart))) * (0.5 * size);
    out.rel = moved;
    out.clip = g.view_proj * vec4f(moved, 1.0);
    out.on = vec4f(on.xy, age, select(select(0.0, 2.0, spark), 1.0, heart));
    out.layer = floor(much.y) / 64.0;
    out.much = hot;
    return out;
}

// A patch at a dot of the picture: its colour, and how much of the fire
// is there (under 0.2: none).
fn flame_at(in: Falling) -> vec4f {
    let age = in.on.z;
    let heart = in.on.w > 0.5 && in.on.w < 1.5;
    let spark = in.on.w > 1.5;
    let wide = max(in.layer, 0.02);
    let distance = length(in.rel);
    let to_eye = -in.rel / distance;
    let up = normalize(in.rel - g.center.xyz);
    let one = normalize(cross(up, vec3f(0.31, 0.74, 0.59)));
    let two = cross(up, one);
    // The world's pattern here: on the upright plane that the eye looks
    // at most squarely, and between two such planes mixed.
    let here = g.anchor.xyz + in.rel;
    let high = dot(here, up);
    let level = normalize(to_eye - up * dot(to_eye, up) + one * 1.0e-4);
    let t = g.ticks.x;
    let pattern = mix(
        flame_pattern(dot(here, one), high, wide, t),
        flame_pattern(dot(here, two), high, wide, t),
        abs(dot(level, one)));
    // The patch's own fullness: round, and the less the older it is.
    let full = 1.0 - smoothstep(0.43, 1.0, age);
    let round = max(1.0 - length(in.on.xy) - (1.0 - full), 0.0);
    var value = pattern * round + 0.55 * pow(round, 4.0) * pow(full, 8.0);
    if (heart) {
        value = (max(1.0 - length(in.on.xy), 0.0) * 1.5 - (1.0 - pattern)) / 1.5;
    }
    if (spark) { value = select(0.0, 1.0, length(in.on.xy) < 1.0 - 0.7 * age); }
    // Young and bright, old and deep red and dim: the world's own fire
    // colours (`lava_fire`).
    // (Never black: what is old is eaten away, it does not go dark.)
    // (And brighter towards the middle of what is left of it: a flame is
    // hottest inside.)
    var tone = clamp(select(1.0 - 0.8 * age, 0.8, heart) - 0.25 + 0.7 * smoothstep(0.2, 0.75, value), 0.0, 1.0);
    // (A spark is small and as hot as the flame it left: as bright as the
    // flame's middle, so that it is not a dark speck before it; it reddens
    // only as it dies, and shrinks away.)
    if (spark) { tone = 1.0 - 0.45 * age * age; }
    // (Bright enough to be fire beside sunlit ground, and to glow.)
    let fire = lava_fire(0.48 + 0.52 * tone) * (1.5 + 2.4 * tone) * (1.0 - select(0.35, 0.0, spark) * age);
    let height = length(in.rel - g.center.xyz) - g.center.w;
    return vec4f(through_air(fire, up, to_eye, distance, height), value);
}

// Where a flame is whole it hides what is behind it, cut crisp. Its edge,
// the outermost of it, is drawn after all that is solid and after the sky,
// and lets what is behind it show through (the owner: "i'd like the orange
// edge of the fire to be a bit less opaque").
const FLAME_EDGE: f32 = 0.34;

@fragment
fn fs_flame(in: Falling) -> @location(0) vec4f {
    let flame = flame_at(in);
    if (flame.a < FLAME_EDGE) { discard; }
    return vec4f(flame.rgb, keep_far(length(in.rel)));
}

@fragment
fn fs_flame_edge(in: Falling) -> @location(0) vec4f {
    let flame = flame_at(in);
    if (flame.a < 0.2 || flame.a >= FLAME_EDGE) { discard; }
    return vec4f(flame.rgb, 0.3 + 0.4 * smoothstep(0.2, FLAME_EDGE, flame.a));
}
