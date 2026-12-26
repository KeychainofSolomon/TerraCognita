# Game plan of the planetary line

Asked for by the owner on 24 December 2026: "lay out your full game-plan on
the git so it doesn't get lost". This is the whole of what the planetary
line (land, sea and liquids, biomes, plants and fungi, the build) means to
do, in the order it means to do it, and why in that order. It is kept up to
date: a step that is done is marked, a step that changes is rewritten here
first. Each step is still written into `CHANGELOG.md` before it is built.

The other lines' work is in `working-together.md`; what the labs of life
agree between them is in `life.md`.

## The rule of the order

The owner: "follow the hierarchy of things laid out, start with what's
immediately necessary so systems aren't invalidated by developments."

So a step comes before another when the second would have to be redone if
the first changed. Three questions settle it:

1. **Does it change how things are weighed?** Then it comes before anything
   that is tuned by weighing.
2. **Does it change what a thing is made of?** Then it comes before anything
   drawn or reckoned from it.
3. **Does it only add a term, a part, or a place?** Then it can wait, and
   comes in the order life or the land came to it.

## Where things stand (0.35.0, 24 December 2026)

| | State |
|---|---|
| The planet | Seeded, streamed from orbit to walking; plates, continents that stand up, where water goes (geology steps 1 and 2a) |
| Plants in the world | 69 kinds made by hand, grown by `flora.rs`; not yet from evolution |
| The land lab | In the program. A plant is numbers that slide (0.28.0); its leaf is 28 numbers of its own (0.29.0). What a body earns is one reckoning, light has no edge, and a line slides in place (0.30.0). Fungi still leap |
| Known faults of the lab | Few kinds are trees now and nothing shades anything on cleared ground (stage 2.4b); traits that cost nothing pile up; a plant's look still changes at a stroke where it becomes a tree; one number stands for everything that eats; wind is not read; warmth and catastrophes are dice; gravity is a fixed number; the picture leaps where the grower's routines change; no branching under 3 m |
| What a thing is to eat | Every kind in the lab carries its chemistry, which descends with a cost and a use; what eating, touching or breathing by it does is reckoned when asked and not known until met (0.31.0, `fare.rs`, for all kingdoms). Nothing in the world can be eaten yet |
| The strand | The way from the sea onto the land, begun: one shared file with the place, the first formula of what air asks, and the door by which a kind is handed over (0.32.0, `strand.rs`, `docs/strand.md`). Nothing can cross yet |
| Fungi | The old model: thirteen forms from a list, leaps, flat colours, no surface. Looked into in `research/fungi.md` |
| The sea lab (ocean line) | Slides in place; reads the world's ages; has senses for animals. On its own branch |

## Part one: life on land

### Stage 1. How selection acts (done: 0.30.0)

Everything after is weighed by this, so it is first.

| # | Step | Done when |
|---|---|---|
| 1.1 | **One reckoning.** What a body earns in a place is one question, `earns(body, what it meets)`, that can be asked of a body that is only thought of | The step of the lab asks it and reckons nothing itself |
| 1.2 | **Light by height without an edge.** A neighbour shades by how much taller it is; an equal, by half | No rule of earning turns on a border; a test moves a height across a neighbour's and finds no jump |
| 1.3 | **A line slides in place.** A kind is tried each step against a variant of itself among the same neighbours, its own kind included. A new kind only when a line parts by where it lives; something new only on a parting line | No body leaps from step to step; trees still arise; far fewer kinds ever made |
| 1.4 | Kinds that live apart are not counted as one | |
| 1.5 | The year plants first hold a third of the land | Reported, for the ocean line's cooling of the world |

### Stage 2. Every part has a cost and a use

The owner: "they do need cost and a use." The rule, for every number a
plant has: **it costs something in the one coin the lab reckons in, and it
is good for something only where its cause is present.** A part with no
cost drifts upward; a part with no use never arises; a use that holds
everywhere is a rule in disguise.

