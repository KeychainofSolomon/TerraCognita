# Buildings from parts: the owner's brief, and how it could be built

Written 25 December 2026 on the `volcanism` line, for whichever line builds it. Nothing of this is built. It is a brief read back and a proposal, to be corrected by the owner before work begins.

## The brief, in the owner's words

"there are only a few things we need to keep in mind with architecture. cell-based procedural buildings, buildings which account for terrain hardness / softness (for our ruin system). for procedural, we'll be designing components for things like tower rooves, tower cylinders/rectangles, doorframes which when mapped onto a surface cut out a passable area. variable cylinders and rectangles in width and height. wooden/thatch types. and yes, we do want individual parts because that way you could have stone walls, thatch roofing, or stone walls, stone flat roofing. or tiled pointed roofing. you get me! for now, just exteriors."

Before it he asked whether humanoid architecture or erosion should come first; the answer given was erosion for anything *placed in the world*, and that design and a parts kit can begin now (see "Order" below).

## What his nine pictures have in common

Described by what is in them, not by where they are from; none is to be copied.

| Seen | What it asks of the kit |
|---|---|
| Round huts of lattice and thatch on platforms round living trunks, joined by rope bridges | A body may be carried by something other than the ground: a trunk, posts, brackets. Bridges that sag |
| Round stone towers with pointed slate roofs, a ring stepping out under the top, domes between them, low houses with tiled roofs below | Cylinders of any width and height; rings that step out; cone, dome and pitched tops; the same top on many bodies |
| A city stacked up a crag, bodies on bodies, a bridge winding up to its gate | Bodies standing on other bodies and on steep rock; one great opening; a walkway that follows the ground |
| A curved stone walkway on arches between pointed roofs | Walkways that bend and are carried on arches |
| Rounded houses of pale plaster grown over rocks, with feet that spread like roots; steps up a rock | Walls that lean inward and swell at the foot; bodies that keep to the rock under them |
| Flat-roofed blocks of mud brick with low domes, close together round a yard | Boxes with flat tops and a low wall round them; domes on boxes; bodies sharing walls |
| Halls with rows of columns, a round hall of many storeys, single tall columns | Columns as a part; rows of them along a curve; storeys |
| A plank bridge to a doorway cut into a sea rock | **A door frame set on a surface that is not a wall of ours: the living rock** |

## The pictures read for profiles (25 December 2026)

The owner: "i want you to 3d analyse the images i sent you to get ideas for component profiles, adjusted for our needs." A profile is the line a part follows from its foot to its top: turned about a round body, or carried along the sides of a box, one line gives a whole part. Read off the pictures by eye, as proportions; forms that buildings of many lands share, none copied.

| Seen in the pictures | As a profile or part | In the kit |
|---|---|---|
| Towers five to six times as high as wide, spreading a little at the foot | Wall profile: straight, with a flared foot | `form=flared-foot` |
| Thin bands round a tower every few metres | Rings up the wall | `courses=N` |
| The top of a tower stepping out by a tenth of its width or more, on brackets, with a toothed low wall | A gallery under the top | `gallery=ring` or `brackets`, `top=flat teeth=yes` |
| A narrower drum above the gallery carrying the spire | A body on a body | `stands=on:N` |
| Spires of 65 to 75 degrees that flatten at the eaves and end in a spike | Crown profile: bell; a spike | `top=bell pitch=70`, `finial=M` |
| Round domes on drums; shallow ribbed domes on flat-roofed blocks; domes drawn to a point; swelling ones | Crown profiles: dome, low dome, ogive, onion; ribs | `top=dome`, `low-dome`, `ogive`, `onion`; `ribs=yes` |
| Drums of falling width one on another, each with its own toothed edge | Bodies stacked, each narrower | three bodies |
| Blocks whose walls lean in by a tenth to a sixth, with a low wall round a flat top | Lean | `lean=0.1`, `top=flat low-wall=0.5` |
| Pale houses with a spreading foot and a rounded shoulder that closes into the top, as if grown | Wall profiles: shouldered, grown | `form=grown`, `top=dome` |
| Tall openings whose sides curve in to meet; pointed gates several storeys high; round heads | Opening heads: tall, pointed, arch | `kind=tall`, `pointed`, `arch` |
| A six- or eight-sided hut of lattice between posts, on a floor wider than itself with a rail, carried high | A many-sided body; stilts, a deck and a rail | `solid=sided sides=6`, `stands=stilts:3 deck=1.3 rail=yes` |
| Thatch reaching far out over the wall, poles lying on it from edge to point | Eaves by the roofing's stuff; ribs | thatch reaches out by more than a quarter; `ribs=yes` |
| Round halls of columns carrying a beam, a drum and dome above | Columns in place of a wall | `columns=yes` |

