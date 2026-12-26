# Research: stone that curls. Overhangs, towers, layers, and stones that only rest

Looked up and thought through on 24 December 2026, by the window that has volcanism (branch `volcanism`). Nothing here is built, and nothing here was measured: every cost is an estimate.

**Asked by the owner**, with fifteen pictures: "there's no 'curvature' possible in the landscape, does that make sense? like there's no overhangs, no curling of stone, the sorts of things that create interesting geological formations." Then: "in the case of leaning stones though, have the wobbling stone on top be kept there by physics rather than being part of the column supporting it." And: "look into how others have tackled this issue in their games engines. the less there's reliance on tacked-on assets the better."

Also said there: "yes, frothy coasts are a flaw. as are the straight mountain ranges."

## The answer in short

1. **It makes sense, and the cause is exact.** Our ground is a height map: for each spot on the planet's surface, one height. A cliff that leans out, a tower with a neck, an arch, a cave: each has two or more surfaces over the same spot. The engine cannot hold them, however fine it gets.
2. **Others solved it in three ways.** Most games keep the height map and set rock models on it: the "tacked-on" way. A few make the whole world out of little cubes of "rock or air" and skin them: everything becomes possible, at a cost tens to thousands of times higher. Research from 2009 to 2019 shows a third way that suits us: keep the height map where it is enough, and where a formation needs more, describe it by a formula of "inside rock or not" that grows out of the same ground and the same rock.
3. **Proposed: one cause for all of it, rock in layers.** Hard and soft layers, tilted and bent by the plates, worn back at different speeds. Nearly every picture the owner sent is that sentence. From it follow four tools, in rising order of work: colour by layer; ground turned upright; small volumes for holes through rock; and loose stones that rest by their weight.
4. **No models are placed.** Every shape is worked out from the place's own rock, as the ground is.

## 1. Why the engine cannot do it today

A patch of ground is a grid of points, each pushed up or down along the line to the planet's centre. That gives exactly one surface over each spot. Three things are then impossible, and a fourth is poor:

| Wanted | Why not |
|---|---|
| A wall that leans outward | The upper surface would lie over the lower |
| A tower narrower below than above; a cap wider than its stem | The same |
| A hole through rock: arch, cave, window | Two surfaces and a gap between |
| A true vertical wall | Possible only as one very steep step between two rows of points: stretched, featureless, with too few points on the wall however high it is |

## 2. What others have done

