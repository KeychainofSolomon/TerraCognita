// Under the sea: the floor, what lives on it, the surface seen from below,
// and the water between. Joined to `planet.wgsl`, whose routine for painting
// the ground paints the floor too, from the table of the sea floor. See
// sea.rs for the few places where the floor differs from the land.
//
// Light in water: it is swallowed by the metre, red first, then green, and
// blue last. So the same coral is red at 2 m, brown at 10 and black at 60,
// unless a lamp shines on it. Water full of life swallows more of all, most
// of the blue, and looks green.

struct SeaView {
    // x: metres from the eye up to the surface. y: how much lives and drifts
    // in the water, 0 to 1. z: 1 if the lamp may shine.
    eye: vec4f,
};
struct LifePlace {
    center: vec4f,
};
@group(2) @binding(0) var<uniform> under: SeaView;
@group(2) @binding(1) var<uniform> life_place: LifePlace;
// The surfaces of what lives here, grown by sea/skins.rs: red is how light a
// spot is, half being the average; green and blue which way it leans; alpha 0
// where nothing is there, else a tone of its own from a half to 1.
@group(2) @binding(2) var skins: texture_2d_array<f32>;
@group(2) @binding(3) var skins_look: sampler;
// How warm the sea's surface is, the year's mean, over the whole planet
// (sea/heat.rs): across by the turn round the axis, down by the sine of the
// latitude, 0 to 1 for SEA_COLDEST to SEA_WARMEST degrees.
@group(2) @binding(4) var warm_sea: texture_2d<f32>;
@group(2) @binding(5) var warm_sea_look: sampler;

// Degrees at the surface over a place. The same as `Table::at` in sea/heat.rs.
fn sea_warmth(up: vec3f) -> f32 {
    let across = fract(atan2(up.z, up.x) / 6.2831853);
    let down = clamp(up.y * 0.5 + 0.5, 0.0, 1.0);
    let read = textureSampleLevel(warm_sea, warm_sea_look, vec2f(across, down), 0.0).r;
    return SEA_COLDEST + read * (SEA_WARMEST - SEA_COLDEST);
}

// Warmth of the water at a depth. The same as `warmth` in sea/mod.rs.
fn water_warmth(air: f32, depth: f32) -> f32 {
    let top = max(air, -1.8);
    let deep = min(top, 2.5);
    return deep + (top - deep) * exp(-max(depth - 40.0, 0.0) / 260.0);
}

// The floor under every cover: sand where waves reach, pale where corals
// make it; mud below; and pale ooze far out.
fn silt(height: f32, warmth: f32) -> vec3f {
    let depth = -height;
    let sand = mix(vec3f(0.235, 0.190, 0.125), vec3f(0.400, 0.355, 0.270), smoothstep(17.0, 24.0, warmth));
    let mud = mix(vec3f(0.120, 0.106, 0.086), vec3f(0.200, 0.180, 0.150), smoothstep(1200.0, 3000.0, depth));
    return mix(sand, mud, smoothstep(35.0, 140.0, depth));
}

// What a metre of water takes from a line of sight, and from daylight on its
// way down.
fn dims() -> vec3f {
    return vec3f(0.160, 0.030, 0.022) + under.eye.y * vec3f(0.050, 0.026, 0.060);
}
fn dims_down() -> vec3f {
    return vec3f(0.085, 0.020, 0.013) + under.eye.y * vec3f(0.030, 0.014, 0.036);
}

