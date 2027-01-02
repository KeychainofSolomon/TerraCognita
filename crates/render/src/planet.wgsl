// A planet and its sky. Positions are relative to the camera, in metres.
// Colours are a first sketch; climate decides them from Phase 3.

struct Globals {
    view_proj: mat4x4f,
    cam_x: vec4f,
    cam_y: vec4f,
    cam_z: vec4f,
    sun: vec4f,       // direction; w: angular radius of its disc
    center: vec4f,    // planet centre; w is the radius
    misc: vec4f,      // x: camera height above sea level, y: angle of one pixel, z and w: cosine and sine of the planet's turn
    moon: vec4f,      // where moonlight comes from, taken together; w: its strength, 1 for a full green moon
    moon_count: vec4f, // number of moons, and how much larger than life they are drawn
    ring: vec4f,      // axis of the ring of rubble; w: how far it has gone around
    heights: vec4f,   // x: the highest tide possible, y: clock for drifting clouds, z: number of pulls, w: 1 while an eclipse of the sun is possible
    pulls: array<vec4f, 6>, // direction from the planet's centre to each body that raises a tide; w: its height
    sea: vec4f,       // number of waves, wind in m/s, surf and swash phase
    anchor: vec4f,    // camera position on the planet, repeating every 1024 m; w: pixels to one square of the ground's pattern
    turns: vec4f,     // how many times 1024 m the camera is from the planet's middle: with `anchor`, its true place
    skims: vec4f,     // metres that the wind has carried the skin of the water, summed as it blew
    ticks: vec4f,     // x: seconds for what moves on water, repeating every 4096; y: metres within which plants stand as objects; z, w: ash from a volcano around the camera, how thickly it falls and how much lies
    breeze: vec4f,    // the weather's wind along the ground at the camera, in m/s; w: its speed
    sun_look: vec4f,       // colour of the sun; w: how busy it is, 0 to 1
    sun_pole: vec4f,       // direction of its axis; w: clock for its slow boiling
    sun_counts: vec4f,     // x: number of spots, y: how cloudy the world is set to be, 1 as on Earth, z: number of small lamps
    spots: array<vec4f, 10>, // direction from the sun's middle; w: radius as a share of the sun's
    skip: vec4f,           // above 0 for what is left out while measuring: clouds, air, what lies on the ground, a volcano's smoke
    air: array<vec4f, 3>,  // clear air and its height, ozone and the dust's height, dust and how far forwards it throws light, and the ozone layer's height and half its thickness
    air_tint: vec4f,       // the look's tint of the sky
    day: array<vec4f, 64>, // light of the sun on the ground for 32 heights of the sun, then light of the sky
    fall: vec4f,      // what falls from clouds: how much, 1 as nature has it; the weather that is asked for here (see weather_read); warmth at the camera; how far the northern year has come, 0 to 1 from the start of spring
    body: vec4f,      // above 0 if the world below is a moon; its own number, radius; w: the pull of the world below, in m/s² (see gravity.wgsl)
    body_more: vec4f, // its air, water, ice and how volcanic it is
    vent: vec4f,      // the floor of the nearest volcano's crater, from the camera; w: metres from its middle to its edge
    vent_wind: vec4f, // the weather's wind at that volcano's foot, in m/s; w: metres that the wind has carried its smoke
    vent_high: vec4f, // the wind at the height its plume reaches; w: metres from the middle to the edge of the flat cloud at its top
    drifts: array<vec4f, 3>, // metres that the wind has carried each sheet of cloud, lowest first (see clouds.wgsl); w of the first: how dark it is around the eye, 1 deep in a cave
    vent_more: vec4f, // how much it smokes, how much it glows, metres that its plume stands, 0 for steam to 1 for ash
    drowned: vec4f,   // the water in a cave: metres of it over the eye; and how high its flood stands over the sea; how high the lake of this room does, and 1 if there is one
    home: vec4f,      // the planet that the moons circle: its centre from the camera; w: radius
    home_x: vec4f,    // while on a moon: right and up in the portrait of the planet,
    home_y: vec4f,    // each made longer so that 1 is its edge; w of the first: above 0 if there is one, w of the second: lit share
    look: array<vec4f, 16>, // colour and light of the chosen art direction. See look.rs.
    lights: array<vec4f, 24>, // small lamps: place from the camera and reach, then colour. sun_counts.z says how many
    moons: array<Moon, 4>,
    waves: array<Wave, 72>,
    airs: array<vec4f, 4>, // the box of moving air: its three ways, each with its length in metres; its corner from the eye, and 1 if there is one
    sprays: array<vec4f, 20>, // of each of four falls: four places along the line where it strikes, from the camera, with, one to each, metres that its spray reaches aside, metres up, how thick it is, how long it has been going on; then which way it is thrown
    lake: vec4f, // the lake in this room of a cave: the middle of its face from the eye; w: metres to its shore, 0 without one
    damp: vec4f, // the air there: degrees that its rock is colder than its dew needs; grams of drops to a cubic metre over the water, and everywhere
    burning: array<vec4f, 4>, // fires that burn now: where each began, from the camera; w: the share of its reach it has run, 0 if there is none
    burning_way: array<vec4f, 4>, // which way the wind drives each; w: how hot it is
    burning_reach: array<vec4f, 32>, // metres each will run along 32 ways round, the first before the wind: one fire to each of x, y, z, w
    burning_more: array<vec4f, 4>, // of each: seconds its whole run lasts; metres its flames stand on the ground; metres up to which they light branches; seconds that what stands there burns
    burning_far: vec4f, // of each such fire: metres that it has got at its farthest
    vent_was: vec4f, // the way the wind went that carried that volcano's or fire's smoke far off, a length of 1; w: metres along its trail at which the smoke turns that way, 0 if it does not
    struck: array<vec4f, 4>, // the strokes of lightning that the program tells of: where each came to ground, from the camera; w: seconds since, below 0 if there is none
};

// One moon. See heavens.rs, and moons.wgsl for how it is drawn.
struct Moon {
    at: vec4f,   // its centre from the camera; w: radius
    ax: vec4f,   // its frame, z towards the planet; w: air at its ground, in bar
    ay: vec4f,   // w: share under water
    az: vec4f,   // w: share under ice
    more: vec4f, // how volcanic, a number of its own, lit share of its face
};

// One of the waves that together make the sea, longest first. See waves.rs.
struct Wave {
    k: vec4f,     // direction times 2 pi / length; w: height of its crest here
    phase: vec4f, // x: phase at the camera, y: its share of roughness, z: length, w: 2 pi / length
    along: vec4f, // k along the surface; w: roughness of this and all shorter waves
};
@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var airs: texture_3d<f32>;
@group(0) @binding(2) var airs_look: sampler;

// The wind at a place, from the eye, in m/s: the weather's, as it comes round
// and through whatever is solid there (`airs.rs` in the world generator).
// Everything that wind can move asks here, and nothing asks what stands about.
fn wind_at(rel: vec3f) -> vec3f {
    if (g.airs[3].w <= 0.0) { return g.breeze.xyz; }
    let p = rel - g.airs[3].xyz;
    let c = vec3f(dot(p, g.airs[0].xyz) / g.airs[0].w, dot(p, g.airs[1].xyz) / g.airs[1].w, dot(p, g.airs[2].xyz) / g.airs[2].w);
    let edge = min(c, 1.0 - c);
    let inside = min(edge.x, min(edge.y, edge.z));
    if (inside <= 0.0) { return g.breeze.xyz; }
    let f = textureSampleLevel(airs, airs_look, c, 0.0).xyz * g.breeze.w;
    return mix(g.breeze.xyz, g.airs[0].xyz * f.x + g.airs[1].xyz * f.y + g.airs[2].xyz * f.z, smoothstep(0.0, 0.10, inside));
}

// The weather map: longitude across, latitude down; red is the share of sky
// that cloud covers, green how thick it is. See weather.wgsl.
@group(1) @binding(0) var weather_map: texture_2d<f32>;
@group(1) @binding(1) var weather_look: sampler;
// What has fallen, and how much of it would be left if it went in each of
// four numbers of hours. See weather.wgsl and falling.wgsl.
@group(1) @binding(4) var weather_past: texture_2d<f32>;
// The planet as it is seen from the moon we stand on. See away.rs.
@group(1) @binding(3) var portrait: texture_2d<f32>;

// The clouds that shade the ground are looked up at the height of the low
// sheet, which clouds.wgsl draws.

const MIST_HEIGHT = 900.0;

const WET_SAND = vec3f(0.094, 0.077, 0.052);
const FOAM = vec3f(0.52, 0.55, 0.54);
// Share of the sun that the moon leaves uncovered, at the point being drawn.
var<private> daylight: f32 = 1.0;

struct Ground {
    @builtin(position) clip: vec4f,
    @location(0) rel: vec3f,
    @location(1) normal: vec3f,
    @location(2) height: f32,
    @location(3) still: vec3f, // where the water would be without waves
    @location(4) crest: f32,   // metres that waves lift the water
    @location(5) tide: f32,    // metres that the sea stands above its average
    @location(6) climate: vec4f,       // warmth at sea level (0 to 1 for -30 to 40 degrees), rain, strangeness, crystal
    @location(7) climate_more: vec4f,  // pocket and kind; how much the ground is a volcano's rock, and how fresh
    @location(8) rock: vec4f,          // the silica of a volcano's rock (0 for 45 parts in a hundred, 1 for 75); how hot lava is there; how much the old floor shows in place of layers; how much the rock is a sea floor's
    @location(13) blown: f32,          // 1: all blown sand; -1: only stones left by the wind
    @location(11) mud: f32,            // how much silt that water carries, 0 to 1
    @location(10) river: vec4f,        // metres of river water over the ground (below 0: how far it stands out of it), and which way it runs in m/s
    @location(12) sees: vec2f,         // how much of the sky the place sees, and 1 if that was worked out for it: it lies in a piece of cliff; up to 1.4, how bare the rock is (`outcrops.rs`). Above 2 it is a cave's wall: 2 at the mouth, 3 where no light comes
    @location(9) beds: f32,            // the place among the layers of rock, in metres along the pile (see `rock_layer`)
    @location(14) steps: vec2f,        // how much of the steps in the rock the ground is too coarse to hold (see `band`); how black fire has left the ground
};

fn unpack_direction(p: vec2f) -> vec3f {
    var n = vec3f(p, 1.0 - abs(p.x) - abs(p.y));
    let t = max(-n.z, 0.0);
    n.x += select(t, -t, n.x >= 0.0);
    n.y += select(t, -t, n.y >= 0.0);
    return normalize(n);
}

fn random3(p: vec3f) -> vec3f {
    var q = fract(p * vec3f(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yxx) * q.zyx);
}

// Three soft washes at once, about one unit across, each from 0 to 1.
// (Its corners written out, without a loop: see `ground_blotches`.)
fn washes(p: vec2f, salt: f32) -> vec3f {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    let low = mix(random3(vec3f(i, salt)), random3(vec3f(i + vec2f(1.0, 0.0), salt)), u.x);
    let top = mix(random3(vec3f(i + vec2f(0.0, 1.0), salt)), random3(vec3f(i + 1.0, salt)), u.x);
    return mix(low, top, u.y);
}

// ---- The painted ground. See docs/research/painted-squares.md.
//
// The ground is a picture of hard squares, each of one colour, as in the
// games of 1997 to 2001. But no square is alone: they were painted by a
// hand, so that neighbours make up strokes, lumps and cracks together.

// One system for all that is painted: ground, cliffs, crags, loose stones,
// caves, water, bark and leaves. Whatever is drawn asks `grain` how large a
// pixel is on it and `dab_at` or `dab_on` for its square, and brings no size
// of its own. See docs/research/painted-squares.md.

// Metres to the side of a square close by. Further off it is as wide as a
// pixel, so that far ground is grain.
// (A share of 1024 m without remainder: see `ground_cell`.)
const DAB: f32 = 0.125;
// What is only a hand long has squares of a quarter of that.
const DAB_SMALL: f32 = 0.03125;

struct Dab {
    at: vec3f,   // the middle of the square, from the camera
    wide: f32,   // its side, in metres
    tone: f32,   // from 0, the darkest of its colours, to 1, the lightest
    hue: f32,    // from 0, towards rust, to 1, towards moss (or slate, where it is dry)
    lump: f32,   // the same for its neighbours, nearly
    lots: vec3f, // its own, each from 0 to 1
    cell: vec2f, // its number, across and up
};

// Metres to a pixel on a face that is so far off and is seen under an angle
// with this cosine. Seen along itself a face has far wider pixels one way
// than the other: squares may then be drawn flat, but not much larger, or
// slopes and crests would be laid in slabs.
fn grain(distance: f32, cosine: f32) -> f32 {
    return distance * g.misc.y / sqrt(clamp(cosine, 0.3, 1.0));
}

// A direction turned by a quaternion.
fn turned(q: vec4f, v: vec3f) -> vec3f {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

// How the triangle that is drawn lies, worked out by `true_face` first of all
// in whatever draws ground or water.
var<private> drawn_face: vec3f = vec3f(0.0);

// Which way the triangle itself looks, not its corners' smoothed directions.
// Squares of paint are laid by this alone: where a wall is one square of the
// mesh wide its corners lean half way to the level ground above and below,
// and paint laid by those would be drawn out down the wall into stripes. So
// `dab_at` takes no direction from anyone, and a test holds that whoever asks
// it has called this (`paint_is_laid_by_the_true_face`). Laid so, no square
// is ever longer than 1.8 times its breadth.
fn true_face(rel: vec3f, up: vec3f) -> vec3f {
    let face = cross(dpdx(rel), dpdy(rel));
    let long = length(face);
    drawn_face = select(up, face / max(long, 1.0e-20), long > 0.0);
    drawn_face *= select(1.0, -1.0, dot(drawn_face, rel) > 0.0);
    return drawn_face;
}

// Metres to a pixel on that face.
fn face_grain(distance: f32, to_eye: vec3f) -> f32 {
    return grain(distance, abs(dot(drawn_face, to_eye)));
}

// The square of the world that a place lies in: counted from the ground, so
// that it stays where it is when the eye moves, and laid by the true face of
// what is drawn, so that it is not drawn out into stripes down a wall.
fn dab_at(still: vec3f, footprint: f32) -> Dab {
    var dab = dab_in(g.anchor.xyz + still, g.turns.xyz, drawn_face, footprint, DAB);
    dab.at -= g.anchor.xyz;
    return dab;
}

// The same for whatever has places of its own, in metres, and moves about
// with them: a leaf, a trunk, a fish. `size`: metres to a square close by,
// `DAB` or `DAB_SMALL`.
fn dab_on(place: vec3f, facing: vec3f, footprint: f32, size: f32) -> Dab {
    return dab_in(place, vec3f(0.0), facing, footprint, size);
}

// `turns`: as `g.turns`, for what lies on the ground.
fn dab_in(place: vec3f, turns: vec3f, facing: vec3f, footprint: f32, size: f32) -> Dab {
    // The two directions that run most along it.
    let lie = abs(facing);
    let side = lie.x > lie.y && lie.x > lie.z;
    let front = !side && lie.z > lie.y;
    let flat = select(select(place.xz, place.xy, front), place.zy, side);
    let own = select(select(turns.xz, turns.xy, front), turns.zy, side);
    // Which size: where one goes over into the next they are mixed square by
    // square, and no line shows.
    let level = max(log2(footprint * 1.25 / size), 0.0);
    let first = size * exp2(floor(level));
    let lot = random3(vec3f(square_in(flat, own, first * 4.0).xy, 5.0)).x;
    let wide = size * exp2(floor(level + lot * step(0.001, level)));
    let square = square_in(flat, own, wide);
    let off = square.zw;
    var out = by_hand(square.xy);
    out.wide = wide;
    out.at = place + select(select(vec3f(off.x, 0.0, off.y), vec3f(off, 0.0), front), vec3f(0.0, off.y, off.x), side);
    return out;
}

// ---- What is fixed to the ground.
//
// Numbers as large as a planet are too coarse for the card. So a place is told
// from the camera, and the camera's own place only modulo 1024 m (`anchor`).
// Whatever is drawn by the NUMBER of a square must not use that alone: each time
// the camera crosses such a line all numbers would change, and the pattern of the
// whole view with them, as if it flew along. Squares are therefore counted from
// the planet's middle, by the two functions below. Nor may a pattern be drawn out
// along a direction from the camera, or carried by the wind of the moment times
// the clock: see `water_strokes` and `skims`.

// The number of the square of so many metres (1024 halved or doubled some times
// over), and how far its middle is. From the middle of the world.
//
// In plain fractions, and without a way round: told in whole numbers, with one
// return for wide squares and one for narrow, it was never done translating in
// the driver that Windows draws with where there is no card.
fn square_in(flat: vec2f, turns: vec2f, wide: f32) -> vec4f {
    let cell = floor(flat / wide);
    // How many lie in 1024 m; and the camera's own number of those, kept so
    // small that the sums are exact: numbers begin again after 65536 squares.
    let many = 1024.0 / wide;
    let again = 65536.0 / many;
    let own = cell + (turns - floor(turns / again) * again) * many;
    let number = own - floor(own / 65536.0) * 65536.0;
    // Wide ones need not fit into 1024 m, and are few enough to be counted all.
    let all = turns * 1024.0 + flat;
    let whole = floor(all / wide);
    let far = wide > 64.0;
    return vec4f(select(number, whole, far), select((cell + 0.5) * wide - flat, (whole + 0.5) * wide - all, far));
}

// The number of the cube of so many metres, a whole share of 1024, that a
// place `rel` from the camera lies in.
fn ground_cell(rel: vec3f, wide: f32) -> vec3f {
    if (wide > 1024.0) {
        return floor((g.turns.xyz * 1024.0 + g.anchor.xyz + rel) / wide);
    }
    let own = vec3i(floor((g.anchor.xyz + rel) / wide));
    return vec3f((own + vec3i(g.turns.xyz) * i32(round(1024.0 / wide))) & vec3i(4095));
}

// The nearest to a size that is a whole share of 1024 m.
fn whole_share(wide: f32) -> f32 {
    return 1024.0 / round(1024.0 / wide);
}

// What the hand did to a square, by its number across and up.
fn by_hand(cell: vec2f) -> Dab {
    var out: Dab;
    // Strokes that lean here one way and there another,
    // lumps, and a good deal that is every square's own.
    let one = vec2f(0.809 * cell.x - 0.588 * cell.y, 0.588 * cell.x + 0.809 * cell.y);
    let two = vec2f(0.407 * cell.x + 0.914 * cell.y, 0.407 * cell.y - 0.914 * cell.x);
    let lump = washes(one * 0.153, 11.0);
    let bent = cell + (washes(two * 0.059, 12.0).xy - 0.5) * 13.0;
    let leans = select(vec2f(bent.x + 0.45 * bent.y, bent.y - 0.45 * bent.x), vec2f(bent.y - 0.3 * bent.x, bent.x + 0.3 * bent.y), lump.z > 0.55);
    let stroke = washes(leans * vec2f(0.15, 0.47), 13.0);
    let own = random3(vec3f(cell, 14.0));
    var tone = 0.38 * stroke.x + 0.32 * lump.x + 0.30 * own.x;
    tone = smoothstep(0.20, 0.80, tone);
    // Here and there a crack winds along, dark, with a lit edge.
    let along = stroke.y - 0.5 + (own.y - 0.5) * 0.05;
    let cracked = smoothstep(0.50, 0.66, lump.y);
    tone = mix(tone, 0.06, (1.0 - smoothstep(0.018, 0.045, abs(along))) * cracked);
    tone = mix(tone, max(tone, 0.86), (1.0 - smoothstep(0.02, 0.04, abs(along - 0.075))) * cracked);
    out.tone = tone;
    out.hue = smoothstep(0.30, 0.70, 0.56 * lump.z + 0.24 * stroke.z + 0.20 * own.z);
    out.lump = 0.6 * lump.x + 0.4 * stroke.x;
    out.lots = random3(vec3f(cell, 1.0));
    out.cell = cell;
    return out;
}

// A colour as that hand would lay it: one of six, from a dark that is cool to
// a light that is warm, and never the same colour made only darker.
// `rain` tells whether there is moss for it to lean to.
fn painted(c: vec3f, dab: Dab, rain: f32, much: f32) -> vec3f {
    let weight = max(dot(c, vec3f(0.2126, 0.7152, 0.0722)), 1.0e-5);
    let dark = mix(c, weight * vec3f(0.45, 1.08, 1.45), 0.72) * 0.30;
    let light = mix(c, weight * vec3f(1.22, 1.06, 0.58), 0.28) * 1.85;
    let t = floor(min(dab.tone, 0.999) * 6.0) / 5.0;
    var out = select(mix(c, light, t * 2.0 - 1.0), mix(dark, c, t * 2.0), t < 0.5);
    let green = smoothstep(0.14, 0.34, rain);
    out *= mix(mix(vec3f(1.12, 0.97, 0.84), vec3f(1.24, 0.93, 0.74), green), mix(vec3f(0.95, 0.99, 1.06), vec3f(0.80, 1.06, 0.98), green), dab.hue);
    // (Nothing in those palettes is garish: the paint takes the edge off.)
    out = mix(out, vec3f(dot(out, vec3f(0.2126, 0.7152, 0.0722))), 0.20);
    return mix(c, out, much);
}

// The square of the sky that lies in a direction: a dome painted once, its
// squares upright over the horizon. x to z: its middle; they are about half
// a degree wide.
const SKY_DAB: f32 = 0.0085;

struct SkyDab {
    dir: vec3f,
    dab: Dab,
};

fn sky_dab(dir: vec3f, here: vec3f) -> SkyDab {
    let east = normalize(cross(vec3f(0.0, 1.0, 0.0), here) + vec3f(1.0e-4, 0.0, 0.0));
    let north = cross(here, east);
    let own = vec3f(dot(dir, east), dot(dir, north), dot(dir, here));
    let far = abs(own);
    // On the four walls and the lid of a box round the eye.
    var at: vec2f;
    var side = 0.0;
    if (far.z > far.x && far.z > far.y) {
        at = own.xy / far.z;
        side = 400.0;
    } else if (far.x > far.y) {
        at = own.yz / far.x;
        side = 100.0 * sign(own.x);
    } else {
        at = own.xz / far.y;
        side = 200.0 * sign(own.y);
    }
    let cell = floor(at / SKY_DAB);
    let mid = (cell + 0.5) * SKY_DAB;
    var back: vec3f;
    if (side == 400.0) {
        back = vec3f(mid, sign(own.z));
    } else if (abs(side) == 100.0) {
        back = vec3f(sign(own.x), mid);
    } else {
        back = vec3f(mid.x, sign(own.y), mid.y);
    }
    var out: SkyDab;
    out.dir = normalize(east * back.x + north * back.y + here * back.z);
    // Long strokes, level as the clouds lie.
    out.dab = by_hand(vec2f(cell.x * 0.45, cell.y) + side);
    return out;
}

// Pools of light and shade, many metres wide, as they were painted into the
// corners of those lands: smooth, and with a colour of their own.
fn pooled(still: vec3f, much: f32) -> vec3f {
    let wide = ground_blotches(still, 0.03125) * 0.62 + ground_blotches(still + 57.0, 0.125) * 0.38;
    return mix(vec3f(1.0), mix(vec3f(0.40, 0.50, 0.62), vec3f(1.26, 1.18, 1.02), smoothstep(0.27, 0.70, wide)), much);
}

// Soft random blotches, about one unit across, from 0 to 1.
fn blotches(p: vec3f) -> f32 {
    // Corners are counted in whole numbers: cards round sums of broken ones
    // each in their own way, and then two cells do not agree on the corner
    // they share, which shows as straight edges.
    let i = vec3i(floor(p)) + 500;
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2i(0, 1);
    let x00 = mix(random3(vec3f(i)).x, random3(vec3f(i + e.yxx)).x, u.x);
    let x10 = mix(random3(vec3f(i + e.xyx)).x, random3(vec3f(i + e.yyx)).x, u.x);
    let x01 = mix(random3(vec3f(i + e.xxy)).x, random3(vec3f(i + e.yxy)).x, u.x);
    let x11 = mix(random3(vec3f(i + e.xyy)).x, random3(vec3f(i + e.yyy)).x, u.x);
    return mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z);
}

// Fire that burns now (`burns.rs`, `fires.rs`) at a place behind the front
// of one.
struct Burns {
    black: f32,  // 1 where the front has gone over it, else 0
    embers: f32, // 1 just behind the flames, 0 some way back
    since: f32,  // seconds since the front came by
    flame: f32,  // metres that the flames on the ground stand tall there
    climbs: f32, // metres up to which they light a tree's branches
};

fn burning_at(rel: vec3f, up: vec3f) -> Burns {
    var out = Burns(0.0, 0.0, 0.0, 0.0, 0.0);
    // (They are told from the first on: with no first there is none.)
    if (g.burning[0].w <= 0.0) { return out; }
    for (var k = 0; k < 4; k++) {
        let share = g.burning[k].w;
        if (share <= 0.0) { continue; }
        let d = rel - g.burning[k].xyz;
        let flat = d - up * dot(d, up);
        let far = length(flat);
        // (Farther than it has got anywhere: not in it, and nothing more
        // to reckon. The same answer as below, sooner.)
        if (far > g.burning_far[k]) { continue; }
        let before = g.burning_way[k].xyz;
        let across = cross(up, before);
        // (The same turn as the world's: from before the wind, towards
        // `up × before`.)
        let turn = atan2(dot(flat, across), dot(flat, before)) / 6.2831853;
        let at = (turn - floor(turn)) * 32.0;
        let ray = i32(at) % 32;
        let next = (ray + 1) % 32;
        let whole = mix(g.burning_reach[ray][k], g.burning_reach[next][k], fract(at));
        let behind = whole * share - far;
        if (behind < 0.0) { continue; }
        out.black = 1.0;
        let hot = g.burning_way[k].w;
        let more = g.burning_more[k];
        out.since = behind / max(whole / more.x, 0.005);
        // Embers lie where the flames stand and for as long again behind
        // them: as deep as the field of fire is.
        // (None where rain has put it out, and few where it is damp.)
        out.embers = max(out.embers, (0.6 + 0.4 * hot) * min(hot * 6.0, 1.0) * (1.0 - smoothstep(0.4 * more.w, 2.4 * more.w, out.since)));
        out.flame = more.y;
        out.climbs = more.z;
    }
    return out;
}

