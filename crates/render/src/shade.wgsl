// What keeps light away. Joined to `planet.wgsl`. The maps are made by
// shade.rs, which explains them.

struct Shades {
    lamp: vec4f,     // direction to the light that throws shadows; w: how dark they are
    which: vec4f,    // x: 1 if that is the moon, y: 1 if there are plants, z: how much the land's shade counts, w: hollows
    sizes: vec4f,    // metres to a point of the near and the far plant map, metres they are deep, highest mountain
    reach: vec4f,    // metres from the middle to the edge of the near and the far map; z: mist; w: metres that the torch reaches, 0 without one
    plants: array<mat4x4f, 4>, // from a place seen from the camera to one on a map; the last is the torch's
    land: array<LandMap, 6>,
};
struct LandMap {
    x: vec4f, // across and along the map, from -1 to 1
    y: vec4f,
    more: vec4f, // height that counts as 0, metres from middle to edge
};
@group(3) @binding(0) var<uniform> shades: Shades;
@group(3) @binding(1) var plant_maps: texture_depth_2d_array;
@group(3) @binding(2) var plant_test: sampler_comparison;
@group(3) @binding(3) var land_maps: texture_2d_array<f32>;
@group(3) @binding(4) var open_maps: texture_2d_array<f32>;
@group(3) @binding(5) var evenly: sampler;

// A map while it is being drawn.
struct Drawing {
    view: mat4x4f,
    more: vec4f,
};
@group(1) @binding(2) var<uniform> drawing: Drawing;

const LAND_POINTS = 256.0;
const PLANT_POINTS = 2048.0;

// Points strewn evenly over a disc: the k-th of n.
fn on_disc(k: i32, n: f32) -> vec2f {
    let r = sqrt((f32(k) + 0.5) / n);
    let a = f32(k) * 2.39996;
    return vec2f(cos(a), sin(a)) * r;
}

// ---- Drawing the maps.

@vertex
fn vs_plant_shade(@location(0) corner: vec4f, @location(1) place: vec4f, @location(2) more: vec4f, @location(5) kept: vec2f, @location(3) on_card: vec2f, @location(4) tint: vec3f) -> PlantShade {
    var out: PlantShade;
    let p = plant_point(corner, place, more.x, kept);
    out.clip = drawing.view * vec4f(p.rel, 1.0);
    out.card = select(0.0, 1.0, corner.w >= 2.5);
    out.on_card = on_card;
    return out;
}

struct PlantShade {
    @builtin(position) clip: vec4f,
    @location(0) card: f32,
    @location(1) on_card: vec2f,
};

@fragment
fn fs_plant_shade(in: PlantShade) {
    let leaf = textureSample(leaves, leaves_look, in.on_card).a;
    if (in.card > 0.5) {
        // A real crown is full of small gaps that a card cannot show. Its
        // shadow has them: that is where flecks of sun on the ground come from.
        // The gaps are as wide as those between twigs, about a third of a
        // metre on a spray, and wider than the points of either map: smaller
        // ones would blink with every flutter of the leaf.
        let bit = floor(in.on_card * 26.0);
        let gap = fract(sin(dot(bit, vec2f(12.9898, 78.233))) * 43758.5453);
        if (leaf < 0.5 || gap < 0.42) { discard; }
    }
}

// A piece of cliff with an inside. The maps of the land hold one height for
// each place and know nothing of roofs; so it throws its shadow here, where
// what stands is seen from the light.
@vertex
fn vs_rock_shade(@location(0) offset: vec3f, @location(4) parent: vec4f, @location(5) patch_center: vec3f, @location(12) river: vec4f) -> @builtin(position) vec4f {
    // The water of a cave throws none: what swims in it would be in the dark.
    if (river.x > 0.0 && parent.y > 1.5) { return vec4f(0.0, 0.0, -1.0, 1.0); }
    return drawing.view * vec4f(patch_center + offset, 1.0);
}

@fragment
fn fs_rock_shade() {}

struct LandPoint {
    @builtin(position) clip: vec4f,
    @location(0) height: f32,
};

