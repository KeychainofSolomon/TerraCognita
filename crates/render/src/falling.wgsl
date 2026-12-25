// What falls from the clouds: rain, snow, and lightning. Joined to `planet.wgsl`.
//
// Where it falls is not decided here: the weather map says how hard, in its
// last channel (see weather.wgsl). Whether it is rain or snow follows from how
// warm it is at the camera. The same rain is told at three distances: single
// drops near the eye, a grey curtain further off, and wet ground below.

const RAIN_FALLS = 9.0;  // m/s, on Earth: see `world_falls` in gravity.wgsl
const SNOW_FALLS = 1.3;
const RAIN_CLOUD = 3000.0; // rain falls from about this height

// How hard it falls over a place, from 0 to 1. Within a wet region it falls in
// showers some kilometres wide; in the heart of a storm everywhere.
fn falls_at(up: vec3f) -> f32 {
    if (g.fall.x <= 0.0) { return 0.0; }
    let much = weather_read(up).w;
    if (much <= 0.0) { return 0.0; }
    let p = up * (g.center.w / 7000.0) + g.heights.y * 90.0;
    let shower = smoothstep(0.38, 0.66, blotches(p) * 0.7 + blotches(p * 2.7 + 9.0) * 0.3);
    return clamp(much * mix(shower, 1.0, smoothstep(0.55, 0.95, much)) * g.fall.x, 0.0, 1.0);
}

// 0 for rain, 1 for snow, between them for sleet.
fn snowy() -> f32 {
    return 1.0 - smoothstep(-0.5, 2.0, g.fall.z);
}

// Light on what falls: from the whole sky, dimmed by the clouds above it.
fn grey_light(up: vec3f, dir: vec3f) -> vec3f {
    let day = day_at(dot(up, g.sun.xyz));
    let low = 1.0 - smoothstep(-0.10, 0.05, dot(up, g.sun.xyz));
    return (g.look[0].rgb * day.sun * 0.030 + day.sky * 0.26) * daylight
        + g.look[4].rgb * 1.5 + g.look[1].rgb * g.moon.w * 0.06 * low;
}

// Rain and snow along a line of sight, as a curtain: its light, already
// weighed, and how much it hides.
fn curtain(dir: vec3f, reach: f32) -> vec4f {
    if (g.fall.x <= 0.0 || g.misc.x > 9000.0) { return vec4f(0.0); }
    let from_center = -g.center.xyz;
    // Steps that grow with distance.
    var before = 0.0;
    var thick = 0.0;
    for (var i = 0; i < 6; i++) {
        let after = min(320.0 * pow(2.35, f32(i)), reach);
        if (after <= before) { break; }
        let p = from_center + dir * (before + after) * 0.5;
        let far = length(p);
        // Rain hangs from the clouds; above them there is none.
        let below = 1.0 - smoothstep(RAIN_CLOUD * 0.75, RAIN_CLOUD * 1.25, far - g.center.w);
        if (below > 0.0) { thick += falls_at(p / far) * below * (after - before); }
        before = after;
    }
    let hides = (1.0 - exp(-thick / mix(6500.0, 1500.0, snowy()))) * 0.94;
    if (hides <= 0.0) { return vec4f(0.0); }
    let up = normalize(from_center);
    return vec4f(grey_light(up, dir) * mix(1.0, 1.35, snowy()) * hides, hides);
}

// Ground where it rains: dark and wet, with puddles that mirror the sky.
// Where it snows, a thin cover on what is flat.
fn wet_ground(land: vec3f, rel: vec3f, still: vec3f, up: vec3f, flat: f32) -> vec3f {
    let falls = falls_at(up);
    if (falls <= 0.0) { return land; }
    // Under trees it stays drier, and little snow comes down.
    let open = overhead(rel, 4);
    let wet = smoothstep(0.02, 0.30, falls) * (1.0 - snowy()) * mix(0.45, 1.0, open);
    let lies = smoothstep(0.42, 0.62, falls * 0.95 + ground_blotches(still, 0.5) * 0.35) * snowy() * mix(0.15, 1.0, open);
    return mix(land * (1.0 - 0.42 * wet), vec3f(0.62, 0.66, 0.70), lies * (0.25 + 0.75 * flat) * 0.92);
}