| # | Step |
|---|---|
| 2.1 | **Done:** `research/costs-and-uses.md`. Sources looked up for each leaf trait: what it costs to build and keep, and what it is known to be good for (teeth, lobes, division into leaflets, spines, hair, wax, thickness, curl, fold, stalk, size, number) |
| 2.2 | The leaf's `worth` rewritten from that: one line of cost and one of use for each number, each with its source or marked as a rule of thumb |
| 2.3 | The same for what is on a trunk and a root: thorns, swelling, root walls, stilts, hanging roots, depth and spread of root, wood |
| 2.4 | A test for every part: with its cause absent it shrinks; with its cause present it grows |
| 2.4b | **What being small is good for. Begun, 0.35.0:** a share of every site stands open, lately cleared; a kind stands on whichever ground pays it better; on cleared ground a large body counts for less because it takes long to grow; a woody stem costs more than in proportion to its height. Plants from a centimetre to trees now live side by side. Still to do: cleared ground that closes again, and leaf reckoned from a body's measures. What follows is the fault as it was found. Since 0.34.0 nothing under 0.4 m survives a run: for a soft plant height costs next to nothing, and nothing gives a small plant a living of its own. To be looked into and built: the time a large body takes to grow, gaps where the tall fall, seasons, and what a body holds in leaf reckoned from its measures and not from the name of its build |
| 2.5 | Measured again: do dry and moist, warm and cold, open and shaded ground come to bear different leaves and roots |

Several uses need something the lab does not have yet (wind for the
tearing of broad leaves, an eater for spines). Those parts get their cost
now and their use when stage 3 or stage 8 brings the cause; until then they
stay small, which is right.

### Fungi, moved up

The owner on 24 December 2026: "fungi should be addressed." They were
stage 4.4; they are now a line of steps of their own, worked beside stage
2, in the order `research/fungi.md` gives and for the reason this plan
gives everywhere: what a thing is made of comes before what is drawn on
it.

| # | Step |
|---|---|
| F1 | The fruit as numbers that slide; the fungus's reckoning as one question, every part with its cost and its one use (more spores, carried further); a line slides in place and parts |
| F2 | The fungi's ladder as rungs: crust, shelf or club, cap on a stalk, an underside of gills, tubes or teeth, and only then a closed ball |
| F3 | One routine that grows any fruit from its numbers and gives every corner its place on a picture: round the middle and out from it on a cap, round and along on a stalk |
| F4 | Surfaces from the ocean line's framework of patterns, once it stands on `main`: a skin for the cap, one for the stalk, one for the underside |
| F5 | Colour as numbers that descend; the list of fifteen named colours removed |

**Next to be built: S3 of the strand (stage 7), F1 for fungi, stage 2.2
for leaves.** S3 and F1 both give a body new numbers with a cost and a
use, so they are stage 2's work in two more places; the owner says which
first.

### Stage 3. The place, through one door

The lab does not know where its weather comes from. It reads a place.
`Ground`, `Site` and `Land::events` are that door; today a made-up strip
stands behind it.

| # | Step | From |
|---|---|---|
| 3.1 | Wind at a site: drying, the load on what stands tall, the tearing of broad limp leaves, and later the carrying of spores, pollen and seed | The engine's wind map; later geology |
| 3.2 | Warmth as a year: its mean, its swing, its coldest night; frost by the swing and not by the mean | The astronomical line's year |
| 3.3 | Warmth and sea level through the ages, as a mean over each step; the wet end narrows, it does not fall dry | The ocean line's `Ages`, once on `main` |
| 3.4 | Each world's own pull, in place of 9.81 | The astronomical line |
| 3.5 | What befalls the land as a dated list for each world: impacts, eruptions, ice, drought | Geology step 6 and the astronomical line; dice until then |
| 3.6 | Light: its strength and colours at a site, and the length of day | The astronomical line |
| 3.7 | Salt in the water at a site: fresh, brackish, salt | Geology step 3 |

Tides and the moons reach plants through the shore that is wet and dry by
turns, not through weight: see `research/rules-of-life.md`.

### Stage 4. The ladder, as one table

`plant-ladder.md` holds the audit and the fourteen rungs, from a film to a
fruit. Its rungs are from general knowledge and **are to be checked against
sources and the ocean line's `research/origins-of-life.md` before this is
built.**

| # | Step |
|---|---|
| 4.1 | The rungs checked and corrected |
| 4.2 | One table in the code: each rung, what it needs before it, its smallest form, what it frees |
| 4.3 | The seven tests of the audit: nothing arises before what it needs; everything starts as its smallest form; no rung is skipped |
| 4.4 | Fungi under the same rule: numbers that slide, a ladder of their own, no leaps |

### Stage 5. One grower, built from the bottom

Today ten routines draw ten builds and the picture leaps where the name
changes. One routine is to grow any plant from its numbers, so that the
picture slides when the numbers do.