@vertex
fn vs_land(
    @location(0) offset: vec3f,
    @location(1) height: f32,
    @location(4) parent: vec4f,
    @location(5) patch_center: vec3f,
    @location(6) morph: vec2f,
    @location(7) fade: f32,
) -> LandPoint {
    let own = patch_center + offset;
    let far = clamp((length(own) - morph.x) / (morph.y - morph.x), 0.0, 1.0);
    let share = max(far, fade);
    let above = max(height + parent.w * share, 0.0);
    var out: LandPoint;
    let at = drawing.view * vec4f(own + parent.xyz * share, 1.0);
    // Where grounds overlap, the higher one stays.
    out.clip = vec4f(at.xy, clamp((above + 1000.0) / 40000.0, 0.0, 1.0), 1.0);
    out.height = above - drawing.more.x;
    return out;
}

@fragment
fn fs_land(in: LandPoint) -> @location(0) vec4f {
    return vec4f(in.height, 0.0, 0.0, 1.0);
}

// ---- Reading them.

// 1 while the light on a piece of cliff is worked out, and how much of the
// sun the land around leaves in sight.
var<private> in_rock: f32 = 0.0;
var<private> land_sun: f32 = 1.0;
// The colour that the edge of the land's shadow has there.
var<private> rim_hue: vec3f = vec3f(1.0);

// Height above the sea of a place given from the camera. Exact near by,
// where the planet's centre is too far away to count from.
fn height_of(rel: vec3f) -> f32 {
    let up = normalize(-g.center.xyz);
    let rise = dot(rel, up);
    return g.misc.x + rise + (dot(rel, rel) - rise * rise) / (2.0 * g.center.w);
}

// The land under or over a place, from the finest map that holds it, but no
// finer than `finest`. y: metres to a point of that map; 0 if none holds it.
fn land_at(rel: vec3f, finest: i32) -> vec2f {
    var found = vec2f(0.0);
    var last = vec2f(0.0);
    var left = 1.0;
    for (var k = finest; k < 6; k++) {
        let m = shades.land[k];
        // A map wider than a small world would fold its far side onto this one.
        if (m.more.y > g.center.w * 0.3) { break; }
        let at = vec2f(dot(m.x.xyz, rel) + m.x.w, dot(m.y.xyz, rel) + m.y.w);
        let edge = max(abs(at.x), abs(at.y));
        if (edge < 0.96) {
            let h = textureSampleLevel(land_maps, evenly, at * vec2f(0.5, -0.5) + 0.5, k, 0.0).r;
            let here = vec2f(h + m.more.x, 2.0 * m.more.y / LAND_POINTS);
            // Near its edge a map runs over into the next, so that no shadow jumps there.
            let share = left * (1.0 - smoothstep(0.80, 0.96, edge));
            found += here * share;
            left -= share;
            last = here;
            if (left <= 0.001) { break; }
        }
    }
    if (last.y <= 0.0) { return vec2f(-20000.0, 0.0); }
    return found + last * left;
}

// How a ray towards a light passes over the land at `t` metres on its way: under 0
// the light is hidden, over 1 all of it is seen, and beyond that how much room
// there is to spare. `step`: metres to the next look, which says how fine a map
// is worth asking.
fn land_gap(rel: vec3f, h0: f32, towards: vec3f, climb: f32, t: f32, step: f32) -> f32 {
    let ray = h0 + t * climb + t * t * (1.0 - climb * climb) / (2.0 * g.center.w);
    let finest = i32(clamp(log2(step / 24.0) * 0.5, 0.0, 5.0));
    let land = land_at(rel + towards * t, finest);
    return 0.5 + (ray - land.x + land.y * 0.10) / (t * 0.055);
}

// So much room to spare, and no ridge that was stepped over can reach the ray.
const LAND_CLOSE = 3.0;

