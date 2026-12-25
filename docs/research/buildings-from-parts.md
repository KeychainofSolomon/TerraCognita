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

## Second round of pictures: shapes, roofs, depth, growth (25 December 2026)

The owner sent twenty more, with: "obviously look at these for structural 3d depth too", "look into more building shapes than just 'rectangle' and 'circle'", "extract more roof types from the images too", "pay attention to windows too. windows should be able to snap onto a face much like doors to allow passage. bake collission into these things", "support beams and pillars as well", and "we're right now grabbing components so we can procedurally diversify buildings."

**Measured as before** (regions chosen by eye): ivy on blocks is half as bright as the bare blocks beside it and olive, never a bright green; moss is greyer still; turf is yellow-olive; half-timbered walls at dusk are near black with a few warm lit panes; a sandstone hall by lamplight is strong orange throughout (colour strength 0.75), a ruin in daylight grey-green (0.30). The same lesson as before: the light carries the colour.

**Outlines seen, beyond box and round.** Round-ended bastions; ovals; half rounds against a rock face; wings bent along a curve (a colonnade, an amphitheatre, a curved terrace); many-sided towers; plans of several boxes joined (L, T, a yard between). In the kit: `solid=oval`, `stadium`, `half`, `arc` (with `thick` and `sweep`), `sided`; joined plans are several bodies. All are walked round by one rule, so every part (openings, rings, plinths, tops) works on all of them.

**Roofs seen.** Gables; roofs with a slope at each end; one slope against a higher wall; barrels over long rooms; steep-below-flat-above; roofs in tiers with eaves at each; turf over mounds; green scales; domes of several heights. In the kit: `top=hip`, `shed`, `vault`, and the crowns `mansard` and `tiered`, with roofing `turf` and `copper`. A bent wing takes a ridge or a barrel along its bend.

**Depth in the build itself.** No front in the pictures is one flat face. Counting outward: hollows and niches set back; the wall; strips standing out up it; bands and a foot stepping out; brackets, galleries and eaves furthest. Three to five such steps within a pace is what makes a front read as built. In the kit: `kind=niche`, `pilasters=N`, `plinth=M`, with `courses` and `gallery` from before; upper storeys that jut are a wider body on a narrower.

**Beams and pillars.** Struts under eaves and under floors on posts; rows of beam ends under flat earthen roofs; columns in rows and alone. In the kit: `braces=yes`, `beams=yes`, `columns=yes`; a pillar alone is a thin round body with a foot and a ring.

