// The tables that ground.rs and liquid.rs write, as they lie in the graphics
// card's memory. A constant table inside a shader is copied for every pixel
// that looks up a row by number, and it is large. Here it is stored once, and
// a pixel reads only the rows it needs.

// One row of the table of ground covers, and one of its ranges. The table
// itself (RANGES, LAYERS, ZONED) is written by ground.rs and put in front of
// this text; what the numbers mean is explained there.
struct Range {
    axis: u32,
    at: vec4f, // rises from x to y, falls from z to w
};

// One row of the table of liquids, written by liquid.rs.
struct Liquid {
    body: vec4f, // its own colour; w: how well it mirrors the sky
    how: vec4f,  // x: how lively, from water's 1 towards 0; y: share of its surface that bubbles
    glow: vec4f, // light that its bubbles give off at night
};

struct Layer {
    first: u32,   // its ranges
    count: u32,
    most: f32,
    seat: f32,    // where on the lie of the land it lies, from low to high
    edge: f32,    // its rim: 0 crisp, 1 feathered
    kin: f32,     // how far its colours lean to the ground it lies on
    single: u32,  // if 1, it spreads as single figures of its pattern
    stands: u32,  // 0: nothing stands on it. 1: its figures stand as plants near the camera. 2: as trees, which shade the ground
    pattern: u32,
    size: f32,    // of a figure, in metres
    fill: f32,    // share of a patch that the figures take
    ground: vec4f,
    figure: vec4f,
    accent: vec4f, // colour and share of single squares
    glow: vec4f,   // the same for squares that shine at night
    liquid: u32,   // if its figures are pools: which liquid; 99 if none
};

struct Tables {
    layers: array<Layer, LAYER_COUNT>,
    ranges: array<Range, RANGE_COUNT>,
    zoned: array<array<vec3f, 5>, ZONED_COUNT>,
    liquids: array<Liquid, LIQUID_COUNT>,
    low: array<u32, LOW_COUNT>,
    high: array<u32, HIGH_COUNT>,
};