fn burning_here(rel: vec3f, up: vec3f) -> vec2f {
    let fire = burning_at(rel, up);
    return vec2f(fire.black, fire.embers);
}

// Blotches fixed to the ground, `per_metre` (a power of two) to the metre.
// They repeat every 1024 m, too far to notice.
fn ground_blotches(rel: vec3f, per_metre: f32) -> f32 {
    let p = (g.anchor.xyz + rel) * per_metre;
    let period = 1024.0 * per_metre;
    let q = p - floor(p / period) * period;
    let i = floor(q);
    let f = q - i;
    let u = f * f * (3.0 - 2.0 * f);
    // The eight corners, written out: this is asked for so often that a
    // loop here keeps the compiler of Direct3D busy for hours (see CHANGELOG).
    let a = (vec3f(vec3i(i * 2.0)) + 1.0) * 0.5;
    let next = i + 1.0;
    let b = (vec3f(vec3i((next - floor(next / period) * period) * 2.0)) + 1.0) * 0.5;
    let x00 = mix(random3(a).x, random3(vec3f(b.x, a.yz)).x, u.x);
    let x10 = mix(random3(vec3f(a.x, b.y, a.z)).x, random3(vec3f(b.xy, a.z)).x, u.x);
    let x01 = mix(random3(vec3f(a.xy, b.z)).x, random3(vec3f(b.x, a.y, b.z)).x, u.x);
    let x11 = mix(random3(vec3f(a.x, b.yz)).x, random3(b).x, u.x);
    return mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z);
}

// The same, drawn out: so many to the metre along each axis of the world.
fn long_blotches(rel: vec3f, per_metre: vec3f) -> f32 {
    let p = (g.anchor.xyz + rel) * per_metre;
    let period = 1024.0 * per_metre;
    let q = p - floor(p / period) * period;
    let i = floor(q);
    let f = q - i;
    let u = f * f * (3.0 - 2.0 * f);
    // The eight corners, written out: this is asked for so often that a
    // loop here keeps the compiler of Direct3D busy for hours (see CHANGELOG).
    let a = (vec3f(vec3i(i * 2.0)) + 1.0) * 0.5;
    let next = i + 1.0;
    let b = (vec3f(vec3i((next - floor(next / period) * period) * 2.0)) + 1.0) * 0.5;
    let x00 = mix(random3(a).x, random3(vec3f(b.x, a.yz)).x, u.x);
    let x10 = mix(random3(vec3f(a.x, b.y, a.z)).x, random3(vec3f(b.xy, a.z)).x, u.x);
    let x01 = mix(random3(vec3f(a.xy, b.z)).x, random3(vec3f(b.x, a.y, b.z)).x, u.x);
    let x11 = mix(random3(vec3f(a.x, b.yz)).x, random3(b).x, u.x);
    return mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z);
}

// How bright ground is where stones of about one size lie side by side; or
// `under`, where none lies.
fn one_stone(rel: vec3f, about: f32, few: f32, under: f32) -> f32 {
    let size = whole_share(about);
    let spot = (g.anchor.xyz + rel) / size;
    let cell = floor(spot);
    let r = random3(ground_cell(rel, size) + 40.0 * about);
    let away = length(spot - cell - 0.5 - (r - 0.5) * 0.35);
    return mix(under, 0.80 + 0.55 * r.z - 0.5 * away, (1.0 - smoothstep(0.30, 0.40, away)) * step(few, r.y));
}

// The lacework of foam on water, from 0 to 1.
fn lace(rel: vec3f, pixel: f32) -> f32 {
    let bend = vec3f(ground_blotches(rel, 0.5), ground_blotches(rel + 31.0, 0.5), 0.0) * 1.6;
    let a = 1.0 - abs(2.0 * ground_blotches(rel + bend, 1.0) - 1.0);
    let b = 1.0 - abs(2.0 * ground_blotches(rel - bend.yxz, 4.0) - 1.0);
    let web = a * a * 0.65 + b * b * 0.35;
    // Average it out where it gets too fine to see.
    return mix(smoothstep(0.30, 0.75, web), 0.45, smoothstep(0.15, 0.8, pixel));
}

// Sea ice from 0 to 1. It reaches further where the water is shallow, and
// comes and goes with the seasons: `frost::on_sea`, number for number.
fn sea_ice(up: vec3f, height: f32) -> f32 {
    let pole = abs(up.y);
    if (pole < 0.80) { return 0.0; }
    var rough = 0.0;
    var size = 7.0;
    var strength = 0.5;
    for (var i = 0; i < 6; i++) {
        rough += (blotches(up * size) - 0.5) * strength;
        size *= 2.7;
        strength *= 0.62;
    }
    let edge = 0.968 + 0.0014 * g.fall.w * sign(up.y) - 0.055 * exp(height / 350.0) + rough * 0.16;
    return smoothstep(edge, edge + 0.004, pole);
}

// Height of the tide: every body pulls two bulges, towards it and away from it.
fn tide(up: vec3f) -> f32 {
    var h = 0.0;
    for (var i = 0u; i < u32(g.heights.z); i++) {
        let c = dot(up, g.pulls[i].xyz);
        h += g.pulls[i].w * (1.5 * c * c - 0.5);
    }
    return h;
}

// Moves a point of the sea with the waves. xyz: movement, w: its upward part.
fn wave_shift(rel: vec3f, up: vec3f, depth: f32) -> vec4f {
    var shift = vec3f(0.0);
    var lift = 0.0;
    // Points of ground get further apart with distance; waves that they cannot
    // show are left to the shading.
    let points = max(length(rel) * 0.010, 0.6);
    for (var i = 0u; i < u32(g.sea.x); i++) {
        let w = g.waves[i];
        let keep = smoothstep(4.0, 9.0, w.phase.z / points);
        if (keep <= 0.0) { break; }
        let a = w.k.w * clamp(depth * w.phase.w * 0.8, 0.0, 1.0) * keep;
        let phase = dot(w.k.xyz, rel) + w.phase.x;
        lift += a * sin(phase);
        // Water also swings back and forth, which sharpens the crests.
        shift += w.along.xyz * (a * cos(phase) / w.phase.w);
    }
    return vec4f(shift + up * lift, lift);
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
    @location(8) climate: vec4f,
    @location(9) climate_more: vec4f,
    @location(10) rock: vec4f,
    @location(11) beds: f32,
    @location(12) river: vec4f,
    @location(13) mud: vec4f,
    @location(14) blown: f32,
) -> Ground {
    var out: Ground;
    let own = patch_center + offset;
    // Slide into the coarser shape with distance, so that detail never pops.
    let far = clamp((length(own) - morph.x) / (morph.y - morph.x), 0.0, 1.0);
    let share = max(far, fade);
    out.rel = own + parent.xyz * share;
    out.normal = mix(unpack_direction(normal), unpack_direction(parent_normal), share);
    // A piece of cliff has no parent. In that place it brings how much of the
    // sky each point sees past its own rock (`walls.rs`).
    let loose = f32(morph.x > 9.0e29 && parent.y > 0.5);
    out.sees = parent.xy * loose;
    let above = height + parent.w * share;
    // The mesh holds the sea at its average level. Move it with the tide, and
    // bare or flood the shore. From here on, heights count from the water.
    let up = normalize(out.rel - g.center.xyz);
    out.tide = tide(up);
    out.climate = climate;
    out.climate_more = climate_more;
    out.rock = rock;
    // Its place among the layers: its height, and what the folds add here.
    out.beds = above + beds;
    // Where a river stands higher than the sea, the mesh already holds its
    // water. (The surface is what is highest of ground, river and sea.)
    out.river = river;
    out.mud = mud.x;
    out.steps = mud.yz;
    out.blown = blown;
    let stands = above + max(river.x, 0.0);
    out.rel += up * (max(stands, out.tide) - max(stands, 0.0));
    out.height = above - out.tide;
    out.still = out.rel;
    out.crest = 0.0;
    if (out.height < 0.0 && stands <= out.tide && length(out.rel) < 30000.0) {
        let moved = wave_shift(out.rel, up, -out.height) * (1.0 - sea_ice(up, out.height));
        out.rel += moved.xyz;
        out.crest = moved.w;
    }
    out.clip = g.view_proj * vec4f(out.rel, 1.0);
    return out;
}

// The weather over a place, given as a direction from the planet's centre.
fn weather_at(dir: vec3f) -> vec2f {
    return weather_read(dir).xy;
}

// One reading of the weather map over a place. The map has a point about
// every 20 km. Blended in straight lines between them, the weather would
// have a crease along every edge between points, and clouds cut off at a
// level would end in straight rims with corners. So the place between
// points is eased in and out before the card blends.
fn weather_read(dir: vec3f) -> vec4f {
    let across = atan2(-dir.z, dir.x) / 6.2831853;
    let down = 0.5 - asin(clamp(dir.y, -1.0, 1.0)) / 3.1415927;
    let size = vec2f(textureDimensions(weather_map));
    let at = vec2f(across, down) * size - 0.5;
    let whole = floor(at);
    let part = at - whole;
    let eased = part * part * part * (part * (part * 6.0 - 15.0) + 10.0);
    let own = textureSampleLevel(weather_map, weather_look, (whole + eased + 0.5) / size, 0.0);
    // Ash that is asked for changes no cloud.
    if (g.fall.y < 0.5 || g.fall.y > 4.5) { return own; }
    // A weather that was asked for, over some hundred kilometres around the
    // camera: clear, rain, thunderstorm, snow.
    var asked = vec4f(0.03, 0.0, own.z, 0.0);
    if (g.fall.y > 3.5) { asked = vec4f(0.97, 0.80, own.z, 0.75); }
    else if (g.fall.y > 2.5) { asked = vec4f(0.99, 1.0, 0.45, 1.0); }
    else if (g.fall.y > 1.5) { asked = vec4f(0.97, 0.80, own.z, 0.70); }
    let near = dot(dir, normalize(-g.center.xyz));
    return mix(own, asked, smoothstep(0.9988, 0.9997, near));
}

// The wind of the weather over a place, in m/s.
fn weather_wind(dir: vec3f) -> f32 {
    return weather_read(dir).z * 40.0;
}

// The colour that smoke over a place gives the sun's light there, beside
// how much it lets through: set by `cloud_light`, used by `lamps_at`.
var<private> smoke_hue: vec3f = vec3f(1.0);

// How much of the sun's light the clouds above a place let through, and the
// smoke of a volcano.
fn cloud_light(place: vec3f, up: vec3f, height: f32) -> f32 {
    // Follow the light back up into the clouds.
    let climb = (sheet_height(SHEETS[0].height, g.misc.x) - height) / max(dot(up, g.sun.xyz), 0.08);
    // A volcano's plume stands above the weather and shades what is under it.
    let smoke = smoke_shade(place + g.center.xyz);
    // (And colours it: whoever asks for the lamps of this place next gets
    // the sun as the smoke lets it through. `smoke` itself is the green.)
    smoke_hue = smoke_reddens(smoke) / max(smoke_reddens(smoke).g, 1.0e-4);
    if (climb <= 0.0) {
        return smoke;
    }
    let w = weather_at(normalize(place + g.sun.xyz * climb));
    return (1.0 - w.x * mix(0.45, 0.80, w.y)) * smoke;
}

// Where a line from `origin` (from the planet's centre) along `dir` enters
// and leaves a ball of radius `r` around the centre; x is greater than y if
// it misses.
fn ball_span(origin: vec3f, dir: vec3f, r: f32) -> vec2f {
    let high = length(origin);
    let along = dot(origin, dir);
    let root = along * along - (high - r) * (high + r);
    if (root < 0.0) {
        return vec2f(1.0, -1.0);
    }
    return vec2f(-along - sqrt(root), -along + sqrt(root));
}

// Soft clouds of noise, from 0 to 1.
fn billows(p: vec3f) -> f32 {
    return blotches(p) * 0.5 + blotches(p * 2.03 + 7.1) * 0.3 + blotches(p * 4.1 + 3.3) * 0.2;
}

// Warmth in degrees and rain from 0 to 1. The same as in biome.rs; change both together.
struct Climate {
    warmth: f32,
    rain: f32,
    pocket: f32,
    strange: f32,
    kind: f32,
    crystal: f32,
};

// Light that the ground gives off by itself, for the pixel being drawn.
var<private> ground_glow: vec3f = vec3f(0.0);
// The share of the pixel being drawn that is a pool, and of which liquid.
var<private> pool: f32 = 0.0;
var<private> pool_liquid: u32 = 0u;

// One colour per zone, from arctic to equatorial.
fn by_zone(warmth: f32, arctic: vec3f, boreal: vec3f, temperate: vec3f, subtropical: vec3f, equatorial: vec3f) -> vec3f {
    var c = mix(arctic, boreal, smoothstep(-11.0, -3.0, warmth));
    c = mix(c, temperate, smoothstep(0.0, 8.0, warmth));
    c = mix(c, subtropical, smoothstep(11.0, 19.0, warmth));
    return mix(c, equatorial, smoothstep(19.0, 27.0, warmth));
}

// The tables of covers, zones and liquids. See tables.wgsl.
@group(3) @binding(6) var<storage, read> tables: Tables;

// A colour from the table: fixed, or one that changes with warmth.
fn ink(i: vec4f, warmth: f32) -> vec3f {
    if (i.w < 0.0) {
        return i.rgb;
    }
    // Reads: zoned.
    let z = u32(i.w);
    return by_zone(warmth, tables.zoned[z][0], tables.zoned[z][1], tables.zoned[z][2], tables.zoned[z][3], tables.zoned[z][4]) * i.x;
}

// The brightness the eye gives a colour.
fn weight(c: vec3f) -> f32 {
    return max(dot(c, vec3f(0.30, 0.55, 0.15)), 1.0e-4);
}

// A cover's colour as it looks on a given ground: dust and light are shared
// by all that lies together, so its hue leans to the ground's and its
// brightness comes some way towards it.
fn akin(c: vec3f, ground: vec3f, kin: f32) -> vec3f {
    let ratio = weight(c) / weight(ground);
    return mix(c, ground * ratio, kin) * mix(1.0, pow(ratio, -0.55), kin);
}

// How wide the largest shapes of the lie of the land are, in metres.
const LIE = 128.0;

// The lie of the land at a place, from 0 (low, sheltered, damp) to 1 (high,
// exposed, dry): one field for everything that lies on the ground, so that
// covers nest around its hollows and rises and never cut across each other.
// y is a finer waviness, from -0.5 to 0.5, for rims that feather.
//
// It follows the ground itself where the ground says anything. What is
// steep is exposed and dry: water and earth run off it, so it takes what
// sits high. What is level keeps them, so it takes what sits low. Only where
// the ground is even in both does chance decide, and then in patches of
// many sizes at once, great ones broken by lesser ones, as real ground is
// patched; no longer in lobes all of one width.
fn lie_of_the_land(still: vec3f, steep: f32) -> vec2f {
    let lobes = vec3f(ground_blotches(still + 91.0, 0.03125), 0.0, ground_blotches(still - 57.0, 0.03125)) - 0.5;
    let crumbs = vec3f(ground_blotches(still + 23.0, 0.125), 0.0, ground_blotches(still - 141.0, 0.125)) - 0.5;
    let bent = still + lobes * 56.0 + crumbs * 10.0;
    let chance = 0.40 * ground_blotches(bent, 0.00390625) + 0.28 * ground_blotches(bent + 211.0, 0.015625)
        + 0.20 * ground_blotches(bent + 77.0, 0.0625) + 0.12 * ground_blotches(still + 149.0, 0.25);
    let even = smoothstep(0.26, 0.74, chance);
    // Level ground leans low, steep ground is pushed high; between them the
    // patches still show, so that a slope is no single band.
    let lie = even * (1.0 - 0.62 * steep) * mix(0.82, 1.0, steep) + 0.62 * steep;
    return vec2f(clamp(lie, 0.0, 0.9999), ground_blotches(still + 300.0, 0.0625) - 0.5);
}

// Noise from 0 to 1 in which every value is about equally common, so that
// "below 0.3" really is about three tenths of the ground.
fn even_blotches(rel: vec3f, per_metre: f32) -> f32 {
    return smoothstep(0.15, 0.85, ground_blotches(rel, per_metre));
}

// Round figures on plots `size` wide, on `density` of the plots: x is 1 on a
// figure, y is 1 in its shadow, z says how far towards the sun a point of it lies.
fn crowns(flat: vec2f, size: f32, density: f32, sunward: vec2f, salt: f32) -> vec3f {
    var seen = vec3f(0.0, 0.0, 0.5);
    // Figures do not stand in rows: a second, wider grid of plots, shifted
    // against the first, hides the pattern of either.
    for (var grid = 0u; grid < 2u; grid++) {
        let second = f32(grid);
        let plot = (flat + 37.0 * second) / (size * (1.0 + 0.375 * second)) + salt;
        let lot = random3(vec3f(floor(plot), 7.0 + 4.0 * second));
        let from_mid = fract(plot) - 0.5 - (lot.xz - 0.5) * 0.42;
        let reach = 0.25 + 0.23 * lot.z;
        let stands = step(lot.y + 0.0001, density * (1.0 - 0.2 * second));
        if (stands * step(length(from_mid), reach) > 0.0) {
            seen.x = 1.0;
            seen.z = clamp(0.5 + 1.6 * dot(from_mid, sunward), 0.0, 1.0);
        }
        seen.y = max(seen.y, stands * step(length(from_mid + sunward * 0.22), reach));
    }
    seen.y *= 1.0 - seen.x;
    return seen;
}

// How many times as far as single trees the far wood is seen: `FAR_STEPS` in
// flora.rs, doubled as often.
const WOOD_REACH = 32.0;
// The mean tint of the leaves of trees, by the ground that they hide
// (0.89, 1.01, 0.74), and how much more light a crown catches on all its sides
// than level ground does.
const WOOD_TINT = vec3f(1.12, 1.40, 0.90);

// How much more ground a tree hides when seen aslant than from straight above:
// `slant` is the tangent of the angle from the upright, and a tree stands some
// four and a half times as high as its crown reaches out. Of far wood, drawn
// `wider` times as wide and no higher, less.
fn aslant(slant: f32, wider: f32) -> f32 {
    return 1.0 + 2.0 * slant / wider;
}

fn slant_of(rel: vec3f, up: vec3f, most: f32) -> f32 {
    let down = abs(dot(rel, up));
    return min(length(rel - up * dot(rel, up)) / max(down, 0.001), most);
}

// The share of the ground that a wood hides, by the share that its cover takes.
// Measured on the trees that really stand there: worldgen's example `canopy`.
fn wood_hides(cover: f32, slant: f32) -> f32 {
    let from_above = 0.7 * pow(cover, 1.6) + 0.45 * smoothstep(0.94, 1.0, cover);
    return 1.0 - exp(-from_above * aslant(slant, 1.0));
}

// The cover of plants that lies over the earth: from straw to green by
// rain, tinted by warmth. Plants lean to this colour.
// How far the cover of plants is cured, from 0 to 1.
// In its cold season it cures: grass grows above some five degrees and
// stands as straw below, so where winter is colder than that the green
// goes out of it, and comes back with the spring. `up`: where, for the
// season there (`Heavens::season_warmth`, as the ice on rivers has it).
// Evergreen where the year has no winter; where the whole year is cold
// the short summer is green. (A dry season does not cure it yet: the
// rain here is the year's.)
fn cured(warmth: f32, up: vec3f) -> f32 {
    let season = g.fall.w * up.y;
    return smoothstep(2.0, 8.0, -season) * (1.0 - smoothstep(-1.0, 6.0, warmth + season));
}

fn sward(warmth: f32, rain: f32, up: vec3f) -> vec3f {
    let green = smoothstep(0.24, 0.52, rain) * (1.0 - 0.8 * cured(warmth, up));
    return mix(ink(vec4f(1.0, 0.0, 0.0, 5.0), warmth), ink(vec4f(1.0, 0.0, 0.0, 3.0), warmth), green);
}

// The earth itself, which lies under everything that grows: darker the
// wetter, darkest under temperate grassland, and paling to sand where it
// is dry. Until geology gives the rock it weathered from and how deep it
// lies, climate alone decides it; this is the one place to change then.
fn earth(warmth: f32, rain: f32) -> vec3f {
    var soil = ink(vec4f(1.0, 0.0, 0.0, 6.0), warmth) * mix(1.25, 0.8, smoothstep(0.2, 0.75, rain));
    let steppe = smoothstep(0.24, 0.32, rain) * (1.0 - smoothstep(0.42, 0.50, rain))
        * smoothstep(0.0, 8.0, warmth) * (1.0 - smoothstep(16.0, 24.0, warmth));
    soil *= mix(1.0, 0.6, steppe);
    return mix(ink(vec4f(1.0, 0.0, 0.0, 4.0), warmth), soil, smoothstep(0.07, 0.30, rain));
}

// How closed the cover of plants over the earth is: more with rain, less
// under trees and on slopes. ground.rs has the same rule.
fn closed_cover(rain: f32, warmth: f32, shade: f32, steep: f32) -> f32 {
    let green = max(smoothstep(0.50, 0.78, rain), 1.0 - smoothstep(0.0, 7.0, warmth));
    let litter = 0.8 * shade * (1.0 - 0.8 * green);
    return smoothstep(0.10, 0.42, rain) * (1.0 - litter) * (1.0 - smoothstep(0.3, 0.9, steep));
}

// The pattern by which a cover that is not closed breaks up. ground.rs has the same.
fn thatch(rel: vec3f) -> f32 {
    return smoothstep(0.3, 0.7, 0.6 * ground_blotches(rel, 0.125) + 0.4 * ground_blotches(rel + 47.0, 0.5));
}

// Ground that a volcano built is its rock: dark lava, cinders rusted red, and
// pale ash, in patches. How much of it shows follows from causes. Fresh
// rock is bare. Steep rock sheds what would cover it. In a dry land nothing
// comes to cover it for ages; in a wet one it is soon earth and green.
//
// Its colour is that of its melt. With little silica: black lava, and
// cinders rusted red-brown. Between: grey blocks. With much: pale stone,
// tan to pink, with white pumice on it and black glass showing through.
fn volcanic_ground(land: vec3f, rock: vec2f, silica: f32, still: vec3f, steep: f32, rain: f32) -> vec3f {
    if (rock.x <= 0.0) { return land; }
    let wide = ground_blotches(still, 0.015625);
    let small = ground_blotches(still + 71.0, 0.125);
    // The stone itself: at 50, 60 and 70 parts of silica in a hundred.
    let middling = smoothstep(0.23, 0.50, silica);
    let stiff = smoothstep(0.55, 0.85, silica);
    let lava = mix(mix(vec3f(0.040, 0.036, 0.034), vec3f(0.115, 0.112, 0.110), middling), vec3f(0.30, 0.25, 0.22), stiff);
    // What was thrown out as froth: dark cinders that rust, or pale pumice.
    let froth = mix(mix(vec3f(0.090, 0.042, 0.028), vec3f(0.105, 0.082, 0.070), middling), vec3f(0.46, 0.44, 0.40), stiff);
    let ash = mix(vec3f(0.115, 0.108, 0.100), vec3f(0.34, 0.33, 0.31), stiff);
    var stone = mix(lava, froth, smoothstep(0.52, 0.70, wide) * 0.85);
    stone = mix(stone, ash, smoothstep(0.58, 0.80, small) * 0.4);
    // Stiff melt that froze at once is black glass, in streaks.
    let glass = stiff * smoothstep(0.62, 0.70, ground_blotches(still + 133.0, 0.0625)) * (1.0 - smoothstep(0.50, 0.62, wide));
    stone = mix(stone, vec3f(0.022, 0.021, 0.022), glass * 0.8);
    let dry = 1.0 - smoothstep(0.10, 0.50, rain);
    let bare = clamp(rock.y * 0.9 + steep * 0.5 + dry * 0.45, 0.0, 1.0);
    // It ends in tongues, not along a line.
    let reach = smoothstep(0.0, 0.5, rock.x + (wide - 0.5) * 0.5 * (1.0 - rock.x));
    return mix(land, stone, reach * bare);
}

// ---- Rock.
//
// One pile of layers, the same as `tc_worldgen::rock` has it, from whole-
// number sums that come out alike on every card; a test there holds the
// numbers of the two together. A point's place in the pile is its bed:
// metres along the pile, which each ground point brings with it.

const ROCK_FORMATION = 90.0;
const ROCK_BED = 6.0;
const ROCK_UNEVEN = 0.35;
const ROCK_GROUP = 1400.0;
// The share of a layer, from each edge, over which it fades into the next.
const ROCK_FADE = 0.22;

fn rock_hash(x: u32) -> u32 {
    let v = x * 747796405u + 2891336453u;
    let w = ((v >> ((v >> 28u) + 4u)) ^ v) * 277803737u;
    return (w >> 22u) ^ w;
}

// From 0 to 1, for a whole number and a salt.
fn rock_unit(i: i32, salt: u32) -> f32 {
    return f32(rock_hash(bitcast<u32>(i) ^ (salt * 0x9E3779B9u)) >> 8u) / 16777216.0;
}

fn rock_edge(i: i32) -> f32 {
    return f32(i) + ROCK_UNEVEN * (rock_unit(i, 1u) - 0.5);
}

struct RockLayer {
    colour: vec3f,
    hard: f32,   // from 0, crumbles, to 1, stands for ages
    within: f32, // from 0 at the layer's foot to 1 at its top
    which: i32,  // the formation's number in the pile
}

// A formation's own colour, and how hard it is.
fn rock_stone(i: i32) -> vec4f {
    let which = rock_unit(i, 2u);
    let tone = rock_unit(i, 3u);
    let firm = rock_unit(i, 4u);
    // Its family of colour is its group's: red beds, grey country, drab
    // country, dark slaty country. In each: its sandstone, its mudstone,
    // its limestone.
    let families = array<vec3f, 12>(
        vec3f(0.2, 0.11, 0.07), vec3f(0.15, 0.08, 0.09), vec3f(0.23, 0.18, 0.15),
        vec3f(0.18, 0.18, 0.16), vec3f(0.1, 0.1, 0.11), vec3f(0.24, 0.24, 0.23),
        vec3f(0.2, 0.17, 0.12), vec3f(0.13, 0.14, 0.12), vec3f(0.24, 0.22, 0.18),
        vec3f(0.14, 0.13, 0.13), vec3f(0.07, 0.07, 0.09), vec3f(0.19, 0.19, 0.2),
    );
    let family = u32(rock_unit(i32(floor((f32(i) + 0.5) * ROCK_FORMATION / ROCK_GROUP)), 6u) * 4.0) % 4u;
    var kind_of = 2u;
    var hard = 0.65 + 0.2 * firm;
    if (which < 0.40) {
        kind_of = 0u;
        hard = 0.5 + 0.3 * firm;
    } else if (which < 0.75) {
        kind_of = 1u;
        hard = 0.1 + 0.2 * firm;
    }
    // Within its family each formation is a little lighter or darker.
    return vec4f(families[family * 3u + kind_of] * (0.82 + 0.36 * tone), hard);
}