**Windows, passing and meeting.** Every opening but a niche is a real gap in the faces and tells where one may pass (`Hole`, with its kind: a window's threshold is its sill). The faces themselves are what is solid: `Shape::meets` tells what a line meets first, `lets_pass` whether a walker's width gets from one place to another, `floor` what is stood on. The dark back of an opening is told as the inside, where an outside without an inside ends.

**Growth.** In half the pictures plants have taken the stone. `growth=0..1`: ivy climbs from the ground in patches and thins upward, moss lies on what faces up.

**Framed walls.** `wall=framed`: posts, rails and slanting braces of dark timber with plaster between.

**By chance.** `Building::sprung(seed)` puts a building together out of one of five ways of building (towers of stone, blocks of earth, framed houses, halls of columns, grown houses), every choice within the rules. Three hundred seeds give three hundred different buildings without a fault (tested). This is the first use of the parts for what they are gathered for.

**Seen and still missing:** stairs, bridges and walkways between bodies; dormers; shutters and panes in windows; tracery; lit windows by night; fluted and banded columns, and broken ones; corner turrets carried out on brackets; rock-cut fronts that are part of the ground; cracks, fallen stones and broken tops (the ruin step); trees growing from ledges.

## Third round of pictures: ways of building, and what goes together (25 December 2026)

Eight more pictures: a marsh village, two castles, a great church in
mist, a bell tower, a broken round tower, a town of shacks on a crag.

What they show that the kit did not have as a way of building:

| Seen | Reading | In the kit as |
|---|---|---|
| Houses with stone below, frame above, thatch so deep it rounds the eaves; a round tower whose thatch lies in tiers | one village, three parts | way `marsh` |
| Square towers under four-sided points beside round towers under cones; walls with teeth on a row of small arches; a gate between two towers | a castle is towers joined by walls | `keep`, now with a wall, a gate and a lesser tower |
| A long high body, pointed windows as tall as the wall, piers between them, every pier and tower ending in a needle | upward lines repeated at every size | way `spire` |
| Square storeys, each ending in a band on small arches; arches in threes, set back in steps; an eight-sided lantern under a dome | the same edge at every storey | way `belfry` |
| A tower broken off slanting, its stones lying round it | the ruin step | not yet |
| A covered way on posts from house to house; plank walks with posts and rope; a rounded gable with an arched window in the thatch; small turrets on the corners of a tower | joining parts and small parts | not yet |

A way of building is a set of parts (`Style::set`). Ways that one country
would build side by side are a family (`Family`). The northern family
holds keep, framed, marsh, spire and belfry: stone, timber frame, thatch,
slate, steep points.

## Segments (the owner's rule, 25 December 2026)

A building is a ground storey, then as many storeys as it has, each a
segment of its own that slots in on the one under it, and last a roof. A
building with no further storey simply has one of the roofs on its
ground storey. Every way of building has its own ground storeys, storeys
and roofs, and they may be mixed (`Building::stacked`).

Restored from the fourth round of pictures (ruins as they stand today,
built here as they would have stood whole): `front` (a deep porch of
columns on a foot under a low gable, and over it a round of columns
under a low point), `stupa` (a wide brick terrace, a plastered square
body with a niche between strips on each side, eight-sided rings, a bell
and a long spike), `prang` (a square tower on a high foot, a door on one
side and blind doors on the others, storeys that grow smaller, a bud).
Not taken: the great carved faces, and cutting a front into living rock.

## The ancient builders' set (25 December 2026)

Decided already in `world-theory.md`: a frame of black diamond in small
pieces, under a living skin of stone; black shows where the skin has lost
ground. The owner first saw the skin pale, then chose dark stone after
seven reference pictures.

Read from those pictures:

| Seen | In the kit as |
|---|---|
| Colossal masses that lean in, on buttresses that spread at the foot | `lean`, `fins` |
| Edges of three stacked slabs, each reaching further, repeated partway up a pier | gallery `slabs`, and thin rings drawn as two slabs |
| Free-standing rings, open below, on slab blocks | piece `ring` |
| Curved ribs leaning together and broken off short | piece `ribs` |
| Causeways on arches between piers in two heights | piece `span` |
| Sheaves of tall six-sided crystals with cut points; one crowning a mass | piece `crystals` |
| Great plates of dark stone, rust in patches, edges worn pale; labyrinths and flutes carved in some | stuff `skin` |
| Crystal that throws back sea-green, violet and rose | stuff `diamond` |

Not taken: gold domes, stairs, figures on the scale of the walls.

What is known, and what is taken from it:

| Known | Taken from it |
|---|---|
| Corals build stone in forms set by light and moving water. Branching kinds grow 10 to 20 mm a year, massive ones about 1 mm | The skin is grown in plates and heals from the rim of a wound |
| Bone lays itself down along the lines of force | The frame runs in slanting crosses from the top to the foot, closest where it carries |
| Termites raise mounds with no plan, each answering what the others left | A city as a process: the skin grows where it is worn |
| Diamond of many small crystals is far tougher than a single one, but burns in air from about 700 degrees | The frame is many shards that can be replaced, and is kept covered |

"Xenoarchitecture" as a field gave little to build from: most of it is
essays on novels.

**Three states.** `bared` runs from 0 to 1. At 0 all is stone. Between,
the skin is gone in patches (`built::lost` says where, so that shape and
picture agree), one sees its thickness, the frame and through it; round a
wound the stone is dead and grey, and at its rim new stone grows. At 1
the frame stands alone, crystals growing out where its struts meet.

Sources: https://www.nature.com/scitable/knowledge/library/coral-reefs-15786954 ,
https://coris.noaa.gov/about/what_are ,
https://link.springer.com/article/10.1007/s00040-019-00719-7 ,
https://news.harvard.edu/gazette/story/2019/02/how-do-tiny-termites-make-such-massive-mounds/ ,
https://pmc.ncbi.nlm.nih.gov/articles/PMC10604682 ,
https://en.wikipedia.org/wiki/Carbonado ,
https://en.wikipedia.org/wiki/Material_properties_of_diamond ,
https://journals.open.tudelft.nl/footprint/article/view/6927

## The fusion set (25 December 2026)

A set of its own, with shapes of its own at every tier, not old parts
stacked. The method is that of shape grammars for hybrid design (done for
minarets): substitute, transform, and merge parts of the parents' shapes
within one set of rules. What makes one building of it: one shape of arch
all the way up, one roofing stuff, heavy below and light above.

| Tier | Shape | Bred from |
|---|---|---|
| Ground | `stepped`: a square folded back at its corners, leaning in | prang and temple (folds), earthen (lean, beam ends), belfry (square) |
| Ground | `star`: two squares laid across each other | temple (squares), keep and spire (many sides) |
| Ground | `lobed`: bows round a middle | hall and front (the round of columns), grown (swelling), keep (round tower) |
| Ground | `soft`: a box with round corners, spreading at the foot | framed and marsh (the house's box), earthen, keep (the foot) |
| Storey | `broached`: a square that turns to eight sides as it climbs | belfry and prang (square), spire and stupa (eight sides) |
| Storey | the ground's outline again in a timber frame | framed, marsh, with whichever outline it stands on |
| Storey | a lantern of eight bows | belfry (lantern), front (round of columns) |
| Between | `skirt`: a narrow roof round the wall over the ledge | marsh and framed (eaves), temple (an edge at every storey) |
| Roof | `budded`: swelling tiers up to a bud | prang, stupa (rings), grown (onion) |
| Roof | `swept`: swept eaves, a neck, a dome, a needle | marsh (bell), hall (dome), spire (needle) |
| Roof | `capped`: a skirt, a drum, a small roof | framed and stilt (steep roof), hall (drum), temple (tiers) |
| Opening | `ogee`: swells, then draws up to a tip | pointed (keep, spire), onion (grown) |
| Opening | `foiled`: three bows | arch (belfry, earthen), the bowed plan |

Stilts lend their roof but not their posts: a heavy ground storey does
not stand on them. The stupa lends its rings, not its solid body.

The square that turns to eight sides is an old answer: a squinch bridges
the corner of a square room so that a dome can stand on it, and spreads
the dome's weight over both walls. Here the same cut is on the outside.
Star plans come of turning a square about its middle.

Sources: https://vbn.aau.dk/files/43874731/ecaade2010_022_Chase.pdf ,
https://www.mit.edu/~tknight/IJDC/page_introduction.htm ,
https://en.wikipedia.org/wiki/Squinch ,
https://www.sas.upenn.edu/ancient/masons/abstracts/Agudo/D-Khostaria.html ,
https://en.wikipedia.org/wiki/Bhumija ,
https://en.wikipedia.org/wiki/Hoysala_architecture

## Insides: what older editors did, and what is done here (25 December 2026)

The owner named four to look at, and wanted "a bit more freedom" than the
first of them gives.

| Editor | How its rooms go together | Taken from it | Not taken |
|---|---|---|---|
| Neverwinter Nights, Aurora | Square tiles that fit by the ground named at each corner, by what crosses each edge, and by corner height; the toolset picks and turns a tile that fits; larger rooms are ready groups of tiles | The program, not the maker, sees to it that neighbours fit; pieces of several cells that turn | A fixed list of tiles: a joint nobody drew cannot be built |
| Morrowind, Construction Set | Free pieces laid by hand on a grid of half a piece, turned by 45 degrees; an inside should answer to its outside | Insides laid within the true walls and door of the outside | Fitting by hand and by eye |
| Tomb Raider, Level Editor | Rooms are sheets of squares whose floor and ceiling go up and down in quarter steps; rooms join through openings at the side and also above and below | Shafts and bridges: a room may open to the one under it | Raised floors within a room (only the dais does so yet) |
| Daggerfall | Ready blocks of many rooms on a flat grid, up to 32; each inner block has two openings on each of its four sides, at set places, one higher than the other; border blocks close the rim | Always closing the rim. For the vaults to come: openings at set places, so any block meets any other | Few blocks used often: players know them again |

Kits of later games by the makers of Morrowind keep one footprint, with
small rooms, large rooms and halls as multiples of it. Here that is 4 m.

**More freedom** comes from not having tiles. A plan only says which cell
belongs to which room; walls, doorways and rails are worked out from that.
So a new arrangement is a few lines, holds on a floor of any outline, and
turns and mirrors without anything else being drawn.

**Proposed next: vaults under the monoliths**, in the way of Daggerfall:
blocks of rooms on a grid with openings at set places on two heights, each
block arranged as the floors above are, so no two need be alike. Its
known faults to avoid: too vast by default, and sameness.

Sources: Aurora: <https://nwn.wiki/x/SQBRB>, <https://nwn.wiki/x/WQBRB>.
Construction Set: <https://en.uesp.net/wiki/Morrowind_Mod:Editing_Interiors>,
<https://cs.uesp.net/wiki/Tileset>. Level Editor:
<https://tombraiderwiki.org> (Block), <https://tombengine.com>. Daggerfall:
<https://en.uesp.net/wiki/Daggerfall:Dungeons>,
<https://forums.dfworkshop.net/viewtopic.php?p=19227>.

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
