# Tools for those who build this

Made on 25 December 2026 at the owner's word ("build some dev tools so you all can do things more easily without wasting too much time"). For every line. Add to it: a tool written to look at one thing is worth keeping if anyone will want to look at that kind of thing again.

## Before a commit: `tools/check.sh`

    tools/check.sh quick              about five minutes
    tools/check.sh full               about twenty-five without a graphics card
    tools/check.sh quick weather::    quick, and the tests named as well

One line for each check, and of a check that fails only the lines that say why. `quick`: format; the lint exactly as the build has it (warnings fail); the tests of lava and gravity; the world's checksum; the drawing code; and that no name of a person, tool or company is in what is about to be committed. `full` adds every test and the self-test. The build runs the full set on every push to a pull request, so `quick` is enough before most commits; run `full` after taking another branch in.

## The build: `tools/build.sh`

    tools/build.sh            this branch
    tools/build.sh main

One line: the commit being built and where each half stands; and a second with the address of the Windows download once there is one. A build takes about 45 minutes; a branch is built only while it has a pull request open.

## Finding things in a world: `dev find`

    cargo run --release -p terracognita --example dev -- find eruptions 20 --runny --land
    cargo run --release -p terracognita --example dev -- find volcanoes 20

No graphics card is needed, and it answers in seconds. Eruptions are listed soonest first; **the number in the first column is the eruption's name for the other commands**, and stays the same whatever is left out by `--runny` (silica under 54) and `--land` (vent above the sea). North and east are degrees.

## Lava from above: `dev map`

    cargo run --release -p terracognita --example dev -- map 5 --hours 12 --out map.png

Steps eruption 5 to twelve hours in and draws its lava from above, as wide as shows all of it: open lava yellow, skinned lava dark red, set stone black, a white mark at the vent. Seconds, no graphics card. Use it first: most questions about where lava went are answered here without drawing the world.

## Pictures of water: `dev river` and `dev waters`

`dev river --at 0.3,0.7` follows the greatest river and takes pictures at
shares of its way; `--steep` takes one that comes down fast. `dev waters --of
fall,shore,lake,creek` takes each of those; `--number 3` takes another one. For dry land: `dunes`,
`crescents`, `longdunes`, `stars`, `hulls`, `stones`; with `-high` behind it
from far above. Caves: `cave-lime`, `cave-gypsum`, `cave-tube`, `cave-quartz`,
`cave-frost`, and behind it `-in`, `-hall` or `-wall` (one with writing).
Deep ones: `cave-any-lake`, `cave-any-fall`, `cave-any-dry0` (the largest dry
room far down), with `TC_CAVE=x,y,z` for which cave; the example `delve` finds
them, draws their cuts and tells where they are; `tiles` times them. In the
game: **Cave monitor** (`TC_CAVES=1`). **Congruence monitor**
(`TC_CONGRUENCE=1`, or `=x,y,z`): whether the systems tell one story. The
**laws monitor** holds everything to 14 kinds of physics. The world beneath: `below-shore`,
`below-wood`, `below-high`.

## Pictures of the world: `dev look`

    cargo run --release -p terracognita --example dev -- look 5 --hours 12 --night --stand beside,above --out pictures