// Which stone a place is, for its grain: x is 0 for sandstone, 1 mudstone,
// 2 limestone, 3 the old floor's granite, 4 a sea floor's basalt; y is how
// many metres its upright cracks stand apart. The same numbers as
// `tc_worldgen::rock` has, by which walls will part into towers and pillars.
fn rock_cracks(i: i32, kind: vec2f) -> vec2f {
    let u = rock_unit(i, 5u);
    if (kind.y > 0.5) { return vec2f(4.0, 1.0); }
    if (kind.x > 0.5) { return vec2f(3.0, 8.0 + 30.0 * u); }
    let which = rock_unit(i, 2u);
    if (which < 0.40) { return vec2f(0.0, 5.0 + 40.0 * u); }
    if (which < 0.75) { return vec2f(1.0, 0.5); }
    return vec2f(2.0, 10.0 + 60.0 * u);
}

// How light or dark a bare face is at a point, by what the stone is: its
// grain in the ground's own squares, its thin beds, the upright cracks that
// part it, and dark streaks where rain runs down. `plumb` is the point's
// place with its height taken off: the same all the way up a wall, so that
// what is drawn by it runs upright.
fn rock_grain(stone: vec2f, bed: f32, still: vec3f, plumb: vec3f, dab: Dab, footprint: f32, rain: f32) -> f32 {
    let is = vec4f(vec4<bool>(stone.x < 0.5, abs(stone.x - 1.0) < 0.5, abs(stone.x - 2.0) < 0.5, abs(stone.x - 3.0) < 0.5));
    // Squares and lumps as on all ground (see `land_color`).
    let fine = exp2(floor(log2(max(footprint * g.anchor.w, 0.125))));
    let speck = random3(ground_cell(still, fine)).x;
    let lump = ground_blotches(still, 1.0 / clamp(fine * 4.0, 1.0, 256.0));
    // Granite is speckled, mud is even.
    var tone = 1.0 + (speck - 0.5) * dot(is, vec4f(0.26, 0.16, 0.22, 0.46)) + (lump - 0.5) * 0.42;
    // Flakes: mudstone comes off in sheets under a metre thick; sandstone's
    // beds are a few metres.
    let sheet = bed / dot(is, vec4f(2.2, 0.7, 3.5, 1.0));
    let near = 1.0 - smoothstep(0.25, 1.0, footprint * 2.0 / dot(is, vec4f(2.2, 0.7, 3.5, 1.0)));
    let leaf = rock_unit(i32(floor(sheet)), 8u);
    let seam = smoothstep(0.75, 0.95, fract(sheet)) * step(0.35, leaf);
    tone *= 1.0 - (0.22 * seam + 0.18 * (leaf - 0.5)) * near * dot(is, vec4f(1.0, 1.3, 0.5, 0.0));
    // Upright cracks: the great ones as far apart as the stone has them,
    // lesser ones between, each at least a pixel wide while it shows.
    let swayed = plumb + (lump - 0.5) * 0.9;
    for (var k = 0; k < 2; k++) {
        let apart = stone.y * select(0.27, 1.0, k == 0);
        let shows = 1.0 - smoothstep(0.12, 0.35, footprint / apart);
        if (shows <= 0.0) { continue; }
        let often = exp2(floor(log2(1.4 / apart)));
        let wide = clamp(max(select(0.10, 0.22, k == 0), footprint * 0.8) * often * 0.8, 0.0, 0.12);
        let off = abs(ground_blotches(swayed + f32(k) * 13.0, often) - 0.5);
        tone *= 1.0 - (1.0 - smoothstep(wide * 0.4, wide, off)) * shows * select(0.26, 0.48, k == 0);
    }
    // Where rain runs down a face it leaves it dark; most on pale lime.
    let run = smoothstep(0.52, 0.78, ground_blotches(plumb + 57.0, 0.25) * 0.65 + ground_blotches(plumb + 91.0, 1.0) * 0.35);
    tone *= 1.0 - run * smoothstep(0.05, 0.45, rain) * dot(is, vec4f(0.26, 0.10, 0.38, 0.22)) * (1.0 - smoothstep(4.0, 12.0, footprint));
    return tone;
}

// The layer at a place in the pile. `kind.x`: how much the old floor shows
// in place of layers; `kind.y`: how much the rock is a sea floor's.
fn rock_layer(bed: f32, kind: vec2f) -> RockLayer {
    var out: RockLayer;
    let t = bed / ROCK_FORMATION;
    var i = i32(floor(t));
    if (t < rock_edge(i)) { i -= 1; } else if (t >= rock_edge(i + 1)) { i += 1; }
    out.which = i;
    out.within = clamp((t - rock_edge(i)) / (rock_edge(i + 1) - rock_edge(i)), 0.0, 1.0);
    let own = rock_stone(i);
    out.hard = own.w;
    // Sand gives way to mud and mud to lime over some metres, not at a
    // line: near its edge a layer fades into its neighbour's colour, half
    // and half at the edge itself.
    let past = out.within - 0.5;
    let next = rock_stone(i + select(-1, 1, past > 0.0));
    out.colour = mix(own.rgb, next.rgb, 0.5 * smoothstep(0.5 - ROCK_FADE, 0.5, abs(past)));
    // The old floor under all layers, and a sea floor's rock: no layers.
    let granite = vec3f(0.2, 0.18, 0.18);
    let basalt = vec3f(0.06, 0.06, 0.07);
    let floor_shows = smoothstep(0.35, 0.65, kind.x);
    out.colour = mix(out.colour, granite, floor_shows);
    out.hard = mix(out.hard, 0.9, floor_shows);
    let sea_floor = smoothstep(0.35, 0.65, kind.y);
    out.colour = mix(out.colour, basalt, sea_floor);
    out.hard = mix(out.hard, 0.8, sea_floor);
    return out;
}

// Rock shows where the ground is steep enough to shed its cover, as in every
// picture of a mountain: green on all that is flatter, bare above. What shows is
// the layer that the ground cuts there: its own stone, with thin beds a
// little lighter and darker inside it, and a faint shade at the foot of
// each hard layer. Layers that lie level show the same bed at the same
// height on the far side of a valley; folded ones bend over a crest.
// `bare`, from 0 to 1: rock that stands out by itself has shed its earth
// whatever its slope.
fn strata(land: vec3f, dab: Dab, bed: f32, kind: vec2f, still: vec3f, plumb: vec3f, slope: f32, footprint: f32, rain: f32, bare: f32) -> vec3f {
    // In dry country a gentler slope is bare already; and its level ground,
    // under sand and gravel, still takes a tinge of the rock it came from.
    let dry = 1.0 - smoothstep(0.06, 0.22, rain);
    // Plants and earth hold on all that is flatter than some 40 degrees;
    // by 50 it is bare. Where little grows, from 20 to 35. (`slope` is one
    // less the cosine of the ground's lean.)
    // The cover does not end at a line: it thins out over the slope, sooner
    // here and later there.
    let holds = (ground_blotches(still, 0.125) - 0.5) * 0.6 + (ground_blotches(still + 31.0, 0.5) - 0.5) * 0.4;
    let lean = slope * (1.0 + 0.45 * holds);
    let steep = max(smoothstep(mix(0.15, 0.04, dry), mix(0.40, 0.20, dry), lean), bare);
    let shows = max(steep * 0.92, dry * 0.14);
    if (shows <= 0.0) { return land; }
    // A bed's line is never ruled.
    let place = bed + (ground_blotches(still, 0.03125) - 0.5) * 7.0;
    let layer = rock_layer(place, kind);
    // Thin beds melt into their layer before they are finer than the picture.
    let fine = 1.0 - smoothstep(1.5, 5.0, footprint);
    let along = place / ROCK_BED;
    let thin = mix(rock_unit(i32(floor(along)), 7u), rock_unit(i32(floor(along)) + 1, 7u), smoothstep(0.55, 1.0, fract(along)));
    let layered = 1.0 - max(smoothstep(0.35, 0.65, kind.x), smoothstep(0.35, 0.65, kind.y));
    let tone = 1.0 + 0.16 * (thin - 0.5) * fine * mix(0.3, 1.0, layered);
    let ledge = smoothstep(0.0, 0.05, layer.within) * (1.0 - smoothstep(0.05, 0.14, layer.within)) * smoothstep(0.45, 0.6, layer.hard) * 0.14
        * (1.0 - smoothstep(8.0, 30.0, footprint)) * layered;
    // Level dry ground takes only a tinge of its rock, and none of its face.
    var face = 1.0;
    if (steep > 0.02) { face = mix(1.0, rock_grain(rock_cracks(layer.which, kind), place, still, plumb, dab, footprint, rain), steep); }
    return mix(land, layer.colour * tone * face * (1.0 - ledge), shows);
}

// How much of a pixel is the upright face of a hard layer that the ground is
// too coarse to hold, as all ground is some way off (`rock::worn` lets the step
// go, and says how much: `steps`). A cliff takes as much of the picture as it
// would if it stood there: little from above, much from the plain before it,
// none from behind. `real` is how the ground lies, `wide` metres to a pixel on it.
fn band(within: f32, hard: f32, steps: f32, real: vec3f, up: vec3f, to_eye: vec3f, wide: f32) -> f32 {
    let lift = clamp(dot(real, up), 0.05, 1.0);
    let climbs = sqrt(1.0 - lift * lift) / lift;
    let h = clamp((hard - 0.45) / 0.35, 0.0, 1.0);
    // What stands upright of a step: the rest is hidden by what has fallen.
    let tall = 0.58 * 0.85 * h * sqrt(h) * steps;
    if (tall <= 0.002 || climbs < 0.004) { return 0.0; }
    // From how high it is looked at, and how much from in front.
    let above = clamp(dot(up, to_eye), 0.0, 1.0);
    let before = dot(real - up * lift, to_eye) / sqrt(1.0 - lift * lift);
    let ground = before + above / climbs;
    if (ground <= 0.0) { return 0.0; }
    let share = clamp(tall * max(before + above / 2.75, 0.0) / ground, 0.0, 0.9);
    // Its rim lies high in its layer. No line is finer than a pixel: there it
    // is as faint as it is thin.
    let pixel = max(wide * climbs * lift / ROCK_FORMATION, 0.004);
    let off = abs(within - 0.85 + 0.5 * share) - 0.5 * share;
    return clamp(0.5 - off / pixel, 0.0, 1.0) * min(share / pixel, 1.0) * (1.0 - smoothstep(0.5, 1.5, pixel)) + share * smoothstep(0.5, 1.5, pixel);
}

// The share of the ground hidden by painted wood, as `land_color` found it.
var<private> under_wood: f32;

// The ground's colour. There are no biomes here, no borders, and no rule
// about any single kind of ground. The floor is earth with a thin cover
// of plants over it, which is closed or broken by rain, shade and slope. Over it, every row of the
// table is painted the same way:
//   1. its amount, from its ranges: always smooth;
//   2. how it takes ground: in patches from near, as a share from far;
//   3. its pattern, of a true size in metres, which melts into its average
//      colour before its figures become smaller than the squares.
// `up` points away from the planet, `facing` is the ground's own normal, `still` the place from the camera,
// `footprint` the size of a pixel on the ground, `baked` what was worked out
// once per ground point when the patch was made.
fn land_color(height: f32, up: vec3f, facing: vec3f, steep: f32, dab: Dab, footprint: f32, baked: vec4f, baked_more: vec2f) -> vec3f {
    let still = dab.at;
    if (g.skip.z > 0.0) { return vec3f(0.2); }
    var at: array<f32, 8>;
    at[0] = baked.x * 70.0 - 30.0 - max(height, 0.0) * world_cools();
    at[1] = baked.y;
    at[2] = baked.z;
    at[3] = baked.w;
    at[4] = baked_more.x;
    at[5] = baked_more.y;
    at[6] = height;
    at[7] = steep;
    let warmth = at[0];
    let rain = at[1];

    // The squares of `dab_at`.
    let square = dab.wide;
    let fine = dab.wide;
    let place = g.anchor.xyz + still;
    // They lie on the ground: on the two directions that run most along it.
    // On steep ground that is the slope's own facing, so that they do not
    // stretch into streaks there.
    let lie = abs(mix(up, facing, step(0.8, steep)));
    var flat = place.xz;
    var sunward = g.sun.xz;
    if (lie.x > lie.y && lie.x > lie.z) {
        flat = place.zy;
        sunward = g.sun.zy;
    } else if (lie.z > lie.y) {
        flat = place.xy;
        sunward = g.sun.xy;
    }
    sunward = sunward / max(length(sunward), 0.001);
    let cell = dab.cell;
    let near = dab.lots;
    let speck = dab.tone;
    // Lumps a few squares wide. The noise holds no lumps wider than 256 m.
    let clump = dab.lump;
    // Single squares are told apart up to this distance.
    let detail = 1.0 - smoothstep(24.0, 96.0, square);

    // Reads: layers ranges low high.
    // 1. The amount of every cover.
    var amounts: array<f32, LAYER_COUNT>;
    var total = 0.0;
    // [amounts
    for (var i = 0u; i < LAYER_COUNT; i++) {
        var amount = tables.layers[i].most;
        let first = tables.layers[i].first;
        let end = first + tables.layers[i].count;
        for (var k = first; k < end; k++) {
            let x = at[tables.ranges[k].axis];
            let r = tables.ranges[k].at;
            amount *= smoothstep(r.x, r.y, x) * (1.0 - smoothstep(r.z, r.w, x));
        }
        amounts[i] = amount;
        if (tables.layers[i].single == 0u) {
            total += amount;
        }
    }
    // The floor: earth, and over it a thin cover of plants. Where the
    // cover is not closed it breaks into patches and the earth shows; far
    // away the two melt into their average.
    var wooded = 0.0;
    for (var i = 0u; i < LAYER_COUNT; i++) {
        if (tables.layers[i].stands == 2u) {
            wooded += amounts[i];
        }
    }
    // amounts]
    let dry = 1.0 - smoothstep(0.07, 0.25, rain);
    let soil = earth(warmth, rain);
    let turf = sward(warmth, rain, up);
    let closed = closed_cover(rain, warmth, min(wooded, 1.0), steep);
    let covered = mix(step(thatch(still), closed), closed, smoothstep(1.0, 5.0, footprint));
    var c = mix(soil, turf, covered);
    // The ground that everything here lies on: all colours lean to it.
    let floor_tone = mix(soil, turf, closed);
    var v = speck * 0.65 + clump * 0.35;
    // The drier, the more the wind shapes it: ripples, long dunes, and pebbles.
    let ripples = sin((place.x + place.z) * 0.3927 + clump * 5.0) * (1.0 - smoothstep(4.0, 12.0, square));
    let dunes = sin((place.x - place.z) * 0.0491 + ground_blotches(still, 0.015625) * 6.0);
    v += dry * (0.20 * ripples + 0.22 * dunes - 0.10);
    

    var glow = vec3f(0.0);
    pool = 0.0;
    under_wood = 0.0;

    // 2. They share out the lie of the land in bands, in the order of their
    // seats: those seated low from the low end up, those seated high from the
    // high end down, each as wide as its amount. Open ground keeps the middle.
    let fit = 1.0 / max(total, 1.0);
    var starts: array<f32, LAYER_COUNT>;
    // How feathered each band's two rims are. Two bands that touch share one
    // rim, as feathered as the softer of the two: no gap and no overlap.
    var rims: array<vec2f, LAYER_COUNT>;
    var edge_low = 0.0;
    var last = 99u;
    // [seats
    for (var k = 0u; k < LOW_COUNT; k++) {
        let i = tables.low[k];
        starts[i] = edge_low;
        if (amounts[i] < 0.002) {
            continue;
        }
        edge_low += amounts[i] * fit;
        rims[i] = vec2f(0.0, tables.layers[i].edge);
        if (last < 99u) {
            let softer = max(tables.layers[i].edge, tables.layers[last].edge);
            rims[last].y = softer;
            rims[i].x = softer;
        }
        last = i;
    }
    var edge_high = 1.0;
    last = 99u;
    for (var k = 0u; k < HIGH_COUNT; k++) {
        let i = tables.high[k];
        if (amounts[i] < 0.002) {
            starts[i] = edge_high;
            continue;
        }
        edge_high -= amounts[i] * fit;
        starts[i] = edge_high;
        rims[i] = vec2f(tables.layers[i].edge, 0.0);
        if (last < 99u) {
            let softer = max(tables.layers[i].edge, tables.layers[last].edge);
            rims[last].x = softer;
            rims[i].y = softer;
        }
        last = i;
    }
    // seats]
    let lay = lie_of_the_land(still, steep);
    // From far, bands melt into their shares.
    let melted = smoothstep(0.5, 2.0, square / (LIE * 0.25));
    var rest = 1.0;

    for (var i = 0u; i < LAYER_COUNT; i++) {
        let amount = amounts[i];
        if (amount < 0.002) {
            continue;
        }
        let l = tables.layers[i];
        // Noise of its own only for the figures inside its ground, never for
        // where it lies.
        let apart = vec3f(f32(i) * 37.0, f32(i) * 11.0, f32(i) * 53.0);
        // 3. The share of this spot that is its own.
        var own = 1.0;
        var density = l.fill;
        // How far across its band this spot lies, from its low rim to its high one.
        let across = (lay.x - starts[i]) / max(amount * fit, 0.001);
        if (l.single == 1u) {
            density = amount;
        } else {
            let width = amount * fit;
            let share = clamp(width / max(rest, 0.001), 0.0, 1.0);
            rest -= width;
            own = share;
            if (melted < 1.0) {
                // A feathered rim wanders; a crisp one keeps to the lie of the land.
                let x = clamp(vec2f(lay.x) + lay.y * rims[i] * 0.22, vec2f(0.0), vec2f(0.9999));
                let inside = step(starts[i], x.x) * step(x.y, starts[i] + width);
                own = mix(inside, share, melted);
            }
            if (own <= 0.0) {
                continue;
            }
        }
        // 3. Its pattern.
        let shows = 1.0 - smoothstep(0.7, 3.0, square / l.size);
        let size = max(l.size, fine);
        var figure = 0.0;
        var average = l.fill;
        var lit = 1.0;
        var shadow = 0.0;
        // A wood is painted only where the last of its trees has ended (they
        // stand as far wood long after single ones: `plant_point`), and there as
        // much ground lies under it as under those.
        let wood = l.stands == 2u && g.ticks.y > 0.0;
        if (wood) {
            let ends = WOOD_REACH * g.ticks.y;
            average = wood_hides(density, slant_of(still, up, 8.0)) * smoothstep(0.8 * ends, ends, length(still));
        } else if (l.pattern == 2u) {
            average = 0.65 * density;
        } else if (l.pattern == 3u) {
            average = 0.28;
        } else if (l.pattern == 4u) {
            average = 0.30;
        } else if (l.pattern == 5u) {
            average = 0.09;
        }
        if (shows > 0.0 && !wood) {
            if (l.pattern <= 1u) {
                figure = step(even_blotches(still - apart, 1.0 / size) + (speck - 0.5) * 0.10, l.fill);
            } else if (l.pattern == 2u) {
                let seen = crowns(flat, size, density, sunward, f32(i));
                figure = seen.x;
                shadow = seen.y;
                lit = mix(0.62, 1.30, seen.z);
                if (l.stands >= 1u) {
                    // Near the camera these stand as plants; the painted
                    // ones are the same plants seen from far.
                    let painted = smoothstep(0.8 * g.ticks.y, g.ticks.y, length(still));
                    figure *= painted;
                    shadow *= painted;
                }
            } else if (l.pattern == 3u) {
                // Strokes made of squares, all leaning one way.
                figure = step(0.72, fract((cell.x + cell.y * 3.0) * fine / (size * 4.0) + near.x * 0.4));
            } else if (l.pattern == 4u) {
                // Cracks that part it into plates, no two alike.
                figure = step(abs(ground_blotches(still, exp2(floor(log2(0.7 / size)))) - 0.5), 0.045);
            } else {
                // Lines that run with the rim of its own ground, as the
                // shores of a pan that dried in stages: they follow the lie
                // of the land, like everything else here.
                let rings = max(1.0, floor(amount * fit * 9.0));
                figure = step(abs(fract(across * rings + 0.5) - 0.5), 0.045) * step(0.02, across) * step(across, 0.98) * 0.35 * step(0.55, clump);
            }
        }
        figure = mix(average, figure, select(shows, 0.0, wood));
        if (l.pattern == 1u && l.single == 0u) {
            // A liquid gathers in the low part of its ground, with the rest
            // as its shore: one body, not a scatter of puddles.
            figure = mix(l.fill, step(across, l.fill), 1.0 - melted);
        }
        var under = own;
        if (l.single == 1u) {
            // Under many figures, the ground lies in their shade.
            under = amount * amount * 0.85;
        }
        var soil = akin(ink(l.ground, warmth), floor_tone, l.kin);
        if (wood) {
            // What grows on the floor of a wood stands there only near the camera:
            // further off its green is in the floor.
            soil = mix(soil, ink(l.figure, warmth) * 0.5, 0.65 * smoothstep(0.4, 1.0, length(still) / g.ticks.y));
        }
        c = mix(c, soil, under);
        c = mix(c, c * 0.45, shadow * shows * own);
        var figure_ink = ink(l.figure, warmth);
        under_wood = mix(under_wood, figure * f32(wood), own);
        if (wood) {
            figure_ink *= WOOD_TINT;
        }
        if (l.liquid >= 99u) {
            figure_ink = akin(figure_ink, floor_tone, l.kin);
        }
        c = mix(c, figure_ink * mix(1.0, lit, shows), figure * own);
        // Single squares of another colour: stones, seed heads, crystals.
        // Not on what lies flat and smooth.
        var free = own;
        // What is painted here covers any pool below it.
        pool *= 1.0 - own;
        if (l.pattern == 1u) {
            free *= 1.0 - figure;
            v = mix(v, 0.6, figure * own);
            if (l.liquid < 99u && figure * own > pool) {
                pool = figure * own;
                pool_liquid = l.liquid;
            }
        }
        // They keep together: a few to a lump, none between the lumps.
        c = mix(c, akin(l.accent.rgb, floor_tone, l.kin), mix(l.accent.w, step(1.0 - 2.5 * l.accent.w, near.z) * step(0.6, clump), detail) * free);
        glow = glow * (1.0 - own) + l.glow.rgb * step(1.0 - l.glow.w, near.y) * detail * own;
    }
    ground_glow = glow;
    // The ground's tone drifts with the lie of the land, over tens of kilometres.
    c *= 0.88 + 0.24 * at[4];

    return c * mix(1.0, 0.86 + 0.28 * clamp(v, 0.0, 1.0), detail);
}

// How strongly a wavy surface mirrors a lamp towards the eye.
// `rough` is the average square of the slopes that are too small to see.
fn glitter(n: vec3f, to_eye: vec3f, lamp: vec3f, rough: f32) -> f32 {
    let half_way = normalize(lamp + to_eye);
    let c = max(dot(n, half_way), 1.0e-3);
    let c2 = c * c;
    let spread = exp((c2 - 1.0) / (c2 * rough)) / (3.1416 * rough * c2 * c2);
    let mirror = 0.02 + 0.98 * pow(1.0 - max(dot(lamp, half_way), 0.0), 5.0);
    let grazing = max(max(dot(n, to_eye), dot(n, lamp)), 0.15);
    return min(spread * mirror / (4.0 * grazing), 1.6) * smoothstep(-0.02, 0.08, dot(lamp, n));
}

// The slopes of small ripples, as a vector along the surface: two layers of
// noise that slide across each other, so that no pattern can form. They show
// only near the eye. `lively` is 1 for water and less for thicker liquids,
// which ripple less and more slowly.
fn ripples(still: vec3f, up: vec3f, pixel: f32, lively: f32) -> vec3f {
    let shows = (1.0 - smoothstep(0.05, 0.25, pixel)) * lively;
    if (shows <= 0.0) {
        return vec3f(0.0);
    }
    let east = normalize(cross(vec3f(0.0, 1.0, 0.0), up) + vec3f(1.0e-4, 0.0, 0.0));
    let north = cross(up, east);
    let pace = g.ticks.x * lively;
    let one = still + east * (pace * 0.35) + north * (pace * 0.12);
    let two = still - east * (pace * 0.17) + north * (pace * 0.29);
    let e = 0.12;
    let here = ground_blotches(one, 2.0) + 0.5 * ground_blotches(two, 4.0);
    let to_east = ground_blotches(one + east * e, 2.0) + 0.5 * ground_blotches(two + east * e, 4.0);
    let to_north = ground_blotches(one + north * e, 2.0) + 0.5 * ground_blotches(two + north * e, 4.0);
    return (east * (to_east - here) + north * (to_north - here)) * (0.22 / e) * shows;
}

// How much of the sky a surface mirrors: little from straight above, nearly
// all at a shallow angle, less where it is rough.
fn mirrors(n: vec3f, to_eye: vec3f, rough: f32) -> f32 {
    return 0.02 + 0.98 * pow(1.0 - max(dot(n, to_eye), 0.03), 5.0) / (1.0 + 3.0 * sqrt(rough));
}

// The sky as a surface mirrors it: `back` is where the mirrored line of
// sight points. Brightest near the horizon, with the glow around a low sun.
fn mirrored_sky(up: vec3f, back: vec3f) -> vec3f {
    let level = normalize(back + up * max(0.02 - dot(back, up), 0.0));
    let lift = dot(level, up);
    return told(air_seen(up * g.center.w, level, 1.0e9, 5).light, lift, level, up) + night_glow(lift, up) - g.look[4].rgb;
}

// Breaks a smooth glint into squares that flicker, a few bright ones among
// many faint ones, without changing how much light there is in all.
fn sparks(strength: f32, still: vec3f, pixel: f32) -> f32 {
    if (strength <= 0.0) {
        return 0.0;
    }
    let size = exp2(floor(log2(max(pixel * 3.0, 0.03))));
    let r = random3(ground_cell(still, size) + floor(g.ticks.x * 7.0) * 0.37).x;
    return strength * (0.25 + 3.0 * step(0.75, r));
}