// Share of a light, drawn as a wide disc, that the land leaves in sight.
// Walks towards it, each step longer than the last, and keeps the narrowest
// gap between the ray and the land. `steps`: more finds narrower ridges.
fn land_shade(rel: vec3f, height: f32, towards: vec3f, steps: i32) -> f32 {
    if (shades.which.z <= 0.0) { return 1.0; }
    let up = normalize(rel - g.center.xyz);
    let climb = dot(up, towards);
    if (climb < -0.12) { return 1.0; } // no light to take away
    let level2 = 1.0 - climb * climb;
    let start = land_at(rel, 0);
    if (start.y <= 0.0) { return 1.0; }
    // The maps are coarser than the ground. A place stands on the land, not
    // in it, or everything would shade itself.
    let h0 = max(height, start.x) + 0.6;
    // Beyond this the ray is higher than any mountain.
    let end = clamp((shades.sizes.w - h0) / max(climb, 0.004), 200.0, 3.0e5);
    var t = max(start.y * 1.2, 7.0);
    let growth = pow(end / t, 1.0 / f32(steps));
    var share = LAND_CLOSE;
    var nearest = t;
    for (var i = 0; i < steps; i++) {
        let ray = h0 + t * climb + t * t * level2 / (2.0 * g.center.w);
        if (ray > shades.sizes.w) { break; }
        let seen = land_gap(rel, h0, towards, climb, t, t * (growth - 1.0));
        if (seen < share) {
            share = seen;
            nearest = t;
        }
        if (share <= 0.0) { break; }
        t *= growth;
    }
    // Far out a step is hundreds of metres long, and a ridge can stand between
    // two of them. So where the ray went close over the land it looks again, on
    // both sides of where it was closest, twice as finely each time. What lies
    // in full shade, or far under the ray, needs none of this.
    if (share > 0.0 && share < LAND_CLOSE) {
        var wide = growth;
        for (var i = 0; i < 2; i++) {
            wide = sqrt(wide);
            let middle = nearest;
            for (var side = 0; side < 2; side++) {
                let at = select(middle / wide, middle * wide, side == 1);
                let seen = land_gap(rel, h0, towards, climb, at, at * (wide - 1.0));
                if (seen < share) {
                    share = seen;
                    nearest = at;
                }
            }
            if (share <= 0.0) { break; }
        }
    }
    share = clamp(share, 0.0, 1.0);
    return mix(1.0, share * share * (3.0 - 2.0 * share), shades.which.z);
}

// A place on a plant map: across and along from 0 to 1, and its depth.
fn on_map(k: i32, rel: vec3f) -> vec3f {
    let at = shades.plants[k] * vec4f(rel, 1.0);
    return vec3f(at.xy * vec2f(0.5, -0.5) + 0.5, at.z);
}

// Share of the light that plants let through. Shadows are crisp where a
// thing touches the ground, and soften with the height of what throws them.
fn plant_shade(rel: vec3f, n: vec3f) -> f32 {
    let far = length(rel);
    if (shades.which.y <= 0.0 || far > shades.reach.y) { return 1.0; }
    // How far above, towards the light, hangs what stands in the way?
    let wide = on_map(1, rel + n * 0.25);
    var gap = 0.0;
    var found = 0.0;
    let look = 1.4 / shades.reach.y * 0.5;
    for (var i = 0; i < 7; i++) {
        let spot = clamp(wide.xy + on_disc(i, 7.0) * look, vec2f(0.0), vec2f(0.999));
        let d = textureLoad(plant_maps, vec2i(spot * PLANT_POINTS), 1, 0);
        if (d < wide.z - 0.0004) {
            gap += wide.z - d;
            found += 1.0;
        }
    }
    var soft = 0.05;
    if (found > 0.0) { soft = clamp(gap / found * shades.sizes.z * 0.028, 0.05, 1.3); }
    // Wide edges are read from the coarse map, where few looks fill them.
    // Between the two maps there is no switch but a slow change: a switch
    // would jump back and forth where the edge's width is uncertain.
    let near = (1.0 - smoothstep(0.75, 0.95, far / shades.reach.x)) * (1.0 - smoothstep(0.30, 0.75, soft));
    var share = 0.0;
    if (near > 0.0) { share += near * edge_share(rel, n, 0, min(soft, 0.6)); }
    if (near < 1.0) { share += (1.0 - near) * edge_share(rel, n, 1, soft); }
    // What stands low over the ground is grass and herbs: blades with air
    // between them, which let much of the light by. Their shadow is a dimming,
    // not a black patch. A crown some metres up shades in full.
    var low_over = 0.0;
    if (found > 0.0) { low_over = gap / found * shades.sizes.z; }
    // (A ledge of rock is no grass: under it the shade is whole.)
    share = mix(1.0, share, mix(0.30, 1.0, max(smoothstep(0.35, 3.0, low_over), in_rock)));
    return mix(share, 1.0, smoothstep(0.78, 0.98, far / shades.reach.y));
}