| Way | Who | How | For us |
|---|---|---|---|
| **A. Height map plus rock models** | Most open worlds. One studio's own account: their height-map landscape "forced us to work around limitations like using tunnels, caves and overhangs by adding special meshes". Others scatter rocks by rules for each kind of country, or blend the models' edges into the ground's colour | Artists make cliffs and rocks; rules scatter them | Cheap and proven, and what the owner does not want. It also needs artists, which this project does not have: here everything is reckoned |
| **B. The whole world as volume** | No Man's Sky: its makers describe a chain from "voxel-based world generation" to making triangles, colouring, populating. Dual Universe and EverQuest Landmark with a method named dual contouring. Deep Rock Galactic: caves grown as a volume, then cut as shapes out of a mesh | Space is cut into cells; each knows how much rock it holds; a surface is drawn between rock and air | Anything can be made and dug. But a volume holds many times what a height map holds ("several orders of magnitude larger", by one comparison), and joining coarse and fine blocks without cracks needs its own method (Transvoxel, 2009, free to use, exists for Rust). For a planet seen from orbit to boot soles it would mean a new engine |
| **C. Push the height map sideways** | Research, 2001 (Gamito and Musgrave) | Each point of the grid is moved sideways as well as up, by a formula | Very cheap: the same grid. Gives overhangs. Gives no holes, and by a later judgement "relies on unintuitive manipulation": hard to steer |
| **D. Thicken steep faces while drawing** | Research, 2020 | The card adds points on steep faces and pushes them out | Roughness on cliffs. Not shapes |
| **E. Height map as base, volume only where needed** | Research: stacks of materials (Peytavie and others, 2009); shapes by formula added to a height map (Paris and others, 2019), which "is capable of importing existing large-scale heightfield terrains and amplifying them with such diverse structures as slot canyons, sea arches, stratified cliffs, fields of hoodoos, and complex karst cave networks"; a hobby planet engine: "3D features are localized ... a hybrid of fast GPU based 2D terrain and volumetric features"; and Crysis is said to have cut holes in its height map and filled them with built geometry (a forum's account, not checked) | The world stays a height map. Where a formation stands, a formula says for any point in space "rock" or "air", and only there a surface is made from it | **The way that fits.** The cost is where the formations are, which is a small share of any landscape. And the formula reads the same rock as the ground does, so nothing is set on top: it is the ground |

The 2019 paper says why this is worth it at all: such landforms "occupy a relatively small proportion of most computer generated landscapes" but "have an outsize visual impact".

## 3. The cause to build on: rock in layers

The page on landforms already has the sentence: "a kind of rock, worked on by something, for some time, in some climate". What it lacks, and what the pictures show, is that rock lies in **layers of different hardness**, and that the plates **tilt and bend** them.

**One function, asked for any point in space:** which layer is here; how hard; how it cracks (in sheets, in blocks, in columns, not at all); what colour. A stack of layers is a short list for a region. Tilt and bend come from the plates: flat far from their edges, tilted and folded where they met.

**One rule of wear:** every exposed face goes back at a speed set by its hardness, the water that reaches it, and frost. Soft layers go back fast, hard ones slowly.

From these two, without anything else:

| What happens | Gives |
|---|---|
| A hard layer over a soft one, cut by a river or the sea | A cliff whose top juts: the hard layer overhangs the hollowed soft one |
| The same, nearly worn through | A stem of soft rock under a cap of hard: a hoodoo. When the stem is thinner than the cap can rest on, the cap falls |
| Layers tilted on edge | Hard ones stand as blades and fins in rows |
| Layers bent into an arch or a trough and planed off | Stripes of colour that chevron over a ridge |
| Rock that cracks in upright joints, worn along the cracks | Walls, then rows of pillars, then lone towers |
| Rock that dissolves (limestone) in a wet warm climate | Cones and towers with caves through them |
| Rock that does not crack at all (a body of granite, a volcano's pipe) while all around it goes | A dome, a spire, a neck |
| Two hollows meeting from both sides of a fin | An arch |

So the shapes are not a list of formations. They are what the layers and the wear leave, and new ones come out that nobody listed.

## 4. The fifteen pictures, read

As they look to me; I did not check where each was taken.

| # | Shows | The sentence | Needs |
|---|---|---|---|
| 1 | A tower on a cone of rubble, above cliffs | A volcano's hard pipe; the soft cone gone; rubble at the angle a heap lies at | Upright ground; rubble is height map |
| 2 | A crag above a slope of broken stone | A cliff shedding by frost | Upright ground; loose blocks |
| 3 | A forest of pillars in mist, trees on each top | Flat-lying hard sandstone, cracked upright, worn along the cracks | Upright ground, hundreds of times; **plants must grow on the tops** |
| 4 | High peaks, glaciers, a deep valley | Ice carved it: horns, knife ridges, a valley shaped like a trough | Mostly height map. Carving by ice is not built |
| 5 | Grey walls a kilometre high over forest | Massive limestone, upright cracks | Upright ground for the walls |
| 6, 7 | Steep green cones and towers, a road winding up | Limestone dissolving in a wet warm climate | Height map for cones, upright ground for towers |
| 8 | Needles of pale rock above ice | A body of granite, cracked upright, cleaned by ice | Upright ground |
| 9, 10 | A ridge striped red, yellow and green, the stripes bending over its crest | Layers of different stuff, bent and planed off | **Colour by layer only.** The ground is smooth |
| 11 | Rock eaten into honeycomb | Salt and wind at a shore, pitting sandstone | A surface pattern on rock faces; small volumes for the deep ones |
| 12 | Stems with flat stones resting on top, at dusk | Soft clay protected by a slab of hard rock | Upright ground for the stem; **the slab a loose stone** (section 6) |
| 13 | A flat-topped tower fluted from top to bottom | A volcano's pipe or a sheet of melt, cooled slowly into columns | Upright ground with the column pattern of `volcanism.md` |
| 14 | Rounded domes banded orange and dark, narrow green gaps | Flat sandstone layers, worn round, the bands hard and soft or wet and dry | Colour by layer; narrow gaps need fine ground |
| 15 | Red blades standing out of scrub | Layers tilted on edge | Upright ground along the layers' line |

Twelve of fifteen need a surface that stands upright or leans. Three need only colour. One needs a stone that can fall.

## 5. The four tools

### Tool 1: colour and hardness by layer

The layer function colours the ground and steers how steeply it stands. No new geometry at all. It gives pictures 9, 10 and 14 almost whole, bands on every cliff, and stair-stepped slopes where hard and soft alternate. It is the first rows of geology step 5, and it is where to begin: cheap, visible everywhere, and everything below reads it.

### Tool 2: ground turned upright

**The idea.** A height map says "how far up from the round planet". Turn the same thing on its side: a sheet that stands, and for each point on it, "how far out from the sheet". That is a wall with relief. Because out is not up, a hard layer can stand out above a soft one: an overhang, from the wear rule and nothing else.

| Shape of the sheet | Gives |
|---|---|
| A curtain along a line | A cliff, a sea cliff, a canyon wall, a caldera's rim |
| A sleeve closed around an axis, with a lid on top | A pillar, tower, neck, spire, hoodoo stem. The lid is an ordinary small height map, so plants and a walker stand on it |
| A curtain doubled back | A blade or fin |

**Why this and not a general volume:** it is the engine's own patch, the same grid, the same fine and coarse levels, the same drawing and shadows. Memory and time are those of ground: a pillar is a few patches. The ground's own patch is left as it is underneath and simply ends against the wall.

**What it cannot do:** holes. A sleeve has no window.

**Where they stand** follows from the coarse world, as plants do: a curtain where a hard layer meets a slope steeper than it could stand as rubble; sleeves where a cracked hard layer is nearly worn away; a neck at each dead volcano of the eruption list.

### Tool 3: a small volume, where rock has a hole

For arches, windows, caves and deep honeycomb: in a box around the formation, the formula "rock or air" is asked on a fine grid and a surface made from it once, then kept. This is way E in the small. It belongs with caves, which the plan has after step 6, and should wait for them: it is the most work and serves the fewest shapes.

### Tool 4: loose stones

Section 6.

## 6. Stones that rest: the cap, the boulder, the block

The owner's word: the stone on top is to be "kept there by physics rather than being part of the column".

**What a resting stone is:** its own body, with a shape, a weight, a centre of weight and a patch where it touches. It is not joined to what it lies on.

**Whether it stays** is one comparison. A sideways push topples it when the push, as a share of its weight, exceeds (half the width of what it rests on) / (the height of its centre of weight above that). In shaking, that push is the ground's acceleration against the world's own pull. Field workers measure real balanced rocks this way: one that falls at a tenth to three tenths of the pull of gravity is called precarious. They use such rocks to tell how hard the ground has **not** shaken since the rock came to rest.

**So for the engine:**

- **Made honestly.** When a stem is worn under a slab, the generator works out the slab's balance. Slabs that could not rest there are not set down; they lie below as fallen blocks.
- **Asleep until disturbed.** A resting stone costs nothing while nothing happens: no physics runs. It is woken by ground shaking at that place stronger than its limit, by something striking it, or by its stem wearing through.
- **When woken** it is a rigid body for some seconds: it rocks, slides or falls, rolls, and comes to rest. Where it lies is written into the world's list of changes, like an eruption.
- **By the world's own pull.** The limit is a ratio, so it is the same on every world; but the same quake is a larger share of a light world's pull. Balanced stones are rarer on a light world that shakes, and what falls there falls slowly and rolls far.
- **The world's history thins them.** Near a plate edge that has had great quakes, or near a volcano, the precarious ones are gone and only stout ones stand; in old still country there are many. That is the real pattern.

**The same body serves** boulders on slopes, blocks at the foot of a crag, and what an eruption throws.

**What the engine lacks for this:** any moving rigid body. Today only the walker moves. A small solver for a handful of stones is not much; it is new, and it is the one part here that is physics in the strict sense.

## 7. Costs, estimated

Nothing was measured. By comparison with what was:

| Tool | Time | Memory |
|---|---|---|
| 1 Layers | A few more sums at each point of ground. Ground costs 12 to 16 ms a patch today | None |
| 2 Upright ground | As ground: 12 to 16 ms a patch, some patches a formation, made as the walker nears | As ground: about half a megabyte a patch at today's measure |
| 3 A small volume | Tens to hundreds of ms a formation, once, on a side thread | Megabytes each |
| 4 Loose stones | Nothing asleep; microseconds each when awake | Bytes |

A field of two hundred pillars in view is the heavy case: several hundred patches, as much again as the ground under them. It fits in the 3 to 10 GB the owner allows, beside the 3.3 GB measured for the engine today, but it is the case to measure first.

## 8. What is hard, said plainly

1. **The join.** Where a wall meets the ground and where it meets the plateau above, two grids must close without a gap at every level of fineness. Ground patches hide their own seams with curtains; walls need the like.
2. **Walking.** Today "where is the ground under me" is one question with one answer. With walls it becomes "what is the nearest surface below, beside and above me". That changes the walker.
3. **Shadows, plants, rain shelter** all read the ground from above. A wall throws a shadow rightly through the shadows' own maps; but plants on ledges, and rain under an overhang, need thought.
4. **Layers must first exist.** There is no rock in the world yet. Tool 1 is the true first step and is geology step 5, which the plan puts after rivers.
5. **Far away** a pillar forest must become something cheap: a rough height map with the right silhouette.

## 9. Order, and whose

| # | Step | Proves |
|---|---|---|
| R1 | The layer function, and colour and steepness from it | Rock exists; pictures 9, 10, 14 |
| R2 | One curtain by hand at one cliff, with the join and walking | Upright ground works at all. To be measured on the owner's PC |
| R3 | Curtains by rule at cliffs and shores; the wear rule; overhangs | Craggy shores, canyon walls |
| R4 | Sleeves: necks first (they come with the volcanoes), then pillars and fins | Pictures 1, 3, 8, 13, 15 |
| R5 | Loose stones and their balance; caps on stems | Picture 12 |
| R6 | Small volumes: arches, with caves | Holes |

Rock is geology step 5 and belongs to the planetary line; only step 2b was handed to this window. So this page is a proposal to the owner and to that line. R4's necks are needed by volcanism in any case.

**Taken up on 25 December 2026** by the planetary line, on the owner's word. R1's first half is made (`crates/worldgen/src/rock.rs`; CHANGELOG, "Rock: the layers under the land"). Twelve more pictures were read for it: `mountains-read.md`. That reading moved R1's second half, the land's height shaped by hardness, to come next, and asked that the layer function carry the upright cracks too, which it does.

**R2, R3 and R6 were made in one on 25 December 2026** (CHANGELOG, "Cliffs with an inside"), and otherwise than sections 5 and 9 have it: a small volume (tool 3) turned out to do what upright sheets (tool 2) were meant for, and holes as well, for seconds of work beside the drawing. R4's pillars come out of it by themselves now and then; necks and whole fields of pillars are still to do. R5 is next.

R1's second half is made too (CHANGELOG, "Rock that shapes the land"): cliffs over fallen slopes, by hardness and by the world's pull. R2, one standing wall, is next of these steps.

## 10. Questions for the owner

1. **Bring rock forward?** The plan has it after rivers. Layers (R1) could come now, before rivers, since volcanoes lay down layers too and rivers will want to know what they cut.
2. **Who builds R1 to R5:** this window with volcanism, or the planetary line when it returns from plants?
3. **May the walker climb** what stands upright, or only walk what is flat enough? It decides how much of the walker changes.

## Sources

- Shapes by formula added to a height map: Paris, Galin, Peytavie, Guérin and Gain 2019. https://perso.liris.cnrs.fr/aparis/public_html/projects/paris2019_3D.html ; the paper. https://people.cs.uct.ac.za/~Jgain/wp-content/papercite-data/pdf/paris2019.pdf ; rock faces in blocks, 2020. https://hal.archives-ouvertes.fr/hal-02926218v2/file/2020-rocks-author.pdf
- Earlier ways named (sideways displacement, 2001; stacks of materials, 2009) and judged. https://history.siggraph.org/wp-content/uploads/2022/09/2017-Poster-64-Dey_Procedural-Feature-Generation-for-Volumetric-Terrains.pdf ; a survey. https://www.cs.princeton.edu/courses/archive/fall16/cos526/papers/smelik14.pdf
- A height map with volume where needed, and how much larger a volume is. https://repository.bilkent.edu.tr/bitstream/11693/26473/1/A%20hybrid%20representation%20for%20modeling%2c%20interactive%20editing%2c%20and%20real-time%20visualization%20of%20terrains%20with%20volumetric%20features.pdf ; a hobby planet engine. https://discourse.threejs.org/t/tesseract-open-world-planetary-engine/1473 ; on Crysis (a forum's account). https://gamedev.net/forums/topic/439081/
- Thickening steep faces while drawing, 2020. https://diglib7.eg.org/bitstream/handle/10.2312/egs20201016/053-056.pdf
- A studio on its height map's limits. https://history.siggraph.org/wp-content/uploads/2022/10/2015-Talks-Nilsendahl_A-Landscape-Engine-for-A-New-Generation-of-Open-World-Games.pdf ; rocks scattered by rule. https://80.lv/articles/landscape-and-material-pipeline-of-ghost-recon-wildlands/?amp=1 ; height map with rock models as the usual way. https://gamedev.net/forums/topic/686150-non-heightmap-terrain/5331419
- No Man's Sky's chain of making (conference talk, 2017). https://gamedeveloper.com/programming/video-how-continuous-world-generation-works-in-i-no-man-s-sky-i- ; Dual Universe. https://pcgamer.com/dual-universe-dev-diary-shows-off-the-voxel-technology-that-powers-the-game ; Deep Rock Galactic (players' analysis, not the makers'). https://redlib.hbubli.cc/r/howdidtheycodeit/comments/1e69166/how_did_they_code_the_pathfinding_implementation
- Joining coarse and fine volume: Transvoxel. https://zeli.app/story/50559441 ; for Rust. https://lib.rs/crates/transvoxel
- Balanced rocks and their toppling. https://central.scec.org/node/3538 ; what counts as precarious. https://www.iitk.ac.in/nicee/wcee/article/WCEE2012_4468.pdf ; one studied in full. https://www.usgs.gov/publications/toppling-analysis-echo-cliffs-precariously-balanced-rock
