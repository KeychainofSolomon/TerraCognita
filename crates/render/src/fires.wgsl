// Fire that burns (`tc_worldgen::burns`). Where it burns the program sets
// out flames (`crates/app/src/fires.rs`); here they are drawn. Read together
// with planet.wgsl and falls.wgsl (the corners are laid out as a
// waterfall's).
//
// The make of a flame is the torch's of the cave lab, which is the one fire
// the owner said had come out right ("abandon the old fire rendering
// technique we used. look into the cave lab's torch flame"), carried into
// the round. What went before and was refused, so that nobody tries it
// again: flames painted on sheets; sheets one behind the other; bodies that
// stood and were bent ("a bouncing jello"); streams of small bodies that
// rose and were eaten (arrowheads and shards, and no bright heart inside a
// darker coat); the make of a fire of particles with five hard pieces.
//
// A tongue of flame is ONE outline: a drop, broad low down and drawn to a
// point, whose middle is pushed aside by unevenness that travels upward,
// the more the higher; its top is torn by gaps that go up with it. Its
// colours are three, flat, nested from the edge inward: a pale heart low
// down, orange, and a red coat; on squares of one size. It is a body and
// not a sheet: round about its own middle, so that it is the same flame
// from every side, and stands in the world at its middle, before what is
// behind it and behind what is before it. What is sent here is only a
// hull that holds it; the flame is reckoned in it for every dot, by how
// near the eye's line passes the tongue's middle. The draft it was agreed
// by is `tools/flame-bench/flame.py`.

// Unevenness between 0 and 1, even across 1 of `p`.
fn flame_hash(p: vec2f) -> f32 {
    var q = fract(p * vec2f(0.1031, 0.1030));
    q += dot(q, q.yx + 33.33);
    return fract((q.x + q.y) * q.x);
}

fn flame_noise(p: vec2f) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(flame_hash(i), flame_hash(i + vec2f(1.0, 0.0)), f.x),
        mix(flame_hash(i + vec2f(0.0, 1.0)), flame_hash(i + vec2f(1.0, 1.0)), f.x), f.y);
}

// A corner of a tongue's hull. `at`: the tongue's foot. `on`: the corner's
// place from the foot, in heights of the tongue (across, up, across); then,
// packed, which way the wind leans it (whole part, of 64 to a turn) and the
// tongue's own number (share). `much`: the tongue's height in metres; then,
// packed, how broad it is (whole part, in sixteenths of what is usual) and
// how fierce the fire is (share).
@vertex
fn vs_flame(@location(0) at: vec3f, @location(1) on: vec4f, @location(2) much: vec2f, @location(3) place: vec4f) -> Falling {
    var out: Falling;
    let foot = at + place.xyz;
    let up = normalize(foot - g.center.xyz);
    let one = normalize(cross(up, vec3f(0.31, 0.74, 0.59)));
    let two = cross(up, one);
    let moved = foot + (up * on.y + one * on.x + two * on.z) * much.x;
    out.rel = moved;
    out.clip = g.view_proj * vec4f(moved, 1.0);
    out.on = vec4f(on.xyz, much.x);
    out.layer = on.w;
    out.much = much.y;
    return out;
}

struct Flame {
    @location(0) color: vec4f,
    @builtin(frag_depth) depth: f32,
};

@fragment
fn fs_flame(in: Falling) -> Flame {
    let tall = in.on.w;
    let leans = floor(in.layer) / 64.0 * 6.2831853;
    let own = fract(in.layer) / 0.99 * 50.0;
    let broad = floor(in.much + 0.002) / 16.0;
    let hot = fract(in.much) / 0.99;
    let up = normalize(in.rel - g.center.xyz);
    let one = normalize(cross(up, vec3f(0.31, 0.74, 0.59)));
    let two = cross(up, one);
    let foot = in.rel - (up * in.on.y + one * in.on.x + two * in.on.z) * tall;
    // Where the eye's line passes nearest the upright through the foot.
    let ray = normalize(in.rel);
    let along = dot(ray, up);
    let lies = max(1.0 - along * along, 0.02);
    let to_foot = dot(ray, foot);
    let foot_up = dot(up, foot);
    let far = (to_foot - along * foot_up) / lies;
    if (far <= 0.0) { discard; }
    let side = normalize(cross(up, ray));
    // On squares: of one size close by, and doubled as often as it takes
    // far off for a square not to be finer than a dot of the picture.
    let dot_wide = grain(far, 1.0);
    var square = select(DAB, DAB * 0.5, tall < 1.5);
    square *= exp2(max(ceil(log2(dot_wide * 1.2 / square)), 0.0));
    let met = ray * far - foot;
    let x = (floor(dot(met, side) / square) + 0.5) * square;
    let high = (floor(dot(met, up) / square) + 0.5) * square;
    let y = high / tall;
    if (y < -0.02 || y > 1.0) { discard; }
    // The taller, the slower. Gusts hurry it a little.
    let t = g.ticks.x * 2.6 / sqrt(max(tall, 0.34) / 0.34) + own;
    // Its middle is pushed aside by unevenness that travels upward, the
    // more the higher: in the world, so that it is the same from all round.
    let push = vec2f(
        flame_noise(vec2f(own * 3.1, y * 3.0 - t)) - 0.5 + 0.5 * (flame_noise(vec2f(own * 5.0 + 7.0, y * 7.0 - t * 1.9)) - 0.5),
        flame_noise(vec2f(own * 2.3 + 40.0, y * 3.0 - t * 1.1)) - 0.5 + 0.5 * (flame_noise(vec2f(own * 4.1 + 90.0, y * 7.0 - t * 1.7)) - 0.5));
    var middle = (one * push.x + two * push.y) * (0.60 * y * tall);
    // The wind leans it: the more the higher.
    middle += (one * cos(leans) + two * sin(leans)) * (0.30 * y * y * tall);
    let fierce = 0.7 + 0.5 * hot;
    let wide = 0.16 * tall * broad * pow(max(1.0 - y, 0.0), 0.72) * smoothstep(-0.35, 0.12, y) * (0.75 + 0.5 * fierce);
    var f = 1.0 - abs(x - dot(middle, side)) / max(wide, 1.0e-3) - 0.5 * max(y - 0.55 * fierce, 0.0);
    // Its top is torn: gaps that open and go up with it.
    let tear = flame_noise(vec2f(own * 7.0, y * 6.0 - t * 2.4));
    f -= 1.1 * smoothstep(0.55, 0.95, y) * smoothstep(0.45, 0.75, tear);
    if (f <= 0.0) { discard; }
    // Three colours, nested: the world's own fire colours (`lava_fire`).
    var tone = 0.25;
    var fore = 0.0;
    if (f > 0.62 && y < 0.55) { tone = 1.0; fore = 2.0; } else if (f > 0.30) { tone = 0.6; fore = 1.0; }
    let fire = lava_fire(0.42 + 0.58 * tone) * (1.5 + 2.1 * tone) * (1.0 - 0.45 * y);
    // It stands at its middle; and where tongues stand close, the heart of
    // one shows through the coat of the next, so that they are one fire.
    let stands = ray * max(far - fore * 0.12 * tall, 0.05);
    let clip = g.view_proj * vec4f(stands, 1.0);
    let to_eye = -ray;
    let height = length(stands - g.center.xyz) - g.center.w;
    var out: Flame;
    out.color = vec4f(through_air(fire, up, to_eye, far, height), keep_far(far));
    out.depth = clamp(clip.z / clip.w, 0.0, 1.0);
    return out;
}
