# Loose rock: boulders, stones and what falls from a wall

The owner, 26 December 2026: "introduce some larger boulders and such into the world which take qualities from the underlying geology. rock formations. the geology is extremely important these break up the monotony. one such rock should be no larger than 7 meters tall. no wider than double that. they can of course be smaller. we need a rock lab to create some parameters." And: "loose rocks should work the same way as these cliff pieces do".

## One rock, at every size

Until now a loose stone was one lump out of three recipes, in the nearest of four colours; one walked through it. A cliff was a body cut from the layers, worn by weather and held up by its own strength. Now both are the second.

1. **Cut** (`Rock::cut`, `boulders.rs`): a block of its rock, along that rock's own cracks and beds.
2. **Worn** by `hewn.rs`, the code that wears the cliffs: rain, blown sand, water in the seams; what is pressed holds, what bears nothing crumbles, what cannot hold falls. Two things were added there: a block that lies **loose** is open on all sides, and one can be **rolled** by water.
3. **Set down** where the ground says so (`Planet::rocks_near`), in the very colour of the layer there.

| Rock | What it is cut by | What comes of it | Source |
|---|---|---|---|
| Granite | Cracks a metre or three apart, upright and level | Corners go first, for weather comes at them from three sides: rounded blocks, piled, split, some hardly resting | [Spheroidal weathering](https://en.wikipedia.org/wiki/Spheroidal_weathering); [USGS](https://pubs.usgs.gov/of/2004/1007/granite.html) |
| Sandstone | Beds of unlike firmness, with mud between | Ledges and grooves; undercut within a metre of dry ground, where most sand flies; hollows eaten by salt | [Mushroom rock](https://en.wikipedia.org/wiki/Mushroom_rock); [Tafoni](https://en.wikipedia.org/wiki/Tafoni) |
| Limestone | Wide cracks, thick beds | Rain takes it along in runnels | [Dissolution patterns](https://iris.polito.it/bitstream/11583/2872892/3/2021%20the%20hydrodynamic%20Main%20Manuscript.pdf) |
| Basalt | Six-sided columns | Bundles of columns broken off at unlike heights | general knowledge |
| Mudstone | Thin beds | Low, flaky, soon gone: never over 1.4 m | general knowledge |

(Real runnels in limestone are often only centimetres wide; the cells here are a hand to a foot wide, so ours are the coarse ones.)

## Where they lie

- **Where rock is bare:** in drought, in frost, on slopes that shed their soil. In green country only here and there.
- **In groups:** rock comes to the surface in places some hundreds of metres wide, with wide ones between that have none. There it stands as **tors** (three to six great ones side by side along the country's two sets of cracks, leaning on each other), lies in **fields** (up to thirty, thick in the middle), or as **one great one** with what came off it, below it if the ground slopes.
- **Few great, many small:** some five of half the size to each ([fall deposits were measured to follow such a rule](https://pubs.usgs.gov/publication/70258360); the exponent here is ours).
- **At the foot of walls:** what fell from them, fresh and unworn, many small ones and few great.
- Not in rivers (which have stones of their own), not on beaches, and in deep sand only what is tall enough to look out.

**None stands in another.** The great ones are set down first, and a lesser one only where there is room; so does [Unreal's tool for scattering](https://dev.epicgames.com/documentation/en-us/unreal-engine/procedural-content-generation-framework-node-reference-in-unreal-engine) ("self pruning", large to small). What we do not take from there: groups put together by hand and stamped into the land. Ours follow from the rock, its cracks and the slope.

They are solid: one stands on them, wind goes round them, and they give shade (`solid.rs`).

## The rock lab

In the panel, "Rock lab": kind, how it came to lie there, height, breadth, hardness, cracks, beds, how long the weather had it, rain, wind, water, the world's pull. `dev rocks` draws all 45 that the world uses, in some seconds.

## Not done

- **Pieces do not break off while one plays.** `steady.rs` can say when one should.
- Moss lies on them; nothing grows in their cracks.
- They do not darken when wet by their own kind of rock.
- 45 shapes, turned and sized. Seen side by side they may be known again.