// Daylight just under the surface, at the eye's place: from the sun, and all.
struct Day_under {
    sun: vec3f,
    all: vec3f,
    // What there is over the ice, where ice lies over the eye.
    over: vec3f,
    // And of that what comes straight from the sun: none under clouds.
    over_sun: vec3f,
    // How much of the sea is closed there.
    ice: f32,
};
fn day_under(up: vec3f) -> Day_under {
    daylight = sun_share(vec3f(0.0));
    let clear = cloud_light(-g.center.xyz, up, 0.0);
    let light = lamps_at(up, clear);
    let high = max(dot(up, g.sun.xyz), 0.0);
    // A low sun glances off.
    let enters = 1.0 - pow(1.0 - min(high + 0.05, 1.0), 5.0);
    var sun = light.sun * high * enters;
    let all = sun + light.moon * max(dot(up, g.moon.xyz), 0.0) + light.base;
    // Under ice it is as dark as the mean of what ice and drifts let through,
    // and the sun has no direction left.
    var ice = sea_ice(up, 0.0);
    if (ice > 0.0) {
        // Near a hole there is more, the less so the deeper one is.
        let away = ice_gone(up * under.eye.x, up, 0.0).away;
        ice *= mix(0.45, 1.0, smoothstep(-1.0, 1.5 + 0.6 * under.eye.x, away));
    }
    let lets = 0.5 * (ice_lets(IceLies(0.0, 0.25), SEA_ICE) + ice_lets(IceLies(1.0, 0.25), SEA_ICE));
    return Day_under(sun * (1.0 - ice), all * mix(vec3f(1.0), lets, ice), all, sun, ice);
}

// The light that the water itself throws towards the eye along a line of
// sight `reach` long. It is brightest looking up. The sum over all depths
// that the line crosses has a closed form.
fn water_light(day: vec3f, up: vec3f, dir: vec3f, reach: f32) -> vec3f {
    let own = mix(vec3f(0.014, 0.120, 0.215), vec3f(0.030, 0.125, 0.090), smoothstep(0.15, 0.95, under.eye.y));
    let c = dims();
    let k = dims_down();
    let rate = max(c - k * dot(dir, up), c * 0.12);
    let here = day * exp(-k * max(under.eye.x, 0.0));
    return here * own * (c / rate) * (1.0 - exp(-rate * reach));
}

// How far the lamp is needed: not at all by day near the surface.
fn lamp_share(day: vec3f) -> f32 {
    let left = day * exp(-dims_down() * max(under.eye.x, 0.0));
    return under.eye.z * (1.0 - smoothstep(0.02, 0.22, max(left.g, left.b)));
}

// The lamp's light on something at `rel`, before the way back to the eye.
fn lamp_on(rel: vec3f, n: vec3f, share: f32) -> vec3f {
    let far = max(length(rel), 0.3);
    let dir = rel / far;
    let ahead = dot(dir, normalize(g.cam_z.xyz));
    let cone = 0.10 + 0.90 * smoothstep(0.55, 0.94, ahead);
    let faces = 0.25 + 0.75 * abs(dot(n, dir));
    // One holds the lamp aside from what is close.
    let aside = clamp(0.10 + far * 0.30, 0.0, 1.0);
    return vec3f(4.2, 3.7, 2.9) * share * aside * cone * faces / (1.0 + far * far * 0.075) * exp(-dims() * far);
}

// Flakes of what sinks from above, drifting past, lit by the lamp or by day.
fn sea_snow(dir: vec3f, up: vec3f, reach: f32, day: vec3f, share: f32) -> vec3f {
    var sum = vec3f(0.0);
    let pixel = g.misc.y;
    let here = day * exp(-dims_down() * max(under.eye.x, 0.0));
    let drift = up * (g.ticks.x * -0.03125) + vec3f(1.0, 0.0, 1.0) * (g.ticks.x * 0.015625);
    var far = 1.1;
    for (var i = 0; i < 5; i++) {
        if (far < reach) {
            let size = 0.25 * far;
            let p = (g.anchor.xyz + dir * far - drift) / size;
            let cell = floor(p);
            let r = random3(cell - floor(cell / 251.0) * 251.0 + f32(i) * 17.0);
            let spot = 0.25 + 0.5 * r.yzx;
            let off = length(p - cell - spot) * size;
            let wide = max(0.0035, pixel * far * 0.7);
            let seen = step(0.80, r.x) * (1.0 - smoothstep(wide * 0.5, wide, off));
            if (seen > 0.0) {
                sum += seen * (here * 0.10 + lamp_on(dir * far, dir, share) * 0.16) * exp(-dims() * far) * (0.4 + r.y);
            }
        }
        far *= 1.6;
    }
    return sum;
}

