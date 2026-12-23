# Flora plan

For Phase 4. How plants are placed, how they affect each other, and how each one gets its shape. It follows [world-theory.md](world-theory.md).

## What stands so far

Since 0.19.0 (23 December 2026), brought forward from Phase 4 to judge the look: `flora.rs` and the plant stages of `planet.wgsl`.

| Of this plan | Built | Still open |
|---|---|---|
| Placement by the processor | Fixed cells of about 2.5 m on the planet's faces, one candidate each | |
| Big ones first | Three storeys since 0.21.0: giants, canopy, small trees and shrubs. The big decide where the small may stand | Ferns, grass, moss and flowers; shade as a measure, not just room |
| Strength within a layer | A candidate keeps its place if no stronger candidate lies within the spacing. Every candidate competes, whether its cover is there or not: that keeps the result exact across patches without a margin of ground | Competition only among plants that really stand |
| Which and how many | How many from the ground table. Which from the table of kinds (`flora::KINDS`, sixteen rows): each by the warmth, rain and lie of the land it needs, with groves where it leads | Soil, time since clearing |
| Shape | Broadleaf trees grown by space colonisation, with a trunk grown in unequal pieces that bend at their joints, thickness from what each limb carries, open-grown and forest-grown habits; conifers by a rule of whorls; cap as a parametric shape. Foliage as cards showing leaf sprays drawn by rule | Species (0.21.0); wind, snow and age in the shape |
| The floor, since 0.22.0 | Two more storeys: brush (bushes, tall grasses, bamboo, tree ferns, lying trunks) on a lattice of one cell, and herbs (grasses, ferns, flowers, creepers) on one of a quarter cell, on the finest ground only. Each kind also says how much tree cover it lives under, so meadow, wood edge and deep forest differ. They grow on open ground and under trees, never on a cover without plants of its own. Marshes carry their own kinds, by whether a place is pool or bank. Grasses spread evenly and vary in height by clumps; flowers stand in clumps. Climbers take to the trunks of some trees where they also cover the ground | Undergrowth is not yet thinned by the trunks and crowns actually standing near, only by the share of trees in the cover. Nothing yet for dry, strange or frozen covers |
| Moss | A rule of the drawing code (`moss` in `planet.wgsl`), from a surface's direction, its height over the ground and the climate: with rain, thickest at the foot, on the side towards the nearer pole, on upper sides, in patches. On all wood | **Rocks are to use the same rule** when geology brings them; it takes nothing that is particular to trees |
| Wind | Every plant bends from its foot in the weather's own wind (`sway` in `planet.wgsl`); see `docs/research/grass.md` | Nothing gives way to feet or wheels yet |
| Forms by distance | Near: full plant, up to about 650 triangles. Middle: a trunk and crossed cards showing a whole crown, about 20. Far: the crowns painted on the ground | The far form as one uneven surface of crowns |

Plants stand as objects as far as the ground is sure to be fine enough to carry them: about 430 m at the usual quality. Beyond, they are painted.

## Requirements

- Plants influence each other. They are not sprinkled independently.
- A species is recognisable; no two plants need to be identical.
- Surroundings shape the individual: a tree on a windy ridge differs from one in a sheltered valley.
- The same forest has several forms, from single leaves to a colour on the map.

## Placement: big ones first

If every plant could influence every other, the result would depend on the order of calculation, and no place could be worked out on its own. The solution is a fixed order of size, in which influence only runs downwards:

| Layer | Reads | Effect on the next layers |
|---|---|---|
| 1. Large trees | Climate, soil, rock, slope, water | Shade, water and food taken, leaf litter |
| 2. Small trees, large shrubs | The above, and layer 1 nearby | A little more shade |
| 3. Shrubs, ferns | Layers 1 and 2 nearby | Cover |
| 4. Grass, moss, fungi, flowers | Layers 1 to 3 nearby | |

"Nearby" is a margin around the patch, wide enough for the largest crown and root. Each patch works out its own margin and discards it, so patches never need to ask each other.