fn puddles(color: vec3f, rel: vec3f, still: vec3f, up: vec3f, to_eye: vec3f, flat: f32, distance: f32) -> vec3f {
    let falls = falls_at(up);
    if (falls <= 0.0 || distance > 400.0) { return color; }
    let wet = smoothstep(0.10, 0.45, falls) * (1.0 - snowy());
    let lies = ground_blotches(still, 0.25) * 0.65 + ground_blotches(still + 7.0, 1.0) * 0.35;
    let pool = smoothstep(0.60, 0.66, lies) * flat * wet * (1.0 - smoothstep(150.0, 400.0, distance));
    if (pool <= 0.0) { return color; }
    // Rings where drops strike: one cell of ground, one ring at a time.
    let place = (g.anchor.xyz + still) * 4.0;
    let cell = floor(place);
    let r = random3(cell + 40.0);
    let age = fract(g.ticks.x * (1.2 + r.x) + r.y);
    let away = length(place - cell - 0.5);
    let ring = smoothstep(0.10, 0.0, abs(away - age * 0.55)) * (1.0 - age) * (1.0 - smoothstep(12.0, 40.0, distance));
    let slant = max(dot(up, to_eye), 0.04);
    let mirror = 0.08 + 0.80 * pow(1.0 - slant, 4.0);
    // Under trees a puddle mirrors leaves, not sky.
    let open = overhead(rel, 6);
    let seen = grey_light(up, to_eye) * (1.3 + 1.2 * ring) * mix(0.16, 1.0, open * open);
    return mix(color, mix(color * 0.55, seen, mirror), pool);
}

// A plant's colour in the weather: dark when wet, white where snow finds hold.
// `own`, 0 to 1, differs from spray to spray, so that snow comes in patches and
// no two plants whiten at the same moment. a: how much of it is under snow,
// where no light comes through.
fn on_plant(c: vec3f, rel: vec3f, n: vec3f, up: vec3f, own: f32, leafy: bool) -> vec4f {
    let falls = falls_at(up);
    if (falls <= 0.0) { return vec4f(c, 0.0); }
    let snow = snowy();
    let open = overhead(rel, 3);
    let wet = smoothstep(0.02, 0.30, falls) * (1.0 - snow) * mix(0.3, 1.0, open);
    // On what faces the sky; leaves hold it on more of a slope than wood.
    let faces = dot(n, up);
    let hold = smoothstep(select(0.30, -0.10, leafy), select(0.75, 0.70, leafy), faces);
    let lies = smoothstep(own * 0.55, own * 0.55 + 0.28, falls * hold * mix(0.25, 1.0, open)) * snow;
    return vec4f(mix(c * (1.0 - 0.28 * wet), vec3f(0.62, 0.66, 0.70), lies * 0.88), lies);
}

// Whether plants hang over a place.
fn covered(rel: vec3f) -> bool {
    let at = on_map(2, rel);
    if (shades.which.y <= 0.0 || max(abs(at.x - 0.5), abs(at.y - 0.5)) > 0.49) { return false; }
    return textureSampleCompareLevel(plant_maps, plant_test, at.xy, 2, at.z) < 0.5;
}

// ---- Drops and flakes near the eye.

const FULL_TURN = 6.2831853;

struct Drop {
    @builtin(position) clip: vec4f,
    @location(0) at: vec2f,
    @location(1) color: vec4f,
    @location(2) @interpolate(flat) snow: f32,
    @location(3) @interpolate(flat) own: vec4f, // four numbers that are this flake's alone
    @location(4) @interpolate(flat) middle: vec3f, // where it is, from the camera
};

