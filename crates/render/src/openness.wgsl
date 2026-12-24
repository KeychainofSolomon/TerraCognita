// How open each point of a map of heights is to the sky, from 0 to 1.
//
// In eight directions the steepest rise is looked for, over five distances.
// What lies above the horizon found that way is sky.

@group(0) @binding(0) var<uniform> sizes: vec4f; // metres from point to point, points along a side
@group(0) @binding(1) var heights: texture_2d<f32>;

@vertex
fn vs_open(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0, 0.0, 1.0);
}

fn height_at(at: vec2i) -> f32 {
    return textureLoad(heights, clamp(at, vec2i(0), vec2i(i32(sizes.y) - 1)), 0).r;
}

@fragment
fn fs_open(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let here = vec2i(at.xy);
    let own = height_at(here);
    if (own < -15000.0) { return vec4f(1.0); }
    var sum = 0.0;
    for (var d = 0; d < 8; d++) {
        let angle = (f32(d) + 0.5) * 0.7854;
        let dir = vec2f(cos(angle), sin(angle));
        var steepest = 0.0;
        var far = 1.0;
        for (var k = 0; k < 5; k++) {
            let rise = height_at(here + vec2i(round(dir * far))) - own;
            let metres = far * sizes.x;
            // Distant land sinks behind the planet's curve.
            steepest = max(steepest, (rise - metres * metres / 1.27e7) / metres);
            far *= 2.2;
        }
        // Light from low in the sky counts for less than light from above.
        sum += 1.0 / (1.0 + steepest * steepest);
    }
    return vec4f(sum / 8.0);
}
