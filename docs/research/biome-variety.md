# Variety inside a biome: why made land looks the same, and what grown land does instead

Asked by the owner on 30 December 2026: "i cant help but feel like rn the biomes still feel
too monotone", "do research into biome variance to avoid everything looking the same in
procedural worlds. in particular, explore sub-biomes more, and ranging features within the
environment. i want everywhere to tell its own little story without being the same from the
next."

Read on that day. Each point has its source at the end. Where sources disagree it is said.
What the engine has was read from the code (branch `boulders`), not remembered.

## 1. The fault has a name

**Ten thousand bowls of oatmeal.** A generator can make ten thousand bowls in which every
oat lies otherwise, and whoever looks sees ten thousand times the same bowl. Two things are
told apart: that a piece is *not the same* as the last (easy: any noise does it), and that
a piece has *a character of its own* (hard). Noise gives the first and never the second.

**What people notice.** A study of what players remember of made worlds found that they
hold on to a small part of what is there, and that the usual measures of a generator's
range say little about what was felt. It sorts what stands out into three, each a kind of
the one before: what is merely *noticed* because it differs from its like in size, colour
or height; what *calls something up* (a mood, a memory, a sign of what happened there);
and what makes one *want to go and do something* about it. Its advice for made worlds: let
few things stand out among many plain ones, let rarity be seen, and give signs of a state
(lived in, left, overrun).

**In the craft of made landscapes** two findings bear on this. Land of several biomes with
a climate worked out is, by those who built one, "scarcely explored", and where things
stand on the land weighs as much as the land. And plants and wear work on each other: roots
hold a slope, a slide clears a wood, beasts tread paths and keep clearings open; a
landscape in which these do not show reads as laid on.

So variety that is seen needs three things that noise has not: **a cause** one can read,
**several sizes** nested in one another, and **rare things** among common ones.

## 2. Grown land is nested

Those who map land for foresters divide it by what rules at each size, and every unit lies
whole within one of the size above:

| Size | What rules | Called (two systems) | In the engine |
|---|---|---|---|
| Thousands of km | Climate | Domain, division, province / ecozone, ecoregion | The atlas: warmth, rain with its shadow |
| Tens to hundreds of km | Rock, the build of the land | Section, subsection / ecodistrict | Plates, folds, `Causes`: the kinds of country |
| Hundreds of m to km | The landform: this ridge, that fan, this terrace | Landtype / ecosection | **Thin.** Woods and open land in patches of a kilometre, by lot |
| Tens to hundreds of m | Place on the slope, which way it faces, soil, water in the ground | Land unit / ecosite | Partly: `soil.rs` (depth, wet, hollows), river banks |
| Metres | The single log, mound, boulder, pool | Ecoelement | Partly: rocks, crags; little that plants answer to |

The two lowest rows are where a walker is. The engine is rich at the top and thins out just
there.

## 3. Seven causes of difference inside one biome

Each with what one sees and how large it is. This is the list to build from.

**1. Place on the slope.** Soils down one slope make a chain: thin and dry on the shoulder,
where rain takes soil away; deep, dark and wet at the foot, where it comes to rest; five
parts are told apart (summit, shoulder, back slope, foot slope, toe slope). Same rock, same
climate, other soil, other plants, within tens to hundreds of metres. At the toe the soil's
very colour turns from red-brown to grey, because it stands wet.

**2. Which way the slope faces.** The side turned from the sun is cooler and damper: more
cover, taller growth, shrubs where the sunny side has herbs. Measured, the two sides of one
valley differ as much as places some 500 km apart north to south, or some 900 m apart in
height; 2.5 to 3 degrees in the year's mean; snow lies about three weeks longer on the
shaded side. *Sources disagree on dry land:* the difference is called strongest in half-dry
country, yet one study found it all but gone under 400 mm of rain a year, another did not.
Safest reading: strongest where water just about suffices, weak where there is plenty or
none.

**3. Wind and snow above the trees.** Where no tree stands the wind sorts the snow, and
snow sorts the plants: a blown-bare ridge of cushions and lichens, then dry grass, then
lush herbs, then a hollow where snow lies into summer and only moss and a few small herbs
have time to grow. All four within some tens of metres, and so over and over, ridge after
ridge. A survey in Lapland told seven communities along such lines. Bent dwarf trees stand
in hollows above the tree line, where snow covers them in winter.