// Something at `rel` as it is seen through the water.
fn through_water(seen: vec3f, rel: vec3f, up: vec3f, day: vec3f) -> vec3f {
    let far = length(rel);
    let dir = rel / max(far, 1.0e-3);
    let color = seen * exp(-dims() * far) + water_light(day, up, dir, far)
        + sea_snow(dir, up, far, day, lamp_share(day));
    return min(color, vec3f(60.0));
}

// The net of bright lines that waves throw on whatever is not far down.
fn caustics(still: vec3f, depth: f32) -> f32 {
    let strength = exp(-depth / 11.0) * smoothstep(0.0, 0.8, depth);
    if (strength < 0.02) { return 1.0; }
    let t = g.ticks.x;
    let a = 1.0 - abs(2.0 * ground_blotches(still + vec3f(t * 0.25, 0.0, t * 0.125), 1.0) - 1.0);
    let b = 1.0 - abs(2.0 * ground_blotches(still.zyx + vec3f(-t * 0.1875, t * 0.125, 31.0), 1.0) - 1.0);
    let net = pow(min(a, b), 5.0) * 4.2;
    return mix(1.0, 0.55 + net, strength);
}

// What lights a spot on the floor or on what lives there.
fn light_under(rel: vec3f, still: vec3f, n: vec3f, up: vec3f, depth: f32, day: Day_under, wrap: f32) -> vec3f {
    // The eye gets used to blue light: it makes up for part of the lost red.
    let left = exp(-dims_down() * max(depth, 0.0)) * vec3f(1.75, 1.30, 1.15);
    // Water bends the sun's light towards the upright.
    let sunward = normalize(g.sun.xyz + up * 1.2);
    let facing = max((dot(n, sunward) + wrap) / (1.0 + wrap), 0.0);
    let direct = day.sun * facing * caustics(still, depth) * exp(-max(depth, 0.0) * 0.012);
    let round = day.all * (0.42 + 0.30 * dot(n, up));
    return (direct + round) * left + lamp_on(rel, n, lamp_share(day.all));
}

// ---- The floor.

struct Floor {
    @builtin(position) clip: vec4f,
    @location(0) rel: vec3f,
    @location(1) normal: vec3f,
    @location(2) above: f32,   // metres over the average sea; below zero under it
    @location(3) level: vec3f, // the same spot at sea level: patterns are fixed to it
    @location(4) depth: f32,   // metres of water over it now
    @location(5) climate: vec4f,
    @location(6) climate_more: vec2f,
};

@vertex
fn vs_floor(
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
) -> Floor {
    var out: Floor;
    // The mesh holds the surface of the sea. The floor lies as far below it
    // as the height says.
    let own = patch_center + offset;
    let up = normalize(own - g.center.xyz);
    let there = own + up * min(height, 0.0);
    let far = clamp((length(there) - morph.x) / (morph.y - morph.x), 0.0, 1.0);
    let share = max(far, fade);
    out.level = own + parent.xyz * share;
    out.above = height + parent.w * share;
    out.normal = mix(unpack_direction(normal), unpack_direction(parent_normal), share);
    out.rel = out.level + up * min(out.above, 0.0);
    out.depth = tide(up) - out.above;
    out.climate = climate;
    out.climate_more = climate_more.xy;
    out.clip = g.view_proj * vec4f(out.rel, 1.0);
    return out;
}