// The share of light on one map, its edge `soft` metres wide.
fn edge_share(rel: vec3f, n: vec3f, k: i32, soft: f32) -> f32 {
    let point = select(shades.sizes.y, shades.sizes.x, k == 0);
    let reach = select(shades.reach.y, shades.reach.x, k == 0);
    let at = on_map(k, rel + n * (point * 1.5 + 0.02));
    let spread = max(soft, point * 1.2) / (2.0 * reach);
    var sum = 0.0;
    for (var i = 0; i < 14; i++) {
        sum += textureSampleCompareLevel(plant_maps, plant_test, at.xy + on_disc(i, 14.0) * spread, k,
            at.z - (0.03 + soft * 0.35) / shades.sizes.z);
    }
    return sum / 14.0;
}

// Metres before the torch, from a depth on its map: as `torch_view` in shade.rs.
const TORCH_NEAR = 0.12;
const TORCH_WIDE = 2.144; // the tangent of half its width
const FLAME = 0.045; // metres from the middle of the flame to its rim

fn before_torch(depth: f32) -> f32 {
    let end = shades.reach.w;
    return TORCH_NEAR * end / (end - depth * (end - TORCH_NEAR));
}

// The share of the flame that a place sees. The flame has a width: a shadow is
// crisp where a thing touches the rock and loosens with the way behind it.
// `away`: metres from the flame.
fn torch_share(rel: vec3f, n: vec3f, away: f32) -> f32 {
    if (shades.reach.w <= 0.0) { return 1.0; }
    let seen = shades.plants[3] * vec4f(rel + n * (0.015 + 0.006 * away), 1.0);
    if (seen.w < 2.0 * TORCH_NEAR) { return 1.0; }
    let at = seen.xy / seen.w;
    // (Beside the map it is close to the hand, or behind.)
    let edge = max(abs(at.x), abs(at.y));
    if (edge > 0.99) { return 1.0; }
    let on = at * vec2f(0.5, -0.5) + 0.5;
    let point = 1.0 / PLANT_POINTS;
    // What stands in the way, and how far before it?
    let look = max(FLAME / (TORCH_NEAR * 6.0 + 0.3 * seen.w) / (2.0 * TORCH_WIDE), 2.0 * point);
    var before = 0.0;
    var found = 0.0;
    for (var i = 0; i < 8; i++) {
        let spot = clamp(on + on_disc(i, 8.0) * look, vec2f(0.0), vec2f(0.9995));
        let d = before_torch(textureLoad(plant_maps, vec2i(spot * PLANT_POINTS), 3, 0));
        if (d < seen.w * 0.985 - 0.03) {
            before += d;
            found += 1.0;
        }
    }
    if (found == 0.0) { return 1.0; }
    before /= found;
    let soft = max(FLAME * (seen.w - before) / before / seen.w / (2.0 * TORCH_WIDE), 1.2 * point);
    // Held against a place a little nearer to the flame than itself.
    let nearer = seen.w * 0.99 - 0.015;
    let end = shades.reach.w;
    let depth = end * (nearer - TORCH_NEAR) / (nearer * (end - TORCH_NEAR));
    var sum = 0.0;
    for (var i = 0; i < 12; i++) {
        sum += textureSampleCompareLevel(plant_maps, plant_test, on + on_disc(i, 12.0) * soft, 3, depth);
    }
    return mix(sum / 12.0, 1.0, smoothstep(0.90, 0.99, edge));
}

// The same for one point in the air, with a single look.
fn plant_shade_quick(rel: vec3f) -> f32 {
    let at = on_map(1, rel);
    if (shades.which.y <= 0.0 || max(abs(at.x - 0.5), abs(at.y - 0.5)) > 0.49) { return 1.0; }
    return textureSampleCompareLevel(plant_maps, plant_test, at.xy, 1, at.z);
}

// And for low plants: four looks at the coarse map.
fn plant_shade_low(rel: vec3f) -> f32 {
    let far = length(rel);
    if (shades.which.y <= 0.0 || far > shades.reach.y) { return 1.0; }
    let at = on_map(1, rel);
    var sum = 0.0;
    for (var i = 0; i < 4; i++) {
        sum += textureSampleCompareLevel(plant_maps, plant_test, at.xy + on_disc(i, 4.0) * 0.4 / (2.0 * shades.reach.y), 1, at.z - 0.0002);
    }
    return mix(sum / 4.0, 1.0, smoothstep(0.78, 0.98, far / shades.reach.y));
}

