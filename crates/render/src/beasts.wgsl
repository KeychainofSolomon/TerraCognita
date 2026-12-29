// Beasts: bodies whose corners the program has put where they are, and
// members of colonies, of which one is drawn as often as there are of them.
// Read together with planet.wgsl. Their skins lie where the bark of trees
// lies for plants, so that nothing about the layout changes between the two.

struct Beast {
    @builtin(position) clip: vec4f,
    @location(0) rel: vec3f,
    @location(1) on_skin: vec2f,
    // How much light it gives, where along the body, how much goes through.
    @location(2) glows: vec3f,
    @location(3) @interpolate(flat) cloak: vec4f,
    @location(4) @interpolate(flat) light: vec4f,
    // Which skin, its own number (below nought for a body), lure, seconds.
    @location(5) @interpolate(flat) more: vec4f,
}

fn turned(q: vec4f, v: vec3f) -> vec3f {
    return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

@vertex
fn vs_beast(@location(0) corner: vec3f, @location(1) on_skin: vec2f, @location(2) glows: vec3f, @location(3) at: vec4f, @location(4) turn: vec4f, @location(5) cloak: vec4f, @location(6) light: vec4f, @location(7) more: vec4f) -> Beast {
    var out: Beast;
    out.rel = at.xyz + turned(turn, corner * at.w);
    out.on_skin = on_skin;
    out.glows = glows;
    out.cloak = cloak;
    out.light = light;
    out.more = more;
    out.clip = g.view_proj * vec4f(out.rel, 1.0);
    let sunk = in_water(out.rel);
    if (sunk.x > 0.0) {
        // The water of a cave is drawn as if one could not see through it, with
        // the bed painted on. What swims in it is therefore drawn on its face,
        // the deeper the further behind, and takes the water's colour below.
        let on = out.rel * sunk.y * (0.985 + 0.010 * sunk.x / (sunk.x + 3.0));
        let there = g.view_proj * vec4f(on, 1.0);
        out.clip.z = there.z / there.w * out.clip.w;
    }
    return out;
}

// Metres under the lake of the cave one is in, seen from over it; and at which
// share of the way from the eye the water begins.
fn in_water(rel: vec3f) -> vec2f {
    if (g.drowned.w <= 0.0) { return vec2f(0.0); }
    let high = height_of(rel);
    if (high > g.drowned.z || g.misc.x < g.drowned.z + 0.05) { return vec2f(0.0); }
    return vec2f(g.drowned.z - high, (g.misc.x - g.drowned.z) / (g.misc.x - high));
}

@fragment
fn fs_beast(in: Beast) -> @location(0) vec4f {
    let up = normalize(in.rel - g.center.xyz);
    let distance = length(in.rel);
    let to_eye = -in.rel / max(distance, 1e-3);
    let sun = g.sun.xyz;
    daylight = sun_share(in.rel);
    let height = length(in.rel - g.center.xyz) - g.center.w;
    let clear = cloud_light(in.rel - g.center.xyz, up, height);
    // Flat faces, as all is cut here.
    var n = facet(in.rel, to_eye);
    if (dot(n, to_eye) < 0.0) {
        n = -n;
    }
    // Dots stay dots: nothing is smoothed between them.
    let side = vec2f(textureDimensions(barks).xy);
    var c = textureLoad(barks, vec2i(clamp(in.on_skin, vec2f(0.0), vec2f(0.9999)) * side), i32(in.more.x), 0).rgb;
    // Painted for the light of a cave: under a sky they are twice as light.
    c = c * c * 0.85;
    // One that takes on the colour of what it lies on.
    c = mix(c, in.cloak.rgb * (0.7 + 0.6 * blotches(in.rel * 6.0)), in.cloak.a);
    // Snow and rain fall on it as on all else.
    let caught = on_plant(c, in.rel, n, up, 0.45, true);
    c = caught.rgb;
    let light = shaded(lamps_at(up, clear), in.rel, height_of(in.rel), n, false, false);
    // (No light of the sky comes into a cave.)
    let open = (1.0 - g.drifts[0].w) * (1.0 - g.drifts[0].w);
    let edge = pow(1.0 - max(dot(n, to_eye), 0.0), 3.0) * 0.30;
    let lamps = open * (light.sun * max((dot(n, sun) + 0.10) / 1.10, 0.0)
        + light.moon * max((dot(n, g.moon.xyz) + 0.10) / 1.10, 0.0)
        + light.base * (0.80 + 0.8 * max(dot(n, up), 0.0))
        + (light.sun * max(-dot(to_eye, sun), 0.0) + light.moon * max(-dot(to_eye, g.moon.xyz), 0.0)) * edge)
        + lamp_light(in.rel, n, 0.35 + 0.5 * in.glows.z);
    var color = c * lamps;
    // Its own light.
    var much = in.glows.x * (0.6 + 0.4 * sin(in.more.w * in.light.a * 6.2832 + in.more.y * 40.0));
    var hue = in.light.rgb;
    if (in.more.y >= 0.0) {
        much *= step(in.more.y, 0.15);
        if (in.more.z > 0.0) {
            let own = fract(in.more.y * 91.7) * 6.2832;
            much = in.glows.x * step(in.more.y, 0.05) * in.more.z * pow(max(sin(in.more.w * 0.55 + own), 0.0), 2.0) * 2.0;
            hue = mix(hue, vec3f(0.10, 0.80, 1.0), in.more.z);
        }
    }
    color += hue * much * 0.9;
    let sunk = in_water(in.rel);
    if (sunk.x > 0.0) {
        // Down with the light and back to the eye: as in `cave_water`.
        let through = exp(-(sunk.x + distance * (1.0 - sunk.y)) * vec3f(1.1, 0.42, 0.34) * 0.45);
        color = color * through + lamp_light(in.rel, up, 0.5) * vec3f(0.010, 0.026, 0.034) * (1.0 - through);
    }
    return vec4f(through_air(color, up, to_eye, distance, height), keep_far(distance));
}

// And the shadow it throws, on the same maps as those of plants.
@vertex
fn vs_beast_shade(@location(0) corner: vec3f, @location(3) at: vec4f, @location(4) turn: vec4f) -> @builtin(position) vec4f {
    return drawing.view * vec4f(at.xyz + turned(turn, corner * at.w), 1.0);
}