// Two triangles for each. They fill a box around the eye that repeats: what
// leaves it on one side comes back on the other. Half fill a small box densely,
// half a wide one.
@vertex
fn vs_drop(@builtin(vertex_index) corner: u32, @builtin(instance_index) i: u32) -> Drop {
    var out: Drop;
    out.clip = vec4f(2.0, 2.0, 2.0, 1.0); // out of the picture
    let up = normalize(-g.center.xyz);
    let falls = falls_at(up) * (1.0 - smoothstep(RAIN_CLOUD * 0.8, RAIN_CLOUD * 1.2, g.misc.x));
    let r = random3(vec3f(f32(i % 97u), f32(i / 97u), 5.0));
    let more = random3(vec3f(f32(i / 89u), f32(i % 89u), 23.0));
    if (more.x > sqrt(falls) * 1.05 || falls <= 0.0) { return out; }
    let snow = step(more.y, snowy());
    let box = select(16.0, 64.0, i % 5u > 2u);
    let speed = world_falls(mix(RAIN_FALLS, SNOW_FALLS, snow)) * (0.8 + 0.4 * more.z);
    // All this in the frame that stands still on the planet, so that walking
    // moves the eye through the rain and does not drag the rain along.
    var p = r * box - up * (speed * g.ticks.x) - g.anchor.xyz;
    p = (fract(p / box + 0.5) - 0.5) * box;
    // Wind: further along the lower it has come. Told by height and not by
    // time, so that a change of wind bends the paths and makes nothing jump.
    let wind = g.breeze.xyz * mix(0.75, 0.9, snow);
    let high = dot(p, up);
    p += wind * clamp(-high / speed, -14.0, 14.0);
    if (snow > 0.5) {
        let sway = g.ticks.x * 1.7 + r.x * 40.0;
        p += (g.cam_x.xyz * sin(sway) + g.cam_z.xyz * cos(sway * 0.8)) * 0.10;
    }
    let far = length(p);
    // Gone before the edge of the box, and none in the eye itself.
    let shows = (1.0 - smoothstep(0.36, 0.50, far / box)) * smoothstep(0.5, mix(1.5, 1.9, snow), far);
    if (shows <= 0.0) { return out; }
    let to_eye = -p / far;
    let pixel = far * g.misc.y;
    let along = normalize(wind - up * speed);
    var side = normalize(cross(along, to_eye));
    // At least about a pixel wide; the wider that makes it, the fainter.
    let real = mix(0.006, 0.030 + 0.022 * (1.0 - smoothstep(2.0, 6.0, far)), snow) * (0.7 + 0.6 * r.y);
    let half_wide = max(real, pixel * mix(0.42, 0.62, snow));
    var length_axis = along * mix(0.22 + 0.012 * box, 0.0, snow);
    if (snow > 0.5) {
        // Flakes are dots that face the eye.
        // They turn and tumble as they come: seen aslant, a flake is narrower.
        let turn = r.z * FULL_TURN + g.ticks.x * (more.z - 0.5) * 2.4;
        let level = normalize(cross(up, to_eye));
        let steep = cross(to_eye, level);
        side = level * cos(turn) + steep * sin(turn);
        length_axis = (steep * cos(turn) - level * sin(turn)) * half_wide
            * (0.55 + 0.45 * abs(cos(g.ticks.x * (0.6 + more.y) + r.x * FULL_TURN)));
    }
    let corners = array<vec2f, 6>(
        vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0),
        vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0),
    );
    let c = corners[corner];
    daylight = sun_share(vec3f(0.0));
    out.clip = g.view_proj * vec4f(p + side * half_wide * c.x + length_axis * c.y, 1.0);
    out.at = c;
    let faint = clamp(sqrt(real / half_wide) * 1.5, 0.25, 1.0);
    out.color = vec4f(grey_light(up, -to_eye) * mix(2.3, 3.6, snow), shows * faint * mix(0.42, 0.95, snow));
    out.snow = snow;
    let last = random3(vec3f(f32(i % 83u), f32(i / 83u), 61.0));
    out.own = vec4f(last, more.z);
    out.middle = p;
    return out;
}

// A snow crystal: one arm with three pairs of twigs around a small plate,
// mirrored and turned six times. Where the twigs stand, how long they are and
// how wide the plate is come from four numbers, so no two are alike.
fn crystal(at: vec2f, own: vec4f) -> f32 {
    let r = length(at);
    // Sixths of a turn, each folded in half: x along the arm, y beside it.
    let sixth = FULL_TURN / 6.0;
    let turn = abs(fract(atan2(at.y, at.x) / sixth + 0.5) - 0.5) * sixth;
    let q = r * vec2f(cos(turn), sin(turn));
    var gap = min(max(q.y, q.x - 0.94), q.x - mix(0.10, 0.42, own.x * own.x));
    for (var k = 0; k < 3; k++) {
        let twig = fract(own.yzw * (3.7 + 5.3 * f32(k)) + own.wxy);
        let p = q - vec2f(0.24 + 0.22 * f32(k) + 0.14 * twig.x, 0.0);
        // Twigs leave the arm at sixty degrees, as ice does.
        let along = clamp(dot(p, vec2f(0.5, 0.866)), 0.0, mix(0.06, 0.40, twig.y) * (1.0 - 0.22 * f32(k)));
        gap = min(gap, length(p - along * vec2f(0.5, 0.866)));
    }
    let line = mix(0.045, 0.085, own.y);
    let pixel = fwidth(at.x) + fwidth(at.y);
    return 1.0 - smoothstep(line - 0.5 * pixel, line + 0.5 * pixel, gap);
}