@fragment
fn fs_floor(in: Floor) -> @location(0) vec4f {
    let up = normalize(in.level - g.center.xyz);
    let far = length(in.rel);
    let to_eye = -in.rel / max(far, 1.0e-3);
    let n = normalize(in.normal);
    let slope = 1.0 - clamp(dot(n, up), 0.0, 1.0);
    let steep = smoothstep(0.05, 0.20, slope);
    true_face(in.rel, up);
    let footprint = face_grain(far, to_eye);
    ground_glow = vec3f(0.0);
    let dab = dab_at(in.level, footprint);
    var floor_color = land_color(min(in.above, -0.1), up, n, steep, dab, footprint, in.climate, in.climate_more);
    floor_color = painted(floor_color, dab, 0.6, 0.8) * pooled(in.level, 0.5);
    let day = day_under(up);
    let lit = light_under(in.rel, in.level, n, up, in.depth, day, 0.1);
    let dark = 1.0 - smoothstep(0.01, 0.12, max(lit.g, lit.b));
    let color = floor_color * lit + ground_glow * (0.25 + 0.75 * dark);
    return vec4f(through_water(color, in.rel, up, day.all), 1.0);
}

// ---- What lives there. See sea/body.rs for what a corner is made of.

struct Life {
    @builtin(position) clip: vec4f,
    @location(0) rel: vec3f,
    @location(1) own: vec3f,   // the place in the body, in metres
    @location(2) tint: vec3f,
    @location(3) on_skin: vec2f,
    @location(4) @interpolate(flat) part: f32,
    @location(5) depth: f32,
    @location(6) level: vec3f,
    @location(7) @interpolate(flat) lot: f32,
    @location(8) high: f32,    // from 0 at its foot to 1 at its top
    @location(9) @interpolate(flat) light: vec2f, // how it gives light, see Glow in dwellers.rs; and how much it has been stirred
    @location(10) turn: f32,   // around it, 0 to 1
};