// Share of the sky that no plant covers, over a circle of a few metres.
fn overhead(rel: vec3f, looks: i32) -> f32 {
    let far = length(rel);
    if (shades.which.y <= 0.0 || far > shades.reach.y) { return 1.0; }
    let up = normalize(-g.center.xyz);
    let at = on_map(2, rel + up * 1.2);
    var sum = 0.0;
    for (var i = 0; i < looks; i++) {
        sum += textureSampleCompareLevel(plant_maps, plant_test, at.xy + on_disc(i, f32(looks)) * 5.5 / (2.0 * shades.reach.y), 2, at.z);
    }
    return mix(sum / f32(looks), 1.0, smoothstep(0.70, 0.98, far / shades.reach.y));
}

// How much of the sky's light reaches a place: less in valleys, less under trees.
fn sky_share(rel: vec3f, low: bool) -> f32 {
    if (shades.which.w <= 0.0) { return 1.0; }
    var open = 1.0;
    if (shades.which.z > 0.0) {
        // So many maps count together. Where the finest ends, the next one joins
        // by as much as it leaves.
        var left = select(3.0, 1.0, low);
        for (var k = 0; k < 6 && left > 0.0; k++) {
            let m = shades.land[k];
            if (m.more.y > g.center.w * 0.3) { break; }
            let at = vec2f(dot(m.x.xyz, rel) + m.x.w, dot(m.y.xyz, rel) + m.y.w);
            let inside = min(1.0 - smoothstep(0.80, 0.96, max(abs(at.x), abs(at.y))), left);
            if (inside > 0.0) {
                let o = textureSampleLevel(open_maps, evenly, at * vec2f(0.5, -0.5) + 0.5, k, 0.0).r;
                // Darker than in truth: a hollow should feel like one.
                open *= mix(1.0, o * o, inside * shades.which.z);
                left -= inside;
            }
        }
    }
    let trees = mix(0.85, 1.0, overhead(rel, select(10, 4, low)));
    return mix(1.0, open * trees, shades.which.w);
}

// Sun, moon and sky at a place after all that stands in their way. The soft
// rim of a shadow takes a colour of its own, if the look has one.
// `thin` things, as leaves, are also lit from behind. `low` plants are many
// and hide one another: theirs is read with a few looks only.
// Light on water, foam and ice: the same shadow, without its coloured edge. On
// white foam that was a red line. (Of what `shaded` told last.)
fn on_water(light: SeaLight) -> SeaLight {
    var out = light;
    if (shades.which.x > 0.5) { out.moon /= rim_hue; } else { out.sun /= rim_hue; }
    return out;
}

fn shaded(all: SeaLight, rel: vec3f, height: f32, n: vec3f, thin: bool, low: bool) -> SeaLight {
    var out = all;
    let distance = length(rel);
    if (shades.lamp.w > 0.0) {
        let lamp = shades.lamp.xyz;
        var share = 1.0;
        // The coloured rim belongs to the long shadows of the land. Under a
        // tuft of grass the whole shadow is rim: with a red rim it looked
        // like a stain of blood. So what plants throw has none.
        var of_land = 1.0;
        var of_plants = 1.0;
        if (thin || dot(n, lamp) > -0.35) {
            of_land = land_shade(rel, height, lamp, select(select(20, 14, distance > 4.0e3), 7, low));
            share = of_land;
            land_sun = of_land;
            if (share > 0.0) {
                if (low) { of_plants = plant_shade_low(rel); } else { of_plants = plant_shade(rel, n); }
                share *= of_plants;
            }
        }
        let rim = 4.0 * of_land * (1.0 - of_land) * of_plants * g.look[15].w;
        let kept = mix(1.0, share, shades.lamp.w);
        let hue = mix(vec3f(1.0), g.look[15].rgb, rim * shades.lamp.w);
        rim_hue = max(hue, vec3f(0.05));
        if (shades.which.x > 0.5) { out.moon *= kept * hue; } else { out.sun *= kept * hue; }
    }
    out.base *= sky_share(rel, low);
    return out;
}
