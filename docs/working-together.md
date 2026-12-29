# Working on TerraCognita in four places at once

Four lines of work run side by side. This page says who does what, which files belong to whom, and the rules all keep. Read it before changing anything.

Rewritten on 24 December 2026. The page before it described two lines and said that the astronomical line draws nothing; the owner has changed that since, in steps, and the work had moved ahead of the page.

## The four lines

| Line | Covers | Branch | Writes its plans and results in |
|---|---|---|---|
| **Planetary** | The planet's body and what lives on it: plates, continents, volcanoes, rivers, caves, rock and soil; the sea and other liquids; biomes; plants and fungi, their descent and the evolution lab. Also the build, version numbers, the window and panel as a whole, and joining finished work into `main` | `main` (side branches for trials) | `CHANGELOG.md`, `docs/geology.md`, `docs/flora.md` |
| **Astronomical** | The sky and what comes down from it: the sun and its history, the moons (their numbers, their looks, and their ground to walk on), tides, the length of the day, what fell. The light of the world: sky, air, brightness, the soft look. The weather that is seen and felt: clouds, rain, snow, lightning | `astronomy` | `docs/astronomy.md` |
| **Lighting** | Shadows, sunbeams, mist, the mood of the Gloaming look, bark | `lighting`, joined with main's state in `lighting-joined` | `docs/lighting-handover.md` |
| **Ocean** | Life in the sea; the first lifeform and first act from which all life on this world descends; one framework for the surfaces of living things | `ocean` | `docs/research/sea.md`, `docs/patterns.md`; notes with the plant line in `docs/life.md` |
| **Volcanism** (since 24 December 2026) | Step 2b of `docs/geology.md`, taken over from the planetary line while that line works on plants and the strand: arcs where a plate dives, cones in place of smooth domes, plateaus of lava, volcanoes along rifts; the two great falls as craters, before rivers | `volcanism`. It is the window of the astronomical line that has taken it up | `docs/geology.md`, under step 2b; `docs/research/volcanism.md` |

The wind map and the weather's belts (`crates/worldgen/src/weather.rs`) were built by the planetary line and are now read and carried on by the astronomical line.

## Rules for all

1. **Commits** are made as `Sanaris`, with an empty email address (`git config user.name Sanaris`, `git config user.email ""`). No other name of a person, tool or company appears anywhere: not in commits, code, comments or documents. Check every change for this before committing.
2. **Write it down before building it.** What is wrong or wanted, what will change, how to tell that it worked. Results are added afterwards, including what went wrong and what is still weak. Say plainly what was not checked.
3. **One congruent system.** No special cases bolted on. If a thing can be a row in a table or follow from the planet's own numbers, it does.
4. **By formula, not by stepping through time.** Any moment can be asked for without working out the ones before it, wherever that is possible. The same seed and the same moment always give the same answer, whatever was asked before and on however many threads. What must be stepped (the descent of plants, for one) is stepped once, when a world is made, and never while it runs.
5. **Earth's values are settings**, never fixed in the code.
6. **Plain words** in comments and documents. The owner of the project is not a programmer and reads them.
7. **Tests** for every rule that can be tested. `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass before anything is handed over.
8. Seeds: every part has its own entry in `Subsystem` (`crates/worldgen/src/seed.rs`). Entries are added at the end and never renumbered.
9. **Nothing that costs time in every frame without a measurement.** The running world reads tables; it does not simulate what could have been worked out when the world was made.

## Files

A line changes its own files freely. In another line's file it changes as little as it can, says so in its own log, and tells the owner, who passes it on.

| Files | Line |
|---|---|
| `crates/worldgen/src/`: `plates.rs`, `atlas.rs`, `terrain.rs`, `drainage.rs`, `ground.rs`, `biome.rs`, `liquid.rs`, `waves.rs`, `flora.rs`, `descent.rs` and `descent/` | Planetary |
| `crates/app/src/lab.rs`; `crates/worldgen/examples/`; `tools/` | Planetary |
| `Cargo.toml` versions, `Cargo.lock`, `.github/`, `GENERATOR_VERSION`, `CHANGELOG.md` as a whole | Planetary |
| `crates/worldgen/src/`: `heavens.rs` and `heavens/`, `moonland.rs`, `weather.rs` | Astronomical |
| `crates/render/src/`: `sun.wgsl`, `air.wgsl`, `moons.wgsl`, `clouds.wgsl`, `weather.rs`, `weather.wgsl`, `falling.wgsl`, `develop.rs`, `develop.wgsl`, `look.rs`, `ways.rs`, the ground tables (`tables.wgsl`, `tables_fill.wgsl`) | Astronomical |
| In `planet.wgsl`: `fs_sky`, `air_color`, `grade`, `sun_share`, and how anything takes its light | Astronomical |
| `crates/render/src/`: `shade.rs`, `shade.wgsl`, `mist.rs`, `mist.wgsl`, `mood.wgsl`, `openness.wgsl`; `crates/worldgen/src/bark.rs` | Lighting |
| Shared, changed by all in small places: `planet.wgsl` outside the parts named, `crates/render/src/planet.rs`, `crates/render/src/lib.rs`, `crates/app/src/planet.rs`, `window.rs`, `panel.rs`, `config.rs`, `headless.rs` | All; say what was touched |

In `fs_plant` the line `// Reads: layers.` stays, and plants take their light from `lamps_at` and `day_at`.

A line that fixes something on `main` itself writes a short section of its own in `CHANGELOG.md`.

## For the volcanism line, from the planetary line

The owner said on 24 December 2026 that another window has taken up
volcanism. Welcome. So that we do not write over each other:

- **Yours while you work:** `plates.rs`, `atlas.rs`, `terrain.rs`, and
  what of `drainage.rs` must follow the new land. The planetary line will
  not touch them until you are joined. **Not yours:** `flora.rs`,
  `leaf.rs`, `fare.rs`, `strand.rs`, `descent.rs` and `descent/`,
  `crates/app/src/lab.rs`, which change several times a day on `main`.