// The surface of a pool of the liquid `kind`: its own colour, the sky
// mirrored, ripples, and bubbles that swell and break.
fn pool_color(kind: u32, still: vec3f, up: vec3f, to_eye: vec3f, pixel: f32, light: SeaLight) -> vec3f {
    // Reads: liquids.
    let q = tables.liquids[kind];
    let n = normalize(up - ripples(still, up, pixel, q.how.x) * 0.6);
    let lit = light.sun * max(dot(up, g.sun.xyz), 0.0) + light.moon * max(dot(up, g.moon.xyz), 0.0) + light.base;
    var color = q.body.rgb * lit;
    color = mix(color, mirrored_sky(up, reflect(-to_eye, n)), mirrors(n, to_eye, 0.003) * q.body.a);
    color += light.sun * vec3f(1.0, 0.95, 0.88) * sparks(glitter(n, to_eye, g.sun.xyz, 0.006), still, pixel) * 2.0 * q.body.a;
    // Bubbles: the thicker the liquid, the wider and slower. Each swells as
    // a ring and is gone.
    if (q.how.y > 0.0 && pixel < 0.4) {
        let width = whole_share(mix(1.2, 0.25, q.how.x));
        let spot = (g.anchor.xyz + still) / width;
        let r = random3(ground_cell(still, width));
        let age = fract(g.ticks.x * mix(0.15, 1.6, q.how.x) * (0.6 + 0.8 * r.z) + r.y);
        let from_mid = length(fract(spot) - 0.5);
        let ring = step(r.x, q.how.y) * (1.0 - smoothstep(0.0, 0.07, abs(from_mid - 0.38 * age))) * (1.0 - age);
        color = mix(color, color * 1.8 + lit * 0.02, ring);
        ground_glow += q.glow.rgb * ring * 0.5;
    }
    return color;
}

// Fresh water that runs: clear over its bed where it is shallow, brown-green
// where it is deep, wrinkled along its way, white where it falls fast.
// Metres of ice on a river: `frost.rs`, number for number. `warm`: the year's
// mean at the sea's level, from 0 to 1 for -30 to 40 degrees.
fn river_ice(warm: f32, up: vec3f, height: f32, fast: f32) -> f32 {
    let air = warm * 70.0 - 30.0 - max(height, 0.0) * world_cools() + g.fall.w * up.y;
    let still = 0.6 * 0.034 * sqrt(60.0 * max(-air, 0.0));
    let holds = 0.5 + 0.10 * max(-air, 0.0);
    return still * (1.0 - smoothstep(0.7 * holds, 1.4 * holds, fast));
}

// Metres up to which falling water is drawn as sheets of its own (the
// program's `falls.rs`).
const SHEETS_END: f32 = 1500.0;

// How much foam lies on the water at a place below a fall: all white where
// the fall strikes, in lanes further down, and none after some of its
// breadths. (By the lines along which the falls near by strike: `sprays`.)
fn foam_below_falls(rel: vec3f) -> f32 {
    var most = 0.0;
    for (var k = 0; k < 4; k++) {
        if (g.sprays[k * 5 + 2].w <= 0.0) { continue; }
        var near = 1.0e9;
        for (var i = 0; i < 3; i++) {
            let a = g.sprays[k * 5 + i].xyz;
            let along = g.sprays[k * 5 + i + 1].xyz - a;
            let t = clamp(dot(rel - a, along) / max(dot(along, along), 1.0e-6), 0.0, 1.0);
            near = min(near, length(rel - a - along * t));
        }
        let wide = g.sprays[k * 5].w;
        most = max(most, exp(-near / (0.9 * wide)) + 0.45 * exp(-near / (7.0 * wide)));
    }
    return min(most, 1.0);
}

// ---- Ice, on lakes, rivers and the sea, from above and from below: one for all.
//
// Clear ice, dark as the water under it; walls of cracks that go down through
// it; bubbles that froze on their way up; ice that is milky with air; and snow
// in drifts. What lies where is told once (`ice_lies`, `ice_walls`), so a drift
// that one walks over is the dark patch that one sees from under it. See
// docs/research/ice.md for what it was read from.

// What light loses to a metre of it: clear ice takes the red first. (Measured on
// lakes, all colours together: 0.8 clear, 4.4 milky, 9 snow.)
// Metres that it is thick on the sea (`SEA_ICE` in frost.rs).
const SEA_ICE: f32 = 1.6;
const ICE_TAKES: vec3f = vec3f(1.55, 0.50, 0.36);

struct IceLies {
    snow: f32,    // the share of it that snow lies on
    milky: f32,   // how much air is in it
};

// `pixel`: metres to a pixel on it; what is finer than that is not drawn.
fn ice_lies(still: vec3f, up: vec3f, pixel: f32, thick: f32) -> IceLies {
    let half_metre = 1.0 - smoothstep(0.4, 1.4, pixel);
    let metres = 1.0 - smoothstep(2.0, 6.0, pixel);
    let tens = 1.0 - smoothstep(5.0, 18.0, pixel);
    let hundreds = 1.0 - smoothstep(60.0, 200.0, pixel);
    // What is wide is counted by the way up: what is counted from the anchor
    // comes back every kilometre, and from high up one would see that.
    // (Drawn out from east to west, as the wind lays them.)
    let drawn = up * vec3f(1.0, 2.6, 1.0);
    let wide = mix(0.5, blotches(drawn * 9300.0), hundreds) * 0.20 + mix(0.5, blotches(drawn.zxy * 31000.0), hundreds) * 0.20
        + mix(0.5, blotches(drawn.yzx * 170000.0), tens) * 0.28;
    let lies = wide + mix(0.5, ground_blotches(still + 40.0, 0.0625), metres) * 0.18
        + mix(0.5, ground_blotches(still, 0.5), half_metre) * 0.10 + mix(0.5, ground_blotches(still, 2.0), half_metre) * 0.04;
    // (The less of it is drawn, the softer its edge, until it is half snow
    // everywhere: else it would end at a line some way off.)
    let soft = 0.003 + 0.05 * (1.0 - half_metre) + 0.06 * (1.0 - metres) + 0.12 * (1.0 - tens);
    let snow = smoothstep(0.575 - soft, 0.575 + soft, lies) * smoothstep(0.08, 0.25, thick);
    let air = mix(0.5, ground_blotches(still + 70.0, 0.03125), metres) * 0.55 + mix(0.5, ground_blotches(still + 9.0, 0.25), half_metre) * 0.45;
    return IceLies(snow, smoothstep(0.48, 0.70, air) * smoothstep(0.10, 0.45, thick));
}

// The walls that cracks are, seen along a line that goes in at `still` and is
// `aside` metres away when it comes out: how much of a wall it meets (x), which
// share of the ice lies before it there (y), and whether a crack's edge is just
// where it goes in (z).
//
// Ice breaks straight. A crack is an upright plane in a cell of a grid, with a
// few kinks, and it runs out towards the cell's edge; nine grids of five sizes
// lie across each other, so long ones are crossed by short ones. Where the line
// of sight goes in on one side of a plane and comes out on the other, it met the
// wall, and how far down follows from the two distances: no steps are needed.
fn ice_walls(still: vec3f, aside: vec3f, up: vec3f, pixel: f32) -> vec3f {
    var out = vec3f(0.0, 1.0, 0.0);
    let shows = 1.0 - smoothstep(0.5, 2.5, pixel);
    if (shows <= 0.0) { return out; }
    for (var k = 0; k < 9; k++) {
        let own = f32(k);
        // 64, 64, 32, 32, 16, 16, 8, 8 and 4 metres.
        let wide = 64.0 * exp2(-floor(own * 0.5));
        let moved = still + vec3f(0.37, 0.71, 0.13) * wide * own;
        let lot = random3(ground_cell(moved, wide) + own * 13.0);
        let inside = fract((g.anchor.xyz + moved) / wide) - 0.5;
        let turn = lot.x * 6.2832;
        let across = normalize(cross(up, vec3f(cos(turn), sin(turn), lot.y - 0.5) + up * 0.01));
        let along = cross(up, across);
        let to = inside - (lot.zxy - 0.5) * 0.45;
        // It runs out towards the edge of its cell.
        let near = 0.5 - max(abs(inside.x), max(abs(inside.y), abs(inside.z)));
        let runs = smoothstep(0.0, 0.22, near);
        // Kinks: straight from one to the next.
        let at = dot(to, along) * wide;
        let jag = (abs(fract(at * (0.11 + 0.05 * lot.y) + lot.z) - 0.5) - 0.25) * (0.7 + 1.4 * lot.z)
            + (abs(fract(at * 0.61 + lot.x) - 0.5) - 0.25) * 0.22;
        let a = dot(to, across) * wide + jag;
        // Most walls stand nearly upright. Some lean far over: a wide pale band.
        let leans = (lot.z - 0.5) * (0.35 + 3.2 * step(0.68, lot.x) * step(15.0, wide));
        let b = a + dot(aside, across) + leans;
        // From a hairline to a hand wide: the long ones gape.
        let open = (0.004 + 0.045 * lot.y * lot.y * wide / 64.0) * runs;
        // (Narrower than a pixel it is as much fainter.)
        let half = max(open, pixel * 0.5);
        let edge = (1.0 - smoothstep(half, half * 1.5 + 0.004, abs(a))) * min(1.0, open * 2.5 / half) * step(0.02, runs);
        out.z = max(out.z, edge);
        if (a * b < 0.0 && runs > 0.0) {
            let share = a / (a - b);
            // Torn: it goes deep here and hardly in there.
            let deep = runs * (0.45 + 0.75 * abs(fract(at * 0.23 + lot.y) - 0.5) * 2.0);
            let much = (1.0 - smoothstep(deep - 0.12, deep + 0.02, share)) * (0.85 - 0.35 * lot.x) * (0.55 + 0.45 * wide / 64.0);
            if (much > out.x) { out = vec3f(much, share, out.z); }
        }
    }
    return vec3f(out.x * shows, out.y, out.z * shows);
}

// Where a plate of the ice is missing. `away`: metres to its edge, less than
// nought in the hole. `star`: how much of a crack runs out from it there.
struct IceGone {
    away: f32,
    star: f32,
};

// Each plate has this chance to be gone.
const ICE_GONE: f32 = 0.07;

// Ice breaks into plates with straight sides and corners; there are four times
// as many of half the size (floes: number by size to the power of -2). So: one
// plate to a cell in grids of 64, 32, 16 and 8 metres, all with the same
// chance; five sides, some plates drawn out into a slit. Half of them are not
// gone but cut loose, and swim in the hole with a gap round them. Where ice is
// pushed through it cracks like a star, some 60 degrees from ray to ray.
// `gone` in frost.rs, number for number: one falls in where it is drawn.
fn ice_gone(still: vec3f, up: vec3f, pixel: f32) -> IceGone {
    var out = IceGone(1000.0, 0.0);
    for (var k = 0; k < 4; k++) {
        let own = f32(k);
        let wide = 64.0 * exp2(-own);
        // (Lost in a pixel.)
        if (pixel > wide * 0.3) { continue; }
        let moved = still + vec3f(0.1875, 0.53125, 0.8125) * wide * (own + 1.0);
        let cell = ground_cell(moved, wide) + own * 19.0;
        let lot = random3(cell + 7.0);
        if (lot.x > ICE_GONE) { continue; }
        let more = random3(cell + 57.0);
        let inside = fract((g.anchor.xyz + moved) / wide) - 0.5;
        let turn = more.x * 6.2832;
        let across = normalize(cross(up, vec3f(cos(turn), sin(turn), more.y - 0.5) + up * 0.01));
        let to = inside - (lot.zyz - 0.5) * 0.2;
        // Drawn out: one in three is a slit.
        let slim = 1.0 + 5.0 * max(more.z - 0.66, 0.0) * 3.0;
        let q = vec2f(dot(to, across) * slim, dot(to, cross(up, across))) * wide;
        let sides_a = random3(cell + 101.0);
        let sides_b = random3(cell + 151.0);
        var far = array<f32, 5>(sides_a.x, sides_a.y, sides_a.z, sides_b.x, sides_b.y);
        // (The wall of its cell is a side as well.)
        var away = (max(abs(inside.x), max(abs(inside.y), abs(inside.z))) - 0.47) * wide;
        for (var i = 0; i < 5; i++) {
            let a = (f32(i) + 0.5 * far[i]) * 1.2566 + lot.y * 6.2832;
            away = max(away, dot(q, vec2f(cos(a), sin(a))) - wide * (0.10 + 0.20 * far[i]));
        }
        // Cut loose: a gap of a foot or some.
        if (sides_b.z > 0.5 && wide > 8.0) { away = max(away, -(away + 0.35 + 0.05 * wide * lot.z)); }
        let long = length(q);
        let ray = abs(fract(atan2(q.y, q.x) / 1.0472 + lot.z) - 0.5) * 1.0472;
        let reach = 1.0 - smoothstep(0.0, 0.16 * wide, max(away, 0.0));
        let thin = 0.02 + pixel * 0.5;
        out.star = max(out.star, (1.0 - smoothstep(thin, thin * 1.6, sin(ray) * long)) * step(0.0, away) * step(0.001, reach) * (0.35 + 0.65 * reach) * min(1.0, 0.06 / thin));
        out.away = min(out.away, away);
    }
    return out;
}

// Water in such a hole, and the broken edge of the ice that one sees under it.
fn ice_hole(water: vec3f, gone: IceGone, still: vec3f, up: vec3f, to_eye: vec3f, pixel: f32, light: SeaLight, thick: f32) -> vec3f {
    let flat = to_eye - up * dot(to_eye, up);
    let into = -flat / sqrt(1.7689 - min(dot(flat, flat), 1.0));
    let there = ice_gone(still + into * thick, up, pixel).away;
    if (there <= 0.0) { return water; }
    // (At the very edge it is met at once.)
    let down = thick * clamp(-gone.away / max(there - gone.away, 0.001), 0.0, 1.0);
    let lit = light.sun * max(dot(up, g.sun.xyz), 0.0) + light.moon * max(dot(up, g.moon.xyz), 0.0) + light.base;
    let wall = lit * vec3f(0.34, 0.52, 0.55) * exp(-ICE_TAKES * down * 1.6);
    let mirror = mirrors(up, to_eye, 0.004);
    return mix(water, wall, 0.9 * (1.0 - mirror));
}

// What a hole or a gap leaves of the ice, and what it shows instead.
fn ice_with_holes(still: vec3f, up: vec3f, to_eye: vec3f, pixel: f32, light: SeaLight, thick: f32, under: vec3f) -> vec3f {
    let gone = ice_gone(still, up, pixel);
    let soft = 0.01 + pixel * 0.5;
    let whole = smoothstep(-soft, soft, gone.away);
    var color = vec3f(0.0);
    if (whole < 1.0) {
        // The ice keeps the wind off it: hardly a ripple, and no squares of
        // paint, as in a cave.
        let n = normalize(up - ripples(still, up, pixel, 1.0) * 0.18);
        let calm = mix(under, mirrored_sky(up, reflect(-to_eye, n)), mirrors(n, to_eye, 0.002))
            + light.sun * vec3f(1.0, 0.95, 0.88) * glitter(n, to_eye, g.sun.xyz, 0.004) * 1.6
            + light.moon * glitter(n, to_eye, g.moon.xyz, 0.004) * 2.0;
        color = ice_hole(calm, gone, still, up, to_eye, pixel, light, thick);
    }
    if (whole > 0.0) {
        var ice = ice_seen(still, up, to_eye, pixel, light, thick, under);
        let lit = light.sun * max(dot(up, g.sun.xyz), 0.0) + light.moon * max(dot(up, g.moon.xyz), 0.0) + light.base;
        // The edge is white: broken, and wet snow on it.
        let rim = 1.0 - smoothstep(0.04, 0.12 + pixel, gone.away);
        ice = mix(ice, lit * vec3f(0.66, 0.72, 0.74), max(rim * 0.8, gone.star * 0.8));
        color = mix(color, ice, whole);
    }
    return color;
}

// Gas that froze in on its way up: `at` is where the line of sight is so far
// down, moved up to the face of the ice. It rises from one spot for weeks, so
// plate lies over plate, each as wide as there was gas that night. How much of
// a plate is met, brighter at its rim.
fn ice_plate(at: vec3f, wide: f32, layer: f32, much: f32) -> f32 {
    let own = random3(ground_cell(at, wide) + 31.0);
    let night = fract(own.x * 7.3 + layer * 0.381);
    let r = (0.05 + 0.25 * own.z) * (0.45 + 0.55 * night);
    let off = fract((g.anchor.xyz + at) / wide) - (0.3 + 0.4 * own) - (vec3f(night, own.y, own.z) - 0.5) * 0.05;
    let far = length(off);
    return step(far, r) * step(1.0 - much, own.x) * (0.62 + 0.38 * smoothstep(r * 0.72, r, far));
}

// From above. `under`: what light the water below it, and its bed, throw back.
// What is bare is a mirror for the sky, the sun and the moon by the same
// functions as water is (`mirrors`, `mirrored_sky`, `glitter`): ice bends light
// by 1.31 and water by 1.33, so both throw back 2 in 100 of what comes from
// straight above and nearly all of what grazes them. Snow is dull.
fn ice_seen(still: vec3f, up: vec3f, to_eye: vec3f, pixel: f32, light: SeaLight, thick: f32, under: vec3f) -> vec3f {
    let lit = light.sun * max(dot(up, g.sun.xyz), 0.0) + light.moon * max(dot(up, g.moon.xyz), 0.0) + light.base;
    let lies = ice_lies(still, up, pixel, thick);
    let white = vec3f(0.62, 0.66, 0.68) * (0.84 + 0.18 * ground_blotches(still, 0.25) + 0.12 * ground_blotches(still, 2.0)) * lit;
    if (lies.snow > 0.995) { return white; }
    let deep = clamp(thick, 0.05, 2.0);
    // The way down through it, bent as it goes in, for each metre of depth.
    let flat = to_eye - up * dot(to_eye, up);
    let steep = sqrt(1.7161 - min(dot(flat, flat), 1.0));
    let into = -flat / steep;
    let long = deep * 1.31 / steep;
    // Light has gone down as far as it comes back up.
    let through = exp(-ICE_TAKES * (long + deep));
    // The ice itself throws back a little, blue-green, more where air is in it.
    let glow = mix(vec3f(0.020, 0.075, 0.085), vec3f(0.20, 0.33, 0.36), lies.milky);
    var body = under * through * (1.0 - 0.85 * lies.milky) + lit * glow * (1.0 - exp(-(0.9 + 3.6 * lies.milky) * long));
    // What hangs in it, the lowest first: each through the ice above it.
    let seen = 1.0 - smoothstep(0.10, 0.40, pixel);
    if (seen > 0.0) {
        let swarm = smoothstep(0.34, 0.60, ground_blotches(still + 130.0, 0.125));
        if (swarm > 0.0) {
            for (var k = 5; k >= 0; k--) {
                let down = deep * (0.05 + 0.13 * f32(k));
                let at = still + into * down;
                let some = max(ice_plate(at, 1.0, f32(k), swarm), ice_plate(at + 3.3, 0.5, f32(k), swarm * 0.8)) * seen;
                body = mix(body, vec3f(0.60, 0.68, 0.71) * lit * exp(-ICE_TAKES * down * 2.2), some * 0.62);
            }
        }
        // And beads, everywhere, that one sees only from close by.
        let close = 1.0 - smoothstep(0.012, 0.04, pixel);
        if (close > 0.0) {
            let beads = max(ice_plate(still + into * deep * 0.10, 0.125, 1.0, 0.7), ice_plate(still + into * deep * 0.35 + 1.7, 0.0625, 2.0, 0.6) * 0.7);
            body = mix(body, vec3f(0.55, 0.66, 0.70) * lit, beads * close * 0.55);
        }
    }
    let walls = ice_walls(still, into * deep, up, pixel);
    // (Light that comes in aside runs along a wall and lights it.)
    let around = lit + light.sun * 0.12;
    body = mix(body, vec3f(0.50, 0.60, 0.62) * around * exp(-ICE_TAKES * walls.y * deep * 2.2), walls.x * 0.62);
    body = mix(body, vec3f(0.70, 0.76, 0.78) * around, walls.z * 0.85);
    // It is not quite level: it heaved as it froze.
    let east = normalize(cross(vec3f(0.0, 1.0, 0.0), up) + vec3f(1.0e-4, 0.0, 0.0));
    let north = cross(up, east);
    let here = ground_blotches(still, 0.25);
    let heave = (east * (ground_blotches(still + east, 0.25) - here) + north * (ground_blotches(still + north, 0.25) - here)) * 0.10 * (1.0 - smoothstep(0.4, 1.4, pixel));
    let n = normalize(up - heave);
    let rough = 0.0015 + 0.02 * lies.milky;
    var color = mix(body, mirrored_sky(up, reflect(-to_eye, n)), mirrors(n, to_eye, rough) * (1.0 - 0.35 * lies.milky) * (1.0 - 0.6 * walls.z));
    color += (light.sun * vec3f(1.0, 0.95, 0.88) * glitter(n, to_eye, g.sun.xyz, rough + 0.002) * 1.6
        + light.moon * glitter(n, to_eye, g.moon.xyz, rough + 0.002) * 2.0) * (1.0 - 0.5 * lies.milky);
    return mix(color, white, lies.snow);
}

// What of the daylight comes through ice at a place, with what lies on it.
fn ice_lets(lies: IceLies, thick: f32) -> vec3f {
    // (Drifts are some 25 cm deep; the milky part is the uppermost of the ice.)
    return exp(-ICE_TAKES * thick - vec3f(3.6) * lies.milky * min(thick, 0.35)) * exp(-8.96 * 0.25 * lies.snow) * (1.0 - 0.45 * lies.snow);
}

// From below, by daylight `day` over it; `mirror`: what its face throws back of
// the water, along `dir`. It glows where it is bare, is dark under drifts, and
// air that rose under it lies there in flat pools that mirror the deep.
fn ice_from_below(still: vec3f, up: vec3f, dir: vec3f, pixel: f32, day: vec3f, sun: vec3f, thick: f32, mirror: vec3f) -> vec3f {
    let lies = ice_lies(still, up, pixel, thick);
    let rises = max(dot(dir, up), 0.12);
    let flat = dir - up * dot(dir, up);
    let aside = flat / rises * thick;
    var lets = ice_lets(lies, thick);
    // Its face down here is cupped, some metres from one cup to the next.
    let cups = mix(0.5, ground_blotches(still + 260.0, 0.25) * 0.6 + ground_blotches(still + 260.0, 0.0625) * 0.4, 1.0 - smoothstep(0.8, 3.0, pixel));
    // Milk in the ice spreads the light: one sees a glow, not the sun. Through
    // clear ice the sun is a blurred bright place.
    let bent = refract(-g.sun.xyz, up, 0.76);
    let towards = max(dot(dir, -bent), 0.0);
    let spot = sun * (pow(towards, 60.0) * 2.4 + pow(towards, 6.0) * 0.5) * (1.0 - 0.7 * lies.milky);
    // Air in the ice, and its cupped face, throw the light every way: that part
    // glows from wherever one looks. The rest is as clear as open water, and
    // like it lets the sky in only from nearly overhead (49 degrees off the
    // upright); aslant it is a mirror for the deep. So a hole is the brightest
    // place from under it, and a dark one from the side.
    let cloudy = clamp(0.40 + 0.50 * lies.milky + 0.30 * lies.snow, 0.0, 1.0);
    let window = smoothstep(0.60, 0.74, rises);
    var color = (day * 0.34 * (cloudy + (1.0 - cloudy) * window * 1.3) + spot) * lets * (0.65 + 0.70 * cups);
    let walls = ice_walls(still, aside, up, pixel);
    color *= 1.0 + 1.1 * walls.x + 0.8 * walls.z;
    color += mirror * (1.0 - cloudy) * (1.0 - window);
    let pools = smoothstep(0.70, 0.72, ground_blotches(still + 300.0, 0.25) * 0.75 + ground_blotches(still + 300.0, 1.0) * 0.25) * (1.0 - smoothstep(0.3, 1.2, pixel));
    return mix(color, mirror * 0.7 + color * 0.15, pools);
}

