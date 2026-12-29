# Rivers, lakes and small water

What the research says, and what this world does with it. The code is
`crates/worldgen/src/rivers.rs` with `rivers/lakes.rs` and
`rivers/creeks.rs`; which way water goes is `drainage.rs`.

## The one rule

Water stands at a level that never rises on its way down. Everything else
here is made to fit that.

## Where water goes, and how much

- Every piece of land drains to the neighbour towards which it falls most
  steeply, once its hollows are filled to the brim (Barnes, Lehman and
  Mulla, 2014). Rain is handed down and added up. So **rivers join by
  themselves**: nets of rivers look alike at every size (Horton; Tokunaga;
  [tested on 408 American river nets](https://efi.eng.uci.edu/papers/efg_128.pdf)).
- **Wind.** Air driven up a range drops its rain; behind it little is left.
  The belts of wind decide how much water a river gets.
- **Creeks** climb from a river's bank through the lowest ground and fork on
  the way. How much land one drains goes with its length (Hack, 1957). The
  angle at which two meet is
  [wider where it is wet than where it is dry](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9897458/).

## How wide, how deep, how fast: by gravity

- **Speed against depth.** Water runs just so fast that the drag of its bed
  holds the part of its weight that points down the slope. That law is
  `Pull::rushes`, the same that lava uses.
- **Width.** No such law sets it: the banks give way until the water can no
  longer move what lies on them. The measured rule, with the pull in it, is
  [Parker and others, 2007](https://doi.org/10.1029/2006JF000549). It was
  measured on gravel; using it for sand and boulders stretches it.
- **What lies on the bed** comes from the rock that is worn: sand from soft
  rock, boulders from hard. So hard rock makes narrow deep rivers.
- On a steep way a river cuts itself in narrow (Finnegan and others, 2005).
- Under a weak pull the same water runs slower, and so stands deeper and
  wider. There is a test for it.

## What a river does to the land

- **Cutting** goes with the root of the water, the slope, and how soft the
  rock is ([the stream power law](https://doi.org/10.5194/esurf-5-807-2017)),
  taken in long steps from the sea up (Braun and Willett, 2013). It is done
  before the rock's layers are laid out, so cliffs stand on valley walls.
- **What is cut goes somewhere.** A river carries so much and lays the rest
  down; a lake keeps most. Cut = laid down + brought to the sea, and a test
  holds the ledger. What it carries colours it.
- **Forks.** A river parts round bars where it is too steep for so much water
  (Leopold and Wolman, 1957), or where it brings more than it can carry on.
- **Floods** drop their sand first, so banks are the highest part of the
  floor. [Behind them lies the back swamp](https://en.wikipedia.org/wiki/Backswamp),
  with old arms of the river.
- **Dry country.** The wind takes silt off the floor and heaps it on the lee
  side as low dunes.

## Falls

- A river on a steep way over hard rock wears back what lies under the hard
  bed ([caprock falls](https://web.mit.edu/oeit/pgt/index-part%3D1.3.0.1.html)):
  it comes down in steps with quiet water between.
- A side river cannot cut as fast as the great one it runs to, so its valley
  is left hanging and it falls in over the edge.
- Under each fall lies a pool that it dug.
- Steps are 35 to 110 m high here by a rule of thumb, not by the beds of rock
  at that very place. That link is still to be made.

## Lakes

- A hollow on a river's way fills until the water finds the lowest place in
  the rim. It rises over a grid of 1.2 km cells, always into the lowest dry
  one.
- Two waters in one hollow are one lake at one level.
- A hollow less than 28 m deep has long been filled with silt: wet plain, not
  lake. An outlet may be cut 800 m deep, no more. Both numbers are chosen, so
  that lakes take a share of the land of the right size.
- On Earth ice made [most lakes](https://experts.umn.edu/en/publications/origins-of-types-of-lake-basins/).
  Ice has not worked on this world's land yet.

## Marsh and green banks

How high the ground stands over the nearest water tells how wet it is
([Nobre and others, 2011](https://developers.google.com/earth-engine/datasets/catalog/projects_global-wetland-watch_assets_features_hand_v1)).
Under 1.5 m: marsh. Up to 11 m: greener than the country round it.

## Where rivers end, other than in the sea (none of it built yet)

| End | What takes the water | Example | Where it could be here |
|---|---|---|---|
| Salt lake, salt pan | the sun, faster than rivers bring it | Caspian, Dead Sea | closed hollows in dry country: 4 to 8 in 100 of the land |
| Inland delta | plants and sun, over a fan of sand | Okavango | a river that leaves hills for desert |
| Dry bed | the sand itself | rivers of the Tarim | the same, smaller rivers |
| Swallow hole | limestone caves; it comes out again as a spring | Danube at Immendingen, Lika | 24 in 100 of all river length runs on limestone |
| Lava plain | cracks in young lava | Big Lost River, Idaho | plateaus of lava |
| Gravel | loose stones under the bed | Selwyn, New Zealand | plains below young mountains |
| Shaft in ice | the ice sheet, down to its bed | rivers on Greenland | the ice sheets |

The world is too wet for the first three: rain over thirst (as the UN counts drylands)
is under 0.2 on 1 in 100 of the land; on Earth on some 17.

## What is not there

- Salt lakes: in dry country a lake should shrink until the sun takes as much
  as comes in.
- Mouths that spread in many arms (deltas).
- Creeks far from any river; springs; water under the ground.
- Ice on lakes and rivers; seasons and floods as they happen.
- Diving in fresh water.
- Lava does not know of valleys yet.
- The wind's rain counts for rivers, not yet for what grows.