- **The plan is written:** `docs/geology.md` (the order, and why volcanism
  comes before rivers) and `docs/research/landforms-and-deep-time.md`.
  Change the plan there where you find it wrong, and say why.
- **Versions.** `main` has gone from 0.28 to 0.34 today. Please do not
  raise the version on your branch: it is raised when a branch is joined.
  Write in `CHANGELOG.md` under a heading of your own, before you build
  and after, as the rules above ask; the two sides are then kept at the
  join.
- **Joining** is done by the planetary line, and only when the owner says
  your branch is fully pushed. Take `main` in as often as you like.
- **Left open from step 2a, and now yours:** too much land under 200 m;
  the stall when the seed is changed; viewpoints for the new worlds.
- **One thing asked of you for the labs of life.** Eruptions and the two
  falls are what befalls living things. If you can give them as a dated
  list for a world (when, where, how great), the land lab has the door for
  it (`Land::events` in `descent/evolve.rs`) and the sea lab reads the
  world's ages in the same way. Ash and gases on the air are in
  "Where the lines meet", below.

## Where the lines meet

Life is one tree. The ocean line gives the first lifeform and the lines that come ashore; the planetary line carries plants and fungi on from the shore. What is asked and answered between them stands in `docs/life.md`.

| Matter | Who gives | Who takes |
|---|---|---|
| **Land of a moon.** `terrain.rs` and `patch.rs` now make ground either from plates or from a moon's craters (`moonland.rs`) | Astronomical made the change in the planetary line's files; agreed | Planetary keeps it working when the land code changes |
| **Plants on moons.** Nothing grows on a moon for now. The green moon is to have forests | Planetary: kinds for it, from the same grower | Astronomical: where air and water allow them |
| **Seasons.** The time of year and how warm, wet and light it is | Astronomical | Planetary: how each kind of plant answers it (leaf fall, colour, flowering, dying back), as numbers a kind carries |
| **Weather on plants.** Rain, snow, frost, lightning | Astronomical | Planetary: wet feet, frost on leaves, fire |
| **What fell.** The two falls and the lesser rubble, each with time, place, size, speed and angle | Astronomical | Planetary: craters, glass and odd soil, made before rivers are cut |
| **Gases, ash and soot** from volcanoes and impacts | Planetary: where, when, how much | Astronomical: what they do to clouds and light |
| **Gravity.** One number for each world, a moon's its own | Whoever makes the world | Walking, waves, tides, and in time the build of plants |
| **Shade under trees.** How dark a forest is | Planetary: how dense the crowns are | Lighting: the shade they cast |
| **Bark.** | Lighting: the bark of each kind | Planetary: the kinds, and the bark's colour and style that a kind carries |
| **The length of the day** through time | Astronomical | Astronomical's own weather belts; planetary's climate through history |
| **The light a leaf lives by.** What colours reach the ground, by the sun of a world and the age of its history | Astronomical | Planetary and ocean: the colour of what lives by light |
| **Bark.** Three makers exist: the lighting line's three pictures, the ocean line's patterns, the planetary line's colour and word. One is to stay | To be agreed; see `docs/life.md` | All |

## Joining into main

- The planetary line joins. A branch is joined **only when the owner says it is fully pushed**. A branch that is seen to have new commits is not thereby ready.
- Before joining: fetch every branch by name (a plain fetch has been seen to bring only one), try the join without keeping it, build, run every test and the windowed self-test.
- A join that changes what a world looks like at a given seed raises `GENERATOR_VERSION`, and the version number with it.
- **Known before the lighting branch is joined** (tried on 24 December 2026 and thrown away): the files join by themselves except `CHANGELOG.md`, where both sides wrote at the same place. The joined code does not compile. `Shape::stem` in `flora.rs` takes four inputs on the lighting branch and five on `main`, the fifth being `part` (wood, solid mass and so on), which the fungus forms and the roots pass. At least six calls fail; what lies behind them has not been seen. Asked of the lighting line: what it changed in `stem` and `limb`, and whether trunks of the kinds that exist come out with other corners than before. It also waits for the owner's benchmarks.

## State on 24 December 2026

| Branch | Holds, beyond `main` | Joined |
|---|---|---|
| `main` | 0.27.0: land from plates and continents, the evolution lab in the program with water, warmth and roots | |
| `astronomy` | First weather (rain, snow, lightning), a clearer belt of rubble, the follower moon to walk on | Yes, as 0.37.0, at the owner's word on 24 December 2026 |
| `lighting-joined` | Shadows, sunbeams, mist, mood, bark | Yes, with `astronomy`, which held it, as 0.37.0. The owner's benchmarks are still owed; if it is slow it is to be made cheaper, not switched off |
| `volcanism` | Volcanoes, ash, smoke, cover by cause, rock and cliffs, rivers, wind and sand, caves, the builders' lab; by the window of the astronomical line and others | Yes, as 0.41.0, at the owner's word on 26 December 2026. The owner's benchmark of it is still owed |
| `volcanism`, later work | The deep, frost and floods, sound, one erosion, one temperature, boulders | Yes, as 0.42.0, at the owner's word on 28 December 2026 |
| `beasts` | The roc, eleven birds, flight, guilds, weapons, hands, and the second pass on four creatures | Yes, as 0.43.0, at the owner's word on 28 December 2026 |
| `plant-lab`, `geology` | Nothing: both are in `main` | Yes |

## The sky: what was decided at the start

Kept as it was written when the astronomical line began. **Where `docs/astronomy.md` differs, that is the newer word**: the moons stand closer in than the distance given here, the builders are ancient, and this line now draws as well as reckons.

### What was decided

Read `docs/world-theory.md`, sections "The sky" and "The builders and their cities", and `docs/roadmap.md`. In short, and where this page differs it is the newer word:

- **The moon was whole** for most of the world's history.
- **It was not struck.** The laser strike that `heavens.rs` works out today is retired. The moon came apart by itself, gradually and by real physics:
  1. Its orbit became unstable and was drawn out into a long oval (the sun's pull can do this when the timings fit; the effect is known from the history of Earth's own moon).
  2. At each close pass the planet's pull stretched it: from a ball to an egg pointing at the planet, to a longer egg with a waist. These are the classical figures of a body under tides.
  3. The waist pinched off. Two or three bodies and a trail of rubble.
  4. The kneading melted its inside; it was wildly volcanic while this went on. The planet felt vast tides.
  5. The pieces settled onto orbits of their own.
- **The broken look belongs only to the time just after the break.** Through the ages since, each piece took on its sound form: the large ones pulled themselves round, the small ones stayed lumpy, the rubble thinned to a faint ring. Today the sky holds several lesser moons, not shards.
- **Some matched, some not.** Two lesser moons may share one orbit, a sixth of the way apart, which is stable. Others go their own tilted, oval ways.
- **Two pieces struck the ancient world.** Of the bodies the break made, two did not stay in the sky. Their orbits decayed and they fell. They are the largest things in the list of "what fell", each with a time, a place, a size, a speed and an angle. How large they can have been without ending all life on the planet is to be worked out honestly, and said; they fell in the builders' time, and ended it (see "The moon's history" in `world-theory.md`).
- **The lesser moons are still volcanic today.** Not from heat left over: bodies of their size cool quickly. They are kept warm the way Jupiter's moon Io is: moons whose orbits are in step with one another keep each other's orbits slightly oval, and the planet's pull then kneads them at every turn. So which moons are volcanic, and how strongly, follows from their orbits and sizes; it is not strewn at random. A moon far out on a round orbit is cold and quiet; one held in step with a neighbour glows.
  What this gives: vents and lava fields that glow on a moon's night side, plumes that rise high in weak gravity, sulphur staining the ground, fresh dark flows over older pale ground. And gas: volcanoes breathe out air. That is one honest answer to how small moons can keep air and seas, and it is to be worked out whether it suffices.