**4. Water that comes out of the ground.** Springs are of few kinds: where a hollow cuts
down to the water in the ground; where rock that lets water through lies on rock that does
not, and then *several come out at one height along a hill*, a line of springs; along
cracks and faults; and from caves in limestone. Some do not run but seep, and keep a marsh
wet. Streams can also end: a whole creek may sink into its bed. How much of a country has
running water hangs on rain: lasting streams all but vanish under some 400 mm a year (found
for Africa), and of all stream length a half to seven tenths runs only part of the year.
**Small standing water** counts for more than its size: across several countries ponds were
found to hold more kinds of water life between them than rivers or large lakes, each pond
other than the next. Pools that fill in spring are many where the ground is uneven: one to
every 12 to 44 hectares of wood in two surveys of the north-east of America.

**5. Islands of other rock.** Within one climate, odd ground carries its own plants: on
rock of the deep (poor in food, rich in metals), on lime, on bare granite, on white quartz
gravel. Even an outcrop of a few metres of another lava was found to hold plants that the
country round it has not. Such places give far more than their share of the world's kinds.

**6. What happened here.** No wood is of one age. Fire, storm, flood and slide each clear
a patch; it grows back through stages; elsewhere the next patch falls. Over a large country
the share of each age stays the same, while no place does: a mosaic that shifts. Which
trees stand decides what clears them next, and so a pattern can keep itself for
generations. A patch of this kind shows *what happened* and *how long ago*: black trunks
and tall herbs, or a thicket all of one age, or old giants with light between them.

**7. Who lives here.** Beasts and plants make patterns too, evenly spaced, the same over
whole countries: mounds of termites and ants, each a green island; low mounds some metres
across by the thousand, and rings of bare ground in dry grass, about four metres wide; in
half-dry country on gentle slopes bush in bands across the slope with bare ground between.
Their causes are disputed (the animals' own spacing, or plants helping near neighbours and
robbing far ones); the review read here holds that both work, at different sizes. Larger
beasts tread paths and keep clearings open.

## 4. The engine against this list

| Cause | Has it | What is missing |
|---|---|---|
| 1 Place on the slope | **Mostly.** `soil.rs`: soil thin on slopes, deep in hollows; wet by hollow, slope, rock; cold air in hollows (`Climate::lying`) | Ground that *looks* otherwise at the foot of a slope; fans and aprons of what came down |
| 2 Facing | **Yes.** `warmth::sunny_side` and `by_the_sun`, asked for every point of ground (`patch.rs`): up to 3.5 degrees warmer and 0.07 of the rain drier on the sunny side; nothing at the equator, most far from it | It is as strong in wet country as in half-dry; the measurements say strongest where water just suffices |
| 3 Wind and snow above trees | **No.** Above the trees one meadow | Ridge, lee and snow hollow; dwarf trees in hollows |
| 4 Water from the ground | **Partly.** Rivers, creeks that all end in a river, lakes, oases, green banks, marsh by water | Springs and lines of them, seeps, creeks of their own, creeks that sink, ponds and spring pools |
| 5 Islands of rock | **At the size of countries** (`atlas.rs`, `Causes`). Outcrops, crags and boulders stand, and cliffs have plants | Plants do not answer to the outcrop beside them; no small islands |
| 6 What happened | **Thinly.** `soil::Stand`: by lot, patches of 40 to 110 m where trees stand closer or thinner, lower or higher, more gaps on ridges and thin soil. Dead trees, fallen and rotting trunks stand now and then wherever trees do | The cause cannot be read: the dead wood is not where a gap is, nothing is burnt, no herbs that come first, no patch larger than a stone's throw, no flood bars, no slide scars with their wood |
| 7 Who lives here | **Hardly.** Fairy rings of fungus, rare (`fairy.rs`) | Mounds, rings of bare ground, bands, paths |
| Rare things among common | **Few.** Great outcrops, balancing stones, arches, old volcanoes | One great old tree, a lone spring in dry land, a burnt hill |