@fragment
fn fs_drop(in: Drop) -> @location(0) vec4f {
    // Nothing falls where something stands overhead: the same map that
    // darkens the ground under trees tells. Through a thin roof fewer come,
    // and what light they catch is dimmer. Asked here and not in `vs_drop`:
    // there Direct3D 12 lost the card over it.
    let open = overhead(in.middle, 6);
    if (covered(in.middle) || in.own.w > 0.12 + open) { discard; }
    // A streak fades towards both ends, a flake towards its rim.
    let streak = 1.0 - in.at.y * in.at.y;
    // Too small to see its arms, it is a soft dot: no wider to the eye than the
    // ice of a crystal, or far flakes would look heavier than near ones. Only
    // where it is about a pixel does it fill its whole square.
    let pixel = fwidth(in.at.x) + fwidth(in.at.y);
    let near = 1.0 - smoothstep(0.30, 0.55, pixel);
    let tiny = smoothstep(0.7, 1.6, pixel);
    let round = (1.0 - smoothstep(0.10, mix(0.62, 1.0, tiny), length(in.at))) * mix(0.75, 1.0, tiny);
    let flake = mix(round, crystal(in.at, in.own), near);
    return vec4f(in.color.rgb * mix(0.20, 1.0, open), in.color.a * mix(streak, flake, in.snow));
}

// ---- Lightning.

const STRIKE_CELL = 8000.0; // metres
const STRIKE_EVERY = 6.0;    // seconds

struct Strike {
    at: vec3f,   // where it meets the ground, from the camera
    up: vec3f,
    light: f32,  // how bright now; 0 if there is none
    r: vec3f,
    first: f32,  // the light of the first stroke alone: only it shows the twigs
    ground: f32, // 1 if it reaches the ground, 0 if it stays in the cloud
    head: vec3f, // where it begins, from the camera: its path runs from here to `at`
    veiled: f32, // 1 if its head lies in cloud, which hides the uppermost part
};

// Lightning is made by ice: soft hail and ice crystals strike each other
// among droplets colder than freezing, between about 0 and 40 degrees below.
// How much of that zone lies inside the cloud over a place, from 0 to 1.
// Rain from a shallow cloud does not flash, however hard it falls.
// (docs/research/lightning.md. The cloud's top is a stand-in: thick cloud
// stands tall, up to the top of the weather.)
fn ice_zone(up: vec3f) -> f32 {
    let base = sheet_height(SHEETS[0].height, g.misc.x);
    let top = mix(base + 1500.0 * world_reach(), world_weather_top(), weather_read(up).y);
    // How fast it cools with height is the world's own.
    let freezing = g.sun_counts.w + max(g.fall.z, 0.0) / world_cools();
    let depth = min(freezing + 40.0 / world_cools(), top) - max(freezing, base);
    return smoothstep(800.0 * world_reach(), 4200.0 * world_reach(), depth);
}

