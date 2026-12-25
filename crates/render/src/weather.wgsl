// The weather map: one picture of the whole planet, with longitude across
// and latitude down. Red: the share of sky that cloud covers. Green: how
// thick the cloud is. Blue: the wind's speed, where 1 is 40 m/s. Alpha: how
// hard it rains or snows. Clouds, their shadows, the roughness of the sea,
// what falls (falling.wgsl) and later currents all read this one map; nothing else works out weather.
//
// The rules are those of weather.rs, which also provides the storms.

struct Storm {
    at: vec4f,  // its middle as a direction; w: its radius as an angle
    how: vec4f, // strength from 0 to 1, sense of turn, age in days, its strongest wind in m/s (below zero: it has an eye)
};

struct Weather {
    about: vec4f, // belts per hemisphere, part of the drift's cycle gone, cloudiness, number of storms
    more: vec4f,  // the belts' wind as an angle per cycle, seed, slow change
    share: vec4f, // for the map of what has fallen: how much this moment counts in each of its four answers
    storms: array<Storm, 32>,
};
@group(0) @binding(0) var<uniform> w: Weather;

struct Out {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
};

@vertex
fn vs_weather(@builtin(vertex_index) i: u32) -> Out {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    var out: Out;
    out.clip = vec4f(p * 2.0 - 1.0, 0.0, 1.0);
    out.uv = vec2f(p.x, 1.0 - p.y);
    return out;
}

// The same two as in planet.wgsl.
fn random3(p: vec3f) -> vec3f {
    var q = fract(p * vec3f(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yxx) * q.zyx);
}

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

// Cloud-like noise: large masses with ever finer edges.
fn masses(p: vec3f) -> f32 {
    var sum = 0.0;
    var size = 0.42;
    var total = 0.0;
    var q = p;
    for (var i = 0; i < 6; i++) {
        sum += blotches(q) * size;
        total += size;
        q = q * 2.07 + 11.3;
        size *= 0.62;
    }
    return sum / total;
}

// Turns `p` about `axis` by `angle`.
fn turned(p: vec3f, axis: vec3f, angle: f32) -> vec3f {
    let c = cos(angle);
    let s = sin(angle);
    return p * c + cross(axis, p) * s + axis * dot(axis, p) * (1.0 - c);
}

@fragment
fn fs_weather(in: Out) -> @location(0) vec4f {
    return weather_of(in.uv);
}

// The map of what has fallen (see falling.wgsl): how hard it fell at one
// past moment, counted for what would be left of it now. The moments are
// summed by the card.
@fragment
fn fs_past(in: Out) -> @location(0) vec4f {
    return w.share * weather_of(in.uv).w;
}

// The weather over a point of the map, at the moment told.
fn weather_of(uv: vec2f) -> vec4f {
    let longitude = uv.x * 6.2831853;
    let latitude = (0.5 - uv.y) * 3.1415927;
    let p = vec3f(cos(latitude) * cos(longitude), sin(latitude), -cos(latitude) * sin(longitude));

    // Air circles a storm faster near its middle than at its rim, so
    // whatever cloud is there is wound into a spiral, more with every day.
    // To know what is here now, look where it came from.
    var q = p;
    var lift = 0.0;
    var eye = 0.0;
    var gale = 0.0;
    for (var i = 0u; i < u32(w.about.w); i++) {
        let s = w.storms[i];
        let x = acos(clamp(dot(p, s.at.xyz), -1.0, 1.0)) / s.at.w;
        if (x < 1.4) {
            let rim = 1.0 - smoothstep(0.9, 1.4, x);
            let wound = s.how.x * s.how.y * min(s.how.z, 3.0) * 0.36 / (0.4 + x * x) * rim;
            q = turned(q, s.at.xyz, -wound);
            // Air rises in a low: more cloud towards its middle.
            let eyed = step(s.how.w, 0.0);
            lift += s.how.x * (1.0 - smoothstep(0.1, 1.0, x)) * mix(0.30, 0.55, eyed);
            eye = max(eye, eyed * s.how.x * (1.0 - smoothstep(0.035, 0.075, x)));
            // Fastest at the edge of the core, slower inside and outside it.
            let core = x / 0.25;
            gale = max(gale, abs(s.how.w) * s.how.x * min(core, 1.0 / max(core, 0.001)) * (1.0 - smoothstep(0.7, 1.0, x)));
        }
    }

    // Cloud where air rises: at the equator, and at every second belt's edge
    // up to the pole. Storms drag these bands along, which makes their tails.
    let wave = 2.0 * w.about.x * asin(clamp(abs(q.y), 0.0, 1.0));
    let rising = cos(wave);

    // The belts' wind carries cloud east or west, at a different pace at each
    // latitude, which draws it out into streaks. Two pictures half a cycle
    // apart take turns, so that the stretching never runs away.
    // Towards the poles there is no room left to drift around.
    let around = sqrt(max(1.0 - q.y * q.y, 0.0));
    let pace = -w.more.x * sin(wave) / max(around, 0.3) * smoothstep(0.05, 0.3, around);
    var cloud = 0.0;
    for (var k = 0; k < 2; k++) {
        let part = fract(w.about.y + 0.5 * f32(k));
        let source = turned(q, vec3f(0.0, 1.0, 0.0), -pace * (part - 0.5));
        // Cloud is drawn out along the wind: longer east to west than north to south.
        let drawn_out = vec3f(source.x, source.y * 2.0, source.z) * 6.5;
        // One mass of cloud pushes another about, which frays their edges.
        let frayed = drawn_out + (vec3f(blotches(drawn_out * 1.7 + 3.1), blotches(drawn_out * 1.7 + 17.9), blotches(drawn_out * 1.7 + 41.3)) - 0.5) * 0.9;
        cloud += masses(frayed + vec3f(w.more.y + w.more.z + 31.7 * f32(k))) * (1.0 - abs(2.0 * part - 1.0));
    }
    // Every value about equally common, so that amounts are true shares.
    let even = smoothstep(0.30, 0.70, cloud);

    let amount = clamp(w.about.z * (0.46 + 0.32 * rising) + lift, 0.02, 0.97);
    // With cloudiness at nothing, there are none at all.
    // Masses of cloud thin out over some hundred kilometres: that is where
    // broken skies are.
    let cover = smoothstep(1.0 - amount - 0.20, 1.0 - amount + 0.13, even + lift * 0.7) * (1.0 - eye) * smoothstep(0.0, 0.05, w.about.z);
    // Thick in the middle of a mass and in storms, thin at the edges.
    let thick = smoothstep(1.0 - amount, 1.0 - amount + 0.35, even + lift * 0.6) * cover;
    // The belts' steady wind (8 m/s at its strongest, as in weather.rs), with
    // gusty patches, and the storms.
    let here = 2.0 * w.about.x * asin(clamp(abs(p.y), 0.0, 1.0));
    let steady = 8.0 * abs(sin(here)) * (0.6 + 0.8 * blotches(p * 23.0 + w.more.z));
    // It falls only in the heart of a mass of cloud, and around the middle of
    // a storm: over about a tenth of the world at any moment, as on Earth.
    let heart = even + lift * 0.6 - (1.0 - amount);
    let falls = max(smoothstep(0.40, 0.88, heart), smoothstep(0.16, 0.32, lift) * smoothstep(0.15, 0.45, even + lift)) * cover;
    return vec4f(cover, thick, clamp((steady + gale) / 40.0, 0.0, 1.0), falls);
}