fn river_color(given: Ground, up: vec3f, real: vec3f, to_eye: vec3f, distance: f32, light: SeaLight) -> vec3f {
    var in = given;
    let depth = in.river.x;
    let pixel = distance * g.misc.y / sqrt(max(dot(up, to_eye), 0.02));
    // (Falling water is painted on the wall that it falls over.)
    let dab = dab_at(in.still, face_grain(distance, to_eye));
    in.still = dab.at;
    let runs = in.river.yzw - up * dot(in.river.yzw, up);
    let fast = length(runs);
    // The pattern is carried by the water. As it would be torn if carried
    // for long, two take turns, each beginning anew while it is not seen.
    // (Not longer: what is carried fast in one place and slowly in the next
    // is drawn out the more the longer it goes.)
    let turn = 2.0;
    let clock = g.ticks.x / turn;
    let one = fract(clock);
    let two = fract(clock + 0.5);
    let share = abs(one * 2.0 - 1.0);
    let slow = runs * (0.55 + 0.45 * smoothstep(0.0, 1.0, depth));
    let a = in.still - slow * ((one - 0.5) * turn) + vec3f(17.3, 4.1, 9.7) * floor(clock);
    let b = in.still - slow * ((two - 0.5) * turn) + vec3f(5.9, 23.7, 12.1) * floor(clock + 0.5);
    // (Strokes and foam lie in squares of paint; the face itself, that mirrors and
    // that one looks through, does not.)
    let clear = given.still - in.still;
    let wrinkled = 0.20 + 0.80 * smoothstep(0.1, 1.8, fast);
    // The wind wrinkles it as well, more where it blows against the stream.
    let wind = g.breeze.w;
    let against = 1.0 - 0.6 * dot(runs, g.breeze.xyz) / max(fast * wind, 0.2);
    let blown = ripples(given.still - g.skims.xyz, up, pixel, 1.0) * smoothstep(1.0, 9.0, wind) * clamp(against, 0.4, 1.6) * 0.8;
    let wave = mix(ripples(a + clear, up, pixel, 1.0), ripples(b + clear, up, pixel, 1.0), share) * wrinkled + blown;
    // Where it runs fast over a shallow bed the surface itself is uneven.
    let rough = smoothstep(1.3, 3.2, fast) ;
    let n = normalize(up - wave * (0.55 + 0.9 * rough));
    let lit = light.sun * max(dot(up, g.sun.xyz), 0.0) + light.moon * max(dot(up, g.moon.xyz), 0.0) + light.base;
    // Light goes down, meets the bed and comes back: twice the way. Fresh
    // water carries what the land gives it, and takes the blue away first.
    let way = depth * 2.0;
    let mud = in.mud * in.mud;
    let through = exp(-way * (vec3f(0.42, 0.26, 0.50) + mud * vec3f(3.0, 3.6, 5.0)));
    let stones = stones_on_bed(seen_on_bed(given.still, up, to_eye, min(depth, 6.0), wave), pixel) * 1.2;
    // The sun's net on the bed, as in the sea and in caves.
    let net = net_on_bed(given.still, up, to_eye, depth, pixel);
    let on_bed = lit + light.sun * (max(dot(up, g.sun.xyz), 0.0) * (net - 1.0));
    let bed = mix(vec3f(0.050, 0.044, 0.030), vec3f(0.150, 0.135, 0.105), clamp(stones, 0.0, 1.0));
    var color = lit * mix(vec3f(0.014, 0.026, 0.019), vec3f(0.125, 0.088, 0.048), mud) * (1.0 - through) + on_bed * bed * through;
    let below = color;
    color = mix(color, mirrored(given.rel, up, reflect(-to_eye, n), in.climate.xy, light), mirrors(n, to_eye, 0.002 + 0.02 * rough));
    color += light.sun * vec3f(1.0, 0.95, 0.88) * sparks(glitter(n, to_eye, g.sun.xyz, 0.005 + 0.02 * rough), in.still, pixel) * 1.6;
    color += light.moon * sparks(glitter(n, to_eye, g.moon.xyz, 0.006), in.still, pixel) * 2.0;
    // White water, torn along the way it runs, and a thin line at the edge.
    let web = mix(lace(a, pixel), lace(b, pixel), share);
    // It breaks where it runs as fast as a wave on it would (Froude's number
    // near 1): shallow and swift. A deep river runs as fast and stays smooth.
    let breaks = smoothstep(0.50, 1.05, fast / sqrt(world_pull() * max(depth, 0.05)));
    let white = (smoothstep(5.0, 10.0, fast) * (0.72 + 0.28 * web) + smoothstep(2.0, 4.2, fast) * smoothstep(0.30, 0.75, web + 0.30 * smoothstep(3.0, 5.5, fast))) * breaks;
    let rim = (1.0 - smoothstep(0.02, 0.10, depth)) * smoothstep(0.5, 1.6, fast) * smoothstep(0.35, 0.7, web) * (1.0 - smoothstep(0.05, 0.4, pixel));
    // Where it falls it is torn into long threads that come down with it.
    let steep = smoothstep(0.10, 0.45, 1.0 - dot(real, up));
    var torn = 0.0;
    if (steep > 0.0) {
        let high = in.height + in.tide;
        let thread = in.still - up * (high * 0.93 - 0.07 * 14.0 * g.ticks.x);
        let ropes = ground_blotches(thread, 0.6) * 0.55 + ground_blotches(thread + 9.0, 2.2) * 0.45;
        // Close by the water hangs before the rock, as a sheet of its own
        // (falls.wgsl): here is the wet rock behind it, with threads that
        // run down over it. From afar both are one.
        let far = smoothstep(0.75 * SHEETS_END, SHEETS_END, distance);
        // Only what falls has a sheet before it. Water that runs down a
        // steep way without falling is a torrent: white nearly all over.
        let falling = smoothstep(6.0, 11.0, fast);
        let edge = mix(0.30, mix(0.70, 0.36, far), falling);
        torn = (0.55 + 0.45 * floor(ropes * 5.0) / 4.0) * smoothstep(edge - 0.04, edge + 0.04, ropes);
        // (A film of water down a steep bank is wet rock with a thread or
        // two, not a white wall.)
        torn *= mix(smoothstep(0.03, 0.40, depth), 1.0, falling);
        // The rock is the rock of the place, as on every wall near by: wet, so
        // darker and with a gloss, and green with moss where it is not cold.
        let on_face = distance * g.misc.y / sqrt(max(abs(dot(real, to_eye)), 0.05));
        var stone = strata(vec3f(0.08, 0.07, 0.05), dab, in.beds, in.rock.zw, in.still, in.still - up * (in.height + in.tide), 0.6, on_face, 1.0, 1.0);
        let grows = smoothstep(0.50, 0.68, ground_blotches(in.still + 19.0, 0.25) * 0.6 + ground_blotches(in.still, 1.0) * 0.4) * smoothstep(-2.0, 6.0, in.climate.x * 70.0 - 30.0 - max(in.height, 0.0) * world_cools());
        stone = mix(stone, vec3f(0.030, 0.052, 0.014), grows * 0.75);
        let on_it = light.sun * max(dot(real, g.sun.xyz), 0.0) + light.moon * max(dot(real, g.moon.xyz), 0.0) + light.base;
        let wet = stone * 0.42 * on_it + mirrored_sky(up, reflect(-to_eye, real)) * mirrors(real, to_eye, 0.08) * 0.5;
        color = mix(color, wet, steep * 0.95 * mix(0.45, 1.0, falling));
    }
    // Torn water throws light about in itself: it is pale in shade as well.
    let open_sky = lamps_at(up, 1.0);
    let all_round = lit + (open_sky.sun * max(dot(up, g.sun.xyz), 0.0) * 0.22 + open_sky.base * 0.5) * steep;
    // The brush goes with the stream: long strokes that are carried along.
    let strokes = mix(water_strokes(a, runs, fast), water_strokes(b, runs, fast), share);
    // (Not where it falls: there they would lie across the wall.)
    // (Nor from so far that a stroke is smaller than a pixel: there they would
    // be speckles. As on the sea.)
    // (Still water has none: it is a mirror.)
    let brushed = (1.0 - steep) * (1.0 - smoothstep(0.6, 6.0, pixel)) * smoothstep(0.35, 2.2, fast);
    color *= mix(vec3f(1.0), mix(vec3f(0.62, 0.80, 0.90), vec3f(1.42, 1.34, 1.12), strokes), brushed);
    // Where it draws together and shoots over an edge it is a smooth
    // shoulder of green glass: light goes through it there.
    color = mix(color, vec3f(0.07, 0.17, 0.145) * lit, 0.7 * smoothstep(9.0, 20.0, fast) * (1.0 - steep));
    // Below a fall it boils white, and foam goes on down the river in lanes.
    let boils = foam_below_falls(-to_eye * distance);
    let lanes = clamp(boils * 1.5 - (1.0 - (0.45 * web + 0.55 * strokes)) * 0.95, 0.0, 1.0) * (1.0 - steep);
    color = mix(color, FOAM * all_round, clamp(max(max(max(white * (0.06 + 0.32 * strokes), rim * 0.6) * (1.0 - steep), steep * torn), lanes), 0.0, 1.0));
    // Ice: from the banks and the still places outward, clear and dark while
    // it is thin, then white; with cracks, and snow blown over it in drifts.
    let grown = river_ice(in.climate.x, up, in.height + in.tide, fast);
    if (grown > 0.0) {
        let edge = (ground_blotches(in.still, 0.25) - 0.5) * 0.10 + (ground_blotches(in.still, 0.0625) - 0.5) * 0.10;
        let thick = grown + edge;
        let closed = smoothstep(0.04, 0.10, thick) * (1.0 - steep);
        // (Not in squares of paint: one looks through it, and cracks finer than a
        // square would fall to bits.)
        color = mix(color, ice_with_holes(given.still, up, to_eye, pixel, light, thick, below), closed);
    }
    return color;
}

// Strokes of the brush on running water, six tones, drawn out along its way.
fn water_strokes(at: vec3f, runs: vec3f, fast: f32) -> f32 {
    let way = runs / max(fast, 0.01);
    let long = 0.82 * smoothstep(0.02, 0.4, fast);
    // Drawn out along the way from a place close by, not from the eye: where
    // the way bends, round a stone, what is drawn out from afar would wind up
    // into rings. Four such places lie round every point, and what is seen
    // goes over from one to the next.
    // (A share of 1024 m without remainder, or they would jump where the
    // anchor begins again.)
    const CLOSE = 8.0;
    let q = (g.anchor.xyz + at) / CLOSE;
    let up = normalize(at - g.center.xyz);
    let lie = abs(up);
    let flat = select(select(q.xz, q.xy, lie.z > lie.x && lie.z > lie.y), q.zy, lie.x > lie.y && lie.x > lie.z);
    let one = floor(flat);
    let f = flat - one;
    let w = f * f * (3.0 - 2.0 * f);
    var tone = 0.0;
    for (var k = 0; k < 4; k++) {
        let corner = vec2f(f32(k & 1), f32(k >> 1u));
        let off = (flat - one - corner) * CLOSE;
        let from_there = select(select(vec3f(off.x, 0.0, off.y), vec3f(off, 0.0), lie.z > lie.x && lie.z > lie.y), vec3f(0.0, off.y, off.x), lie.x > lie.y && lie.x > lie.z);
        let much = mix(1.0 - w, w, corner);
        tone += much.x * much.y * ground_blotches(at - way * dot(from_there, way) * long, 3.2);
    }
    // (Four laid over each other are paler than one.)
    tone = (tone - 0.5) * 1.25 + 0.5;
    tone = tone * 0.62 + ground_blotches(at + 13.0, 1.1) * 0.38;
    return floor(smoothstep(0.22, 0.78, tone) * 5.999) / 5.0;
}

struct SeaLight {
    sun: vec3f,
    moon: vec3f,
    base: vec3f,
};

// Sun, moon and sky as they light whatever is on the ground at a place.
// `clear` is the share of sunlight that the clouds let through.
fn lamps_at(up: vec3f, clear: f32) -> SeaLight {
    let height = dot(up, g.sun.xyz);
    let here = day_at(height);
    let day = smoothstep(-0.12, 0.25, height);
    return SeaLight(
        g.look[0].rgb * here.sun * daylight * clear * smoke_hue,
        g.look[1].rgb * (1.0 - day * daylight) * g.moon.w,
        shade_hue(vec3f(0.006, 0.010, 0.017) + here.sky * daylight * mix(0.45, 0.72, g.look[8].w)) + shade_hue(g.look[13].rgb) * (1.0 - day) * 0.85 * g.look[8].w,
    );
}

// ---- What sea, lakes and rivers have in common: a mirror, and a bed under it.

// What open water mirrors along `back`: the sky, and before it the land. The land
// is met on the maps that shadows are thrown by (`land_at`): each step longer than
// the last, and where the line of sight comes to lie under the ground, back to
// where it went in. Its colour is guessed from the climate over the water; what
// stands on it is not on the maps.
fn mirrored(rel: vec3f, up: vec3f, back: vec3f, climate: vec2f, light: SeaLight) -> vec3f {
    let sky = mirrored_sky(up, back);
    let far = length(rel);
    if (shades.which.z <= 0.0 || far > 3.0e4) { return sky; }
    let climb = max(dot(back, up), 0.004);
    // The gap between two steps is what a ridge can hide in: as many steps as it
    // takes to the height of the highest land, and no further.
    let way = normalize(back + up * (climb - dot(back, up)));
    // Steeper than any land round a water.
    if (climb > 0.85) { return sky; }
    let face = height_of(rel);
    var last = 0.0;
    var over = 0.5;
    var t = 2.0 + far * 0.01;
    let end = clamp((shades.sizes.w - face) / climb, 60.0, 4.0e4);
    let growth = max(pow(end / t, 1.0 / 18.0), 1.15);
    for (var k = 0; k < 19; k++) {
        if (t > end * 1.2) { break; }
        // (No finer a map than the steps are long.)
        let finest = i32(clamp(log2(t * (growth - 1.0) / 24.0) * 0.5, 0.0, 5.0));
        let gap = face + climb * t + t * t / (2.0 * g.center.w) - land_at(rel + way * t, finest).x;
        if (gap < 0.0) {
            let met = mix(last, t, over / (over - gap));
            let at = rel + way * met;
            // How it leans there, from the maps.
            let east = normalize(cross(up, way));
            let wide = max(met * 0.05, 4.0);
            let here = land_at(at, 0).x;
            let lean = way * (land_at(at + way * wide, 0).x - here) + east * (land_at(at + east * wide, 0).x - here);
            let n = normalize(up - lean / wide);
            let cold = climate.x * 70.0 - 30.0 - max(here, 0.0) * world_cools() + g.fall.w * up.y;
            let green = smoothstep(0.15, 0.6, climate.y) * smoothstep(-3.0, 6.0, cold);
            let steep = smoothstep(0.75, 0.55, dot(n, up));
            var land = mix(vec3f(0.150, 0.110, 0.070), vec3f(0.045, 0.062, 0.024), green);
            land = mix(land, vec3f(0.110, 0.098, 0.084), steep);
            land = mix(land, vec3f(0.62, 0.66, 0.70), smoothstep(-2.0, -6.0, cold) * (1.0 - steep));
            land *= 0.72 + 0.56 * ground_blotches(at, 0.0625);
            let lit = light.sun * max(dot(n, g.sun.xyz), 0.0) + light.moon * max(dot(n, g.moon.xyz), 0.0) + light.base;
            return mix(land * lit, sky, 1.0 - exp(-(far + met) / 9000.0));
        }
        last = t;
        over = gap;
        t *= growth;
    }
    return sky;
}

// Where the line of sight, bent at the water's face and by its ripples, meets
// the bed. `wave`: how the face leans there.
fn seen_on_bed(still: vec3f, up: vec3f, to_eye: vec3f, deep: f32, wave: vec3f) -> vec3f {
    let flat = to_eye - up * dot(to_eye, up);
    return still - flat * (deep * 0.75 / sqrt(max(1.0 - 0.56 * dot(flat, flat), 0.1))) - wave * deep * 0.5;
}

// The bed itself, painted in squares like all ground: from 0 dark to 1 light. What is
// finer than a pixel is not drawn.
fn stones_on_bed(on: vec3f, pixel: f32) -> f32 {
    let square = dab_at(on, max(pixel, 0.05));
    let lumps = ground_blotches(on, 0.5) * 0.45 + ground_blotches(on + 7.0, 2.0) * 0.30;
    return clamp(lumps + 0.32 * square.lots.x - 0.02, 0.0, 1.0);
}

fn sea_color(given: Ground, up: vec3f, to_eye: vec3f, distance: f32, depth: f32, pull: f32, light: SeaLight) -> vec3f {
    var in = given;
    // The wind here: the setting, made stronger or weaker by the weather.
    let wind = g.sea.y * clamp(0.35 + weather_wind(up) / 10.0, 0.35, 3.0);
    // Size of a pixel on the water; it stretches towards the horizon.
    let pixel = distance * g.misc.y / sqrt(max(dot(up, to_eye), 0.02));
    // Foam is painted in squares. The water's face is not: it is a mirror, and one
    // looks through it.
    if (distance < 3.0e4) { in.still = dab_at(in.still, face_grain(distance, to_eye)).at; }
    var slope = vec3f(0.0);
    var unseen = 0.0035 + 0.0005 * wind; // ripples too small to be waves of their own
    var steep = 0.0;
    // Short waves in a few directions make a lattice where they cross. Their
    // crests are bent by slow noise, each place a little differently, so
    // that they cannot line up. Long waves stay as the surface moves.
    let bent = given.still + vec3f(ground_blotches(given.still, 0.0625) - 0.5, 0.0, ground_blotches(given.still + 31.0, 0.0625) - 0.5) * 7.0;
    if (distance < 3.0e6) {
        for (var i = 0u; i < u32(g.sea.x); i++) {
            let w = g.waves[i];
            let keep = smoothstep(2.0, 5.0, w.phase.z / pixel);
            let shoal = clamp(depth * w.phase.w * 0.8, 0.0, 1.0);
            if (keep <= 0.0) {
                // This wave and all shorter ones are too small to see.
                unseen += w.along.w * shoal * shoal;
                break;
            }
            unseen += w.phase.y * shoal * shoal * (1.0 - keep * keep);
            let a = w.k.w * shoal * keep;
            let phase = dot(w.k.xyz, mix(bent, given.still, smoothstep(6.0, 40.0, w.phase.z))) + w.phase.x;
            slope += w.along.xyz * (a * cos(phase));
            // Only real waves break; ripples riding on them do not.
            steep += a * w.phase.w * sin(phase) * smoothstep(2.0, 7.0, w.phase.z);
        }
    } else {
        unseen += 0.0045 * wind;
    }
    unseen *= mix(0.5, 1.8, smoothstep(2.0, 22.0, wind));
    let wave = slope + ripples(given.still, up, pixel, 1.0) * mix(0.15, 1.0, smoothstep(0.5, 6.0, wind));
    let n = normalize(up - wave);

    // Light that enters the water and returns: dark at sea, bright over sand.
    let lit = light.sun * max(dot(up, g.sun.xyz), 0.0) + light.moon * max(dot(up, g.moon.xyz), 0.0) + light.base;
    let shelf = exp(-depth / 420.0);
    let deep = mix(vec3f(0.004, 0.012, 0.018), vec3f(0.010, 0.050, 0.050), shelf);
    let through = exp(-depth * vec3f(0.55, 0.13, 0.12));
    // The ripples gather the sun's light to a net on the bed (`net_on_bed`).
    let net = net_on_bed(given.still, up, to_eye, depth, pixel);
    let on_bed = lit + light.sun * (max(dot(up, g.sun.xyz), 0.0) * (net - 1.0));
    var sand = WET_SAND;
    if (depth < 12.0 && pixel < 4.0) {
        let stones = stones_on_bed(seen_on_bed(given.still, up, to_eye, depth, wave), pixel);
        sand *= mix(1.0, 0.55 + 0.95 * stones, 1.0 - smoothstep(1.0, 4.0, pixel));
    }
    var color = lit * deep * (1.0 - through) + on_bed * sand * through;
    // Thin crests let light through.
    let thin = clamp(in.crest / (0.12 * wind * wind / world_pull() + 0.3), 0.0, 1.0);
    color += lit * vec3f(0.006, 0.050, 0.045) * thin * thin * (1.0 - max(dot(up, to_eye), 0.0));

    // The sky mirrored in the water.
    color = mix(color, mirrored(given.rel, up, reflect(-to_eye, n), in.climate.xy, light), mirrors(n, to_eye, unseen));
    color += light.sun * vec3f(1.0, 0.95, 0.88) * sparks(glitter(n, to_eye, g.sun.xyz, unseen), in.still, pixel) * 2.2;
    color += light.moon * sparks(glitter(n, to_eye, g.moon.xyz, unseen), in.still, pixel) * 3.0;

    // Foam: on crests that become too steep, and in lines that roll ashore.
    let limit = mix(0.42, 0.10, smoothstep(4.0, 26.0, wind));
    var caps = smoothstep(limit, limit + 0.20, steep) * smoothstep(5.0, 11.0, wind);
    // (Whole waves to 1024 m each way.)
    let bend = 0.10 * sin(dot(g.anchor.xyz + in.still, vec3f(15.0, 18.0, 13.0) * (6.2831853 / 1024.0)));
    let p = fract(depth * 0.42 + g.sea.z + bend);
    let sharp = 1.0 - smoothstep(0.15, 0.5, fwidth(depth) * 0.42);
    // Foam belongs to a shore. How steeply the sea floor falls here, from how
    // the depth changes across the picture; and from that, how far off the
    // waterline is. On a shelf that falls a metre in kilometres the water is
    // shallow far out to sea, and nothing breaks there.
    let across = max(distance * g.misc.y, 1.0e-3);
    let along = across / max(dot(up, to_eye), 0.02);
    let fall = length(vec2f(dpdx(depth) / across, dpdy(depth) / along));
    let ashore = depth / max(fall, 1.0e-5);
    let beach = smoothstep(0.004, 0.02, fall);
    var surf = smoothstep(0.60, 0.68, p) * (1.0 - smoothstep(0.68, 1.0, p))
        * (1.0 - smoothstep(1.2, 4.2, depth)) * sharp * smoothstep(0.5, 4.0, wind)
        * beach * (1.0 - smoothstep(3.0, 12.0, across));
    // The rim where water meets sand: thick while it advances, thin while it retreats.
    var edge = (1.0 - smoothstep(0.0, mix(0.085, 0.035, pull), depth)) * sharp
        * (1.0 - smoothstep(3.0, 9.0, ashore));
    // Foam that the last line of surf left floating in the shallows.
    var apron = (1.0 - smoothstep(0.10, 0.95, depth)) * sharp * smoothstep(0.5, 4.0, wind)
        * (1.0 - smoothstep(25.0, 70.0, ashore));
    if (caps + surf + edge + apron > 0.01) {
        // Dense where it forms, torn open as it fades.
        let web = lace(in.still, pixel);
        caps = smoothstep(0.05, 0.65, caps * (0.25 + web));
        surf = smoothstep(0.0, 0.55, surf * (0.35 + web) - 0.10);
        edge = smoothstep(0.22, 0.70, edge * (0.12 + 1.15 * web));
        apron *= 0.55 * smoothstep(0.42, 0.88, web);
    }
    let foam = clamp(max(max(caps * 0.9, apron), max(surf, edge)), 0.0, 1.0);
    // Strokes that lie across the wind, as the swell does.
    let blows = normalize(g.breeze.xyz + vec3f(1.0e-4, 0.0, 0.0));
    let strokes = select(0.0, water_strokes(given.still - g.skims.xyz, cross(up, blows), 1.0), pixel < 6.0);
    color *= mix(vec3f(1.0), mix(vec3f(0.66, 0.84, 0.94), vec3f(1.38, 1.30, 1.10), strokes), 0.4 * smoothstep(5.0, 16.0, wind) * (1.0 - smoothstep(0.6, 6.0, pixel)));
    return mix(color, FOAM * lit, foam);
}

// How much it counts for the sky's light which way ground faces, and how much
// of the light that falls on ground comes back to what faces it: rock and
// earth give back a third to a half, from all sides together.
const SKY_COUNTS = 0.8;
const BOUNCE = 2.2;
// From high above, relief is drawn by the sun alone, as it was.
fn nearby(distance: f32) -> f32 {
    return 1.0 - smoothstep(2.0e4, 1.0e5, distance);
}

// ---- The deep. See docs/research/deep-caves.md, section 5.

// The hue of the light down there: teal, blue and violet, each over some
// hundred metres. By measure from the owner's pictures most of it is blue.
fn deep_hue(at: vec3f) -> vec3f {
    let where_to = ground_blotches(at, 0.0038) * 0.85 + ground_blotches(at + 57.0, 0.013) * 0.15;
    let cool = mix(vec3f(0.028, 0.290, 0.265), vec3f(0.040, 0.125, 0.340), smoothstep(0.36, 0.52, where_to));
    return mix(cool, vec3f(0.120, 0.058, 0.285), smoothstep(0.58, 0.76, where_to));
}

// The haze in a direction, `at` metres off. It gathers low over water and
// floors and far off, and thins out under the roof: so things near by stand
// dark before a light that comes from behind them.
fn deep_air(at: vec3f, deep: f32) -> vec3f {
    let up = normalize(-g.center.xyz);
    let lift = dot(at, up) / max(length(at), 0.01);
    let band = exp(-pow((lift - 0.05) / 0.30, 2.0));
    let drift = 0.65 + 0.7 * ground_blotches(at - up * 0.6 * dot(at, up), 0.021);
    if (g.drifts[2].w > 0.0) {
        // In the open below it is darker, and of one hue over kilometres; the
        // light lies along the ground and dies away upward.
        let low = exp(-pow(max(lift, 0.0) / 0.13, 0.8));
        return deep_hue(at * 0.05) * (0.035 + 0.42 * low * drift);
    }
    return deep_hue(at) * deep * (0.05 + 0.75 * band * drift);
}

// What water in a cave looks like from within: a little lighter upward, and
// darker the deeper one is.
fn murk(at: vec3f, deep: f32) -> vec3f {
    let up = normalize(-g.center.xyz);
    let lift = dot(at, up) / max(length(at), 0.01);
    let hue = mix(vec3f(0.010, 0.024, 0.028), deep_hue(at) * 0.35, deep);
    return hue * (0.35 + 0.65 * smoothstep(-0.6, 0.9, lift)) * exp(-0.05 * g.drowned.x);
}

// Farther off all goes into the haze.
fn deep_haze(color: vec3f, at: vec3f, distance: f32, deep: f32) -> vec3f {
    if (g.drowned.x > 0.0) {
        // Under water one sees some metres: red goes first, then all.
        return color * exp(-distance * vec3f(0.42, 0.13, 0.11)) + murk(at, deep) * (1.0 - exp(-distance * 0.14));
    }
    // (In the world beneath one sees for a kilometre or two.)
    let clear = select(mix(500.0, 95.0, deep), 1500.0, g.drifts[2].w > 0.0);
    let thick = 1.0 - exp(-pow(max(distance - 8.0, 0.0) / clear, 1.4));
    return mix(color, deep_air(at, deep), thick * smoothstep(0.02, 0.35, deep));
}

// ---- The world beneath: see `beneath.rs` of the generator.

// How far the roof hangs down over a place, in metres.
fn hangs(at: vec3f) -> f32 {
    let broad = ground_blotches(at, 0.00390625);
    let spikes = ground_blotches(at + 91.0, 0.03125);
    // (It has come down in vaults, bed by bed: so it hangs in steps.)
    let vaults = 250.0 * smoothstep(0.15, 0.85, broad);
    let beds = 18.0;
    let step = floor(vaults / beds) + smoothstep(0.75, 1.0, fract(vaults / beds));
    return step * beds + 130.0 * pow(spikes, 4.0) * (0.4 + broad);
}