// The lightning of one of the 27 cells around the camera. Which cells flash,
// and when, follows from the cell and the clock alone.
fn strike(i: u32) -> Strike {
    var out: Strike;
    let warm = smoothstep(4.0, 12.0, g.fall.z);
    if (warm <= 0.0 || g.fall.x <= 0.0) { return out; }
    let here = -g.center.xyz;
    // Four to a cell: a flash and its second foot, and the same again for
    // the flashes that only a strong storm adds, half a beat later.
    let n = i % 27u;
    let foot = (i / 27u) % 2u;
    let surge = f32(i / 54u);
    let cell = floor(here / STRIKE_CELL) + vec3f(f32(n % 3u), f32((n / 3u) % 3u), f32(n / 9u)) - 1.0;
    let own = random3(cell + 700.0);
    let time = g.ticks.x / STRIKE_EVERY + own.x + 0.5 * surge;
    let r = random3(cell + 700.0 + vec3f(floor(time) * 0.71, floor(time) * 1.37, 3.0 + 17.0 * surge));
    let age = fract(time) * STRIKE_EVERY;
    if (age > 0.9) { return out; }
    let p = (cell + 0.15 + 0.7 * random3(cell + 900.0 + floor(time) * 0.53 + 29.0 * surge)) * STRIKE_CELL;
    var up = normalize(p);
    // Only cells that the ground runs through.
    if (abs(length(p) - g.center.w) > STRIKE_CELL * 0.5) { return out; }
    let storm = smoothstep(0.62, 0.92, falls_at(up));
    let charged = storm * ice_zone(up);
    // How often a storm flashes goes with its ice and its updraught: where
    // both are great, flashes crowd.
    if (r.x > charged * 0.75 * mix(1.0, smoothstep(0.55, 0.9, charged), surge)) { return out; }
    let more = random3(cell + 300.0 + vec3f(floor(time) * 0.91, 5.0 + 3.0 * surge, floor(time) * 0.37));
    // Strength is spread as currents are: most are modest, a few many times
    // stronger. About a tenth to ten times the middle one.
    let strength = exp((more.y + r.y + r.z - 1.5) * 1.5);
    // Three in four stay in the cloud.
    out.ground = select(0.0, 1.0, more.x < 0.25);
    // A first stroke, and one or two more down the same path. The strongest
    // are one stroke alone.
    let again = age - 0.16 - 0.10 * r.y;
    let third = again - 0.12 - 0.15 * r.z;
    let single = strength > 3.0;
    let first = exp(-age * 14.0) * strength;
    let second = strength * select(0.0, 0.8 * exp(-again * 11.0), again > 0.0 && !single);
    let later = second + strength * select(0.0, 0.6 * exp(-third * 8.0), third > 0.0 && r.z > 0.4 && !single);
    // One in five keeps a current flowing: it stays lit and does not flicker.
    let lasting = select(0.0, 0.22 * strength * exp(-age * 3.5), more.z > 0.8);
    // Half of the flashes with later strokes come to ground in a second
    // place: a later stroke leaves the old path and finds a foot of its own,
    // up to some kilometres off.
    let forked = out.ground > 0.5 && !single && fract(more.x * 37.0) < 0.5;
    var path = r;
    if (foot == 0u) {
        out.first = first;
        out.light = first + lasting + select(later, 0.0, forked);
    } else {
        if (!forked) { return out; }
        out.first = second;
        out.light = later;
        let aside = normalize(cross(up, random3(cell + 40.0 + floor(time)) - 0.5));
        let off = 500.0 + 3800.0 * more.y * more.y;
        up = normalize(up * g.center.w + aside * off);
        path = fract(r + 0.37);
    }
    out.at = up * g.center.w + g.center.xyz;
    out.up = up;
    out.r = path;
    // A storm's flash begins in the cloud above its foot.
    out.head = out.at + up * bolt_top();
    out.veiled = 1.0;
    return out;
}

struct Bolt {
    @builtin(position) clip: vec4f,
    @location(0) at: vec2f,
    @location(1) light: vec3f,
    @location(2) @interpolate(flat) round: f32,
};

const TRUNK = 26u;
// Pieces to a twig, twigs to a bolt, and pieces to the lesser twig that each
// twig bears. A leader forks again and again on its way down, each fork
// thinner and fainter than what bore it.
const TWIG = 7u;
const TWIGS = 9u;
const LESSER = 4u;

// Where its path begins: some way inside the low sheet, which rides up over
// high land. A bolt has no upper end to be seen: it comes out of the cloud,
// and the cloud glows where it does. So the uppermost part fades (`vs_bolt`).
fn bolt_top() -> f32 {
    return sheet_height(SHEETS[0].height, g.misc.x) + 500.0;
}

// A point of the bolt's path, `t` from 0 at the cloud to 1 at the ground.
// The way a flash runs, from its head to its foot.
fn bolt_along(s: Strike) -> vec3f {
    return normalize(s.at - s.head);
}

// How large a flash is against a storm's bolt from cloud to ground: its
// bends and its twigs are as much smaller as it is shorter.
fn bolt_size(s: Strike) -> f32 {
    return length(s.at - s.head) / bolt_top();
}