More is there than a first reading found (facing was at first written down here as
missing, and is not). So what is built does not settle whether the feeling is right: that
needs the measurement of section 6, on the ground, before anything is built. What the list
does show: most of what differs from place to place is *how much* of the same (denser,
thinner, higher, lower), by lot; little is *something else for a reason that the place
shows*; and between a stone's throw (110 m) and a whole country nothing has a size.

## 5. What to build, in what order

Cheapest and most seen first. All by formula from what a place already knows; nothing
stepped; nothing new that costs time in every frame.

1. **Measure first** (section 6): the same walks before and after everything below.
2. **Water from the ground** (`rivers/creeks.rs`, one system): springs where a wet bed lies
   on mud (the layers are known) in lines at one height, and in hollows; creeks from them
   to the next river, the sea, a pond, or into the ground on lime and in dry land; seeps
   with marsh; ponds in hollows that hold water, more in uneven wet land. By the one rain.
3. **Above the trees:** ridge, lee and snow hollow from the wind (known) and the lie of the
   land (known): four grounds in place of one.
4. **What happened, to be read.** Patches of several sizes, up to a kilometre, each of one
   cause chosen by the country (fire where it is dry in summer, storm on ridges and thin
   soil, flood by rivers, slides where it is steep and shakes), each with an age. The
   stages bring their own: dead stems, logs, first herbs, a thicket, old stands.
5. **Islands of rock:** what grows beside an outcrop answers to it; small patches of the
   odd soils inside ordinary country.
6. **Who lives here:** mounds, rings and bands in the dry countries where they belong.
7. **Rare things,** few enough to be found: by rule, where the land says so.

### Built so far (31 December 2026)

- **The yardstick:** `examples/walks.rs`. Before: a stop 0.47 from the next, 0.62 from the
  one 500 m on; rain forest all but one wood.
- **What happened, to be read:** dead wood of pieces, storms in swathes that the standing
  trees answer to as well (`deadwood.rs`, `soil::Storm`).
- **Above the trees:** ridge and hollow; a tree line that thins out and is ragged.
- **Water from the ground:** ponds (`ponds.rs`); brooks to the sea and brooks that sink,
  with their springs (`rivers/creeks.rs`).
- **Fire** in dry woods; **twelve more trees**, each with its place.
- **What beasts built:** mounds, hills, runs of heaps, combs and nests, each in its
  country (`homes.rs`); hollows in living trees.

Still to build: lines of springs at one height, brooks that feed ponds; flood and slides as
patches; islands of rock and moss on rock and ground; mounds, rings and bands; rare things
(one great old tree); a wood standing in water. And the walks are to be taken again: the
"after" is not measured yet.

## 6. How to tell that it worked

Not by looking from above. On the ground, along walks of two kilometres at many places:
how much what grows and lies at one stop differs from the stop 100 m on, 500 m on and 2 km
on; how many grounds are met; and of the differences, how many have a cause that the place
itself shows. Before and after, the same walks. And pictures from the ground.

## 7. What the owner showed

On the same evening the owner sent eight photographs with the words "more variation in our
forests" and "& geology". What is in them, as a list to build towards (in the engine's own
look: flat faces, few polygons; they say *what is there*, not how finely it is drawn):

- A wood of two sorts at once: dark pointed trees scattered among light broad ones, more of
  the dark towards a rocky top; the top itself bare slabs of smooth rock.
- A northern wood dense to the shore of dark lakes, plants floating on the water, and behind
  it a long wall of layered rock with a slope of fallen stone below.
- Tall straight trunks over blocks of rock as large as huts, everything under moss, and
  bright young trees where light comes in.
- Dead wood that tells what happened: a trunk a metre thick lying across others, a tall
  broken stump still standing, old stumps gone to mossy mounds, pits and mounds where trees
  went over with their roots.
- A few very old trees, thick, crooked, with roots that grip the rocks, among ordinary ones.
- A wood standing in dark still water, fallen trunks lying in it.
- A cliff of pale lime with grass on its ledges and a great opening at its foot, trees
  right up to it.