// The roof, in a direction. It takes no geometry: what holds it, the pillars,
// is ground, and cuts it off.
fn under_the_roof(dir: vec3f, pixel: f32) -> vec3f {
    let up = normalize(-g.center.xyz);
    let haze = deep_air(dir * 1400.0, 1.0);
    let lift = dot(dir, up);
    if (lift < 0.012) { return haze; }
    // To where the lowest of it can be, and on in steps.
    let eye_high = max(g.misc.x, 0.0);
    let whole = max(g.drifts[2].w - eye_high, 20.0);
    var near = max(whole - 380.0, 5.0) / lift;
    var far = whole / lift;
    if (near > 9000.0) { return haze; }
    var t = near;
    for (var k = 0; k < 14; k++) {
        t = mix(near, far, (f32(k) + 0.5) / 14.0);
        if (t * lift > whole - hangs(dir * t)) { break; }
    }
    // Of squares, like all else.
    let size = exp2(ceil(log2(max(t * pixel * 3.0, 0.5))));
    let at = floor((g.anchor.xyz + dir * t) / size) * size - g.anchor.xyz;
    let low = clamp((whole - t * lift) / 380.0, 0.0, 1.0);
    let hue = deep_hue(at * 0.05);
    let rough = ground_blotches(at, 0.0625) * 0.6 + ground_blotches(at, 0.25) * 0.4;
    // Lit from below, and so most where it hangs lowest.
    var color = (hue + vec3f(0.02)) * (0.03 + 0.30 * low * low) * (0.4 + 1.2 * rough);
    // What lives on it: points of light, in drifts, as if it were a sky.
    let lot = random3(ground_cell(at, max(size, 4.0)));
    let drifts_of = smoothstep(0.42, 0.72, ground_blotches(at + 400.0, 0.0078125));
    color += mix(hue * 2.4, vec3f(0.35, 0.75, 0.85), lot.y) * step(0.965, lot.x) * drifts_of * (0.4 + lot.z);
    // And threads of it along the cracks.
    let crack = abs(ground_blotches(at + 31.0, 0.03125) - 0.5) + 0.35 * abs(ground_blotches(at, 0.125) - 0.5);
    color += hue * 1.4 * (1.0 - smoothstep(0.012, 0.05, crack)) * drifts_of;
    return deep_haze(color, dir * t, t, 1.0);
}

// The floor of the world beneath, and its sea.
fn below_ground(given: Ground, up: vec3f, to_eye: vec3f, distance: f32) -> vec4f {
    var in = given;
    // What goes up into the roof is no longer seen.
    if (in.height > g.drifts[2].w + 20.0) { discard; }
    let real = normalize(in.normal);
    let none = SeaLight(vec3f(0.0), vec3f(0.0), vec3f(0.0));
    let small = lamp_light(in.rel, real, 0.0);
    in.sees = vec2f(1.0, 3.0);
    in.climate = vec4f(0.0, 0.0, 1.0, 0.0);
    in.climate_more.x = 0.0;
    in.climate_more.y = 0.0;
    in.mud = 0.0;
    var color: vec3f;
    if (in.height < 0.05) {
        in.river = vec4f(max(-in.height, 0.03), 0.06 * normalize(cross(up, vec3f(0.3, 0.2, 0.9))));
        color = cave_water(in, up, up, to_eye, distance, small, none);
    } else {
        color = cave_color(in, up, real, to_eye, distance, none, small, none);
        let dab = dab_at(in.still, face_grain(distance, to_eye));
        let hue = deep_hue(dab.at * 0.05);
        // Light from all round falls on what lies level.
        let level = smoothstep(0.55, 0.92, dot(real, up));
        color += vec3f(0.115, 0.10, 0.10) * hue * (0.9 + 1.6 * level);
        // A carpet of threads and small fungi: dark, in patches, with points
        // of light in it.
        let grown = smoothstep(0.42, 0.62, ground_blotches(dab.at, 0.03125) * 0.65 + ground_blotches(dab.at, 0.25) * 0.35) * level;
        let lot = random3(ground_cell(dab.at, 0.25));
        let turf = mix(vec3f(0.030, 0.085, 0.080), vec3f(0.085, 0.040, 0.110), smoothstep(0.35, 0.65, ground_blotches(dab.at + 77.0, 0.015625)));
        let lit = small + hue * 0.9 + vec3f(0.04);
        color = mix(color, turf * lit * (0.7 + 0.9 * lot.y) * 2.2, grown * 0.85);
        color += hue * 1.6 * step(0.985, lot.x) * grown;
        // The foot of the water shines on its shore.
        color += hue * 0.10 * (1.0 - smoothstep(0.1, 2.5, in.height));
    }
    return vec4f(deep_haze(color, in.rel, distance, 1.0), keep_far(distance));
}

// Water in a cave: lakes, streams and falls (`cavewater.rs`).
fn cave_water(in: Ground, up: vec3f, real: vec3f, to_eye: vec3f, distance: f32, small: vec3f, open: SeaLight) -> vec3f {
    let deep = in.climate.z;
    let dark = clamp(in.sees.y - 2.0, 0.0, 1.0);
    let runs = in.river.yzw;
    let fast = length(runs);
    let pixel = distance * g.misc.y / sqrt(max(abs(dot(real, to_eye)), 0.04));
    let hue = deep_hue(in.still);
    let around = small + (open.sun * 0.10 + open.base * 0.35) * (1.0 - dark) + hue * deep * 0.16;
    // What a flood has risen over is not seen.
    if (in.height + in.tide < g.drowned.y - 0.2) { discard; }
    let steep = smoothstep(0.35, 0.8, 1.0 - abs(dot(real, up)));
    if (steep > 0.5) {
        // It hangs in threads a few centimetres wide and metres long; the
        // faster it is, the more it has torn.
        let high = in.height + in.tide + 7.0 * g.ticks.x;
        // (One measure for all of it: else it would shear as time goes on.)
        let drawn = 0.30;
        let sway = 0.05 * sin(high * 0.9 + in.river.x * 3.0);
        let threads = blotches(vec3f((in.river.x + sway) * 26.0, high * drawn, 3.0));
        let tufts = blotches(vec3f(in.river.x * 7.0, high * drawn * 2.2, 11.0));
        let body = threads * 0.62 + tufts * 0.38;
        if (body < 0.36 + 0.16 * smoothstep(2.0, 18.0, fast)) {
            discard;
        }
        let light = min(FOAM * around * 0.9, vec3f(0.42, 0.50, 0.58)) + mix(hue, vec3f(0.16, 0.34, 0.50), 0.5) * deep * 1.1;
        return light * mix(0.45, 1.25, smoothstep(0.4, 0.75, body));
    }
    let dab = dab_at(in.still, face_grain(distance, to_eye));
    // (Not longer: what is carried fast in one place and slowly in the next
    // is drawn out the more the longer it goes.)
    let turn = 2.0;
    let clock = g.ticks.x / turn;
    let one = fract(clock);
    let two = fract(clock + 0.5);
    let share = abs(one * 2.0 - 1.0);
    let a = dab.at - runs * ((one - 0.5) * turn) + vec3f(17.3, 4.1, 9.7) * floor(clock);
    let b = dab.at - runs * ((two - 0.5) * turn) + vec3f(5.9, 23.7, 12.1) * floor(clock + 0.5);
    let wave = mix(ripples(a, up, pixel, 1.0), ripples(b, up, pixel, 1.0), share) * (0.20 + 0.7 * smoothstep(0.1, 1.6, fast));
    let n = normalize(up - wave * 0.6);
    if (dot(up, to_eye) < -0.01) {
        return water_from_below(in.rel, n, to_eye, around, deep);
    }
    // Down through it and back: what lies shallow shows its stones.
    let through = exp(-in.river.x * vec3f(1.1, 0.42, 0.34));
    let bed = vec3f(0.125, 0.108, 0.080) * (0.6 + 0.8 * ground_blotches(dab.at, 1.6));
    var color = around * mix(vec3f(0.010, 0.026, 0.034), bed, through);
    // It shines by itself where it is deep.
    // (Out on the sea below in long faint streaks, near its shores more.)
    let sea = f32(g.drifts[2].w > 0.0);
    let pools = smoothstep(0.46, 0.72, ground_blotches(dab.at + wave * 3.0, 0.045)) * (1.0 - sea)
        + sea * (0.10 + 0.55 * smoothstep(0.50, 0.78, ground_blotches(dab.at + wave * 5.0, 0.0078125) * 0.7 + ground_blotches(dab.at + wave * 3.0, 0.0625) * 0.3)) * mix(1.0, 0.35, smoothstep(2.0, 30.0, in.river.x));
    let shine = (1.0 - through.g) * deep * (0.05 + 0.75 * pools) * (0.6 + 0.8 * ground_blotches(dab.at + wave * 2.0, 0.6));
    color += mix(hue, vec3f(0.02, 0.36, 0.46), 0.6) * shine;
    // The haze over it lies on it, and lamps glitter.
    let mirrored = pow(1.0 - clamp(dot(n, to_eye), 0.0, 1.0), 4.0);
    let off = reflect(-to_eye, n);
    if (g.lake.w > 0.0) {
        color = mix(color, deep_air(off * 90.0, deep) + room_in_water(in.rel, off), clamp(0.03 + 0.9 * mirrored, 0.0, 0.92));
        color += lamps_in_water(in.rel, off);
    } else {
        color = mix(color, deep_air(off * 90.0, deep) + small * 0.10, clamp(0.03 + 0.9 * mirrored, 0.0, 0.92));
        color += small * pow(max(dot(n, to_eye), 0.0), 60.0) * 0.5;
    }
    let web = mix(lace(a, pixel), lace(b, pixel), share);
    color = mix(color, FOAM * around, smoothstep(1.6, 4.0, fast) * smoothstep(0.4, 0.8, web) * 0.7);
    return color;
}

// Drops on rock that is colder than the air's dew needs: the stone darker where
// they lie, and near by each drop by itself with the flame in it.
fn dewy(rock: vec3f, still: vec3f, real: vec3f, to_eye: vec3f, distance: f32, small: vec3f, up: vec3f) -> vec3f {
    let much = min(0.45 + 0.4 * g.damp.x, 1.0);
    let lies = much * smoothstep(0.42, 0.66, ground_blotches(still, 2.0) * 0.5 + ground_blotches(still, 0.5) * 0.5 + 0.10 - 0.16 * dot(real, up));
    var c = rock * (1.0 - 0.34 * lies);
    let near = smoothstep(7.0, 2.0, distance) * lies;
    if (near <= 0.0) { return c; }
    // Thirty-two to a metre, but not on every spot.
    let own = random3(ground_cell(still, 0.03125) + 7.0);
    if (own.x > near * 0.55) { return c; }
    let spot = fract((g.anchor.xyz + still) * 32.0) - 0.5 - (own.yzx - 0.5) * 0.4;
    let wide = 0.13 + 0.20 * fract(own.y * 37.0);
    let off = length(spot);
    if (off > wide) { return c; }
    // A ball of water: it shows the stone behind it, bright at its foot, and the
    // light it is lit by as one spark.
    let round = normalize(real * 0.55 + spot / wide);
    let to_flame = normalize(g.lights[max(u32(g.sun_counts.z), 1u) * 2u - 2u].xyz - still);
    c *= 0.80 + 0.40 * max(dot(round, -to_flame), 0.0);
    return c + small * pow(max(dot(reflect(-to_eye, round), to_flame), 0.0), 48.0) * 0.9;
}

// The wall, floor or roof of a cave: bare rock on all sides, silt where it
// is level, ice where it never thaws. `open`: the light outside its mouth.
fn cave_color(given: Ground, up: vec3f, real: vec3f, to_eye: vec3f, distance: f32, light: SeaLight, small: vec3f, sky: SeaLight) -> vec3f {
    var in = given;
    let pixel = distance * g.misc.y / sqrt(max(dot(real, to_eye), 0.05));
    let dab = dab_at(in.still, face_grain(distance, to_eye));
    in.still = dab.at;
    let dark = clamp(in.sees.y - 2.0, 0.0, 1.0);
    let plumb = in.still - up * (in.height + in.tide);
    let on_face = distance * g.misc.y / sqrt(max(dot(real, to_eye), 0.05));
    let young = clamp(in.mud * 2.0, 0.0, 1.0) * (1.0 - step(0.75, in.mud));
    let icy = max(step(0.75, in.mud), smoothstep(0.35, 0.65, in.climate.y));
    // (Taken for steep all round: no earth holds on to it.)
    // (The beds are drawn where they stand out: here nearly ruled.)
    let ruled = in.beds - (ground_blotches(in.still, 0.03125) - 0.5) * 6.0;
    var rock = strata(vec3f(0.12, 0.10, 0.08), dab, ruled, in.rock.zw, in.still, plumb, 1.0, on_face, 0.0, 0.0);
    rock = mix(rock, vec3f(0.052, 0.046, 0.043), young * 0.85);
    // Damp in patches; and where it has run down, a skin of lime.
    let damp = ground_blotches(in.still, 0.25) * 0.6 + ground_blotches(in.still, 1.0) * 0.4;
    rock *= mix(0.62, 1.12, smoothstep(0.25, 0.65, damp));
    let level = dot(real, up);
    let grit = ground_blotches(in.still, 4.0) * 0.5 + ground_blotches(in.still, 16.0) * 0.5;
    let silt = mix(vec3f(0.105, 0.080, 0.056), vec3f(0.150, 0.122, 0.090), grit) * mix(1.0, 0.42, young);
    rock = mix(rock, silt, smoothstep(0.78, 0.95, level) * 0.75);
    let ice = mix(vec3f(0.24, 0.36, 0.44), vec3f(0.46, 0.55, 0.60), damp);
    rock = mix(rock, ice, icy * smoothstep(0.30, 0.52, damp + 0.10 * abs(level)));
    // Its country, by what `countries.rs` says of the place.
    let scoured = smoothstep(0.2, 0.7, in.climate.x);
    if (scoured > 0.0) {
        // Under the high water of every year: rubbed smooth and pale, with
        // hollows as large as a hand, and tide lines of silt over them.
        let scoops = ground_blotches(in.still, 3.0);
        let line = smoothstep(0.35, 0.5, abs(fract((in.height + in.tide) * 0.7 + 0.4 * damp) - 0.5));
        let washed = mix(vec3f(0.135, 0.125, 0.110), vec3f(0.075, 0.066, 0.052), line * 0.7) * (0.72 + 0.5 * scoops);
        rock = mix(rock, washed, scoured * 0.8);
    }
    let sour = in.climate_more.x;
    if (sour > 0.02) {
        // Rock eaten to chalk, and sulphur on it in crusts.
        let crust = smoothstep(0.42, 0.60, ground_blotches(in.still, 0.5) * 0.6 + ground_blotches(in.still, 2.0) * 0.4);
        rock = mix(rock, mix(vec3f(0.260, 0.245, 0.200), vec3f(0.400, 0.310, 0.045), crust), smoothstep(0.1, 0.6, sour) * 0.85);
    }
    let hewn = smoothstep(0.35, 0.65, in.climate_more.y);
    if (hewn > 0.0) {
        // Dark stone in courses, joints between; the black frame looks out
        // where the skin has come off, and shines.
        let high = in.height + in.tide;
        let course = floor(high / 0.9);
        let side = normalize(cross(up, real) + vec3f(1.0e-4, 0.0, 0.0));
        let along = dot(g.anchor.xyz + given.still, side) / 1.7 + 0.5 * fract(course * 0.5) * 2.0;
        let joint = max(smoothstep(0.42, 0.48, abs(fract(high / 0.9) - 0.5)), smoothstep(0.455, 0.485, abs(fract(along) - 0.5)));
        let block = random3(vec3f(course, floor(along), 5.0));
        let bare = smoothstep(0.60, 0.66, ground_blotches(in.still, 0.25) * 0.7 + ground_blotches(in.still, 1.0) * 0.3);
        var stone = mix(vec3f(0.062, 0.066, 0.072), vec3f(0.088, 0.090, 0.092), block.x) * (0.8 + 0.4 * grit) * (1.0 - 0.55 * joint * (1.0 - abs(level)));
        stone = mix(stone, vec3f(0.012, 0.014, 0.020), bare);
        let facet = random3(ground_cell(in.still, 0.2));
        stone += bare * step(0.93, facet.x) * mix(vec3f(0.02, 0.20, 0.18), vec3f(0.18, 0.06, 0.24), facet.y);
        rock = mix(rock, stone, hewn);
    }
    rock = painted(rock, dab, 0.1, 0.85) * pooled(given.still, 0.5);
    let slime = in.climate.w;
    var film = 0.0;
    if (slime > 0.02) {
        // It hangs in runs down the walls and lies in pools on the floor.
        let high = in.height + in.tide;
        let runs = given.still - up * high * 0.82;
        let body = ground_blotches(runs, 1.0) * 0.55 + ground_blotches(runs, 0.25) * 0.45;
        film = smoothstep(0.62 - 0.36 * slime, 0.70 - 0.36 * slime, body);
        // Thick in the middle of a run and dark there, thin and yellow at
        // its rim, with bubbles in it.
        let thick = smoothstep(0.0, 0.22, body - (0.62 - 0.36 * slime));
        let bubble = smoothstep(0.80, 0.86, ground_blotches(runs, 4.0));
        // Every run is many that went one over another: folds of light and
        // dark that hang down, in strokes as all else is painted.
        let hangs = in.still - up * high * 0.90;
        let folds = ground_blotches(hangs + 17.0, 2.0) * 0.6 + ground_blotches(hangs, 8.0) * 0.4;
        var gel = mix(vec3f(0.150, 0.190, 0.040), vec3f(0.022, 0.085, 0.020), thick) * mix(0.35, 1.75, smoothstep(0.28, 0.72, folds)) + bubble * vec3f(0.06, 0.12, 0.03);
        gel = painted(gel, dab, 0.1, 0.85);
        rock = mix(rock, gel, film * 0.90);
    }
    // What was cut into it stands dark in its own shade.
    rock *= 1.0 - 0.80 * clamp(in.blown, 0.0, 1.0);
    let sun = light.sun * max(dot(real, g.sun.xyz), 0.0) + light.moon * max(dot(real, g.moon.xyz), 0.0);
    // By day some light finds its way in from the mouth, off floor and walls.
    let strays = sky.sun * 0.10 + sky.base * 0.35;
    // Down where the deep begins to shine its light comes from all round, most
    // from below and from the open.
    let deep = in.climate.z;
    let hue = deep_hue(in.still);
    let glow = hue * deep * (0.55 + 0.45 * dot(real, to_eye)) * (0.10 + 0.30 * smoothstep(0.4, 0.7, ground_blotches(given.still, 0.05)));
    let lamps = (sun + light.base * in.sees.x) * (1.0 - dark) + strays * in.sees.x + small + glow + thrown_up(in.rel, real);
    var color = rock * lamps;
    if (g.damp.x > 0.0 && dark > 0.5) {
        color = dewy(color, given.still, real, to_eye, distance, small, up);
    }
    // Wet stone throws a lamp's light back.
    if (on_face < 0.05) {
        let wet = smoothstep(0.45, 0.8, damp) * (1.0 - young) + icy;
        color += small * pow(max(dot(real, to_eye), 0.0), 24.0) * 0.05 * wet;
    }
    if (film > 0.0) {
        // Wet, clear, and it gives off a little light that wanders in it.
        let beat = 0.6 + 0.4 * sin(g.ticks.x * 0.7 + 9.0 * ground_blotches(given.still, 0.125));
        color += film * vec3f(0.004, 0.017, 0.003) * beat * (0.4 + 1.2 * dab.tone);
        let ruffled = normalize(real + (ripples(given.still, up, pixel, 1.0)) * 0.7);
        color += film * small * (pow(max(dot(ruffled, to_eye), 0.0), 60.0) * 0.55 + 0.05);
    }
    // Threads of light in the rock, where water has seeped along its cracks.
    if (deep > 0.15 && hewn < 0.5) {
        let crack = abs(ground_blotches(in.still + 31.0, 0.33) - 0.5) + 0.35 * abs(ground_blotches(in.still, 1.3) - 0.5);
        let lit = (1.0 - smoothstep(0.010, 0.050, crack)) * smoothstep(0.50, 0.68, ground_blotches(in.still - 7.0, 0.06));
        color += hue * 2.2 * lit * deep * deep;
    }
    return color;
}

@fragment
fn fs_ground(in: Ground) -> @location(0) vec4f {
    true_face(in.rel, normalize(in.rel - g.center.xyz));
    return ground_seen(in, false);
}

// Loose pieces: cliffs with an inside, and the tiles of caves.
@fragment
fn fs_rock(in: Ground) -> @location(0) vec4f {
    true_face(in.rel, normalize(in.rel - g.center.xyz));
    return ground_seen(in, true);
}

// A moon's ground. See moons.wgsl.
@fragment
fn fs_moon(given: Ground) -> @location(0) vec4f {
    var in = given;
    let up = normalize(in.rel - g.center.xyz);
    let distance = length(in.rel);
    let to_eye = -in.rel / max(distance, 1e-3);
    true_face(in.rel, up);
    let dust = dab_at(in.still, face_grain(distance, to_eye));
    in.still = dust.at;
    return vec4f(painted(moon_land(in, up, to_eye, distance), dust, 0.0, 0.6 * nearby(distance)), keep_far(distance));
}

// The ground of the world beneath.
@fragment
fn fs_deep(in: Ground) -> @location(0) vec4f {
    let distance = length(in.rel);
    true_face(in.rel, normalize(in.rel - g.center.xyz));
    return below_ground(in, normalize(in.rel - g.center.xyz), -in.rel / max(distance, 1e-3), distance);
}