fn bolt_path(s: Strike, t: f32, twig: f32) -> vec3f {
    // Two directions across the way it runs.
    let along = bolt_along(s);
    let east = normalize(cross(along, vec3f(0.0, 1.0, 0.0)) + vec3f(1.0e-4, 0.0, 0.0));
    let north = cross(east, along);
    let k = t * f32(TRUNK);
    let wide = random3(vec3f(floor(k / 6.0), twig, 60.0) + s.r * 31.0) - 0.5;
    let next = random3(vec3f(floor(k / 6.0) + 1.0, twig, 60.0) + s.r * 31.0) - 0.5;
    let small = random3(vec3f(floor(k), twig, 90.0) + s.r * 57.0) - 0.5;
    let bend = mix(wide, next, fract(k / 6.0)) * 420.0 + small * 95.0;
    return mix(s.head, s.at, t) + (east * bend.x + north * bend.y) * bolt_size(s);
}

// A point of a twig: `step` pieces from where it leaves the trunk. Twigs lean
// away from the trunk and downwards, the way the leader was going; some are
// short, a few run far.
fn twig_point(s: Strike, twig: f32, step: f32) -> vec3f {
    let r = random3(vec3f(twig, 12.0, 4.0) + s.r * 11.0);
    let from_t = 0.08 + 0.80 * (twig + r.x) / f32(TWIGS);
    let root = bolt_path(s, floor(from_t * f32(TRUNK)) / f32(TRUNK), 0.0);
    let long = mix(0.5, 2.4, r.y * r.y);
    let lean = (r - 0.5) * 2.0;
    let along = bolt_along(s);
    let sideways = normalize(lean - along * dot(lean, along) + vec3f(1.0e-3, 0.0, 0.0));
    let kink = (random3(vec3f(step, twig, 71.0) + s.r * 13.0) - 0.5) * 70.0 * min(step, 1.0);
    return root + ((sideways * 62.0 + along * 48.0) * step + kink) * long * bolt_size(s);
}

// How long a twig is, against the usual: as in `twig_point`.
fn twig_long(s: Strike, twig: f32) -> f32 {
    let r = random3(vec3f(twig, 12.0, 4.0) + s.r * 11.0);
    return mix(0.5, 2.4, r.y * r.y);
}