**Within a layer**, candidate spots each get a fixed random strength from their location. A plant stands if no stronger competitor's space covers it. This gives natural spacing and is independent of order.

## Relationships

| Relationship | How it is worked out |
|---|---|
| Large trees shade smaller plants | Light left over = sky minus crowns nearby. Each species needs a minimum |
| Roots compete for water and food | Each plant lowers what is available around it; dry or poor soil means wider spacing |
| Fallen trees open gaps | A slow pattern of disturbance (storm, fire, age) gives each spot a *time since last clearing*. Recent clearings hold pioneers and fallen trunks, old ones mature forest |
| Decay enriches soil | Litter from layer 1 and old trunks raises fertility for layers 3 and 4: moss, fungi, seedlings |
| Dense plants keep air moist | One extra step in the world atlas: climate, then forest cover, then a small correction to moisture. Done once, not in a loop |

Succession (bare ground, grass, shrubs, pioneer trees, mature forest) follows from the time since clearing. Nothing has to be simulated year by year.

## Shape of a single plant

A species is a set of rules with ranges. A plant is the species, a seed from its location, and its surroundings.

| Method | Good for |
|---|---|
| **L-systems** | Ferns, herbs, shrubs, conifers: plants with a clear repeating pattern |
| **Space colonisation** | Broad old trees: branches grow towards free light, so crowded trees become tall and narrow by themselves |
| **Parametric shapes** | Grass, reeds, mushrooms, leaves |

**L-systems in short.** A rule such as `F -> F[+F]F[-F]F` replaces every piece of stem by five pieces, two of them on side branches. `F` draws, `+` and `-` turn, `[` and `]` start and end a branch. Four or five rounds give a whole plant. Changing the rule changes the species; changing angle and length a little changes the individual. (Prusinkiewicz and Lindenmayer, *The Algorithmic Beauty of Plants*, 1990.)

| Surroundings | Effect on shape |
|---|---|
| Wind | Shorter, thicker, leaning, crown pressed to one side |
| Shade | Taller, thinner, few low branches |
| Dry or poor soil | Smaller, sparser |
| Snow | Narrow, drooping branches |
| Age | Thicker trunk, broken and dead branches, hollows |

This suits the [art direction](art-direction.md): twisted silhouettes come from wind and age, not from decoration.

## Forms by distance

| Distance | Form | Made |
|---|---|---|
| Near | Full plant with leaves | On demand, kept while near |
| Middle | Simplified plant, clear silhouette | From the full one |
| Far | Crowns as one uneven surface | From the plants in the patch |
| Regional | Density and colour on the ground | From species shares alone |

Every form uses the same facts, so a forest keeps its colour and outline as one approaches. A modest number of variants per species and age is made in advance and shared by many plants, turned and scaled; large old trees near the camera are made individually.

### Decision: flat pictures in place of distant objects (impostors)

22 December 2026. An object may be replaced by a flat picture only if it is expensive to draw **and** so far away that the camera's movement no longer visibly shifts it.

- **Trees, forests, large rocks, later buildings:** yes, in this phase.
- **The land itself:** not for now. All ground together takes 1.3 to 1.5 ms per frame at 2560 x 1369 on the development PC, so there is little to gain. A flat picture of mountains goes wrong as soon as the camera moves sideways, and the change to real ground would show. To be looked at again, with measurements, if land covered in forest becomes too expensive.
- **Distant land that dissolves into painted layers of mist** is a matter of style, not of replacing the land. It belongs to the style experiment.

## Limits

4 ms of graphics time per frame, from the budget in world-theory.md. Where a plant grows is decided by the processor, exactly. Leaves, wind movement and ink are up to the graphics card.

## To test

- The same place gives the same plants, whichever direction one arrives from.
- No visible lines in the forest where patches meet.
- Shade-loving plants are found under trees, and pioneers in clearings.
- A forest seen from 10 km matches the one on the ground in colour and extent.
