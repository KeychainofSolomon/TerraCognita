// Gravity, as one system: the drawing code's page of it. The rules are those
// of tc_worldgen::gravity, where each is explained; they are to be kept
// alike. The pull is that of the world below, a planet's or a moon's, handed
// over once in `g.body.w`. No other page may write Earth's pull, or its
// cooling with height, as a number: a test in gravity.rs reads the source.

const EARTH_PULL = 9.81;

// The pull of the world below at its ground, in m/s².
fn world_pull() -> f32 {
    return max(g.body.w, 0.01);
}

// Against Earth's: 1 on Earth.
fn world_against_earth() -> f32 {
    return world_pull() / EARTH_PULL;
}

// Degrees colder for each metre of height.
fn world_cools() -> f32 {
    return 0.0065 * world_against_earth();
}

// How much higher everything in the air reaches than on Earth.
fn world_reach() -> f32 {
    return 1.0 / world_against_earth();
}

// Metres: where the weather ends.
fn world_weather_top() -> f32 {
    return 12000.0 * world_reach();
}

// The speed at which something falls through air, given its speed on Earth.
fn world_falls(on_earth: f32) -> f32 {
    return on_earth * sqrt(world_against_earth());
}