// One instance for each flash: a glow in the cloud, a trunk, its twigs, and
// a lesser twig on each.
@vertex
fn vs_bolt(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> Bolt {
    var out: Bolt;
    out.clip = vec4f(2.0, 2.0, 2.0, 1.0);
    let s = strike(i);
    if (s.light <= 0.0 || g.misc.x > 3.0e4) { return out; }
    let corners = array<vec2f, 6>(
        vec2f(-1.0, 0.0), vec2f(1.0, 0.0), vec2f(1.0, 1.0),
        vec2f(-1.0, 0.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0),
    );
    let c = corners[v % 6u];
    let part = v / 6u;
    // The rain between dims it.
    let far = length(s.at);
    let dimmed = exp(-far / 14000.0);
    // The light is white. What colour reaches the eye is the air's doing,
    // by the same rule that reddens a low sun.
    let seen = mix(s.head, s.at, 0.5);
    let air = air_seen(-g.center.xyz, normalize(seen), length(seen), 3).through;
    if (part == 0u) {
        // The glow in the cloud: higher and wider where the flash stays in it.
        let within = mix(1600.0, -150.0, s.ground);
        let middle = s.head - bolt_along(s) * within;
        let off = g.cam_x.xyz / length(g.cam_x.xyz) * c.x + g.cam_y.xyz / length(g.cam_y.xyz) * (c.y * 2.0 - 1.0);
        out.clip = g.view_proj * vec4f(middle + off * mix(6500.0, 4200.0, s.ground), 1.0);
        out.at = vec2f(c.x, c.y * 2.0 - 1.0);
        // Seen through the cloud it is a soft light, never a white disc.
        out.light = vec3f(0.36, 0.38, 0.46) * air * min(s.light, mix(1.2, 2.5, s.ground)) * mix(0.45, 1.0, s.ground) * dimmed;
        out.round = 1.0;
        return out;
    }
    if (s.ground < 0.5) { return out; }
    var a: vec3f;
    var b: vec3f;
    var thin = 1.0;
    // The part inside the cloud is hidden by it, the more the deeper.
    var hidden = 1.0;
    if (part <= TRUNK) {
        hidden = mix(1.0, smoothstep(0.03, 0.24, (f32(part - 1u) + c.y) / f32(TRUNK)), s.veiled);
        a = bolt_path(s, f32(part - 1u) / f32(TRUNK), 0.0);
        b = bolt_path(s, f32(part) / f32(TRUNK), 0.0);
    } else if (part <= TRUNK + TWIGS * TWIG) {
        // Twigs leave the trunk and lean away from it.
        let k = part - 1u - TRUNK;
        let twig = f32(k / TWIG);
        let step = f32(k % TWIG);
        a = twig_point(s, twig, step);
        b = twig_point(s, twig, step + 1.0);
        thin = (0.50 * (1.0 - step / f32(TWIG)) + 0.1) * mix(0.55, 1.0, twig_long(s, twig) / 2.4);
    } else {
        // Each twig bears a lesser one, part-way along, leaning its own way.
        let k = part - 1u - TRUNK - TWIGS * TWIG;
        let twig = f32(k / LESSER);
        let step = f32(k % LESSER);
        let r = random3(vec3f(twig, 33.0, 8.0) + s.r * 19.0);
        let root = twig_point(s, twig, 2.0 + floor(r.x * 3.0));
        let lean = (r - 0.5) * 2.0;
        let along = bolt_along(s);
        let sideways = normalize(lean - along * dot(lean, along) + vec3f(1.0e-3, 0.0, 0.0));
        let way = (sideways * 44.0 + along * 36.0) * twig_long(s, twig) * 0.7 * bolt_size(s);
        let one = (random3(vec3f(step, twig, 55.0) + s.r * 23.0) - 0.5) * 40.0 * min(step, 1.0);
        let two = (random3(vec3f(step + 1.0, twig, 55.0) + s.r * 23.0) - 0.5) * 40.0;
        a = root + way * step + one * bolt_size(s);
        b = root + way * (step + 1.0) + two * bolt_size(s);
        thin = 0.20 * (1.0 - 0.6 * step / f32(LESSER));
    }
    let mid = mix(a, b, c.y);
    let side = normalize(cross(b - a, mid));
    let wide = max(4.0 * thin, length(mid) * g.misc.y * mix(0.5, 0.8, thin));
    out.clip = g.view_proj * vec4f(mid + side * wide * c.x, 1.0);
    out.at = vec2f(c.x, 0.0);
    // Twigs are the leader's dead ends: the first stroke lights them, the
    // later ones run down the trunk alone.
    let lit = select(s.light, s.first, part > TRUNK);
    out.light = vec3f(10.5, 11.0, 13.0) * air * lit * dimmed * thin * hidden;
    out.round = 0.0;
    return out;
}

@fragment
fn fs_bolt(in: Bolt) -> @location(0) vec4f {
    let glow = pow(max(1.0 - length(in.at), 0.0), 2.0);
    let line = 1.0 - smoothstep(0.3, 1.0, abs(in.at.x));
    return vec4f(in.light * mix(line, glow, in.round), 0.0);
}

// Everything lights up for a moment: what is in the picture is made brighter
// by as much, which keeps its own colours and its darkness.
struct Flash {
    @builtin(position) clip: vec4f,
    @location(0) @interpolate(flat) light: vec3f,
};

// What one flash throws on the land around the camera.
fn flash_of(s: Strike) -> f32 {
    if (s.light <= 0.0) { return 0.0; }
    let far = length(s.at) / 5500.0;
    // What stays in the cloud is hidden by it for the most part.
    return min(s.light, 6.0) * mix(0.35, 1.0, s.ground) / (1.0 + far * far);
}

// The light of every flash there is at this moment. Whatever else makes
// flashes (a volcano's column) adds its own here, and nowhere else.
fn flash_sum() -> f32 {
    var sum = 0.0;
    for (var i = 0u; i < 108u; i++) {
        sum += flash_of(strike(i));
    }
    return sum;
}

@vertex
fn vs_flash(@builtin(vertex_index) v: u32) -> Flash {
    var out: Flash;
    out.clip = vec4f(2.0, 2.0, 2.0, 1.0);
    let sum = flash_sum();
    let high = 1.0 - smoothstep(4.0e3, 1.2e4, g.misc.x);
    if (sum * high < 0.01) { return out; }
    // By day the sun outshines it.
    let night = 1.0 - smoothstep(-0.15, 0.20, dot(normalize(-g.center.xyz), g.sun.xyz));
    out.clip = vec4f(vec2f(f32((v << 1u) & 2u), f32(v & 2u)) * 2.0 - 1.0, 1.0, 1.0);
    out.light = vec3f(0.85, 0.92, 1.20) * sum * high * mix(0.45, 3.2, night);
    return out;
}

@fragment
fn fs_flash(in: Flash) -> @location(0) vec4f {
    return vec4f(in.light, 0.0);
}