| # | Step |
|---|---|
| 5.1 | A film, a stalk, a stalk that forks. Forking at any height, as numbers: how often, at what angle, how even. **Begun, 0.33.0:** how often and how even are numbers a line inherits, and a bush draws them, with pointed twigs and leaves on them. **0.34.0:** forking needs only a plant that stands, and whatever forks below a tree, soft or woody, is grown by the one routine. Still to do: the tree's boughs joined to it |
| 5.2 | Pipes, a rooting thread, leaves as scales, wood: each a part with its own numbers, as the ocean line's limbs are |
| 5.3 | The leader and boughs: a tree is what forking becomes when one fork leads |
| 5.4 | Bodies for leaves that are fat, curled or folded; today they are shading on a flat card |
| 5.5 | Add-ons as parts that descend: thorns, hairs, swellings, root walls, stilts, hanging roots, hollows and knots by chance |
| 5.6 | Stalks and petals as parts within bounds, as leaves are |
| 5.7 | Roots that follow the ground, so that hollows form under them |
| 5.8 | The old ten routines removed, and with them the sandbox and the browser pages |

Budgets stay: a herb in 14 triangles, a bush in 84, a tree in 790, and
everything through the same filter of the look.

### Stage 6. Surfaces and colour

| # | Step | With |
|---|---|---|
| 6.1 | Bark, leaf, stem and petal surfaces as the ocean line's patterns: one way of making a surface for all life | Ocean line |
| 6.2 | Colour from the light a leaf lives by. **The ocean line has built one record of colour for all kingdoms** (`sea/pigment.rs` and `research/pigmentation.md`, on its branch): a kind keeps no colour, it inherits stuffs that each cost and each do something, and its colour is what they leave of the light. Leaves, flowers, fruit and caps are to use it, not another | Ocean and astronomical lines |
| 6.3 | **One bark system out of three** | The owner's decision |

### Stage 7. One tree of life: the strand

The owner on 24 December 2026: "ok, start working on that", of the bridge
from the sea onto the land. The whole of it, with the rule that keeps it
from tangling, is in `docs/strand.md`. Its steps:

| # | Step | Whose | State |
|---|---|---|---|
| S1 | The shared file `strand.rs`: the place, the column, what crosses; the land lab's door | Plant | Done, 0.32.0 |
| S2 | The sea lab calls the shared formulas; says what the record of crossing lacks | Ocean | |
| S3 | Sites the tide covers on the land's strip, with salt; a plant's water-holding skin and the salt it bears as numbers with cost and use. Whatever comes to stand in the tide must show how it stands there: roots that clear the high water, and no young plant drawn as a crown afloat. The hand-made mangrove does neither (bare poles out of the sea, seen by the owner on 25 December 2026) and is left as it is, since evolved kinds replace it | Plant | Next for the strand |
| S4 | The strand in the sea lab | Ocean | |
| S5 | One clock: the two labs step together on one world | Both; plant builds the runner | |
| S6 | The sea hands a weed and a crust over; the land stops handing itself its founders. The first plants ashore have no roots and live with a partner fungus; fungi have hosts | Ocean writes, plant reads | |
| S7 | A place for animals on land | Both; see the open question in `strand.md` | |
| S8 | The way back to the water | Both | |

### Stage 8. Multiplying, and who carries it

The owner: "consider how propagation would happen irl. like pollen, or
reproduction by seed, or self-cloning. this is important for when we
implement bird and wind systems."

| # | Step |
|---|---|
| 8.1 | Five numbers: the share of copies of itself; what carries the mixing cells (water, wind, an animal); what carries the young; how much each young is given; when |
| 8.2 | Spores, kept young, seed, flower, fruit as rungs of the ladder, each read from those numbers |
| 8.3 | Wind and water as carriers, from stage 3 |
| 8.4 | Animals as carriers, when there are animals: a flower and a fruit are addressed to a sense |

### Stage 9. Who eats whom

The owner: "keep track of things like a foodchain. this may be the most
important part."

| # | Step | With |
|---|---|---|
| 9.0 | **Done (0.31.0):** what a kind is to one who eats it, touches it or breathes by it, from chemistry that descends; hidden until met. `fare.rs`, shared with the ocean line | |
| 9.1 | For every site and kind: what there is to eat (leaf, stem, wood, root, litter, dead wood, flower, nectar, seed, fruit), how much, how good, how guarded | Proposed in `life.md` |
| 9.2 | How a plant shows to a sense: seen, smelled, tasted, touched | The ocean line's senses |
| 9.3 | Eaters in place of the one number. Their feeding is the pressure that gives spines, poison and toughness their use | Ocean line, when animals come ashore |
| 9.4 | Mimicry follows from eaters that remember; no rule is written for it | |