**Seen and not yet in the kit:** stairs, bridges, rope bridges and walkways on arches between bodies; small turrets carried out on brackets at a tower's corners; buttresses and feet that spread like roots at a few places and not all round; dormers and chimneys as parts of a roof; a low gable carried on columns; a door frame of two leaning posts and a great lintel; rounded corners on boxes; a body round a living trunk; walls that curve along their length. Each is a part to add, not a change to what is there.

## Patterns, colour and depth, read from the pictures (25 December 2026)

The owner: "research patterns for tiled roofs, brick walls, clay walls, by looking at the images i sent you", "look into how colour maps in those images too", "infer depth". Regions of his pictures were cut out and measured: the five commonest colours of each and their shares, how bright the darkest and the lightest tenth are, how strong the colours. Measured by a short script, on fifteen pictures and one sheet of some seventy small ones; the regions were chosen by eye.

**What was measured.**

| Region | Darkest tenth to lightest tenth (of 255) | Strength of colour | Its colours, commonest first |
|---|---|---|---|
| Clay roof tiles, three roofs | 37 to 57, up to 161 to 185 | 0.42 to 0.49 | mid orange-red, dull red-brown, a dark violet (a fifth of all), pale orange, deep maroon |
| Plaster between timbers | 28 to 190 | 0.38 | brown, tan, cream; near-black violet where the timber is |
| Cobbles | 62 to 175 | 0.36 | browns to tan, dark violet-brown joints (a sixth) |
| Great squared blocks, mossy | 30 to 170 | 0.41 to 0.49 | dark olive (over half), mid olive, a pale cream (a tenth) |
| Lime-washed rubble | 52 to 249 | 0.31 | near white (three tenths), brown, dark brown |
| Barrel roofs of plaster | 90 to 229 | 0.24 | dull pinks and greys |
| Slate roofs by moonlight | 17 to 70 | 0.63 | dark teals |
| Block tower by moonlight | 61 to 184 | 0.29 | blue-violets, light to dark |
| Paving laid in arcs | 49 to 175 | 0.10 | greys |
| Old dungeon walls, a whole sheet | 1 to 110; half of it under 42 | 0.31 | dark brown-olive and near black (a third each), grey, a little pale |

**What follows for patterns.**

- **Clay tiles** are tongues with a rounded lip, each lapping the one below, laid by eye: rows wander, no two tiles quite the same width. Every tile has its own colour out of four or five that belong together, from pale orange to deep maroon, in about equal shares. This spread from tile to tile, not any single colour, is what reads as a tiled roof.
- **Slates** are thin and square, in crisp rows, and differ little from one to the next.
- **Squared stone** is two to three times as long as high, in level courses, each block its own grey; what tells the blocks apart is a thin light edge above and a dark joint below, not a difference of colour. Low down and under ledges it is darker and greener.
- **Brick** is long and low with pale mortar standing back; bricks vary from dark to light red-brown, a few nearly black.
- **Clay and plaster** are smooth, with slow blotches of lighter and darker, darker at the foot where rain splashes; where it has fallen away, what is under it shows.

**How colour maps.** A stuff's own colour is narrow; the light does the rest. In every picture what is lit leans warm and what is shaded leans cool, and the shade is never grey or black but a colour: violet under orange tiles, teal by moonlight, brown-olive by torch. The same stone is blue-violet in one picture, olive in another, orange in a third. So a stuff should carry a modest colour of its own, and the world's light and its look should tint it; a stuff must not bring its lighting with it.

**How depth is told.** By how much of a surface is dark. On the clay roofs a fifth is dark gap, so the tiles stand some centimetres proud; on squared stone the joints are a twentieth, so they are shallow; in the dungeon sheet half of everything is near black, and depth there is told by light failing with distance, not by the surface. Three things carry it everywhere: what stands back gets less light; a lip or an edge that faces the light is bright and the one that faces away is dark; and dirt, damp and moss lie where things stand back.

**In the lab's picture now.** Every stuff gives its own colour and how far it stands out at each place; the light is turned by the slopes of that; what stands back gets less; the sun is warm and the sky cool. Brick is a stuff of its own. `dev stuffs` draws them all close by.

## The reading: four things kept apart

The brief's last sentence is the heart of it: stone walls with thatch, or with a flat stone roof, or with a tiled point. So four things must not know of each other more than they need to.

1. **Bodies** (his "cells"): a building is a handful of simple solids, each a **box** or a **cylinder** of its own width, depth and height. Not a grid of equal cubes: "variable cylinders and rectangles in width and height". A body stands on the ground, on another body, or on supports.
2. **Parts**, each fitted to a place on a body:

| Place on a body | Parts |
|---|---|
| Foot | Plinth, spread foot, platform cut into rock, posts or stilts, a terrace wall on a slope |
| Wall (each face of a box, the round of a cylinder) | Plain, leaning in, lattice, with a ring stepping out, with buttresses, a row of columns in place of a wall |
| Opening, laid on a wall | **Door frame**, window, arch, gate. A door frame brings a hole with it: it takes away the wall behind it for the eye and for the walker |
| Top | Cone, pyramid, pitched with gables, flat with a low wall, dome, thatch cap, battlements |
| Between bodies | Stair, bridge, rope bridge, walkway on arches, ladder |

3. **Stuff**: what a part is made of, chosen apart from its shape. Stone (of the rock that is there: the ground already tells its kind and colour), mud brick and plaster, timber, lattice, thatch, tile, slate, shingle.
4. **Rules that say which go together**, so that not every mix is built. These are physics and trade, not taste, and should be stated as numbers with their sources when researched:
   - A top's steepness by its stuff: thatch sheds water only when steep, tile less so, a flat roof needs dry weather or stone.
   - How wide a flat span each stuff can bridge, and when a span needs an arch, a dome or a row of columns.
   - How thick a wall must be for its height, **under the world's own pull** (`Pull`, as `docs/gravity.md` requires: a light world builds taller and thinner).
   - What stuff there is: timber and thatch where trees and reeds grow, stone where rock is near the surface, mud brick where there is clay and little rain.

## Hard and soft ground, and ruins

The ground under a building decides two things: how it is founded when built, and how it fails when left.

| Ground | Built | Left alone |
|---|---|---|
| Bare hard rock | A platform cut into it; walls straight off the rock | Stands longest; loses roof, then floors, then wall tops; little is buried |
| Soft: deep soil, river silt, ash, sand | A wide foot, a platform, or posts | Settles unevenly, leans, cracks; sinks and is buried as more is laid down |
| Slope | Terraces with a wall, or stilts on the low side | The low side goes first; a slide can take all of it |

A ruin would then be worked out, not drawn by hand: from the building's parts and stuff, its age, the ground, the weather and what has happened there, parts are taken away in the order they really go (thatch and timber within decades, floors next, walls from the top down), rubble is laid at the foot, and the ground's own cover (ash, soil, sand, lava) rises round it. The engine already knows some of this at any place: the rock and its age, ash that lies and how long it stays (`lingers.rs`), lava that has run there, and the pull. Wear by water and frost waits for erosion.

**To be settled with the owner:** `docs/world-theory.md` describes the ancient builders' cities as frames of diamond under a living skin of stone, lasting through deep time. Thatch and timber cannot be theirs. This brief is taken to be about **younger peoples**, with the ancients' cities as a separate kind built later from the same kit of bodies and openings but with their own stuff and their own way of failing.

## "For now, just exteriors"

Taken as: the outside is whole and can be walked round and up against; a door frame cuts a hole that can be walked into, and behind it is a dark recess a pace or two deep, no rooms. Nothing in the plan may make rooms impossible later: a body keeps its inner width, depth and height from the start.

## What it needs that the engine does not have

| Need | State |
|---|---|
| Solid shapes drawn in the world that are not the ground | Missing. The same need as rock columns (tier 5 of "Ground that fire makes"), being researched in another window. Build once, use for both |
| Walking and bumping against such shapes, and through a cut opening | Missing |
| A footprint made level, cut or terraced in the ground | Missing; the lava already raises the ground under it by a like means (`Planet::height` = ground + what lies on it) |
| Far away: a cheap outline in place of the parts | Missing |
| Where to build (water, soil, shelter, stone near by) and how the land has worn since | Waits for erosion and rivers |

## Order proposed

1. **A lab for buildings** (made 25 December 2026: `worldgen/src/built.rs`, `app/src/build_lab.rs`, and `dev building`, `dev buildings`, `dev parts`; see `docs/dev-tools.md`), like the plant lab and the sea lab: a window of its own where one building is put together from bodies, parts and stuff and turned about. It needs nothing of the world, so it does not wait for erosion, and it is where the kit is designed and judged by eye. First parts: box and cylinder bodies; cone, pitched, flat and dome tops; a door frame that cuts; stone, timber and thatch.
2. The rules of section 4, researched and with numbers, so that the lab only offers what could stand.
3. Ruin by taking parts away, in the lab, on a slider of years and a choice of ground.
4. Solid shapes in the world (with tier 5), then placing; siting after erosion.

## Open questions for the owner

- ~~How tall are the builders?~~ Answered 25 December 2026: "the builders were human sized, but they can be a bit larger for grandiosity. it's sci-fantasy after all". The lab starts at 1.8 m and goes to 3. Door height, stair rise and storey height follow from it.
- Are the younger peoples one culture or several? Several would be several sets of rules and stuff over the one kit.
- May a building lean on a tree, as in the first picture, in the first version, or is that later?