@vertex
fn vs_life(
    @location(0) corner: vec4f,
    @location(1) place: vec4f,
    @location(2) more: vec4f,
    @location(5) kept: vec2f,
    @location(3) on_card: vec2f,
    @location(4) tint: vec3f,
) -> Life {
    var out: Life;
    let foot = life_place.center.xyz + place.xyz;
    let up = normalize(foot - g.center.xyz);
    var east = cross(up, vec3f(0.0, 1.0, 0.0));
    if (dot(east, east) < 1.0e-4) {
        east = cross(up, vec3f(1.0, 0.0, 0.0));
    }
    east = normalize(east);
    let north = cross(up, east);
    let x = east * cos(more.x) + north * sin(more.x);
    let z = cross(x, up);
    let away = length(foot);
    let lot = fract(more.w);
    // The clock repeats every 4096 seconds; all turns fit into it whole.
    let t = g.ticks.x * (6.2831853 / 4096.0);
    // Hundreds: its skin. Tens: how deep that is. Ones: what it is made of.
    let made = floor(corner.w) - 10.0 * floor(corner.w / 10.0);
    let rest = fract(corner.w);
    var at = corner.xyz;
    if (made == 3.0 || made == 5.0) {
        // A valve gapes, breathes, and shuts when something comes near.
        let near = smoothstep(1.3, 3.2, away);
        let gape = mix(0.03, 0.42 + 0.05 * sin(t * 163.0 + lot * 40.0), near) * select(-1.0, 1.0, made == 3.0);
        at = vec3f(at.x, at.y * cos(gape) - at.z * sin(gape), at.y * sin(gape) + at.z * cos(gape));
    } else if (made == 4.0) {
        // A plume draws back into its tube.
        at.y -= 0.20 * (1.0 - smoothstep(1.1, 2.8, away));
    } else if (made == 6.0 || made == 7.0) {
        // A bell draws in fast and opens slowly; what trails follows late.
        // Large ones beat slowly. `low` runs from the top of the bell to its
        // rim, or from the foot of a tentacle to its tip.
        let low = select(clamp(on_card.y, 0.0, 1.0), on_card.y * 0.25, made == 7.0);
        let pace = t * floor(390.0 / (1.0 + 0.35 * place.w)) + lot * 44.0 - select(low, 0.9 + low * 2.0, made == 7.0) * 0.9;
        let beat = pow(0.5 + 0.5 * sin(pace + 0.6 * sin(pace)), 2.0);
        let rim = select(low * low, 0.9 * exp(-low * 2.5), made == 7.0);
        at = vec3f(at.x * (1.0 - 0.30 * beat * rim), at.y + 0.035 * beat, at.z * (1.0 - 0.30 * beat * rim));
        if (made == 7.0) {
            at.x += 0.035 * low * sin(t * 391.0 + rest * 80.0 + low * 7.0);
            at.z += 0.035 * low * cos(t * 326.0 + rest * 50.0 + low * 6.0);
        }
    } else if (made == 9.0) {
        // A lip or a jaw draws aside as its mouth opens: it works a little
        // all the time, and now and then it gapes. Large ones slowly. Where
        // it goes is carried in place of its place on a skin: see `lip` and
        // `gape` in sea/body.rs, which this follows.
        let n = max(floor(260.0 / (1.0 + 0.35 * place.w)), 1.0);
        let open = 0.2 * (0.5 + 0.5 * sin(t * n * 4.0 + lot * 50.0)) + 0.8 * pow(max(sin(t * n + lot * 31.0), 0.0), 6.0);
        if (on_card.x > 1.5) {
            at = vec3f(at.x, at.y + (on_card.x - 3.0) * open, at.z + on_card.y * open);
        } else {
            at = vec3f(at.x + on_card.x * open, at.y, at.z + on_card.y * open);
        }
    }
    let grown = 1.0 - smoothstep(0.80, 1.0, away / kept.x);
    let tall = place.w * grown;
    var rel = foot + (x * at.x + up * at.y + z * at.z) * tall;
    if (made >= 6.0) {
        // What swims drifts in slow loops of its own and rises with its beat.
        let round = t * 65.0 + lot * 40.0;
        rel += (east * cos(round) + north * sin(round * 2.0) * 0.6) * (0.8 + place.w)
            + up * (0.35 * sin(t * 98.0 + lot * 25.0) * (0.6 + place.w));
        if (made == 8.0) { rel -= x * 0.12 * sin(t * 652.0 + lot * 9.0); }
    }
    // The swell rocks everything soft, less the further down.
    let depth = more.y;
    let swell = exp(-depth / 28.0);
    let spot = dot(g.anchor.xyz + foot, vec3f(1.0, 0.0, 1.0)) * (6.2831853 / 64.0);
    let surge = sin(spot - t * 652.0) * 0.7 + sin(spot * 2.0 - t * 1043.0 + 1.7) * 0.3;
    let along = normalize(east + north * 0.6);
    let h = clamp(at.y, 0.0, 1.2);
    if (made == 1.0) {
        let gives = tall * h * h / (1.0 + 0.16 * tall);
        let push = 0.10 + 0.30 * surge * swell;
        let own = sin(t * 391.0 + lot * 60.0 + at.y * 5.0) * 0.05 + sin(t * 977.0 + rest * 90.0) * 0.02;
        rel += along * push * gives + cross(up, along) * own * gives;
        rel -= up * push * push * gives * 0.4;
    } else if (made == 2.0 || made == 9.0) {
        let stir = sin(t * 521.0 + rest * 50.0 + at.y * 4.0 + lot * 30.0);
        rel += (along * (surge * swell * 0.10 + 0.02) + cross(up, along) * stir * 0.028) * tall * h;
    }
    out.rel = rel;
    out.own = corner.xyz * place.w;
    out.tint = tint;
    out.on_skin = on_card;
    out.part = corner.w;
    out.depth = depth - at.y * tall;
    out.level = rel + up * depth;
    out.lot = lot;
    out.high = clamp(corner.y, 0.0, 1.0);
    // Whoever comes near stirs it. Left alone it seldom flashes by itself.
    let near_by = 1.0 - smoothstep(1.5 + place.w * 0.4, 6.0 + place.w * 0.7, away);
    let by_chance = step(0.965, fract(lot * 13.0 + floor(g.ticks.x / 8.0) * 0.618034));
    out.light = vec2f(more.z, max(near_by, by_chance * 0.8));
    out.turn = atan2(corner.z, corner.x) / 6.2831853 + 0.5;
    out.clip = g.view_proj * vec4f(rel, 1.0);
    return out;
}