### Stage 10. The checks

The named rules of biology as tests of what the labs produce, each with
the share of cases it should hold in: see `research/rules-of-life.md`. A
run that breaks one is looked at. None is ever a cause.

### Stage 11. From the lab into the world

| # | Step |
|---|---|
| 11.1 | Evolution runs when a world is made, on that world's own places and history, and its kinds stand in the world in place of the 69 made by hand |
| 11.2 | The lab's strip gives way to the planet's real places: its climates, its coasts, its islands, its drift of continents |
| 11.3 | In the running world nothing evolves. Seasons, wind on plants and what the weather does are the running world's, with the astronomical line |
| 11.4 | Forests as dense and dark as they should be |
| 11.2a | **Gravity as one system** (0.39.0; `crates/worldgen/src/gravity.rs`; the rule for every line in `docs/working-together.md`). Done: one pull to a world, one page of rules, the same in the drawing code, a test that forbids the number elsewhere, the walker falling by the pull at its spot and moment. Owed, both ways between the world and its sky, as told to the owner on 25 December 2026: moons disturbing each other and the sun disturbing moons (orbits that drift over the Ages); the planet's pull on one who stands on a moon; tides in the rock; the planet warmed by kneading as its moons are; its day slowed and its moons drifting outward; its tilt held by a great moon; its wobble about the common centre; tides as a trigger of quakes and eruptions; things that fall from the sky as bodies; the real tide in the shore of the land lab. And on the ground: every system not built yet |
| 11.3a | **Storms as things with a life** (`docs/research/storms.md`, `docs/research/lightning.md`; asked by the owner on 25 December 2026). In this order, each read by the next: (1) a storm cell with a place, a birth and a strength, its stage following from its age; (2) a top to each cloud, from the cell, in place of the stand-in of 0.38.0; clouds that build, darken and spread an anvil; (3) a map of heights the drawing code can read: strikes that seek what stands highest, bolts that end on the ground and not at the sea's height, clouds lifted where they stand, fire on points; (4) storms seen as far as in truth: the cloud's flash to 160 km by night; (5) the storm's own wind: drawn in, then cold and outward behind a gust front; (6) rare things by their causes: a ball where a strong strike meets soil, beads, ribbons. On the planetary side, each measured over seeds: fire as an event, by dryness and by the flash that stays lit; lightning as a cost on standing tallest in the land lab; nitrogen from rain | 
| 11.3c | **Whether ground holds** (`steady.rs`, `docs/research/ground-that-slides.md` 9a; asked by the owner on 25 December 2026). Done: one rule for soil, snow, ash, walls, lips and standing stones, by slope, stone, pull, plants, past rain, snow, ash and wind; told in the panel. Owed: things that fall by it (with loose stones, R5), overhangs that use it (R3), a lip that breaks under a walker, hollows where water gathers, quakes, frost, waves at a cliff's foot |
| 11.3d | **Cliffs with an inside** (`hewn.rs`, `walls.rs`, `app/src/cliffs.rs`; `docs/research/stone-that-curls.md`). Done: overhangs, sea caves, ribs with arches, worn by rain, frost, sea, wind and weight; walked on and under; rock's shadows, sky seen past rock, light thrown back from the ground. Owed: loose stones and what falls in play (R5), blocks at the foot, plants on ledges, longer runs of cliff, pillar fields and necks (R4), lava's arches and tubes, caves that water dissolves (after erosion) |
| 11.3b | **What becomes of what falls** (`docs/research/what-lingers.md`; asked by the owner on 25 December 2026: "nothing just 'goes' nowhere"). Each kind of stuff the weather lays down has a ledger: where it is, what takes it away, how fast, where it goes; the shares sum to one. In this order: (1) ash, in the air and lying, with the layer it leaves (`lingers.rs`; made on `volcanism`); (2) storms that end for a cause: cut off from warm sea, come ashore, their stock used up (**made**, 25 December 2026; a storm is still born by a timetable, and that is owed); (3) snow and wet ground, by warmth, sun and wind (**made**, 25 December 2026, as a map of what has fallen; the warmth is the camera's, and its numbers are not read up yet); (4) a blast's wave that sweeps ash and cloud outward, once volcanism has a rule for the wave; (5) what is washed and blown off arriving: at river mouths, on lee slopes; (6) the kept layers as ground: the geology reads them |
| 11.4a | **Detail that reaches far.** The owner on 24 December 2026: "i want us to have far-reaching detail." Between plants drawn one by one and ground that only has their colour there is to be a third way: a whole tile of forest, scrub or meadow drawn as one stand-in with a canopy and an outline of its own, made on the player's machine from the kinds that grow there when the region is first approached, and made again from the seed whenever needed, so that nothing is kept on disk. Low and cheap, as the look asks: a bumpy roof of a few hundred triangles to a tile. Three bands then, each handing over to the next without a seam: plants, stand-ins, colour. Measured on the owner's card before and after |
| 11.4b | Eating, touching and breathing as things the walker does, and what they do to the walker; what the walker has learnt kept with the world | 
| 11.5 | Measured: making a world must stay within what was agreed, and a rider must not outrun the ground |

## Part two: the ground

In `geology.md`, with its research. In order:

| # | Step | State |
|---|---|---|
| 1 | Where water goes | Done |
| 2a | Continents that stand up | Done |
| 2b | Volcanism: arcs, cones, lava plateaus, rifts. The two great falls as craters, before rivers | **Taken up by another window** on 24 December 2026, at the owner's word; see `working-together.md` |
| 3 | Valleys and rivers; lakes and rivers as bodies of water; salt, fresh and brackish | **Fresh water is in** (26 December 2026, `docs/research/rivers.md`). Left: salt lakes, brackish mouths, deltas |
| 3b | **Caves carry the crystals** (the owner, 26 December 2026: "lets allocate the crystaline growths for when we do caves"). Shapes are ready: `Stand::Gypsum`, `Quartz`, `Frost`, `Glade`, `Glass` in `flora.rs`. Not on open ground | **Done** on 26 December 2026 (`caves.rs`, `docs/research/caves.md`); glade crystals have no place yet |
| 4 | Wet and dry from the land | |
| 5 | Rock, soil, outcrops; the covers that wait for it | |
| 6 | History through time: drift, climates that change, events, on the clock agreed with the astronomical line | |

Then caves and the underground, and the events of the running world
(`roadmap.md`).

## How the two parts meet

Geology is an addition to the lab, not a rework, **because of the door**
(stage 3). Each geology step puts something real behind it: step 3 the
water and its salt, step 4 the wetness, step 6 the history. The lab's rules
do not change when it does.

The two parts are worked in turn. Part one is in hand now through stage 2.
Geology 2b can come at any point after that; stages 3.5, 3.7 and 11 wait
for it.

## Owed between the lines

| From | To | What |
|---|---|---|
| Plant | Ocean | The year plants cover the land (1.5). The record of what there is to eat (9.1) |
| Ocean | Plant | `Ages` on `main`. The first act and its founders. `pattern.rs` on `main`, with the four things fungi ask of it. An answer on the food record. Its kingdoms' numbers for `fare::Known` |
| Astronomical | Plant | Each world's pull. The year at a place. What falls, dated. Light and its colours |
| Plant | Astronomical | Nothing asked yet |

## For the owner to decide

0. Where land animals live. Both lines of life now say: in the ocean
   line's lab of animals, reaching up the strand and over the land, and
   reading the land lab's sites and food (`docs/strand.md`, open question
   1). It stands so unless the owner rules otherwise.

1. One bark system out of three (6.3).
2. Whether "only the first cell is fixed" is meant as strongly as it was
   written down in `life.md`.
3. Whether the lab's pace is right: in 0.30.0 a hand's height after 23 to
   120 million years and a tree after 149 to 241, in four seeds of five.
4. Benchmarks of the astronomical and lighting branches before they join.

## Standing rules

- **Memory.** The owner on 24 December 2026: the machine has 16 GB; about
  2 GB for land, climate and what grows is the working figure, and "we can
  afford a bit more ram for landscapes and the likes since those are big
  things important to the visual experience". So where memory must be
  shared out, land and vegetation come before other things; and the look
  of the PlayStation 2 era keeps pictures and shapes small. The program
  stood at about 530 MB with the lab open in 0.35.0. It is measured again
  whenever something large comes in.

- A change is written down before it is built, and its result after, with
  what was not checked.
- One congruent system. Nothing strange that is not part of the natural
  world; no exceptions among biomes.
- Nothing is steered toward a wanted outcome. Bounds, costs and uses; never
  a target.
- Working software at every step.
- Pictures used as reference are other people's work and are not stored
  here.