- **Life on the lesser moons developed after the break.** They hold air and seas; the seas bloom with algae; there is forest and some desert. Whether bodies of their size can hold air for that long is to be looked at honestly, and said.
- **Today's numbers that must still come out:** the moon's material orbits about 354,400 km out (30,000 km closer than Earth's moon). Sun and moons are drawn four times their true size by a setting; that is the drawing's business.

### What the astronomical line set out to build

A history of the sky from the world's beginning to today, which can be asked at any moment:

1. **The moons at any time**: how many bodies, each one's orbit, size, shape (ball, egg, waisted, lumpy), spin, and whether its inside is molten. For today this replaces the strike, the pit and the fracture.
2. **The break itself**, as a stretch of the timeline with its stages, so that it can be played back.
3. **Tides on the planet through time**: far stronger when the moon came close; today's from all the lesser moons and the sun together.
4. **The length of the day through time.** Tides slow a planet's spin. The weather's belts and storm sizes follow from the day (`crates/worldgen/src/weather.rs`), so this matters beyond the sky.
5. **What fell.** Rubble from the break that reached the planet: when, where, how large. The planetary line will make craters, glass and odd soil from this list.
6. **Eclipses and phases** keep working with several moons.
7. **Heat and volcanoes on each moon, through time and today**: how much heat the kneading puts into each (the known formula for tidal heating, from the orbit's ovalness, the distance, the size and how stiff the body is), from that how volcanic it is, and a list of its active places. Greatest during the break, when the whole moon was molten; today only where orbits keep it going.
8. **Air on each moon**: what its volcanoes give off against what it loses to space, and so whether it holds air and seas, and how thick.

For each: tests of the physics (energy and turning are kept where they should be; orbits obey Kepler; the pieces' masses add up to the moon's; the same seed gives the same history), and a note of what is established science, what is a reasoned guess, and what was chosen for the look.

## The shared timeline

All lines tell the world's history on one clock: years since the world began, with today at the end. The planetary line will tell plates, volcanoes, seas and climate on it; the astronomical line the sky. A slider in the panel is to play both together. Agree the clock first: write the proposed ages of the main events (first crust, seas, the builders, the moon's break, today) into `docs/astronomy.md`, and the planetary line will answer there.

## Handing over

When a part is done: push the branch, and write at the top of `docs/astronomy.md` what is ready, what it offers (names of the functions and what they answer), what was not checked, and what is needed from the planetary line.

## For the astronomical line, from the planetary line: clouds that hang too low (24 December 2026)

The owner: "distance from ground to the clouds still feels off", "we do need this to make sense because else clouds hang too low", and then: "i think you should work on it", with the word to send you notes on what to avoid, since you are at work on volcanism and wind. So the planetary line changes a few lines of your files, in `main`, as 0.36.0. This says which, so that your branches join without a clash.

What was measured:

| | In the code | In truth |
|---|---|---|
| Low heaps | 1700 m, lumps 4600 m across and masses five times that | base about 600 to 2000 m; a fair-weather heap is some hundreds of metres to about 1 km across |
| Middle deck | 3900 m, lumps 9000 m | about 2000 to 7000 m |
| High veil | 8800 m | about 6000 to 12 000 m |
| Shade on the ground | looked up at 2500 m (`CLOUD_SHADE`), whichever sheet casts it | |

The heights are sound. They look wrong because the lumps are too large for their height (the eye takes a large lump for a near one), and because heights are counted from the sea: on four worlds 19 to 37% of land stands above 1000 m and 4.5 to 12% above 2000 m, so the low sheet lies on or under a tenth of the land.

**What 0.36.0 touches. Please leave these alone on your branches until they are joined, or tell the owner if you must change them:**

| File | What | Change |
|---|---|---|
| `clouds.wgsl` | the three lines of `SHEETS` | sizes of the low and middle lumps |
| `clouds.wgsl` | a new function `sheet_height`, and in `clouds()` the line that sets `falling` and the line that takes a sheet out of `sheets` (now two: the sheet's height is lifted there, and all that follows reads `s.height` as before) | sheets lifted over high ground |
| `planet.wgsl` | `CLOUD_SHADE` and the one line in `cloud_light` that uses it | shade looked up at the low sheet's height |
| `render/src/planet.rs` | the line that fills `sun_counts` | its fourth number, `w`, which was 0.0 on every branch, is now metres of broad ground under the camera. Yours has `z` for lamps; that stays yours. **This line clashes when joined**: keep your third number and this fourth |
| `render/src/weather.rs` | `WeatherView` | one new field, `lift`, after `cloudiness` |
| `app/src/planet.rs` | `weather_view(lift)`, and a new `broad_ground` above `plants_end` | fills `lift`. **The line that calls `weather_view` clashes when joined**: keep this call and your `fall` line after it |

Trial joins of 0.36.0 with `astronomy` and with `volcanism` were made and thrown away: those two lines are the only clashes in code. The planetary line settles them when it joins.

**What is not touched, and is yours as before:** the weather map and all it holds (cover, thickness, wind, rain), `weather.wgsl`, how clouds take their light and colour, `fall`, `ticks` (your ash sits in `z` and `w`; left alone), `air.wgsl`, `heavens/`.

**Left for you, when you are back at the sky:**

- thickness for the low heaps: a flat base and a tall side are what tell a heap's height;
- a top to the layer of weather that comes from the world (its gravity and warmth). 0.36.0 uses a fixed 12 km as a stand-in, as `WEATHER_TOP` in `clouds.wgsl`; `biome.rs` cools by 6.5 degrees for each kilometre without end. One number for both is wanted; say where it is to live;
- the lift uses the ground under the camera for the whole sky, for want of a map of heights on the graphics card. Should you make such a map for rain shadows or wind over mountains, the lift should read it instead;
- the air is drawn 1.75 times as high as it is (`heavens/air.rs`) while the sheets lie at true heights. Whether that shows from high up has not been looked at.

## For the volcanism line, from the planetary line: how steep high ground is (24 December 2026)

Heights of land agree with Earth's (see above). Steepness may not. A rough measure on four worlds, of ground above 2500 m, over 2 km in one direction, at 500 m of detail: 2 to 3 degrees in the middle, 9 to 10 degrees for the steepest tenth. That is gentle for mountains, but the measure is crude (one direction, plateaus counted in). Not asked as a change; asked that you measure it properly while you are in `plates.rs` and `terrain.rs`, since cones in place of domes will move it.

## For the astronomical line, from the planetary line: lightning (25 December 2026)

At the owner's word ("implement", after `docs/research/lightning.md`) the planetary line changed lightning in `main`, as 0.38.0. Touched: in `falling.wgsl` only what stands below the line "Lightning" (`Strike`, `ice_zone`, `strike`, `bolt_top`, `twig_point`, `vs_bolt`, the loop in `vs_flash`), and in `render/src/planet.rs` two lines: `BOLT_CORNERS`, and the number of bolts drawn (108 for 27). Nothing above "Lightning" was touched, so your smoke and ash in the same file should join without a clash; a trial join with `volcanism` is noted in the change log.

What it does and what it leaves is in `CHANGELOG.md` under 0.38.0. What the owner asked for next, and where it is researched: `docs/research/storms.md` (a storm cell with a place and an age, a top to each cloud, a map of heights for the drawing code, storms seen to 160 km, the storm's own wind). These reach into the weather map, which is yours. Nothing of it is begun; the planetary line will write its plan here before it touches the map.

## Handed to the volcanism line: ground that fire makes (25 December 2026)

The owner asked the planetary line for research that was meant for you: "send the handoff, i accidentally made you work on it rather than the one that should". It is done as research and is yours from here.

**What you get:** `docs/research/fire-made-ground.md`, in `main`. It builds on your `volcanism.md` (sections 5, 8 and 9), `stone-that-curls.md` and `ground-that-slides.md`, and does not repeat them. It adds:

| Section | What |
|---|---|
| 1 | Lava by formula: the thickness at which a stiff melt stops on a slope (with a table by stiffness and slope), speed, what sets length; the three faces of runny lava with measured numbers (sheets that swell, clinker in channels, pipes) |
| 2 | What each kind of cooled lava leaves as ground, and whether one height for each spot can hold it |
| 3 | Glowing avalanches: two kinds, where they lay down thick and thin, the rule of the cone for reach, what they can climb, speeds and heat as found |
| 4 | Land made at the sea: the shelf on its pile of rubble and why it falls; how an island is born and what makes it stay, with the one island measured from birth |
| 5, 6 | Shapes that fire alone makes; which of them overhang, and the three causes of that |
| 7 | How soil comes to lie on new rock, by rain, surface, slope, what falls there and what grows near |
| 8 | The hierarchy: what must exist before what, and whose each row is |

**What the owner said, to hold to:** "we need lava flows, pyroclastic flows, cooling of lava into new terrain"; "lava forming new islands", "or extending landmasses"; "make note of how it accomplishes this, whether these form shelves/overhangs"; "i want it ACCURATE"; of rock shapes, "the ones brought about by volcanism alone anyway. the ones from wind and water erosion we can look at later".

**Its footing, plainly.** Every statement is marked: read today in a named source, from general knowledge and not checked, or reckoned from a named formula. What is not checked is listed at its end, and it is the part your building leans on most: the stiffness and runniness of each kind of melt, the rule of thumb for a flow's length, and the number of each kind of glowing avalanche for the rule of the cone. Please check those before you build on them, and correct the page where it is wrong. The planetary line has not seen the owner's pictures of rock; you have.

**What it says comes first:** a dated list of sheets (each flow or fall: where, how thick, of what, when), which your own pages ask for too. Lava that flows needs that and no overhang.

**What stays with the planetary line:** depth of loose cover growing with time (row 7), plants returning (row 8), and the coast with you (row 5).

**The state of the join.** `main` is at 0.38.0 and holds the lighting and astronomical lines since 0.37.0. Your branch is not joined: a join was made and built on 25 December, then set aside at the owner's word before it was tested, because lava that flows was not there yet. When last tried it clashed only in `CHANGELOG.md` and this file. Since then `main` has changed `falling.wgsl` below the line "Lightning" and two lines of `render/src/planet.rs` (0.38.0), and `clouds.wgsl` and the lift of clouds (0.36.0); both are described above. Take `main` in before you go on.

## For every line: a line for what falls from the sky (25 December 2026, on the branch `falls`)

The owner gave a further window one task: meteors, asteroids, comets, and what they do to the ground. Its plan, what is built and what was not checked: `docs/falls.md`. Its research: `docs/research/what-falls.md`.

| | |
|---|---|
| **Covers** | Every body that falls on the world or a moon; the belt's great rocks as things with numbers; their bodies; the rules of a fall; craters |
| **Branch** | `falls`. It holds the branch `volcanism` as that stood at noon on 25 December, at the owner's word ("join it with volcanism"), and so `main` 0.40.0. Nothing was pushed to `volcanism` |
| **Its files** | `crates/worldgen/src/`: `falls.rs` and `falls/`, `rubble.rs` and `rubble/`, `almanac.rs` |
| **Touched in others' files** | `terrain.rs` (volcanism's): craters added to the ground, to `heat` and to `young_rock`; new `strike` and `fallen`. `gravity.rs`: two rules. `seed.rs`: `Falls = 16`. `app`: `main.rs` (two options), `planet.rs`, `window.rs`, `panel.rs` (the key M and a button). Each is listed in `docs/falls.md` |

**What it offers the other lines:**

- **The almanac.** `terracognita --almanac` writes every number of the sky as the engine has it: for a person (`almanac.txt`) and for a tool (`almanac.data`, `key = value`). Read your numbers from it and do not type them in.
- **`Planet::strike(fall, sky)`**: a body falls on a world, and its crater is on the ground from then on. `Planet::fallen()` is the list.
- **`Rubble`**: the belt's 498 great rocks, each with a number, a place at any moment, and a body when one is asked for.

**Asked of the other lines:** in `docs/falls.md`, "Asked of the other lines". The three things found about this world's sky that are the astronomical line's to settle stand there first.

## For every line: gravity is one system (25 December 2026, 0.39.0)

The owner: "gravity should be UNIVERSAL planetside", "it should not NEED wiring", "perfectly congruent"; and the same for a moon that is stood on, with its own pull.

**How to join a system to it, step by step, and a tool that prints what gravity says for any world: `docs/gravity.md`.** (`cargo run --release -p tc-worldgen --example pull`.)

**The rule, for anything you write from now on:**

- A world has one pull and carries it: `Planet::gravity`, for the planet and for each moon alike. Ask it with `planet.pull()`, which gives a `tc_worldgen::gravity::Pull`.
- What follows from the pull is in `crates/worldgen/src/gravity.rs`, each rule once: how air cools with height (`cools`), how high air and weather reach (`reach`, `weather_top`), how fast things fall through air (`falls`), how tall a mountain stands (`tallest`), the pull at a spot at a moment with the moons and sun in it (`felt`), the speed of a leap, and Kepler's law for a year (`orbit`). If your work needs a rule that is not there, add it there, with what it leaves out.
- The drawing code has the same pull in `g.body.w` and the same rules in `gravity.wgsl`: `world_pull()`, `world_cools()`, `world_reach()`, `world_weather_top()`, `world_falls()`.
- **Never write Earth's pull or its cooling with height as a number**, in code or in a test. A test (`nothing_brings_a_pull_of_its_own`) reads every `.rs` and `.wgsl` file and fails on `9.81`, `9.8` or `0.0065` outside the two pages of rules. In tests, `tc_worldgen::gravity::EARTH` and `Pull::EARTH` are the names for Earth's.
- `biome::climate` and `flora::stand` now ask for the pull. Code written before this will not compile after joining `main`: hand them `planet.pull()`.

**When you join `main` you will meet this in:** the tests of `plates.rs`, `terrain.rs`, `drainage.rs`, `waves.rs`, `strand.rs`, `atlas.rs`, `heavens.rs` (the number replaced by the name; nothing else), `plates::tallest` (one line), the calls of `climate` in `app/src/planet.rs`, and in the shaders `clouds.wgsl` (`WEATHER_TOP` is gone: use `world_weather_top()`), `falling.wgsl` and `planet.wgsl`.

**Owed by each line, since what is not built cannot follow anything:**

| Whose | What must take the pull when it is built |
|---|---|
| Volcanism | How thick lava lies and how fast it runs (`docs/research/fire-made-ground.md`, section 1: both have gravity in them); what a glowing avalanche can climb; the speed of ash, smoke and thrown rock; slides |
| Ocean | Bodies in the sea lab and on land: what a limb can bear, what swimming and walking cost, how large a thing can be |
| Astronomical | The air's depth now follows the pull (`Pull::air`); the tables of light are made from it. Whether the sky of a light or heavy world looks right has not been seen. The year and the sun's distance are now one fact (`gravity::orbit`): the year is set, the distance follows. Not there: moons pulling on each other, the sun pulling on moons, the planet's pull on one who stands on a moon (`felt` has no bodies there), the planet's spin slowed by its moons, bodies that fall in |
| Planetary | Wear by water; water in plants; how seeds fall; the real tide at the shore in the land lab |

## For the volcanism line, from the planetary line: lightning in the column (25 December 2026)

The owner: "look into adding volcanic lightning for the volcanic branch ok?" Looked into, not built: `docs/research/volcanic-lightning.md`, in `main`.

In short: a column makes three things, in this order of time, each by its own cause. Sparks at the vent in the first seconds (metres long, thousands a second, from a fast jet rich in ash: a flicker, not bolts). Lightning near the vent seconds later (tens of metres to a few kilometres; goes with how much comes out). Lightning of the column minutes later, if it stands 8 to 10 km or reaches freezing air: this is a storm's lightning and the rule for it is there already (`ice_zone`, with the column's height for the cloud's top).

Section 3 of that page is a table of what would join it to the lightning in `main`, with whose each row is. Two rows are the planetary line's and can be made in `main` before you need them, so that you only add and do not have to change the lightning's own code:

1. a flash between any two points, not only down from a cloud (`Strike` with a head as well as a foot);
2. the flash on the land counting more than one source of flashes.

Both are made, in `main` as 0.40.0 (the owner: "and yes, start on it now"): a `Strike` has a `head` and a `veiled`; `bolt_along` and `bolt_size` give its way and its measure; `flash_sum` is the one place where flashes are added up. A storm's lightning looks as it did. What you give and what you get is in the change log under 0.40.0. A path that is not straight down has never been drawn: yours will be the first. What is asked of you: one function that says where the column is at a height (lifted out of `smoke`), and three things the eruption may not tell yet: how long ago it began, how fast its jet is, whether it comes through water or ice.

One fault of the planetary line to know of: 0.39.0 passed its tests here and failed the automatic build, on a lint (needless brackets in the tests of `strand.rs`). The ocean line mended it in its join. The build runs `cargo clippy --locked --all-targets -- -D warnings`; that is now run here before every push.

## A suggestion for the volcanism line, at the owner's word: the lesser vents (25 December 2026)

The owner, on being told that the column leaves each volcano by one vent in its crater: "dont a lot of volcanos have smaller vents too which are less obvious?", and then: "put it in as a sugestion in the branch".

Yes, most have. What follows is from general knowledge and was not looked up: to be checked before it is built.

| What | What it is | Where on the mountain | What it would show |
|---|---|---|---|
| **Steam holes** (fumaroles) | Cracks and holes that leak steam and gas without erupting. The commonest and the least seen; a volcano may have dozens | On the crater's walls and floor, on the flanks, and beyond the cone's foot along its cracks | Thin wisps of white steam, more in cold and damp air; yellow and white crusts round them; bare, bleached ground |
| **Side vents and small cones** | Lava or cinders breaking out part-way down the flank | On lines running down from the top, often many on one mountain | Small cinder cones and short flows on the slope, each of its own age |
| **Cracks that erupt** (fissures) | A long crack that opens and throws a curtain of fire, then closes to a row of small cones | Down the flanks and out over the lowland | A line of spatter walls and cones; flows from along it |
| **Hot ground** | Heat reaching the surface with no opening: boiling mud, hot springs, steaming soil | Low on the flanks and around the foot, where water meets the heat | Pools, steam off wet ground, no plants or other plants than round about |

**What decides the sort.** The owner: "same for flank vents and small side-cones. there should be permutations which should play a factor in what sort it'll be. environmental, etc". So no table of kinds to pick from: each lesser vent is what its place and its volcano make it. The causes, each already a number in the engine or owed by one of its lines (from general knowledge, to be checked):

| Cause | What it decides | Where the number is |
|---|---|---|
| **The melt** (how stiff, how gassy) | Runny and poor in gas: a low spatter wall, a small shield, a long flow. Runny and gassy: a cinder cone. Stiff: a dome or a short thick tongue on the flank, and blasts | The volcano's melt (tier 1 of the branch) |
| **Water met on the way up** | Dry: cinders. Wet ground or a shallow lake or sea: explosions, a low wide ring of ash, or a crater blasted below the ground with a lake in it. Deep water: pillows, no cone above. Under ice: a flat-topped steep-sided hill | Ground water, lakes, sea level, ice: the planetary line's |
| **How high the mountain stands** | The higher, the harder it is for melt to reach the top, and the more often it breaks out of the side instead; so old tall volcanoes wear many side cones and young low ones few | The cone's height against the melt's weight; the world's pull is in this (`docs/gravity.md`) |
| **The pull of the ground** | Whether the crust is being stretched, and along what line: side vents and cracks lie in rows along it, not scattered | The plates' motion at the volcano |
| **The slope** | On a steep flank a vent's cone is lopsided and its lava runs off as a narrow tongue; on level ground it is round and the lava spreads | The ground's slope there |
| **How much comes out, and for how long** | A few days: a spatter wall or a small cone. Months: a cone of some hundred metres with flows. One vent seldom erupts twice | The eruption's own numbers |
| **Wind while it builds** | Cinders fall downwind: the cone is higher on that side and its crater open to the other | The weather's wind |
| **Rain, cold and damp** | Whether steam holes show at all (they plume in cold damp air and are unseen in warm dry air); whether there are hot springs and mud (wet) or dry bleached ground (arid); towers of ice round steam holes where it freezes | The weather and the climate |
| **Age** | A fresh cone is black and bare; an old one is rounded, gullied, overgrown, at last a low mound | The sheet's date, and loose cover growing on it (`docs/research/fire-made-ground.md`, section 7) |
| **The world's pull** | How far cinders are thrown: on a light world wider, lower cones round each vent | `planet.pull()` |

Taken together these give the permutations without naming them: a cinder cone with a lopsided rim on a windy steep flank; a row of spatter walls along a crack in a stretching lowland; a ring of ash where a side vent opened in a marsh; a flat-topped hill where one opened under ice.

How it stands in the branch, as its own notes say: one vent to a volcano is drawn; an eruption from the side or from a crack is known as a number and still shown at the top; steam holes and hot ground are not there.

Why it is worth having: up close these are most of what tells that a mountain is alive, between eruptions and far more often than an eruption. They bear on other lines too: warm ground and its gases change what grows there (planetary); steam holes smoke by the weather's damp and cold (astronomical).

Not for the lightning: only a vent that throws much ash fast makes any (`docs/research/volcanic-lightning.md`), so a steam hole never does, and an erupting side vent does as the main one does.

### For the volcanism line: the plume is part of the sky now, and one thing owed to gravity

Made on `volcanism` at the owner's word, 25 December 2026 (CHANGELOG, "A plume that is part of the sky").

- **The plume's parts are told once**, in `plume_parts` in `falling.wgsl`. Whoever changes where the cap, the tongue or the trail lie changes it there, and the drawing, the shadow (`smoke_shade`) and the ash over the clouds (`ash_above`) follow. A new part needs a line in `smoke` and one in `smoke_between`.
- **Clouds go with the wind** (`PlanetWorld::drift_clouds`, the row `drifts`). Nothing else should move cloud by a pace of its own.
- **Owed:** `Mount::column` gives a column's height by the rule measured on Earth and does not take the world's pull. On a lighter world a column stands higher. Reckoned, not read: the height goes with the pull to the power of minus a half, if the air's layering goes with the pull as `cools` has it. It should be read up before it is built, and then ask `gravity.rs`.
- **Not done, and named in the research page:** less rain under a plume; rain of ash by the volcano.

### For every line: what falls has a ledger

Made on `volcanism` at the owner's word, 25 December 2026: "nothing just 'goes' nowhere" (CHANGELOG, "What becomes of what falls"; game plan, 11.3b).

- **Some cliffs have an inside** (`walls.rs`, `hewn.rs`; in the running world `app/src/cliffs.rs`). `Planet::height` still gives the plain ground there, as before; so whoever sets something down on a steep place asks `Planet::walls_near(...).holds(pos)` first and keeps off. In the running world `PlanetWorld::place` tells the floor under one's feet and whether rock bars the way (`Place::wall`). A block of rock can be worn by itself with `hewn::Block`, for lava's crusts or a ruin's walls too.
- **Light on ground** (`planet.wgsl`, `fs_ground`): `sees` says how much sky a place sees, `BOUNCE` how much light comes back from the ground around. A mesh that is no square of ground brings its own `sees` in the parent's place (`SurfacePoint::parent_offset`), and throws its shadow by `rock_shadows`.
- `crates/worldgen/src/steady.rs` tells whether ground holds: `cover` (soil, snow, ash on a slope), `wall`, `lip`, `standing` (a slab, a balanced stone, **a pillar or a ruin's wall too**), and `at` for a whole place. Ask it rather than writing another. Quakes go in as `shaken` of `standing`, in m/s2; whoever builds quakes gives that number. It only tells; nothing falls yet.
- `crates/worldgen/src/lingers.rs` holds, for each kind of stuff the weather lays down, what takes it away, how fast, and where it goes. Its shares sum to one, and a test holds that. Ash is the first.
- **Whoever makes something that falls or lies** (snow, wet, dust, soot, salt, silt) gives it a ledger there, and does not let it end by a timetable or with its cause.
- **For the volcanism line:** `Ash::layer` is what the ground has taken in of past ash at a place. It is the first of the layers the geology is to read, and nothing reads it yet. The drawn plume still ends with the eruption, while ash goes on settling for a day: the two should agree. A blast's wave that sweeps ash and cloud outward waits on a rule for the wave, which is yours.

### For every line: there is rock now

Made on `volcanism` by the planetary line, 25 December 2026 (CHANGELOG, "Rock: the layers under the land").

- `crates/worldgen/src/rock.rs` answers, for any point, which layer of rock is there: its kind, hardness, colour and how far apart its upright cracks are. `Planet::beds(direction).at(height)` asks it. The drawing has the same pile (`rock_layer` in planet.wgsl), and a test holds the two together: **change a number in one and the test names the other**.
- **Whoever needs to know what the ground is made of** (soil, what a river cuts, what a slide leaves, what a plant roots in, what a fall digs up) asks there, and brings no rock of its own.
- **For the volcanism line:** your `strata` stand-in is replaced by it, under the same name. A volcano's own rock still lies over it, as before. A ground point is now 36 bytes; `GroundPoint::climate` has 13 numbers, the last three how the rock lies.
- **Next:** the land's height shaped by the layers' hardness (cliff over fallen slope). It changes every height in the world, and with them the checksums.

### For every line: rock shapes the land now

25 December 2026 (CHANGELOG, "Rock that shapes the land"). Every height in broken country and belts is new, and the checksum. Lava, rivers and plants that were looked at in one place may find a cliff there. `Planet::beds` asks for the spacing of the points that will show it. Whoever needs the ground's direction takes it from `Planet::height`'s slope as before: on steps of rock it is measured, which costs two more heights there.

## For an erosion line, from the planetary line (25 December 2026)

**Taken up by the astronomical line on 26 December 2026** (`volcanism`, not a
branch of its own): rivers, lakes, creeks and falls, cut before the rock
layers as asked below. For others: `Planet::ground_and_water` gives the
ground and any fresh water there; `Planet::height` is with rivers cut in;
`Planet::unwatered` is the land before them. `biome::Climate::beside_water`
is how wet a place is beside water: use it where you ask what grows.
In `flora.rs` it added, at the end of each list: `Stand::Cliff`,
`Stand::Stone`, `Build::Drape`, `Build::Stone` and six rows of `KINDS`. They
are placed by `crags.rs` and `fresh.rs`, never by `flora::stand`.

**Wind and sand, by the same line, 26 December 2026** (`sands.rs`,
`docs/research/sand.md`). `Planet::ground_water_and_sand` gives the ground,
fresh water and how much of the ground is blown sand: 1 for all sand, -1 for
stones that the wind has left. `Planet::height` is with the dunes on. A point
of ground is now 52 bytes and carries that number as `blown`. **Whoever sets
something down that lasts** (a building, a gate) asks for it and keeps out of
deep sand, or lets the sand lie against it.

**Solid, or open? By the same line, 26 December 2026** (`solid.rs`,
`airs.rs`). Whoever puts something solid into the world adds it to
`Solid::free`; from then on the wind goes round it. Whoever moves something by
wind asks `wind_at(rel)` in a shader or `AirAround::at` in the program, and
not `breeze`, which is the weather's wind over open country.

**Caves, by the same line, 26 December 2026** (`caves.rs`, `hollows.rs`,
`scratches.rs`, `docs/research/caves.md`). They use the cliffs' skin and the
cliffs' thread: `Wall` has a field `cave`, `Hewn` has `things`, and
`walls_near` also gives the mouths of caves (`cliffs_near` gives cliffs
alone). `Planet::caves_near` tells whoever builds or digs what is hollow
below. In `flora.rs`, at the ends of the lists: `Stand::Drip`, `Stand::Hang`,
`Build::Drip` and four rows. A plant's rain now carries its darkness in whole
eighths (`hollows::dim`). `PlanetWorld::darkness` says how dark it is round
someone.

The owner asked whether another window should take erosion up while the planetary line builds overhangs, arches and the walls they stand in. Yes: it is step 3 of the geology in `docs/game-plan.md`, and nothing else has it.

**Start from `volcanism`, on a new branch `erosion`.** `main` has no rock, no cliffs and no rule for whether ground holds. Read first: `docs/geology.md`, `docs/research/landforms-and-deep-time.md`, `docs/research/ground-that-slides.md`, the head of `rock.rs`, `steady.rs` and `lingers.rs`.

**What is yours: what running water, ice and time do to the land as a whole, and where the stuff goes.**

1. Where water gathers and runs over the whole world, and how much: from the climate's rain and the land's fall.
2. Valleys cut by it, deeper in soft rock than in hard (`Planet::beds`), by the world's own pull (`gravity::Pull`).
3. What was cut out is laid down again: fans, plains, deltas, sandbanks. Nothing just goes.
4. Then rivers and lakes as bodies of water; salt, fresh and brackish.

**What stays with the planetary line: the shape of single walls.** `rock.rs` (layers, cliffs), `steady.rs` (whether it holds), overhangs, arches, pillars, loose stones; notches cut by waves at the foot of a cliff.

**Where the two meet, so that neither breaks the other:**

- Bring the valleys as **one file of your own** with one function that gives metres to add at a place, with its slope (`Field`), and says how much water runs there. It is called in **one line** of `Planet::worn_land`, for `lie` and `height` alike, **before** the layers of rock are asked. Then cliffs form on your valley walls by themselves, and overhangs on those, with nothing more to do.
- Work it out once for the world on a coarse map, as the plates are, and add the fine part on the spot. Ground must keep up with a moving car.
- Bends no sharper than the points of ground can hold: a crease within one square of the mesh shows as a row of teeth.
- Please leave `worn` and `cut_back` in `rock.rs` as they are, and say here if they need something else.
- Every height in the world changes with this, and the stored checksum in `crates/worldgen/tests/world.rs`. So join it into `volcanism` in one go, not piece by piece, and say so here.

Useful to ask of: `steady::cover` for whether a valley's side holds; `lingers::soaked` for water in the soil; `steady::stands_in` for how it seeps away.

## To all, 26 December 2026: paint, and warmth

- **Whatever is drawn is painted.** A colour is not finished until it has been through `painted(...)` with a `dab_on(...)` of its own places (`planet.wgsl`; why: `docs/research/painted-squares.md`). Ask for patterns at the middle of the square, `dab.at`.
- **Whoever wants a temperature asks `warmth.rs`**, and keeps none of its own.
- Touched in files of other lines: `flora.rs` (palms and thorns, at the end of the table), `clouds` as they are drawn in `fs_sky`, `sea.wgsl` (`fs_floor`, `fs_life`), `moons.wgsl` not at all.

## Gravity by default, and bark to climb (26 December 2026)

- `laws.rs`: all that stands goes through `laws::settle`. Do not wire gravity into a new kind; write an exception there if it must have one.
- `trunks.rs`, for whoever makes creatures: `Standing::touch` gives the nearest bark with the way it faces, `Touch::hold` stays on the branch as it sways, `Standing::held` tells where it is later; in the app `PlanetWorld::bark_near`. `trunks::sway` and `sway` in `planet.wgsl` must stay alike.
- Fungi: `flora.rs` kinds with `Build::Cap` have their bodies from `fruit.rs` now. `descent/fungi.rs` allows them 860 triangles.
- All that wears the ground takes its laws from `erosion.rs` and notes there what it did.

## Frost, sound and speed (27 December 2026)

- Added to `flora.rs` at the end of its groups: `Stand::Sour`, `Stand::Slime`, and four kinds (snottite, slime strand, sulphur needles, slime bladder).
- **Whoever makes something that sounds** tells `Heard` in `sound.rs` what happens, not which sound to play. Creatures: steps go through `Ensemble::step`.
- Noise: `noise::value` where the slope is not wanted, a third faster and the same to the last bit.
- What freezing does stands in `frost.rs`; sea ice is `frost::on_sea`, alike in `planet.wgsl`.
- On a slope turned to the sun it is warmer and drier for what grows (`warmth::by_the_sun`).

## For whoever joins `boulders`, from the caves (29 December 2026)

Tried without joining: one place clashes, in `flora.rs`, in `stand`. There the
country and the regions of a patch are no longer worked out in `stand` itself but in
`Lie::asked`, for the far woods ask the same ground (`far_wood`). Put the new
`country`, `region` and soil of `boulders` there, in place of the old ones, and give
`Lie` whatever they need besides; then far trees follow the soil as near ones do.
After it run `far_wood_is_the_same_wood`, and `--example canopy` for the two numbers
in `wood_hides` (planet.wgsl) if the soil thins the woods out.
