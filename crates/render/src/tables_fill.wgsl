// Runs once, when the program starts: puts the tables into memory.
@group(0) @binding(0) var<storage, read_write> filled: Tables;

@compute @workgroup_size(1)
fn cs_fill() {
    filled.layers = LAYERS;
    filled.ranges = RANGES;
    filled.zoned = ZONED;
    filled.liquids = LIQUIDS;
    filled.low = LOW;
    filled.high = HIGH;
}
