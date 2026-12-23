// The sun and what is seen around it. Joined to `planet.wgsl`, whose numbers
// and noise it uses.
//
// From space the disc is kept near the brightness of white paper, as if seen
// through a filter, so that its edge can burn orange. Through the day's air it
// has no filter, and dazzles: see develop.wgsl.
//
// What it costs: a pixel far from the sun is done after one comparison. Only
// those within `SUN_REACH` radii look up any noise, about eight times, and once
// more for each spot that covers it.

const SUN_REACH = 9.0;

// `cover` is how much the moon hides here. `sky` is how much lit air lies in
// front: by day it drowns the thin outer parts, as it does in truth.
fn sun_seen(dir: vec3f, pixel: f32, cover: f32, sky: f32) -> vec3f {
    let to = g.sun.xyz;
    let size = g.sun.w;
    let off = dir - to * dot(dir, to);
    let r = length(off) / size;
    let hue = g.sun_look.rgb;
    let busy = g.sun_look.w;
    if (r > SUN_REACH || dot(dir, to) < 0.0) { return vec3f(0.0); }
    // Fades to nothing at the reach, so that no edge shows.
    let hem = 1.0 - smoothstep(0.55, 1.0, r / SUN_REACH);

    // Directions on the sky: up along the sun's axis, and across.
    let up = normalize(g.sun_pole.xyz - to * dot(g.sun_pole.xyz, to));
    let across = cross(up, to);
    let flat = vec2f(dot(off, across), dot(off, up)) / (size * max(r, 0.0001));
    let time = g.sun_pole.w;
    let soft = max(pixel / size, 0.004);

    // The corona: streamers drawn out along the sun's magnetism. A quiet sun
    // has a few long ones beside its equator; a busy one is ringed by them.
    let outside = max(r - 1.0, 0.0);
    // They lean a little as they rise, and settle into straight lines.
    let lean = (blotches(vec3f(flat * 1.7, time * 0.05)) - 0.5) * 0.55 * (1.0 - exp(-outside * 0.7));
    let ray = normalize(flat + vec2f(-flat.y, flat.x) * lean);
    let slow = time * 0.06;
    let broad = blotches(vec3f(ray * 2.3, slow + 3.0));
    let middling = blotches(vec3f(ray * 7.0, slow * 1.7 + 11.0));
    let hair = blotches(vec3f(ray * 27.0, slow * 2.3 + 23.0));
    let belt = mix(exp(-2.6 * flat.y * flat.y), 1.0, 0.25 + 0.6 * busy);
    // Broad petals, split into threads.
    let petal = smoothstep(0.25, 0.85, broad * 0.62 + middling * 0.38) * belt;
    let thread = 0.45 + 0.85 * middling * hair * 2.0;
    let inner = 0.45 * exp(-outside * 7.0) + 0.55 * exp(-outside * 1.9);
    let outer = petal * thread / (1.0 + outside * outside * mix(3.2, 0.75, petal));
    let veil = 1.0 - 0.85 * sky;
    var c = (mix(hue, vec3f(1.0, 0.95, 0.85), 0.4) * inner * 0.42
        + mix(vec3f(1.0, 0.46, 0.16), hue, exp(-outside * 0.8)) * outer * 1.05 * veil) * hem;

    // Arches of red gas on the rim, held up by loops of magnetism. The rim is
    // cut into places; each may carry one arch, which grows, stands and falls.
    if (r > 0.9 && r < 1.5) {
        const PLACES = 13.0;
        let along = (atan2(flat.y, flat.x) / 6.2831853 + 0.5) * PLACES;
        let place = floor(along);
        let age = time / 9.0 + place * 0.37;
        let dice = random3(vec3f(place, floor(age), 5.0));
        if (dice.x < 0.30 + 0.45 * busy) {
            let stands = sin(3.1415927 * fract(age));
            let wide = 0.07 + 0.10 * dice.y;
            let x = (along - place - 0.5) * 6.2831853 / PLACES;
            let y = outside / (0.8 + 1.1 * dice.z) / max(stands, 0.05);
            let rough = (blotches(vec3f(flat * 30.0, r * 26.0 - time * 3.0)) - 0.5) * 0.030;
            let line = abs(length(vec2f(x, y)) - wide + rough);
            let glow = exp(-line * line / (0.00030 + soft * soft * 0.5)) + 0.45 * exp(-line / 0.035);
            // Laid over the corona, not added to it: added, it would be white.
            c = mix(c, vec3f(1.0, 0.20, 0.05) * (0.75 + 0.5 * glow), clamp(1.3 * glow, 0.0, 1.0) * smoothstep(0.0, 0.5, stands) * step(1.0 - soft, r) * veil);
        }
        // A thin red skin all around.
        c += vec3f(1.0, 0.22, 0.06) * exp(-outside / 0.018) * 0.5;
    }
    // The glare in one's eye.
    c += vec3f(1.0, 0.80, 0.55) * pow(max(dot(dir, to), 0.0), 900.0) * mix(0.05, 0.12, daylight);

    // The disc.
    let disc = 1.0 - smoothstep(1.0 - soft, 1.0 + soft, r);
    if (disc > 0.0) {
        let deep = sqrt(max(1.0 - min(r * r, 1.0), 0.0)); // 1 in the middle, 0 at the edge
        let n = off / size - to * deep;                   // the place on its surface
        let still = vec3f(n.x * g.misc.z + n.z * g.misc.w, n.y, n.z * g.misc.z - n.x * g.misc.w);
        // Towards the edge one sees higher, cooler gas: darker, and redder.
        var face = hue * vec3f(1.12, 1.02, 0.80) * pow(vec3f(0.06 + 0.94 * deep), vec3f(0.12, 0.70, 1.45));
        // Boiling cells, drawn much larger than they are. They fade out
        // before they become finer than the picture can show.
        let fine = 1.0 - smoothstep(0.02, 0.09, soft);
        if (fine > 0.0) {
            let cells = blotches(still * 13.0 + vec3f(0.0, time * 2.0, 0.0));
            let grain = blotches(still * 34.0 + vec3f(time * 4.0, 0.0, 0.0));
            let boil = (cells - 0.5) * 0.36 + (grain - 0.5) * 0.30;
            face *= 1.0 + boil * fine * vec3f(0.6, 1.7, 2.6);
        }
        // The eye makes out spots only where the sun does not dazzle it:
        // through a telescope, or low and red in thick air.
        let height = dot(to, normalize(-g.center.xyz));
        let dazzle = sky * smoothstep(0.03, 0.16, height);
        let clear = fine * (1.0 - dazzle);
        for (var i = 0u; i < select(0u, u32(g.sun_counts.x), clear > 0.01); i++) {
            let spot = g.spots[i];
            let away = length(n - spot.xyz) / spot.w;
            if (away > 2.6) { continue; }
            let wobble = 0.75 + 0.5 * blotches(still * 40.0 + f32(i));
            let shade = 1.0 - smoothstep(0.75, 1.25, away * wobble);
            let core = 1.0 - smoothstep(0.30, 0.62, away * wobble);
            // Bright threads around a spot, seen best near the edge.
            face *= 1.0 + 0.22 * (1.0 - deep) * (1.0 - smoothstep(1.2, 2.6, away));
            face *= mix(vec3f(1.0), vec3f(0.62, 0.40, 0.22), shade * clear);
            face *= mix(vec3f(1.0), vec3f(0.30, 0.16, 0.10), core * clear);
        }
        // Through lit air the eye is dazzled, and sees little but white fire;
        // a low sun is still too bright to show its darker edge.
        face = mix(face, hue * 1.1, max(dazzle, 0.75 * sky));
        c = mix(c, face * (1.0 + 22.0 * dazzle + 9.0 * sky), disc);
    }
    return c * (1.0 - cover);
}