Against the list of section 3: place on the slope (rock tops), water from the ground (the
wet wood, the lakes), islands of rock (blocks under trees), what happened (dead wood, gaps
with young trees), and rare things (the giants). And one that section 3 has not: **moss**,
a cover that goes over rock, wood and ground alike where it is damp and shaded.

## Sources

- The oatmeal problem: Compton, "So you want to build a generator", 2016; retold at
  https://ems.andrew.cmu.edu/2021s/60210a/bumble_b/02/13/bumble_b-reading02/index.html
- What players notice: "Landmarks, Monuments, and Beacons: Understanding Generative Calls to
  Action", https://arxiv.org/pdf/2509.19030
- Land of several biomes: Fischer and others, AutoBiomes, 2020,
  https://link.springer.com/article/10.1007/s00371-020-01920-7
- Plants and wear on each other: Cordonnier and others, 2017,
  https://hal.archives-ouvertes.fr/hal-01518967/ ; beasts, paths and clearings:
  Ecormier-Nocca and others, 2021, https://par.nsf.gov/servlets/purl/10286975
- Nested units of land: Cleland and others, 1997 (the hierarchy of ecological units of the
  United States), https://www.fs.usda.gov/land/pubs/ecoregions/intro.html ; Ontario's six
  units, https://www.ontario.ca/document/ecological-land-classification-system
- Chains of soil down a slope: https://en.wikipedia.org/wiki/Catena_(soil) ;
  https://open.library.okstate.edu/rainorshine/chapter/2-3-hillslope-scale/ ; the chapter on
  chains of soil in the Treatise on Geomorphology, 2013
- Facing: https://www.ars.usda.gov/research/publications/publication/?seqNo115=382321
  (as much as 310 miles or 3000 feet); https://www.nature.com/articles/s41598-021-87661-6.pdf
  (2.5 to 3 degrees); https://pmc.ncbi.nlm.nih.gov/articles/PMC7536199 (denser on the shaded
  side; the disagreement on dry land); snow: Microclimate and Local Climate, Cambridge 2016;
  shrubs against herbs: https://pubs.usgs.gov/wri/1989/4094/report.pdf
- Wind and snow above the trees: Billings and Bliss 1959; Choler 2005; the Lapland survey,
  https://www.utupub.fi/bitstreams/c3a2a8e0-1fbe-48df-83ac-6ef07c46fcce/download ; dwarf
  trees in hollows: Geddes and others 2005
- Springs: https://books.gw-project.org/groundwater-surface-water-exchange/?p=267 ;
  https://en.wikipedia.org/wiki/Spring_(hydrology) ; lines of springs,
  https://en.wikipedia.org/wiki/Spring_horizon
- Streams and rain: Wang and Wu 2013,
  https://hess.copernicus.org/articles/17/315/2013/hess-17-315-2013.pdf ; streams that run
  part of the year, https://scholar.colorado.edu/downloads/jd472x515
- Small water: https://pmc.ncbi.nlm.nih.gov/articles/PMC6819953 ; spring pools,
  https://research.fs.usda.gov/download/treesearch/21526.pdf
- Islands of rock: "The edaphic control of plant diversity", 2020,
  https://www.escholarship.org/uc/item/61z4h3rq ; the small outcrops,
  https://bg.copernicus.org/articles/19/1691/2022/
- The shifting mosaic: https://en.wikipedia.org/wiki/Patch_dynamics ; the steady mosaic of an old
  wood on the Amazon, 2013, https://pmc.ncbi.nlm.nih.gov/articles/PMC3593828 ; trees and what clears them,
  https://pmc.ncbi.nlm.nih.gov/articles/PMC4758377
- Patterns made by the living: Pringle and Tarnita 2017,
  https://www.pubmed.gov/28141964/ ; dry-land bands and gaps,
  https://ar5iv.arxiv.org/html/1905.05115

## Not read, or thin

- No measurement was read of how large patches of fire, storm and flood are in each kind of
  country; the sizes in section 5 will be chosen and said to be chosen.
- For facing, the size of the effect on *what grows* was read only as denser and taller,
  shrubs against herbs; no table of kinds.
- Nothing was read on how other games do it beyond what is above.