// The ground under the sky. `caves` is told by whoever calls and never worked
// out, so that a program holds only what its ground can be: the whole of it,
// moons and caves and all, was 130,000 steps long. It also threw dots away,
// as cave water does, and a card that may have to do that cannot leave out
// early what lies hidden behind other ground.
fn ground_seen(given: Ground, caves: bool) -> vec4f {
    var in = given;
    let up = normalize(in.rel - g.center.xyz);
    let distance = length(in.rel);
    let to_eye = -in.rel / max(distance, 1e-3);
    let sun = g.sun.xyz;
    daylight = sun_share(in.rel);
    let day = smoothstep(-0.12, 0.25, dot(up, sun));
    // Clouds between here and the sun dim it.
    let clear = cloud_light(in.rel - g.center.xyz, up, in.height);
    // Water runs up the beach and back, in tongues: further here than there,
    // and not everywhere at the same moment.
    var shore = 0.10;  // height of the waterline now
    var top = 0.10;    // the highest it gets here
    var pull = 0.0;    // 1 while the water retreats
    var runs_up = 0.0; // how far this shore lets waves run up it
    let at_shore = distance < 900.0 && in.height > -8.0 && in.height < 1.2;
    if (at_shore) {
        // As high as what runs up some metres of beach can get: on a flat
        // that falls a hand in a hundred metres the waves are spent long
        // before. (Stockdon and others, 2006: with the slope of the beach.)
        let level_real = normalize(in.normal);
        runs_up = smoothstep(0.002, 0.014, length(level_real - up * dot(level_real, up)));
        let reach = smoothstep(0.5, 4.0, g.sea.y) * (1.0 - smoothstep(300.0, 900.0, distance)) * runs_up;
        let tongues = ground_blotches(in.still, 0.0625) + 0.5 * ground_blotches(in.still, 0.25);
        let phase = g.sea.w + tongues * 4.2;
        let lean = 0.05 * (tongues - 0.75);
        shore += (0.09 * sin(phase) + lean) * reach;
        top += (0.09 + lean) * reach;
        pull = smoothstep(0.15, -0.45, cos(phase)) * reach;
    }
    // Real slopes vanish at this distance, so relief is drawn steeper from
    // far away, as on a printed map.
    let relief = mix(1.0, 14.0, smoothstep(1.0e5, 4.0e6, distance));
    let real = normalize(in.normal);
    let lies = drawn_face;
    let n = normalize(up + (real - up) * relief);
    in_rock = min(in.sees.y, 1.0);
    let open = lamps_at(up, clear);
    var light = shaded(open, in.rel, max(in.height + in.tide, 0.0), real, false, false);
    // Level ground faces all of the sky, a wall half of it, a ceiling none:
    // unless it was worked out for this very place.
    let sees = mix(0.5 + 0.5 * dot(real, up), in.sees.x, in_rock);
    light.base *= mix(0.40 + 0.60 * sees, 1.0, 1.0 - SKY_COUNTS * nearby(distance));
    let small = lamp_light(in.rel, n, 0.0);
    var lamps = light.sun * max(dot(n, sun), 0.0) + light.moon * max(dot(n, g.moon.xyz), 0.0) + light.base + small;
    lamps += open.sun * sun_off_water(in.rel, real, up, in.height + in.tide, distance);

    var color: vec3f;
    // A river, down to where it has sunk to the level of the sea.
    let river_over = in.height + in.river.x - shore;
    var dark = 0.0; // how far from the light of the sky, in a cave
    let river = in.river.x > 0.0 && river_over > 0.0;
    if (caves && in.sees.y > 1.5) {
        dark = clamp(in.sees.y - 2.0, 0.0, 1.0);
        if (in.river.x > 0.0) {
            color = cave_water(in, up, real, to_eye, distance, small, open);
        } else {
            color = cave_color(in, up, real, to_eye, distance, light, small, open);
        }
        color = deep_haze(color, in.still, distance, in.climate.z);
    } else if (river || in.height < shore) {
        let meets = in.height < shore && river_over < 0.6;
        if (!river || meets) {
            color = sea_color(in, up, to_eye, distance, shore - in.height, pull, on_water(light));
        }
        if (river) {
            let fresh = river_color(in, up, lies, to_eye, distance, on_water(light));
            color = select(fresh, mix(color, fresh, river_over / 0.6), meets);
        }
        let ice = select(sea_ice(up, min(in.height, 0.0)), 0.0, river);
        if (ice > 0.0) {
            let wide = distance * g.misc.y / sqrt(max(dot(up, to_eye), 0.02));
            let clean = on_water(light);
            let lit = clean.sun * max(dot(up, sun), 0.0) + clean.moon * max(dot(up, g.moon.xyz), 0.0) + clean.base;
            color = mix(color, ice_with_holes(in.still, up, to_eye, wide, clean, SEA_ICE, lit * vec3f(0.006, 0.026, 0.034)), ice);
        }
    } else {
        let slope = 1.0 - clamp(min(dot(real, up), abs(dot(lies, up))), 0.0, 1.0);
        let steep = max(smoothstep(0.05, 0.20, slope), 0.5 * (1.0 - clamp(dot(n, up), 0.0, 1.0)));
        let footprint = face_grain(distance, to_eye);
        // For the biome, only the slope of the ground counts, as in biome.rs.
        ground_glow = vec3f(0.0);
        // From here on everything is asked for the middle of a square.
        let smooth_at = in.still;
        let dab = dab_at(in.still, footprint);
        in.still = dab.at;
        var land = land_color(in.height, up, lies, smoothstep(0.05, 0.20, slope), dab, footprint, in.climate, in.climate_more.xy);
        land = volcanic_ground(land, in.climate_more.zw, in.rock.x, in.still, smoothstep(0.03, 0.15, slope), in.climate.y);
        // A wall is looked at from the front, not from above.
        let on_face = distance * g.misc.y / sqrt(max(dot(real, to_eye), 0.05));
        // Rims of rock, out to where the hills are that they run round.
        var rim = 0.0;
        if (in.steps.x > 0.004) {
            // (No rim is ruled: it steps back into every gully.)
            let at = in.beds + (ground_blotches(in.still, 0.03125) - 0.5) * 16.0 + (ground_blotches(in.still, 0.0078125) - 0.5) * 26.0;
            let layer = rock_layer(at, in.rock.zw);
            let layered = (1.0 - smoothstep(0.35, 0.65, in.rock.z)) * (1.0 - smoothstep(0.35, 0.65, in.rock.w));
            rim = band(layer.within, layer.hard, in.steps.x * layered, real, up, to_eye, on_face);
        }
        land = strata(land, dab, in.beds, in.rock.zw, in.still, in.still - up * (in.height + in.tide), slope, on_face, in.climate.y, max(rim, clamp((in.sees.y - 1.0) * 2.5, 0.0, 1.0)));
        if (rim > 0.0) {
            // It is lit as the wall that it is, not as the slope it stands on.
            let wall = normalize(normalize(real - up * dot(real, up)) * 0.94 + up * 0.34);
            let on_wall = light.sun * max(dot(wall, sun), 0.0) + light.moon * max(dot(wall, g.moon.xyz), 0.0) + light.base * 0.75;
            land *= mix(vec3f(1.0), clamp(on_wall / max(lamps, vec3f(1.0e-5)), vec3f(0.25), vec3f(2.0)), rim);
        }
        // What the wind has laid down, and what it has left behind.
        let lies = in.blown + (ground_blotches(in.still, 0.25) - 0.5) * 0.35 * (1.0 - smoothstep(2.0, 10.0, footprint));
        let drift = smoothstep(0.12, 0.50, lies);
        if (drift > 0.0) {
            // Pale where it is young, redder the longer it has lain: rust.
            let old = blotches(up * 37.0 + 5.0);
            var dune = mix(vec3f(0.345, 0.262, 0.160), vec3f(0.330, 0.178, 0.095), smoothstep(0.35, 0.75, old));
            // Ripples a hand apart, across the wind that made them: that of
            // the belts, from east or west, and not of the moment. In whole
            // waves to 1024 m each way.
            let east = normalize(cross(vec3f(0.0, 1.0, 0.0), up) + vec3f(1.0e-4, 0.0, 0.0));
            let waves = round(east * 6400.0) * (6.2831853 / 1024.0);
            let place = dot(g.anchor.xyz + in.still, waves) + (ground_blotches(in.still, 0.5) - 0.5) * 43.2;
            let ripple = sin(place) * (1.0 - smoothstep(0.02, 0.07, on_face)) * (1.0 - smoothstep(0.10, 0.16, slope));
            dune *= 1.0 + 0.10 * ripple + 0.10 * (ground_blotches(in.still, 0.125) - 0.5);
            land = mix(land, dune, drift);
            ground_glow *= 1.0 - drift;
            pool *= 1.0 - drift;
        }
        let stones = smoothstep(0.12, 0.45, -lies);
        if (stones > 0.0) {
            // Stones side by side, dark with the varnish of ages, and the
            // paler earth here and there between.
            let near = 1.0 - smoothstep(0.05, 0.4, footprint);
            let pave = ground_blotches(in.still, 4.0) * 0.6 + ground_blotches(in.still, 1.0) * 0.4;
            var tone = mix(0.92, 0.62 + 0.76 * pave, near);
            // Near by, stone by stone, in two sizes.
            let close = 1.0 - smoothstep(0.012, 0.05, footprint);
            if (close > 0.0) {
                let over = one_stone(in.still, 0.21, 0.55, one_stone(in.still, 0.075, 0.25, 0.72));
                tone *= mix(1.0, over, close);
            }
            land = mix(land, mix(min(land, vec3f(0.14)) * 0.62, vec3f(0.112, 0.086, 0.064), 0.72 + 0.23 * stones) * tone, stones * 0.96 * (1.0 - 0.7 * smoothstep(0.10, 0.25, slope)));
            ground_glow *= 1.0 - stones;
        }
        // Where fire went through of late (`burns.rs`): char and ash, black
        // with grey where the most burnt, and the ground showing through at
        // its rim. Dab by dab, as all ground is. And where it burns now:
        // black behind its front as that goes on, and embers close behind it.
        let live = burning_here(in.still, up);
        let burnt = max(in.steps.y, live.x);
        if (burnt > 0.004) {
            let patchy = ground_blotches(in.still, 4.0) * 0.6 + ground_blotches(in.still, 1.0) * 0.4;
            let black = smoothstep(0.25, 0.60, burnt + 0.5 * (patchy - 0.5));
            let ash = step(0.78, ground_blotches(in.still, 8.0) * 0.5 + ground_blotches(in.still, 2.0) * 0.5 + 0.2 * burnt);
            var char = mix(vec3f(0.012, 0.011, 0.011), vec3f(0.085, 0.082, 0.078), ash) * (0.55 + 0.9 * patchy);
            // Embers: dabs that glow, many just behind the flames and ever
            // fewer farther back; each breathes for itself.
            if (live.y > 0.0) {
                let lot = ground_blotches(in.still, 6.0) * 0.5 + ground_blotches(in.still + 31.0, 13.0) * 0.5;
                let breath = 0.75 + 0.25 * sin(g.ticks.x * 2.3 + lot * 40.0);
                let glows = step(1.0 - 0.30 * live.y, lot + 0.10 * breath);
                char = mix(char, lava_fire(0.35 + 0.35 * live.y * breath) * (0.6 + 1.6 * live.y), glows);
            }
            land = mix(land, char, black * 0.94);
            ground_glow *= 1.0 - black;
        }
        // Moss on bare rock, by the rule that logs have: where it is damp, on
        // the shaded side and on ledges, and beside fresh water.
        let bare = smoothstep(0.12, 0.30, slope) * nearby(distance);
        if (bare > 0.0) {
            let warmth = in.climate.x * 70.0 - 30.0 - max(in.height, 0.0) * world_cools();
            let over = max(-in.river.x, 0.0) * 0.25;
            let spot = g.anchor.xyz + in.still;
            let mossy = moss(real, up, over, spot * 0.45, warmth, in.climate.y) * step(-0.2, dot(real, up));
            land = mix(land, sward(warmth, 0.8, vec3f(0.0)) * vec3f(0.80, 1.02, 0.52), mossy * bare * 0.85 * (1.0 - smoothstep(0.15, 0.7, on_face)));
        }
        // Sand along the coast, dark where the water has just been.
        let sand = (1.0 - smoothstep(2.0, 7.0, in.height)) * (1.0 - smoothstep(5000.0, 20000.0, distance));
        land = mix(land, vec3f(0.185, 0.150, 0.100), sand * (1.0 - steep) * (1.0 - smoothstep(0.80, 0.9, abs(up.y))));
        // Sand that the water reaches stays dark, and dries further up.
        land = mix(land, WET_SAND, sand * (1.0 - smoothstep(top + 0.02, top + 0.30, in.height)));
        // Beside a river: gravel and wet silt, then grass right down to it.
        let beside = -in.river.x;
        if (beside < 2.5) {
            let near = 1.0 - smoothstep(4000.0, 15000.0, distance);
            let stones = ground_blotches(in.still, 2.0) * 0.6 + ground_blotches(in.still, 0.25) * 0.8;
            let bar = (1.0 - smoothstep(0.15, 0.35 + 0.9 * stones, beside)) * near;
            land = mix(land, mix(vec3f(0.115, 0.100, 0.078), vec3f(0.175, 0.165, 0.145), stones * 0.7), bar * 0.9);
            land = mix(land, land * vec3f(0.42, 0.42, 0.40), (1.0 - smoothstep(0.02, 0.22, beside)) * near);
        }
        // Up to the high-water mark the sand stays damp, with dark weed low down.
        let mark = g.heights.x * 0.8 - in.tide;
        let damp = sand * (1.0 - steep) * (1.0 - smoothstep(mark - 0.05, mark + 0.12, in.height));
        land = mix(land, mix(WET_SAND * 1.35, vec3f(0.030, 0.042, 0.026), 0.35 * ground_blotches(in.still, 0.6)), damp * 0.8);
        let even_ground = 1.0 - smoothstep(0.02, 0.10, slope);
        // Sand is evener than anything else, and far ground than near.
        let hand = mix(mix(0.66, 0.92, smoothstep(0.12, 0.32, in.climate.y)), 0.38, max(drift, sand * (1.0 - steep))) * mix(1.0, 0.45, smoothstep(3.0, 40.0, dab.wide));
        // (Bare rock has its layers, grain and cracks to show. And the strokes
        // are of the ground; crowns lie over it, each lit as a body.)
        land = painted(land, dab, in.climate.y, hand * (1.0 - 0.5 * clamp((in.sees.y - 1.0) * 2.5, 0.0, 1.0)) * (1.0 - 0.9 * under_wood));
        land *= pooled(smooth_at, mix(0.85, 0.30, drift) * nearby(distance));
        land = wet_ground(land, in.rel, in.still, up, even_ground); // see falling.wgsl
        // What glows by itself shows when it is dark.
        // What does not face the sky faces other ground, and has its light
        // back from there, in that ground's own colour: so shade under a
        // sunlit wall is warm, and never black.
        let floor_light = open.sun * max(dot(up, sun), 0.0) * land_sun + open.moon * max(dot(up, g.moon.xyz), 0.0) + open.base * 0.6;
        lamps += floor_light * land * BOUNCE * (1.0 - sees) * mix(1.0, 0.55, smoothstep(0.75, 1.0, 1.0 - sees) * in_rock) * nearby(distance);
        color = land * lamps;
        // Water stands only where nearly nothing falls away: whole up to two
        // degrees, gone at six. (`slope` is one less the cosine.)
        let holds_water = 1.0 - smoothstep(0.0006, 0.0055, slope);
        color = puddles(color, in.rel, in.still, up, to_eye, holds_water, distance);
        color = lava_floor(color, in.rel, in.still); // see falling.wgsl
        color = lava_glow(color, in.rock.y, in.still, up, real - up * dot(real, up));
        if (pool > 0.0) {
            // Pools are liquid: the same surface as the sea's, by their kind.
            color = mix(color, pool_color(pool_liquid, in.still, up, to_eye, footprint, light), pool * (1.0 - smoothstep(0.8, 3.0, footprint)));
        }
        color += ground_glow * (1.0 - day * daylight);
        if (at_shore && in.height < top + 0.05) {
            // Just above the water the sand is a mirror, like the water beside it.
            let above = in.height - shore;
            let gloss = 1.0 - smoothstep(0.0, 0.16, above);
            let mirror = (0.02 + 0.98 * pow(1.0 - max(dot(up, to_eye), 0.04), 5.0)) * 0.55;
            let back = reflect(-to_eye, up);
            let sky = mirrored_sky(up, back);
            color = mix(color, sky, mirror * gloss);
            // Retreating water leaves torn streaks of foam, which soon vanish.
            let pixel = distance * g.misc.y / sqrt(max(dot(up, to_eye), 0.02));
            let web = lace(in.still, pixel);
            let left = pull * (1.0 - smoothstep(0.0, 0.13, above)) * smoothstep(0.38, 0.80, web);
            color = mix(color, FOAM * lamps, left * 0.85);
        }
    }

    // Deep in a cave there is none of the sky's air between.
    return vec4f(mix(through_air(color, up, to_eye, distance, in.height), color, dark), keep_far(distance));
}

// What the air between does to the colour of something on the ground:
// mist, the blue of distance, clouds in the way, and the look's grading.
// The same for the ground and for all that stands on it.
fn through_air(seen: vec3f, up: vec3f, to_eye: vec3f, distance: f32, height: f32) -> vec3f {
    var color = seen;
    // Mist lies on the land, wherever that is, and thickens towards the
    // horizon. How much, the air of the place says (`weather::mist`).
    let h0 = max(g.misc.x - g.look[7].w, 0.0) / MIST_HEIGHT;
    let h1 = max(height - g.look[7].w, 0.0) / MIST_HEIGHT;
    let rise = h1 - h0;
    var density = exp(-h0);
    if (abs(rise) > 0.001) { density = (exp(-h0) - exp(-h1)) / rise; }
    let mist = 1.0 - exp(-distance * max(density, 0.0) / 26000.0 * g.look[0].w);
    color = mix(color, haze_color(up, -to_eye), mist * 0.92);

    // Through the air between: far land turns blue, and glows towards a low sun.
    var veil = air_seen(-g.center.xyz, -to_eye, distance, select(5, 2, distance < 1.5e4));
    // From orbit the air keeps its own colours.
    veil.light = mix(told(veil.light, 0.0, -to_eye, up), veil.light, smoothstep(2.0e4, 3.0e5, g.misc.x));
    // From orbit the true veil would bleach the land; half of it is left out,
    // so that the lands keep their colours. The planet's edge keeps all.
    let above = 0.6 * smoothstep(2.0e4, 6.0e5, g.misc.x) * smoothstep(0.15, 0.6, dot(up, to_eye));
    color = color * mix(veil.through, vec3f(1.0), above) + veil.light * (1.0 - above);
    // Clouds between the eye and the ground.
    // (The plume is worked out once, and laid in here or with the rain: a
    // second call would be a second copy of it in the card's program.)
    let plume = smoke(-to_eye, distance);
    let first = under_the_clouds();
    let behind = select(vec4f(0.0), plume, first);
    color = color * smoke_reddens(1.0 - behind.a) + behind.rgb;
    let cloud = clouds(-g.center.xyz, -to_eye, distance);
    // Clouds under the cap of a great column get no sun either.
    color = color * (1.0 - cloud.a) + cloud.rgb * (1.0 - 0.94 * under_the_cap());
    let rain = curtain(-to_eye, distance, select(plume, vec4f(0.0), first));
    color = color * (1.0 - rain.a) + rain.rgb;
    return min(color, vec3f(60.0));
}

// ---- Plants that stand on the ground. See flora.rs.

// Where the patch lies whose plants are being drawn, from the camera.
struct PatchPlace {
    center: vec4f,
};
@group(2) @binding(0) var<uniform> planted: PatchPlace;
// Four pictures of foliage, drawn by flora.rs: red is how light a spot of a
// leaf is, alpha whether there is leaf there at all.
@group(2) @binding(1) var leaves: texture_2d<f32>;
@group(2) @binding(2) var leaves_look: sampler;
// Three pictures of bark, drawn by bark.rs: red is how light a spot is, half
// being the average, green and blue which way it leans around and along the
// trunk, alpha a tone of its own for each ridge or plate.
@group(2) @binding(6) var barks: texture_2d_array<f32>;
@group(2) @binding(7) var barks_look: sampler;

struct Plant {
    // Worked out the same way to the last digit in both passes, so that
    // the second finds exactly the depth that the first left.
    @invariant @builtin(position) clip: vec4f,
    @location(0) rel: vec3f,
    @location(1) part: f32,   // below 0.5: wood; tenths say which bark, the rest how deep. 1 to 2: a solid mass. 3 to 4: a card of foliage. 5 to 6: of blossom. 7 to 8: of a climber. The fraction tells one from the next
    @location(6) on_card: vec2f, // where in the leaf texture
    @location(7) tint: vec3f,    // wood and blossom: its colour, or below zero for the colour of its ground. Foliage: a tint on its cover's colour
    @location(2) hues: vec4f, // warmth, rain, row of the ground table (255: open ground), tint
    @location(3) own: vec3f,  // the place within the plant, one unit tall
    @location(4) @interpolate(flat) across: vec3f, // the plant's own sideways direction, in the world
    @location(5) @interpolate(flat) upward: vec3f, // and its upward one
    @location(8) @interpolate(flat) tall: f32,     // metres
    @location(9) @interpolate(flat) dark: f32,     // 0 under the sky, 1 where in a cave no light comes
};

// The nearest and the second nearest of points strewn one to a cell, as
// distances: small cells between them read as warts, tiles or cobbles.
fn cells(p: vec3f) -> vec2f {
    let q = p - 0.5;
    let home = floor(q);
    var near = vec2f(9.0);
    for (var c = 0u; c < 8u; c++) {
        let cell = home + vec3f(f32(c & 1u), f32((c >> 1u) & 1u), f32(c >> 2u));
        let d = length(cell + 0.5 + (random3(cell + 57.0) - 0.5) * 0.7 - p);
        if (d < near.x) { near = vec2f(d, near.x); } else { near.y = min(near.y, d); }
    }
    return near;
}

// The marks on a fungus, by the numbers of `fruit::marks`: how light a spot
// is (x), and how brightly it shines (y). `round` counts gills about the
// middle; what is finer than a pixel fades into its mean. How each is made in
// nature stands in docs/research/fungi.md, section 10.
fn flesh(part: f32, round: f32, spot: vec3f, tall: f32) -> vec2f {
    let kind = i32(clamp(floor((part - 0.5) * 25.0), 0.0, 9.0));
    let out = clamp(((part - 0.5) * 25.0 - f32(kind) - 0.05) / 0.9, 0.0, 1.0);
    // Marks are of the fungus's own size: a great one has them larger.
    let own = spot / max(tall, 0.02);
    let uneven = blotches(own * 9.0);
    let seen = 1.0 - smoothstep(0.22, 0.55, fwidth(round));
    let grain = 1.0 - smoothstep(0.05, 0.25, fwidth(own.x) + fwidth(own.y) + fwidth(own.z));
    switch kind {
        case 0: { return vec2f(0.85 + 0.30 * uneven, 1.0); }
        case 1: { // Threads, that waver and part.
            let w = 1.0 - abs(2.0 * fract(round + 0.35 * uneven + 0.12 * sin(out * 9.0)) - 1.0);
            let s = mix(0.5, w, seen);
            return vec2f(0.58 + 0.44 * s + 0.18 * uneven, 0.55 + 0.65 * s);
        }
        case 2: { // Gills; where they part, short ones between; then shorter.
            var g = 1.0 - abs(2.0 * fract(round) - 1.0);
            g = max(g * g, smoothstep(0.38, 0.50, out) * pow(1.0 - abs(2.0 * fract(round + 0.5) - 1.0), 3.0) * 0.9);
            g = max(g, smoothstep(0.70, 0.80, out) * pow(1.0 - abs(2.0 * fract(2.0 * round + 0.5) - 1.0), 4.0) * 0.7);
            let s = mix(0.45, g, seen);
            return vec2f(0.38 + 0.85 * s, (0.20 + 1.15 * s) * (1.15 - 0.35 * out));
        }
        case 3: { // Panels between ribs; near the rim each rib forks.
            let x = abs(2.0 * fract(0.5 * round + 0.04 * (uneven - 0.5)) - 1.0);
            let fork = smoothstep(0.60, 1.0, out);
            let rib = max(smoothstep(0.86 - 0.10 * out, 0.97, x), fork * smoothstep(0.16, 0.04, abs(x - (1.0 - 0.62 * fork))));
            let s = 1.0 - rib * mix(0.3, 1.0, seen);
            return vec2f(0.25 + 0.95 * s, s * (1.45 - 0.85 * out) * (0.80 + 0.40 * uneven));
        }
        case 4: { // Soft veins that fork, and flecks of light.
            let x = 0.5 * round + 0.55 * (uneven - 0.5) * out + 0.10 * sin(out * 13.0 + round);
            var v = pow(1.0 - abs(2.0 * fract(x) - 1.0), 2.0);
            v = max(v, smoothstep(0.35, 0.70, out) * pow(1.0 - abs(2.0 * fract(2.0 * x + 0.5) - 1.0), 2.0) * 0.8);
            let fleck = smoothstep(0.30, 0.12, cells(own * 15.0).x) * grain;
            let s = mix(0.45, v, seen);
            return vec2f(0.70 + 0.45 * s + 0.40 * fleck, (0.55 + 0.45 * s) * (1.10 - 0.55 * out * out) + 1.3 * fleck);
        }
        case 5: { return vec2f(0.82 + 0.36 * uneven, 1.0); }
        case 6: { // Zones, laid on at the rim, unevenly far apart; creased.
            let zone = out * 8.0 + 1.1 * sin(out * 5.0 + 1.7) + 0.9 * (uneven - 0.5) + 0.22 * sin(round * 1.571);
            let z = fract(zone);
            let band = fract(floor(zone) * 0.618 + 0.3);
            let crease = 1.0 - 0.28 * pow(abs(cos(round * 1.571)), 6.0) * smoothstep(0.2, 0.9, out);
            let pale = smoothstep(0.90, 0.97, out);
            return vec2f((0.45 + 0.75 * band) * (0.72 + 0.50 * smoothstep(0.0, 0.7, z)) * crease + 0.75 * pale, 0.7 + band + pale);
        }
        case 7: { // Scraps of a torn skin: close in the middle, wide apart outward.
            let c = cells(own * mix(17.0, 11.0, out));
            let scrap = smoothstep(0.36, 0.26, c.x) * mix(1.0, step(fract(floor(round) * 0.37 + out * 3.0), 0.8), out);
            return vec2f(mix(0.95, 4.2, scrap * (1.0 - 0.3 * out)), 1.0 + scrap);
        }
        case 8: { // Packed cells: a cobble each, dark between, larger outward.
            let c = cells(own * mix(20.0, 9.0, out));
            let seam = smoothstep(0.02, 0.22, c.y - c.x);
            return vec2f(mix(0.75, 0.35 + 0.95 * seam * (1.15 - 0.6 * c.x), max(grain, 0.3)), 0.4 + 0.9 * seam);
        }
        default: { // Cracked by drying: flat tiles, thin dark seams.
            let c = cells(own * 11.0 + 5.0);
            let seam = smoothstep(0.02, 0.09, c.y - c.x);
            return vec2f(mix(0.85, 0.40 + 0.62 * seam + 0.20 * uneven, max(grain, 0.3)), 1.6 - 0.8 * seam);
        }
    }
}

// Moss, lichen and whatever else takes to a damp surface: how much of a
// spot it covers, from 0 to 1, with hard edges. It grows as it does in
// nature: more the wetter the climate and not in hard frost; thickest near
// the ground, where splash and damp reach; on the side away from the sun,
// which is the side towards the nearer pole, and the more so the further
// from the equator; and on upper sides, where water sits. `n` is the
// surface's direction, `up` away from the planet, `above` metres over the
// ground, `spot` a place on the surface in metres, for its patches. Nothing
// here is about trees: rocks are to use the same rule.
fn moss(n: vec3f, up: vec3f, above: f32, spot: vec3f, warmth: f32, rain: f32) -> f32 {
    let damp = smoothstep(0.38, 0.75, rain) * smoothstep(-10.0, 0.0, warmth);
    // The planet turns about its y axis.
    let axis = vec3f(0.0, 1.0, 0.0);
    var poleward = axis - up * up.y;
    poleward = normalize(poleward + vec3f(1.0e-5, 0.0, 0.0)) * sign(up.y);
    let shaded = 0.5 + 0.5 * dot(n, poleward);
    let side = mix(0.5, shaded, smoothstep(0.08, 0.5, abs(up.y)));
    let low = exp(-max(above, 0.0) / 1.3);
    let top = max(dot(n, up), 0.0);
    let grows = damp * (0.9 * low + 0.7 * top + 0.75 * side - 0.45);
    // Patches the size of a hand to an arm, in two sizes.
    let coarse = blotches(spot * 2.3);
    let fine = blotches(spot * 9.0 + 31.0);
    let tuft = blotches(spot * 34.0 + 7.0);
    return step(0.42 * coarse + 0.36 * fine + 0.22 * tuft, grows);
}

// How far the wind moves one corner of a plant, in metres. A plant bends
// from its foot: the higher a corner, the further it goes, and nothing
// slides over the ground. Gusts roll over the land with the weather's own
// wind, and every plant flutters a little by itself. Low plants give way
// altogether, bushes half, the foliage of trees a little; a trunk stands,
// and branches stir only when the wind is strong. See docs/research/grass.md.
fn sway(foot: vec3f, up: vec3f, corner: vec4f, tall: f32, own: f32) -> vec3f {
    // Asked where its crown is. How strongly things bend was judged by the
    // wind ten metres up over open ground: so by how open it stands here.
    let at = clamp(0.7 * abs(corner.y) * tall, 0.8, 12.0);
    let here = wind_at(foot + up * at * sign(corner.y + 0.001));
    let speed = length(here) * mix(1.0, 5.3 / log((at + 0.05) / 0.05), step(0.5, g.airs[3].w));
    var along = here / max(length(here), 0.01);
    if (speed < 0.01) {
        along = normalize(cross(up, vec3f(0.0, 1.0, 0.0)) + vec3f(1.0e-4, 0.0, 0.0));
    }
    let strong = smoothstep(0.0, 18.0, speed);
    // The clock repeats, so everything turns a whole number of times in it.
    let t = g.ticks.x * (6.2831853 / 4096.0);
    // Gusts: waves 64 m and 16 m long that travel downwind. Lengths divide
    // the 1024 m after which places repeat.
    let spot = g.anchor.xyz + foot;
    let heading = sign(along + vec3f(1.0e-4));
    let roll = dot(spot * heading, vec3f(1.0)) * (6.2831853 / 64.0);
    let gust = 0.5 + 0.35 * sin(roll - t * 391.0 + 1.3 * sin(roll * 0.37 + t * 97.0))
        + 0.15 * sin(roll * 4.0 - t * 1103.0 + own);
    let flutter = sin(t * 1630.0 + own * 7.0) * 0.6 + sin(t * 2609.0 + own * 3.0) * 0.4;
    // How readily it gives way: grass wholly, a tall tree hardly.
    var gives = clamp(1.2 / max(tall, 0.1), 0.03, 1.0);
    if (corner.w < 1.0) {
        // Wood, and the flesh of fungi: the trunk stands; what reaches out from it stirs in strong wind.
        gives *= smoothstep(0.03, 0.25, length(corner.xz)) * smoothstep(7.0, 20.0, speed);
    }
    let high = corner.y * corner.y;
    let lean = (0.05 + 0.40 * strong * gust) + flutter * (0.02 + 0.05 * strong);
    let side = cross(up, along);
    let moved = (along * lean + side * flutter * 0.025) * high * tall * gives;
    // What leans over also comes down a little, and does not grow longer.
    return moved - up * dot(moved, moved) / max(2.0 * abs(corner.y) * tall, 0.05);
}