@fragment
fn fs_life(in: Life) -> @location(0) vec4f {
    let up = normalize(in.level - g.center.xyz);
    let far = length(in.rel);
    let to_eye = -in.rel / max(far, 1.0e-3);
    let whole = floor(in.part);
    let skin = i32(floor(whole / 100.0));
    let deep = (floor(whole / 10.0) - 10.0 * floor(whole / 100.0)) / 9.0;
    let made = whole - 10.0 * floor(whole / 10.0);
    // The skin is read here, before the ways part.
    let worn = textureSample(skins, skins_look, in.on_skin, max(skin - 1, 0));
        // A second time larger and turned, to mix in on large bodies.
    let turned = vec2f(in.on_skin.x * 0.57 - in.on_skin.y * 0.31, in.on_skin.x * 0.31 + in.on_skin.y * 0.57) + in.lot;
    let again = textureSample(skins, skins_look, turned, max(skin - 1, 0));
    let rel_x = dpdx(in.rel);

    let rel_y = dpdy(in.rel);
    let skin_x = dpdx(in.on_skin);
    let skin_y = dpdy(in.on_skin);
    if (skin > 0 && worn.a < 0.30) { discard; }
    // Flat faces, and both sides of a ribbon.
    var n = cross(rel_x, rel_y);
    n = select(up, n / max(length(n), 1.0e-20), dot(n, n) > 1.0e-30);
    if (dot(n, to_eye) < 0.0) { n = -n; }
    let bell = made == 6.0;
    let facing = abs(dot(n, to_eye));
    if (bell) {
        // Clear jelly: seen through but for its rim, its canals and what
        // lies in it. Points are left out, in the grid of the picture.
        let grid = vec2u(in.clip.xy) % 4u;
        let order = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
        let solid = 0.36 + 0.45 * pow(max(1.0 - facing, 0.0), 2.0) + 1.1 * (worn.a - 0.5);
        if (solid < (order[grid.y * 4u + grid.x] + 0.5) / 16.0) { discard; }
    }
    let rest = fract(in.part);
    let glows = step(0.5, rest);
    let own = fract(rest * 2.0);
    let day = day_under(up);
    let weed = made == 1.0;
    let wrap = select(0.25, 0.55, made >= 1.0 && made != 3.0 && made != 5.0 && made != 8.0);
    var c = in.tint * (0.80 + 0.35 * own) * (0.86 + 0.28 * in.lot);
    if (skin > 0) {
        let tall = in.own.y / max(in.high, 0.02);
        let blend = smoothstep(0.7, 1.4, tall) * smoothstep(0.40, 0.60, blotches(in.own * 2.6 + in.lot * 17.0)) * select(0.0, 1.0, made == 0.0);
        c *= mix(1.0, mix(worn.r, again.r, blend) * 2.0, 0.30 + 0.70 * deep);
        // On a large body the picture repeats; nothing alive is so even.
        c *= 0.80 + 0.40 * blotches(in.own * 1.7 + in.lot * 31.0);
        // Hollows and flesh warmer, ridges and bare lime cooler.
        c *= mix(vec3f(1.0), mix(vec3f(0.92, 0.99, 1.06), vec3f(1.12, 1.02, 0.88), clamp(worn.a * 2.0 - 1.0, 0.0, 1.0)), 0.5);
        // Each spot leans its own way, so light rakes over it.
        let area = skin_x.x * skin_y.y - skin_y.x * skin_x.y;
        if (abs(area) > 1.0e-12) {
            let along_u = normalize((rel_x * skin_y.y - rel_y * skin_x.y) * sign(area) + n * 1.0e-9);
            let along_v = normalize((rel_y * skin_x.x - rel_x * skin_y.x) * sign(area) + n * 1.0e-9);
            n = normalize(n - (along_u * (worn.g - 0.5) + along_v * (worn.b - 0.5)) * 2.4 * deep);
        }
    }
    let lit = light_under(in.rel, in.level, n, up, in.depth, day, wrap);
    // Of squares, like all that is above the water: see `dab_on`.
    let turned_to = abs(cross(dpdx(in.own), dpdy(in.own)));
    let across_it = grain(far, facing);
    let mark = dab_on(in.own + in.lot * 37.0, turned_to, across_it, DAB_SMALL);
    c = painted(c, mark, 0.6, 0.6);
    // Darker towards the foot, where little light gets.
    c *= mix(0.62, 1.10, smoothstep(0.0, 0.55, in.high));
    var color = c * lit;
    if (made == 6.0 || made == 7.0) {
        // Jelly takes light in and gives it back on the far side.
        color = c * (lit * 0.6 + day.all * 0.55 * exp(-dims_down() * max(in.depth, 0.0)));
    }
    if (weed) {
        // Daylight comes through a blade.
        let behind = max(dot(-n, normalize(g.sun.xyz + up)), 0.0);
        color += c * vec3f(1.2, 1.1, 0.5) * day.sun * behind * 0.5 * exp(-dims_down() * max(in.depth, 0.0));
    }
    if (in.light.x > 0.5) {
        let kind = u32(in.light.x + 0.5);
        let clock = g.ticks.x;
        let spot = random3(floor(in.own * 22.0 / max(1.0, length(in.own) * 0.6)) + 5.0);
        var shines = 0.0;
        if (kind == 1u) {
            // A lure: always there, at the tips, swelling slowly.
            shines = (0.45 + 0.25 * sin(clock * 0.4 + in.lot * 50.0)) * max(glows, smoothstep(0.75, 1.0, in.high));
        } else if (kind == 2u) {
            // A wave from the foot to the tips, once every few seconds.
            let front = fract(clock * 0.28 + in.lot * 9.0) * 1.5;
            shines = in.light.y * exp(-pow((in.high - front) * 7.0, 2.0)) * 1.5;
        } else if (kind == 3u) {
            // An alarm that races around.
            let front = fract(clock * 0.75 + in.lot * 9.0);
            let behind = fract(front - in.turn + 1.0);
            shines = in.light.y * exp(-behind * 7.0) * 1.8;
        } else {
            // Points, each in its own time.
            let on = fract(spot.x * 7.0 + clock * (0.25 + 0.35 * spot.y));
            shines = (0.12 + in.light.y) * step(0.80, spot.z) * smoothstep(0.80, 0.97, on) * 2.2;
        }
        // Green near the coast and on the floor, blue in open and deep water.
        // What has a colour of its own keeps it.
        let sea_blue = mix(vec3f(0.08, 0.62, 0.34), vec3f(0.06, 0.34, 0.95), smoothstep(40.0, 400.0, in.depth));
        let hue = select(sea_blue, in.tint * 1.2, glows > 0.5 && max(in.tint.r, max(in.tint.g, in.tint.b)) > 0.45);
        // By day nobody sees it.
        let dark = 1.0 - smoothstep(0.02, 0.35, max(day.all.g, day.all.b) * exp(-0.03 * max(in.depth, 0.0)));
        color += hue * shines * (0.03 + 1.6 * dark);
    }
    return vec4f(through_water(color, in.rel, up, day.all), 1.0);
}