| Word | Means | If left out |
|---|---|---|
| `--hours H` | How far into the eruption | 10 |
| `--day`, `--night` | Move on from there to the next moment of day or night | The moment as it is |
| `--stand` | From where, several with commas: `front` (15 m before the lava's far end, looking back at the vent), `beside` (14 m beside the open lava furthest out), `above` (300 m up), `vent` (120 m from it) | `front,beside` |
| `--up M` | Metres above the ground | 3 |
| `--size WxH` | The picture's size | 960x540 |
| `--out` | The folder | `looks` |

It prints the moment, where the sun stands, where the lava lies, and how long each picture took. Without a graphics card a picture takes half a minute to some minutes, **and some places take far longer than others**: eruption 5 (far south, bare) draws in a minute or two, eruption 6 took nine. If a place is slow, take another eruption before waiting.

## In the game: going to an event

In the panel, beside "Go to a volcano": **Go to an eruption: the soonest / one in a storm.** Sets the world's time to a moment while that eruption runs and stands the walker 260 m from its vent. The benchmark's last part uses the same choice.

## What these do not do yet

- Find storms, or say in `find eruptions` whether one has a storm over it or when the sun is up there.
- Go to a place by its degrees.
- Trigger other events: a blast, a column's lightning, a flood.
- Show lava moving: every picture is a still.

## Buildings

A building is a few lines of text: one for each body, and under it one for each of its openings. The lab window writes and reads the same text ("As text"), so a building can be handed between the owner and any line.

```
body solid=round wide=4.4 high=15 form=flared-foot courses=3 gallery=brackets wall=stone top=flat low-wall=1 teeth=yes roof=stone
  open kind=arch wide=1.3 high=2.5
body solid=round wide=3.4 high=2.6 stands=on:1 top=bell pitch=70 roof=slate frame=slate finial=1.8
```

Words left out keep their usual value. What cannot be read is told with its line.

| Word | Means | Values |
|---|---|---|
| `solid` | the body seen from above | `box`, `oval`, `stadium` (with `wide`, `deep`), `round`, `half` (`wide`), `sided` (`wide`, `sides` 3 to 12), `arc` (`wide` across its whole round, `thick`, `sweep` in degrees) |
| `high`, `at=X,Z`, `turn` | metres high; where it stands, to the right and to the front; degrees turned | |
| `stands` | what it stands on | `ground`, `on:N` (body N of this building), `stilts:M` (with `deck`, `rail`) |
| `form`, `lean` | the wall's profile; how much narrower at the top | `straight`, `flared-foot`, `shouldered`, `grown`, `bellied` |
| `courses`, `gallery`, `columns` | thin rings up it; what steps out under its top; columns in place of the wall | `gallery`: `none`, `ring`, `brackets` |
| `top` | what closes it | `flat` (with `low-wall`, `teeth`), `ridge`, `hip`, `shed`, `vault`, or a crown: `cone`, `bell`, `dome`, `low-dome`, `ogive`, `onion`, `mansard`, `tiered`; `pitch` in degrees for ridge, hip, shed, cone and bell |
| `plinth`, `pilasters`, `braces`, `beams`, `growth` | metres of a foot stepping out; strips up each side; struts of timber; beam ends under the top; how overgrown, 0 to 1 | |
| `ribs`, `finial` | ribs on a crown; metres of spike on it | |
| `wall`, `roof`, `frame` | what each is made of | `stone`, `brick`, `plaster`, `framed`, `timber`, `lattice`, `thatch`, `tile`, `slate`, `copper`, `turf` |
| `open kind=` | an opening on the body above | `door`, `window`, `arch`, `pointed`, `tall`, `niche`; with `side` (1 the front, then round to the right), `along` (0 to 1 across the side), `wide`, `high`, `sill` |

```
cargo run --release -p terracognita --example dev -- buildings --out all.png     every ready building, two sides each
cargo run --release -p terracognita --example dev -- building FILE.txt           one building from its text, four sides
cargo run --release -p terracognita --example dev -- building 3 --text           ready building 3 as text, to start a file from
cargo run --release -p terracognita --example dev -- parts --out parts           every wall profile, crown and opening on a plain body
cargo run --release -p terracognita --example dev -- stuffs --out stuffs         every stuff close by, as a wall and as a roof
cargo run --release -p terracognita --example dev -- sprung 16 --seed 1          sixteen buildings put together by chance
cargo run --release -p terracognita --example dev -- styles --family northern          a row for each way of building in a family, and its set of parts
cargo run --release -p terracognita --example dev -- styles --only belfry --stacked      one way from segments, with no, one, two and three storeys
cargo run --release -p terracognita --example dev -- styles --family northern --ruin 0.45  the same as ruins
cargo run --release -p terracognita --example dev -- stacked keep framed marsh           a keep's ground storey, a framed storey on it, a marsh roof
cargo run --release -p terracognita --example dev -- fusion                          the shapes of the fusion set: ground plans, storeys, roofs
cargo run --release -p terracognita --example dev -- builders                        the ancient builders' pieces, whole to bare; --close for the look of their stone and crystal
cargo run --release -p terracognita --example dev -- monoliths                       the four segments of each tier, and monoliths made of them; --bared, --turn
cargo run --release -p terracognita --example dev -- within --tiers 1,0,0,1 --wide 52 --plans 3t1m,-,5   an inside: cut open, each floor from above, each room; --above or --plan for less
```

In `--plans`, one entry a floor: a plan from 1 to 8, `t` and its quarter turns, `m` for mirrored; `-` leaves it to chance.

Each takes a few seconds and needs no graphics card: the picture is drawn by the processor, by the same code as the lab window's. `TC_BUILD_LAB=3` opens the game with the lab unfolded on ready building 3.

## A quick look at the land

`quick` draws the ground as the generator makes it, in some twenty seconds and without a graphics card. Plain colours, nothing that grows: for shapes, and for where things lie.

```
cargo run --release -p terracognita --example quick -- dunes                    from a stand 45 m up
cargo run --release -p terracognita --example quick -- oasis --plan --wide 2400  from above, so many metres across
cargo run --release -p terracognita --example quick -- oasis --plan --warm 13    how hot the ground is at one in the afternoon
cargo run --release -p terracognita --example quick -- --at 12.5,-40 --ask       what is known of a place, and its warmth through a day
```

Places: `dunes crescents longdunes stars hulls stones oasis`, with `--number N` for another one.

## Loose rocks, forests

```
cargo run --release -p terracognita --example dev -- rocks --out rocks.png           all 45 cut rocks on one sheet, without a card
cargo run --release -p terracognita --example dev -- waters --of rocks-granite       where they lie; also -sandstone -limestone -basalt -mudstone
cargo run --release -p terracognita --example dev -- waters --of forest --number 2   a forest; edge: where one ends. Numbers 0 to 4 from cold to hot
```

`TC_LOOK=Crunch` before any of these takes the picture through that look. `TC_ROCK_LAB=1` opens the game with the rock lab unfolded.

## Where the time goes

`crates/worldgen/src/stopwatch.rs` has a name for every part of making ground; `let _w = watch(Part::Rivers);` at the head of a block counts it. A part's time holds that of the parts within it. To add one, give it a line in `parts!`.

- **In the game:** the panel, "Where the ground's time goes". "Count anew" starts it; walk, then read.
- **In the benchmark:** at the end of each report.
- **Without a window:**

```
cargo run --release -p tc-worldgen --example pace                   a patch at three levels, part by part; then single points
cargo run --release -p tc-worldgen --example pace -- --threads 8    patches a second with 1, 2, 4, 8 threads
target/release/terracognita --speed-test                            whether ground keeps up with a horse, a car, a jet
```

One run differs from the next by up to a quarter: compare several, old and new in turn.

## Benchmark memory

`crates/app/src/ledger.rs`. Every benchmark is kept and held against the last on the same card. In the game: "Benchmark memory: all runs so far"; `TC_SHELF=1` opens it at the start. **When the owner sends a report, put it into `docs/benchmarks/`** as `YYYY-MM-DD-HHMM-VERSION.txt` and add it to `BUILT_IN`: then every line sees it. A change counts only if it is greater than what two runs of one build differ by on that card.

## Erosion

```
cargo run --release -p terracognita --example dev -- erosion --north 40 --east 10 --across 3000 --out map.png    who did most, all together, hardness
cargo run --release -p tc-worldgen --example evenness                                                         how uneven the ground is at each size
```

In the game: "Erosion monitor"; `TC_EROSION=1` opens it at the start. How to add a way of wearing: `docs/research/erosion.md`, section 3.

## Fungi

```
cargo run --release -p terracognita --example dev -- fungi                      the parents
cargo run --release -p terracognita --example dev -- fungi --crossed --seed 5   thirty-five children of any two
cargo run --release -p terracognita --example dev -- waters --of fairy          a fairy ring; --number 0 to 4 for its five sorts
cargo run --release -p terracognita --example dev -- waters --of cave-lime-grown   a hall where great fungi grow
```

**Laws monitor** (panel, or `TC_LAWS=1`). Things down the side, laws along the top. Green was measured a moment ago with the law changed; grey is excepted, with the reason under the mouse; red is owed. `crates/worldgen/src/laws.rs`, `crates/app/src/laws_monitor.rs`.

## Caves, countries, floods, frost, sound (27 December 2026)

- Views for `dev waters --of`: `cave-any-<hall|lake|fall|ruin|ice|scoured|sour|slime|hot|shore|wood|drip|sky|bare>`, each with a digit for another one, and `~N` behind it for N times the water (`cave-any-lake~40`). `ice` is a creek in deep winter. Several with commas between share one start.
- With them: `TC_CAVE=x,y,z` for which cave, `TC_WEATHER=rain|snow|storm|ash`, `TC_WIND=15` in metres a second, `TC_TIMES=1` for what a picture costs the processor there, `TC_SOUND=1` for a sound file of what is heard there and what it is made of.
- `cargo run --release -p tc-worldgen --example countries -- 5`: which countries five caves have, how high floods stand; or `-- X Y Z` for one. `PLAN=1` draws ruins from above, `SKY=1` only caves with a fallen roof.
- `cargo test --release -p tc-worldgen --lib to_listen_to -- --ignored` with `TC_OUT=folder`: twelve sound files (brook, surf, storm, steps ...).
- In the game: Cave monitor, "Let that much run through the caves now" (`TC_FLOOD=40` at the start). `TC_CONGRUENCE` as it stands above.
- Why each of the fast ways is fast, and what did not help: [research/making-it-fast.md](research/making-it-fast.md).
- `cargo run --release -p tc-worldgen --example flock -- out.ppm`: every bird, standing and on the wing. `--example hands -- out.ppm [lizard]`: the hands with each weapon; `hands -- out.ppm axe over` one blow from start to end.
- `terracognita --light-study <folder> --only hands`: the hands in the world, in several lights.

## When something looks wrong in the ground (0.44.0)

All are run as `cargo run --release -p CRATE --example NAME -- ...`.

| Name | Crate | What it tells |
|---|---|---|
| `rough [N]` | tc-worldgen | The roughest of N places round caves, and which agent of wear made them so |
| `across X Y Z [STEP] [N]` | tc-worldgen | A walk across one place, point by point: height, what each agent did, how the beds lie |
| `mouths FOLDER [N] [LEAST MOST]` | terracognita | Pictures of the land round open caves, with and without plants: whose fault an odd shape is |
| `slides` | terracognita | Whether the patterns of ground and water stay put when the camera flies on |
| `passage [FOLDER]` | terracognita | Up to the gate, through it and back, with the time of each frame beside the drawing |
| `boot` | terracognita | How long the start takes, stage by stage. Every start writes the same into its log: "start: ..." |
| `made_in` | tc-worldgen | What it costs to make a world, and what is kept of it |
| `gate_pace` | tc-worldgen | What the bending of light at a gate costs, worked out and read |

If the software driver llvmpipe dies of an "invalid opcode", another one may
stand beside a browser on the same machine: name its file in `VK_ICD_FILENAMES`
(`vk_swiftshader_icd.json`). It is some ten times slower, but it draws.

## Fires

- `dev find fires [N] [--places K]`: what lit the world's fires. Asks K places spread evenly over the world (20,000; 6,000 take 17 seconds) for the burns that began within a kilometre, counts them by what lit them (lightning, a volcano's heat, falling rock, a burning seam, of itself) and lists the N latest with where, what lit them, how long ago, how far they ran, how fierce, and whether they burn now.
- `dev waters --of fire --number N`: pictures of a fire that burns. Ones of N: 0/1 close by day/night, 2/3 from 45 m before its head, 4/5 from above, 6/7 beside a fierce fire in a wood, 8/9 inside the burnt wood. From 100: from 450 m aside; from 200: from 6 km; from 300: under its smoke, looking at the sun. `TC_FRAMES=n` takes n pictures a twelfth of a second apart, for a clip. `TC_FIRE_SAY=1` prints what is set out (faces, lamps, rain held, steam, time taken). `TC_FIRE_DAMP=0..1` makes the fire as damp as that; `TC_WEATHER=rain` lets it rain; `TC_SMOKE_TURN=degrees,metres` bends its smoke by hand.
- `tools/flame-bench/`: drafts of flames outside the engine, in seconds: `puffs.py` (the make that is built), `soft.py`, `flame.py` (refused makes, kept for what they taught).

`TC_FIRE_STRIKE=1` with any picture command lights a fire by lightning 25 m
from the eye at once; `TC_FIRE_SAY=1` tells of every stroke, whether it lit
anything, and how many fires and flames are set out.

`TC_SEASON=winter` or `summer` with a picture command takes the picture at
noon on the coldest or warmest day of the year at that place.

`TC_FIRE_STRIKE=smoulder` lights four about the eye that only smoulder
(for a day), each under its thread of smoke.

`TC_FIRE_STRIKE=out` lights one that has burnt out a moment ago: the
black ground that it leaves.