// A point of a plant in the world, with the plant's own directions.
struct PlantPoint {
    rel: vec3f,
    across: vec3f,
    up: vec3f,
};

// The same for the picture and for the maps of shadows, so that a shadow
// sways with what throws it.
fn plant_point(corner: vec4f, place: vec4f, turn: f32, kept: vec2f) -> PlantPoint {
    let foot = planted.center.xyz + place.xyz;
    let up = normalize(foot - g.center.xyz);
    var east = cross(up, vec3f(0.0, 1.0, 0.0));
    if (dot(east, east) < 1.0e-4) {
        east = cross(up, vec3f(1.0, 0.0, 0.0));
    }
    east = normalize(east);
    let north = cross(up, east);
    // Turned about its own axis.
    let x = east * cos(turn) + north * sin(turn);
    let z = cross(x, up);
    // Towards the end of their range plants sink into the ground, where the
    // painted ones take over.
    // Each as far as its kind is drawn: herbs near, bushes further, trees furthest.
    let far = g.ticks.y * kept.x;
    let away = length(foot);
    var grown = 1.0 - smoothstep(0.8 * far, far, away);
    // Low plants are fewer and wider the further off they stand: half of
    // them give up over the outer part of their range, and those that stay
    // spread to fill the room. Nobody can tell them apart from there.
    var wide = 1.0;
    if (kept.x < 0.3) {
        let lot = fract(turn * 0.159155 * 7.0);
        grown = 1.0 - smoothstep(0.8, 1.0, away / (far * mix(0.55, 1.0, lot)));
        wide = mix(1.0, 1.45, smoothstep(0.35, 0.9, away / far));
    }
    if (kept.y > 1.5 && kept.y < 2.5) {
        // The far layer of grass: one wide tuft where near ones stood
        // sixteen to the cell. It grows in as they give up.
        wide = 3.6;
        grown *= smoothstep(0.10, 0.19, away / g.ticks.y);
    }
    let clump = kept.y > 3.5;
    if (clump) {
        // Far wood: each step comes as the one before it goes.
        grown *= smoothstep(0.4 * far, 0.5 * far, away);
        // Told by the ground that it hides from above. Seen aslant a tree hides
        // more, by its height, and these are not as high as they are wide: so they
        // are wider by what is missing, and as much shows through as near by.
        let slant = slant_of(foot, up, 0.6);
        wide = (kept.y - 4.0) * 100.0 * sqrt(aslant(slant, 1.0) / aslant(slant, kept.x));
    }
    // A climber's leaves are there only on a plant that carries one.
    if (corner.w >= 6.5 && kept.y < 0.5) {
        grown = 0.0;
    }
    if (grown < 0.03) {
        // All to one point, or it would be a splinter thinner than a dot, for
        // which nothing between its corners can be told rightly.
        grown = 0.0;
    }
    let tall = place.w * grown;
    // The foot goes a little into the ground, which is not level.
    var rel = foot - up * min(0.25, place.w * 0.08) + (x * corner.x * wide + up * corner.y + z * corner.z * wide) * tall;
    if (kept.y < 2.5) { // (3: stone. No wind bends it.)
        rel += sway(foot, up, corner, place.w, turn) * grown;
    }
    return PlantPoint(rel, x, up);
}

@vertex
fn vs_plant(@location(0) corner: vec4f, @location(1) place: vec4f, @location(2) more: vec4f, @location(5) kept: vec2f, @location(3) on_card: vec2f, @location(4) tint: vec3f, @location(6) stone: vec4f) -> Plant {
    var out: Plant;
    let p = plant_point(corner, place, more.x, kept);
    out.rel = p.rel;
    out.part = corner.w;
    out.on_card = on_card;
    out.tint = select(tint, tint * stone.rgb * stone.rgb, stone.a > 0.5);
    if (corner.w > 0.7 && corner.w < 1.0 && stone.a > 0.5 && stone.a < 0.95) {
        // The skin of a fungus's cap may be of another colour than its
        // flesh: see `dressed` in fruit.rs.
        let hue = stone.rgb * stone.rgb;
        let other = select(hue.gbr, hue.brg, stone.a < 0.78);
        out.tint = tint * mix(hue, other, 0.75);
    }
    // (Whole eighths of darkness come with the rain: see `hollows.rs`.)
    out.dark = clamp(floor(more.z + 0.005) / 8.0, 0.0, 1.0);
    out.hues = vec4f(more.y, max(more.z - floor(more.z + 0.005), 0.0), floor(more.w), fract(more.w));
    out.own = corner.xyz;
    if (kept.y > 3.5) {
        // Far wood: its shape is told as wide as it is high, and is drawn wider;
        // and its colour comes with it, for one shape serves all kinds.
        out.own *= vec3f((kept.y - 4.0) * 100.0, 1.0, (kept.y - 4.0) * 100.0);
        // (The trunks of giants keep that of their bark.)
        out.tint = select(stone.rgb * stone.rgb, tint, corner.w < 0.5);
    }
    out.across = p.across;
    out.upward = p.up;
    out.tall = place.w;
    out.clip = g.view_proj * vec4f(out.rel, 1.0);
    // (Charred is a colour: black bark and black wood, in the sun and the
    // air as all else is. `dark` is not for it: that is for what stands in
    // a cave where no light comes, and is shown without sun or haze.)
    // Where a fire that burns now has gone over it. What is low burns away
    // in a few seconds. A tree is asked for itself (the same rule as
    // `fires.rs` has for its flames, by the same lot): if the flames on the
    // ground reach its lowest branches, fire runs up it, its crown burns for
    // the better part of a minute, and it stands black and bare after; if
    // they do not, it is scorched as high as they stood and keeps its green.
    // (By where its foot is, so that a plant burns whole.)
    let foot = planted.center.xyz + place.xyz;
    let skyward = normalize(foot - g.center.xyz);
    // Nothing is in blossom in the cold season (`cured`).
    if (corner.w >= 5.0 && corner.w < 6.0 && cured(more.y, skyward) > 0.5) {
        out.clip = vec4f(2.0, 2.0, 2.0, 1.0);
    }
    let fire = burning_at(foot, skyward);
    if (fire.black > 0.0) {
        let lot = fract(place.w * 13.7);
        if (kept.y > 3.5) {
            out.tint *= 0.07;
        } else if (place.w < 2.5) {
            if (fire.since > 2.0 + 9.0 * fract(lot * 7.9)) {
                out.clip = vec4f(2.0, 2.0, 2.0, 1.0);
            } else {
                out.tint *= 0.25;
            }
        } else {
            let high = dot(out.rel - foot, skyward);
            // (What fire has to climb by on its kind: where its branches
            // begin, and how readily its crown takes fire. `fires::ladder`.)
            let begin = select(0.25, stone.r, stone.r > 0.0);
            let ready = select(1.0, stone.g, stone.g > 0.0);
            let branches = place.w * begin * (0.8 + 0.4 * lot);
            if (fire.climbs * ready > branches) {
                let since = fire.since - 8.0 * fract(lot * 5.3);
                let climbed = place.w / 2.5;
                let lasts = climbed + 25.0 + 50.0 * fract(lot * 3.1);
                if (since > lasts) {
                    out.tint *= 0.07;
                    // Its leaves are gone.
                    if (corner.w >= 2.5) { out.clip = vec4f(2.0, 2.0, 2.0, 1.0); }
                } else if (since > 0.0 && high < since * 2.5) {
                    out.tint = vec3f(1.0, 0.33, 0.05) * (0.5 + 0.5 * (1.0 - since / lasts));
                }
            } else if (high < fire.flame * 1.2) {
                out.tint *= 0.07;
            }
        }
    }
    return out;
}

// The first pass over plants: only where they are. A card is not there
// between its leaves. Nothing is coloured.
@fragment
fn fs_plant_outline(in: Plant) -> @location(0) vec4f {
    if (in.part >= 2.5 && textureSample(leaves, leaves_look, in.on_card).a < 0.5) {
        discard;
    }
    return vec4f(0.0);
}

// The second pass: colours, for the pixels where a plant is the nearest
// thing. The first pass has cut the holes, so nothing is thrown away here
// and the card can skip hidden pixels before any of this is worked out.
@fragment
fn fs_plant(in: Plant) -> @location(0) vec4f {
    let up = normalize(in.rel - g.center.xyz);
    let distance = length(in.rel);
    let to_eye = -in.rel / max(distance, 1e-3);
    let sun = g.sun.xyz;
    daylight = sun_share(in.rel);
    let day = smoothstep(-0.12, 0.25, dot(up, sun));
    let height = length(in.rel - g.center.xyz) - g.center.w;
    let clear = cloud_light(in.rel - g.center.xyz, up, height);
    // A card shows a picture of leaves.
    let card = in.part >= 2.5;
    let leaf = textureSample(leaves, leaves_look, in.on_card);
    // Flat faces, as cut: each takes the light as a whole. The face's
    // direction is found within the plant, where numbers are small and
    // exact, and then turned into the world.
    let sideways = cross(in.across, in.upward);
    let within = facet(in.own, vec3f(0.0, 1.0, 0.0));
    var n = normalize(in.across * within.x + in.upward * within.y + sideways * within.z);
    if (dot(n, to_eye) < 0.0) {
        n = -n;
    }
    // Bark: the picture is read here, before the ways part, and used on wood.
    let skin = clamp(i32(floor(in.part * 10.0)), 0, 3);
    let bark = textureSample(barks, barks_look, in.on_card, max(skin - 1, 0));
    let deep = clamp((fract(in.part * 10.0) - 0.05) / 0.85, 0.0, 1.0);
    // The marks of a fungus likewise.
    let f = flesh(in.part, in.on_card.x, in.own * in.tall, in.tall);
    // Which way the picture lies on the trunk, from how it changes here.
    let along_x = dpdx(in.rel);
    let along_y = dpdy(in.rel);
    let card_x = dpdx(in.on_card);
    let card_y = dpdy(in.on_card);
    // A plant of open ground has no row of the table.
    let open = in.hues.z > 200.0;
    // Reads: layers.
    // Rounded: blended between corners, 14 may arrive as 13.9999.
    let l = tables.layers[u32(select(round(in.hues.z), 0.0, open))];
    let warmth = in.hues.x;
    let floor_tone = mix(sward(warmth, in.hues.y, in.upward), vec3f(0.150, 0.125, 0.095), min(in.dark * 4.0, 1.0));
    var c: vec3f;
    var wrap = 0.0;
    var through = vec3f(0.0);
    var shines = vec3f(0.0);
    if (in.part < 0.5) {
        // Wood, in its kind's own colour, or the stem of something that
        // takes the colour of its ground.
        c = in.tint;
        if (in.tint.r < 0.0) {
            c = ink(l.ground, warmth) * 1.9;
        }
        c = akin(c, floor_tone, 0.3);
        if (skin > 0 && in.part < 0.5) {
            // Its ridges and furrows: in how light a spot is, and in how it
            // faces the light, so that a low sun rakes over them.
            c *= mix(1.0, bark.r * 2.0, 0.35 + 0.65 * deep);
            // No two ridges are quite the same grey or the same brown.
            c *= mix(vec3f(1.0), mix(vec3f(0.86, 0.92, 1.04), vec3f(1.16, 1.06, 0.92), bark.a), 0.35 + 0.45 * deep);
            let turned = card_x.x * card_y.y - card_x.y * card_y.x;
            if (abs(turned) > 1.0e-12) {
                let around = (along_x * card_y.y - along_y * card_x.y) * sign(turned);
                let upwards = (along_y * card_x.x - along_x * card_y.x) * sign(turned);
                let lean = normalize(around + n * 1.0e-9) * (bark.g - 0.5) + normalize(upwards + n * 1.0e-9) * (bark.b - 0.5);
                n = normalize(n - lean * (0.6 + 2.6 * deep));
            }
        }
        // Darker towards the foot, where little light gets.
        c *= mix(0.75, 1.1, smoothstep(0.0, 0.5, in.own.y));
        if (in.tint.r >= 0.0) {
            // Moss, in the green of the ground of its climate.
            // (Loose stone has no bark. It is moved about and rained clean:
            // moss keeps to its top and its shaded side.)
            let loose = f32(skin == 0);
            let mossy = moss(n, up, in.own.y * in.tall + 1.6 * loose, in.own * in.tall + 3.0 * in.hues.w * loose, warmth, in.hues.y - 0.10 * loose) * step(in.dark, 0.01);
            c = mix(c, sward(warmth, 0.8, vec3f(0.0)) * vec3f(0.95, 1.18, 0.58), mossy);
            if (skin == 0 && distance < 400.0) {
                c = painted(akin(c, floor_tone, 0.25), dab_on(in.own * in.tall + in.hues.w * 37.0, within, grain(distance, dot(n, to_eye)), DAB), in.hues.y, 0.46);
            }
        }
    } else if (in.part < 1.0) {
        // The flesh of a fungus: its own colour, and its marks.
        // By full day those that shine are bland and tan, as the brightest
        // of the real ones is; their colour comes with the dusk.
        let coloured = max(1.0 - 0.60 * smoothstep(0.0, 0.35, dot(up, sun)) * (1.0 - in.dark), step(in.on_card.y, 0.001));
        let bland = weight(in.tint) * vec3f(1.45, 1.02, 0.66);
        c = akin(mix(bland, in.tint, coloured) * f.x, floor_tone, 0.12) * mix(0.70, 1.08, smoothstep(0.0, 0.35, in.own.y));
        shines = in.tint * in.on_card.y * f.y;
        wrap = 0.30;
    } else {
        // Foliage, in the colour its cover has from far; no two sprays and
        // no two plants quite alike, and darker inside the crown.
        // Where a cover's figures are its plants, they give the colour;
        // elsewhere its ground does. Plants of open ground and climbers
        // take the open ground's own colour, so that the floor does not
        // change colour where they end.
        var leaf_ink = ink(l.ground, warmth);
        if (l.pattern == 2u) {
            leaf_ink = ink(l.figure, warmth);
        }
        c = akin(leaf_ink * in.tint, floor_tone, l.kin);
        let crystal = in.part >= 2.0 && in.part < 2.5;
        if (crystal) {
            // Clear stone keeps its own colour; what it stands on only
            // shines up into its foot.
            // Milky and stained where it left the rock, clear only towards
            // its tip, and flawed: no two parts are equally bright.
            let own = leaf_ink * in.tint;
            let grey = dot(own, vec3f(0.3, 0.5, 0.2));
            let clear = smoothstep(0.05, 0.75, in.own.y);
            let stained = akin(mix(vec3f(grey), own, 0.45) * 0.42, floor_tone, 0.45);
            c = mix(stained, own * 0.78, clear) * (0.82 + 0.36 * blotches(in.own * in.tall * 3.0 + in.hues.w * 40.0));
        }
        if (crystal && in.dark > 0.01) {
            // In caves it is gypsum or its like, that no rain has clouded:
            // pale, milky in its foot, with a few veils in it.
            let veils = blotches(in.own * in.tall * vec3f(2.0, 0.7, 2.0) + in.hues.w * 40.0);
            c = in.tint * mix(vec3f(0.17, 0.155, 0.13), vec3f(0.33, 0.36, 0.38), smoothstep(0.0, 0.45, in.own.y)) * (0.62 + 0.7 * veils);
        } else if (open || in.part >= 6.5) {
            c = floor_tone * in.tint;
        }
        if (in.part >= 4.5 && in.part < 6.5) {
            // Blossom keeps its own colour, a little of the ground's in it.
            c = akin(in.tint * 0.68, floor_tone, 0.15);
        }
        c *= (0.80 + 0.40 * fract(in.part)) * (0.86 + 0.28 * in.hues.w) * mix(0.72, 1.12, clamp(in.own.y, 0.0, 1.0));
        wrap = 0.35;
        let low = in.tall < 3.0 && in.part < 6.5;
        if (low) {
            // Low plants are the cover that the ground is painted with, and
            // are to look it: as bright as the paint, seen from the side as
            // from above. Measured against the painted ground on pictures.
            c *= 0.80 / mix(0.72, 1.12, in.own.y) * mix(0.90, 1.04, in.own.y);
        }
        if (card) {
            c *= 0.55 + 0.75 * leaf.r;
            // A crown takes the light as one body: a spray is lit by where
            // in the crown it hangs more than by how it happens to lie.
            let from_heart = in.own - vec3f(0.0, 0.72, 0.0);
            let body = normalize(in.across * from_heart.x + in.upward * from_heart.y + sideways * from_heart.z);
            // Light from behind comes through the leaves, yellower.
            through = max(dot(-n, sun), 0.0) * 0.6 * vec3f(1.30, 1.00, 0.50);
            n = normalize(mix(n, body, 0.65));
            wrap = 0.5;
            if (low) {
                // Low plants take the light as the ground they cover does.
                n = normalize(mix(n, up, 0.85));
                wrap = 0.12;
                // And little light comes through them: against the sun a
                // meadow would turn yellow where the paint stays green.
                through *= 0.3;
            } else if (in.part >= 6.5) {
                // A climber is no part of the crown: it takes the light as
                // the trunk it covers.
                n = normalize(mix(in.across * within.x + in.upward * within.y + sideways * within.z, up, 0.5));
                if (dot(n, to_eye) < 0.0) {
                    n = reflect(n, up) * -1.0;
                }
            }
        }
    }
    // Of squares like everything else, only finer, and its own: they go with
    // it when the wind moves it.
    let across_it = grain(distance, dot(n, to_eye));
    if (in.tall > 0.0 && across_it < 1.5 && !(in.part < 0.5 && skin == 0 && in.tint.r >= 0.0)) {
        let mark = dab_on(in.own * in.tall + in.hues.w * 37.0, within, across_it, DAB);
        c = painted(c, mark, in.hues.y, select(0.75, 0.55, in.part > 0.5));
    }
    // Snow on it, or wet: see falling.wgsl.
    let caught = on_plant(c, in.rel, n, up, fract(in.part * 7.3) * 0.4 + leaf.r * 0.25 + in.hues.w * 0.35, in.part > 0.5);
    c = select(caught.rgb, c, in.dark > 0.01);
    through *= 1.0 - caught.a;
    var light = shaded(lamps_at(up, clear), in.rel, height_of(in.rel), n, card, in.tall < 3.0);
    let lit = 1.0 - in.dark;
    light.sun *= lit * lit;
    light.moon *= lit * lit;
    light.base *= lit * lit;
    through *= light.sun;
    // An edge against the light glows: it parts dark from dark.
    let edge = pow(1.0 - max(dot(n, to_eye), 0.0), 3.0) * 0.35;
    // Leaves let light around their edges; wood does not.
    let lamps = light.sun * max((dot(n, sun) + wrap) / (1.0 + wrap), 0.0) + through
        + light.moon * max((dot(n, g.moon.xyz) + wrap) / (1.0 + wrap), 0.0)
        + light.base * (1.0 + 0.6 * max(dot(n, up), 0.0))
        + (light.sun * max(-dot(to_eye, sun), 0.0) + light.moon * max(-dot(to_eye, g.moon.xyz), 0.0)) * edge
        + lamp_light(in.rel, n, 0.4);
    var color = c * lamps;
    if (in.part >= 2.0 && in.part < 2.5) {
        // A crystal: light goes in at one face and comes out at another, so
        // it is never quite dark, and brightest against the sun and towards
        // its thin end. Its faces are smooth: they mirror the sky and flash.
        let inside = (light.sun * (0.20 + 0.55 * pow(max(-dot(to_eye, sun), 0.0), 2.0)) + light.base * 0.35) * (0.45 + 0.75 * in.own.y);
        color = c * (lamps * 0.72 + inside);
        let pixel = distance * g.misc.y;
        let mirrored = mix(mirrored_sky(up, reflect(-to_eye, n)), lamp_light(in.rel, n, 0.8) * 0.5, min(in.dark * 2.0, 1.0));
        color = mix(color, mirrored, mirrors(n, to_eye, 0.002) * 0.85 + 0.03);
        color += light.sun * vec3f(1.0, 0.97, 0.92) * min(glitter(n, to_eye, sun, 0.004), 6.0) * 0.5 * (1.0 - smoothstep(0.2, 1.0, pixel));
    }
    if (in.part > 0.5 && in.part < 1.0) {
        // Fungi shine only where there is little light: from dusk, and in
        // caves. In deep shade by day no more than a trace.
        let open_sun = weigh(lamps_at(up, clear).sun);
        let sunlit = clamp(weigh(light.sun) / max(open_sun, 1.0e-4), 0.0, 1.0);
        let day_here = smoothstep(-0.05, 0.26, dot(up, sun)) * lit;
        color += shines * (1.0 - day_here * mix(0.80, 1.0, sunlit)) * 1.35;
    }
    if (!open && l.glow.w > 0.0 && in.part > 1.0 && in.part < 2.5) {
        // Of a cover that glows, the plants do too: from beneath, and more in the dark.
        let dark = 1.0 - smoothstep(-0.05, 0.30, dot(up, sun)) * 0.9;
        color += l.glow.rgb * dark * mix(0.16, 1.0, 1.0 - smoothstep(-0.6, 0.3, dot(n, up)));
    }
    if (in.dark > 0.01) {
        // What stands in the haze of the deep goes into it as the rock does.
        let deep = g.drifts[1].w;
        color += c * deep_hue(in.rel) * deep * 0.45;
        if (in.part >= 2.0 && in.part < 2.5) {
            // Clear stone: the light of the haze behind it comes through,
            // bent, and most by its edges and its thin end.
            let bent = normalize(-to_eye - n * 0.45);
            let rim = 0.25 + 0.75 * pow(1.0 - max(dot(n, to_eye), 0.0), 2.0);
            color += deep_air(bent * 110.0, deep) * (0.6 + 1.4 * c) * rim * (0.35 + 0.65 * in.own.y);
        }
        color = deep_haze(color, in.rel, distance, deep);
    }
    return vec4f(mix(through_air(color, up, to_eye, distance, height), color, in.dark), keep_far(distance));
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

fn stars(dir: vec3f, pixel: f32) -> vec3f {
    let grid = dir * 90.0;
    let cell = floor(grid);
    let r = random3(cell + 200.0);
    if (r.x < 0.982) { return vec3f(0.0); }
    let star = normalize(cell + 0.25 + 0.5 * r.yzx);
    // At least a pixel wide, so that stars do not flicker as the camera turns.
    let size = clamp(0.0006, pixel * 0.4, pixel * 1.8);
    let away = length(dir - star) / size;
    let bright = pow(fract(r.y * 7.31), 7.0) * 0.9 + 0.04;
    return mix(vec3f(0.80, 0.88, 1.0), vec3f(1.0, 0.84, 0.66), r.z) * bright * exp(-away * away);
}

@fragment
fn fs_sky(in: SkyOut) -> @location(0) vec4f {
    let c = g.center.xyz;
    let sharp = normalize(in.dir);
    if (g.drifts[2].w > 0.0) {
        return vec4f(under_the_roof(sharp, g.misc.y), 0.0);
    }
    if (g.drowned.x > 0.0) {
        return vec4f(murk(sharp, g.drifts[1].w), 0.0);
    }
    if (g.drifts[1].w > 0.0) {
        // Deep down there is no sky: what is too far to be seen is haze.
        return vec4f(deep_air(sharp * 160.0, g.drifts[1].w), 0.0);
    }
    let pixel = fwidth(in.dir.x) + fwidth(in.dir.y);
    // Of the same squares as the land. Not from orbit, where there is no dome.
    let dome = sky_dab(sharp, normalize(-c));
    let on_ground = g.misc.x < 3.0e4;
    let dir = select(sharp, dome.dir, on_ground);
    daylight = sun_share(vec3f(0.0));
    let body = moons_seen(dir, pixel); // see moons.wgsl
    // The stars stand still while the planet turns under them.
    // (Stars are finer than any square and would be lost between them.)
    let starry = vec3f(sharp.x * g.misc.z + sharp.z * g.misc.w, sharp.y, sharp.z * g.misc.z - sharp.x * g.misc.w);
    let space = (stars(starry, pixel) + storybook(starry, pixel) + debris(sharp, pixel) + vec3f(0.0022, 0.0020, 0.0042)) * (1.0 - body.a);
    // By day, the lit air outshines the stars, and the moon turns pale.
    let here = normalize(-c);
    let lit = min(1.45 * smoothstep(-0.20, 0.10, dot(here, g.sun.xyz)) * exp(-max(g.misc.x, 0.0) / 42000.0) * smoothstep(0.0, 0.2, daylight), 1.0) * (1.0 - g.body.x);
    let glare = sun_seen(dir, pixel, body.a, lit); // see sun.wgsl
    let seen = space * (1.0 - lit) + body.rgb * (1.0 - 0.4 * lit) + glare;
    // A look may keep the sky pale on high ground: it is then worked out for an
    // eye nearer the sea. Above 20 km that ends.
    let high = max(g.misc.x, 0.0);
    let sunk = high * g.look[4].w * (1.0 - smoothstep(8.0e3, 2.0e4, high));
    var veil = air_seen(-c - normalize(-c) * sunk, dir, 1.0e9, SKY_STEPS);
    let lift = dot(dir, here);
    let inside = 1.0 - smoothstep(2.0e4, 3.0e5, g.misc.x);
    veil.light = mix(veil.light, told(veil.light, lift, dir, here) + (night_glow(lift, here) - g.look[4].rgb) * (1.0 - 0.8 * body.a), inside);
    var color = seen * veil.through + veil.light;
    // Clouds against the sky.
    let plume = smoke(dir, 1.0e9);
    let first = under_the_clouds();
    let behind = select(vec4f(0.0), plume, first);
    color = color * smoke_reddens(1.0 - behind.a) + behind.rgb;
    let cloud = clouds(-c, dir, 1.0e9);
    // Clouds under the cap of a great column get no sun either.
    color = color * (1.0 - cloud.a) + cloud.rgb * (1.0 - 0.94 * under_the_cap());
    if (on_ground) {
        // Laid on with the same brush: clouds thickly, clear air thinly, and
        // next to nothing where the sun itself burns.
        let burns = smoothstep(3.0, 12.0, weigh(color));
        color = painted(color, dome.dab, 0.0, mix(0.13, 0.42, cloud.a) * (1.0 - burns));
    }
    let rain = curtain(dir, 6.0e4, select(plume, vec4f(0.0), first)); // see falling.wgsl
    color = color * (1.0 - rain.a) + rain.rgb;
    return vec4f(min(color, vec3f(60.0)), 0.0);
}