// ---- The surface from below, and open water.

@fragment
fn fs_ceiling(in: Ground) -> @location(0) vec4f {
    if (in.height > 0.05) { discard; }
    let up = normalize(in.rel - g.center.xyz);
    let far = length(in.rel);
    let dir = in.rel / max(far, 1.0e-3);
    let pixel = far * g.misc.y / sqrt(max(abs(dot(up, dir)), 0.02));
    // The waves' own slope, and ripples too small to be in the mesh.
    var n = facet(in.rel, up);
    if (dot(n, up) < 0.0) { n = -n; }
    // The curtains that hide gaps between patches of ground hang down here.
    if (dot(n, up) < 0.35) { discard; }
    n = normalize(mix(up, n, 0.8) - ripples(in.still, up, pixel, 1.0) * 1.3);
    let day = day_under(up);
    // Within half a right angle or so of the upright one looks out, into a
    // sky squeezed into a round window. Beyond it the surface is a mirror.
    let out_there = refract(dir, -n, 1.333);
    let mirrored = reflect(dir, -n);
    var below = water_light(day.all * exp(dims_down() * max(under.eye.x, 0.0)), up, mirrored, 200.0);
    var color = below;
    if (dot(out_there, out_there) > 0.0) {
        let level = normalize(out_there + up * max(0.02 - dot(out_there, up), 0.0));
        let sky = air_seen(up * g.center.w, level, 1.0e9, 5).light;
        let sun = day.sun * (pow(max(dot(out_there, g.sun.xyz), 0.0), 220.0) * 9.0 + pow(max(dot(out_there, g.sun.xyz), 0.0), 12.0) * 0.30);
        let cosine = max(dot(dir, n), 0.0);
        let leaves = 1.0 - pow(1.0 - clamp((cosine - 0.66) / 0.34, 0.0, 1.0), 5.0);
        color = mix(below, sky + sun, leaves);
    }
    let ice = sea_ice(up, min(in.height, 0.0));
    if (ice > 0.0) {
        // (By night the lamp that one carries shows its face.)
        let lamp = lamp_on(in.rel, up, lamp_share(day.all)) * vec3f(0.26, 0.34, 0.36);
        // The line of sight meets its lower face first, then, if there is a hole,
        // the broken wall of the hole or the water's face in it.
        let slant = (dir - up * dot(dir, up)) / max(dot(dir, up), 0.12) * SEA_ICE;
        let low = ice_gone(in.still - slant, up, pixel).away;
        let high = ice_gone(in.still, up, pixel).away;
        let soft = 0.01 + pixel * 0.5;
        var seen = ice_from_below(in.still, up, dir, pixel, day.over, day.over_sun, SEA_ICE, below) * (1.0 + 0.5 * exp(-max(low, 0.0) * 1.3)) + lamp;
        if (low < soft) {
            // Light falls down along the wall, less the further down.
            let down = clamp(1.0 - low / min(low - high, -0.001), 0.0, 1.0) * SEA_ICE;
            let wall = day.over * vec3f(0.20, 0.37, 0.39) * exp(-ICE_TAKES * down * 0.9) + lamp;
            // (Eyes that are used to the dark under ice are dazzled by the sky in it.)
            let glare = day.over * vec3f(0.34, 0.42, 0.44) * smoothstep(0.62, 0.80, dot(dir, up));
            let hole = mix(color + glare, wall, smoothstep(-soft, soft, high));
            seen = mix(hole, seen, smoothstep(-soft, soft, low));
        }
        color = mix(color, seen, ice);
    }
    return vec4f(through_water(color, in.rel, up, day.all), 1.0);
}

@fragment
fn fs_open_water(in: SkyOut) -> @location(0) vec4f {
    let up = normalize(-g.center.xyz);
    let dir = normalize(in.dir);
    let day = day_under(up);
    return vec4f(through_water(vec3f(0.0), dir * 900.0, up, day.all), 1.0);
}
