# Falls: what comes down from the sky

Plan, log and results of the line that makes meteors, showers, comets, asteroids, and what they do to the ground. Begun on 25 December 2026, when the owner gave a window this one task:

> "simulate a real meteor shower/fall. also asteroids. comets. that's all you do. document them, and their impact on the terrain. research frequency, the physics, what happens when they enter the atmosphere, how they travel. how they look. impact and how they wire into our geological systems within the world."

The research is `docs/research/what-falls.md`. Rules and file ownership: `working-together.md`. This page is the plan, written before building, as rule 2 asks, and shown to the owner first. **Built so far, at the owner's word on the day** (each below): the almanac; the list of the belt's great rocks; what a rock is made of; its body in 3D; the rules of a fall (step F1); and the door by which an event in play brings a rock down. **Nothing of it is drawn in the running world yet**: that needs the drawing code and a graphics card to look at the result, and this line has had neither.

## The almanac: the sky's numbers in a handful of clicks

The owner, 25 December 2026: "you should build a tool to simplify fetching astronomical data from in-engine down to a handful of clicks", "this will help make life much easier for us in the long run".

**What it is.** One page that reads every number of the sky out of the engine (`Heavens`, made from the settings as the running world makes it) and writes it down: the world, the sun, the old moon, each moon of today, the belt and its great rocks. Nothing in it is typed in; change `terracognita.toml` and it changes.

| To get it | Do this |
|---|---|
| With two clicks | Double-click `almanac.bat` beside `terracognita.exe`. It writes `almanac.txt` and opens it |
| From a command line | `terracognita --almanac`, or from the code `cargo run --release -- --almanac` |
| In code | `tc_worldgen::almanac::Almanac::of(&heavens)`, then `.get("moon.2.month")`, `.page()`, `.data()` |

| It writes | For |
|---|---|
| `almanac.txt` | A person: plain words, one number to a line |
| `almanac.data` | A tool or another window: `key = value` lines, such as `world.leaves_at`, `moon.3.pull`, `belt.lands_at` |
| `belt.data` | The belt's great rocks, one to a line |

**What it tells of each moon:** share, weight, size, distance (average, nearest, farthest), ovalness, tilt, month, speed, width in the sky, tide, pull at its ground, the speed that leaves it, how far its pull holds, heat, air, water, ice. Of the world also: the slowest and fastest that anything can arrive, how far its pull holds against the sun's, and within what distance a loose heap is pulled apart.

**Files.** New: `crates/worldgen/src/almanac.rs`, `docs/almanac.bat`. Touched in shared files: `crates/app/src/main.rs` (the option `--almanac`: one line of help, one action); `crates/app/src/planet.rs` (the sun's place at the start is now a named constant, `SUN_AT_START`, so that the almanac's sky is the running world's; no number changed); `crates/worldgen/src/lib.rs` (two lines). **Asked of the planetary line:** to pack `almanac.bat` beside the program, as `how-to-run.txt` is.

**Tests** (four): a world like Earth gives Earth's known numbers; the moons are those of `astronomy.md`, and the pieces with what was lost make up the old moon; what falls from the belt is slower than what falls from afar; every key is its own and the two forms agree.

**Left out:** anything the engine does not hold. The green moon is told at its full weight; that it is a shell world which hides its weight is on the branch `built-worlds` and not in `Heavens`.

## The belt's great rocks

The owner, 25 December 2026: "determine some large-enough objects within the asteroid belt as well which dont render in 3d except once they breach the atmosphere"; "you will have to identify these so we can make dynamic changes to the asteroid belt rather than having it be merely a visual backdrop now".

**What is built** (`crates/worldgen/src/rubble.rs`; the reckoning behind every number is in the research, section 10):

- **498 rocks from 1 km to 12 km, each with a number that is never given twice.** Number 1 is the greatest. Each has a width, a stuff (stone, iron or mixed), its swarm, how wide it swings, how oval and tilted its path is, how fast it tumbles, and the day it leaves the belt and where it ends.
- **Where they are:** in two swarms on the green moon's path, 59 degrees behind it and 90 degrees ahead, because that is where rubble lasted when it was followed among this world's moons. Not all the way round: a ring there is swept up within years.
- **By formula.** `Rubble::place` gives a rock's place at any moment without stepping. `Rubble::there(years)` gives the rocks that are in the belt at a moment; `Rubble::leaving(from, to)` what leaves in a stretch of time and where it ends. The same world always has the same rocks.
- **Nothing is drawn, and nothing costs time in a frame.** A rock is numbers until something needs more. The whole list is some tens of kilobytes.
- **Smaller rubble is not listed** but counted by the same rule: 10,000 of 300 m and more, 158,000 of 100 m, 50 million of 10 m (`Rubble::smaller`). The falls of F2 draw on that.

**How this makes the belt a thing and not a backdrop.** What leaves is gone from the list from that day on, so whatever draws the belt from the list shows it gone. A rock that ends on the world is a fall of F2, with the rock's own width and stuff; it gets a body to look at when it meets the air (F6, F9) and not before.

**Not built, and whose it is:**

| What | Whose |
|---|---|
| The glints in the sky drawn from this list, in place of rocks made from the number of a cell (`moons.wgsl`) | The astronomical line's file. Asked: 498 points with place, width and tumble, handed over as a table |
| A rock called down by hand (the button of F9), and its being gone kept with the world | With F9 |
| Rocks breaking one another: one number ends, new ones begin, and the dust brightens the band for some years | Planned here, as a dated list like leaving |
| How fast rocks leave | **The owner's to set.** As built, a rock stays a hundred million years on average: one listed rock leaves in 200,000 years |

**Tests** (six): the same world has the same rocks, another world others; numbers follow the rule of sizes; rocks keep to their swarms and never come within reach of a moon, through four swings; a rock is where it was whoever asks and in whatever order; what leaves is gone from then on, and the ends come in the shares found; the listed rocks weigh what a small moon weighs.

**Touched in shared files:** `seed.rs`, one entry at the end, `Falls = 16`.

## A rock's body, what it holds, and how it falls

The owner, 25 December 2026: "build an asteroid-3d generator as well to actually wire into this. that way an event could trigger during gameplay that brings something like this about"; its contents "mostly using preexisting biome/mineral conditions"; "when an asteroid slams into the earth it should disperse these things"; "include some exotic materials only found on asteroids too". The research is section 11 of `what-falls.md`.

### The chain, end to end

    a rock of the belt (rubble.rs)
      -> what it holds (rubble/matter.rs)      from the ground table, and what only the sky brings
      -> its body (rubble/body.rs)             grown by rule from its number
      -> an event calls it down (Rubble::call) or it falls of itself (Rubble::falls)
      -> a fall (falls.rs): through the air, its fate, the hole, the fire and the quake
      -> where its own stuff lies (Story::strewn)   as rows of the ground table and the sky's table

Every link is numbers by formula. The same rock gives the same body, the same fall and the same strewn ground, whoever asks and in whatever order.

### What a rock holds (`rubble/matter.rs`)

- A rock is a piece of the old moon: its crust, the stone between, the seam, or its iron heart.
- **A piece of crust carries the world's own ground table.** The skin of what lay on the old moon's ground there is worked out by `ground::amounts`, the same rule that says what lies where on the world. Nothing is listed twice: a mineral added to the ground table can turn up in a rock without a line changed here.
- **Twelve things only the sky brings**, as one table (`SKY`): sky iron, bronze knots, tin-white plates, sky gems, shock diamond, sky lodestone, forbidden crystal, first grains, star grit, sky tar, deep-blue stone, metal beads. Each is real; the research says what each is in truth.
- The same page serves bodies of the sun's realm (stone that never melted, dark soft stone, comets), for step F2.

### A rock's body (`rubble/body.rs`)

- **Grown by rule, not from a model**: a ball of flat faces, pressed longer than wide and wider than thick as broken stone is, lumped, cut by flat breaks, dented by what has struck it. A great rock is rounder than a small one.
- **Two looks.** In the belt: sharp breaks and old dents. Through the air: rounded in front, a thin black crust with the inside showing where a piece broke away late, and on iron hollows like thumbprints.
- **Four grades**: 20, 80, 320 or 1280 flat faces, the finest the budget of a tree. A coarser grade is the same body seen from further.
- **Colour to each corner** from what the rock holds, in patches as large as each share; no pictures.
- **Pieces**: a body that breaks gives pieces, each with a number and a body of its own (`Make::piece`).
- **It is made only when asked for.** The 498 rocks of the belt have no bodies until one meets the air.

### The rules of a fall (`falls.rs`): step F1

- A body is stepped through the air once, in some hundreds of steps: the air slows it, breaks it when the press is more than it bears, spreads it, and bursts it or lets it reach the ground.
- **Four fates**: burns; a fireball that drops stones; bursts in the air; strikes.
- **The hole**: width, depth, rim, whether a plain bowl or a sprung floor; rock melted; the quake; the ball of fire; how thick the thrown rock lies at any distance.
- **Where the body's own stuff lies**: as whole stones, as torn pieces, as beads of glass and metal, as dust on the air; how many kilograms of each thing, from where to where, and how much of it thrown ahead.
- All from the world's pull and air. Two rules were added to the page of gravity as `docs/gravity.md` asks, each with its line for the tool: how high the air reaches before it thins to a third (`Pull::air_thins`), and where plain bowls end (`Pull::bowls_end`). A moon without air takes every grain at full speed.

| Tried against | The engine gives | In truth |
|---|---|---|
| Chelyabinsk | Bursts between 25 and 38 km up with half a megaton | 29.7 km, about half a megaton |
| Tunguska | Bursts between 5 and 13 km up, digs nothing | 5 to 10 km, no hole |
| Meteor Crater | A bowl 1.2 km wide, 120 to 320 m deep, rim 25 to 70 m | 1.2 km, about 170 m, 30 to 60 m (depth and rim from memory) |
| The fall that ended Earth's great reptiles | 130 to 200 km, floor sprung up | About 180 km |

### The door for an event in play

`Rubble::call(heavens, number, when, over, heading, slant)` brings rock `number` down at a moment, over a place, flying a way, at a slant, and gives back the fall and a note of the call (`Called`). Whatever happens in play can use it: a button, a quake, two moons in line, a story. The rock is gone from the belt from that moment (`Rubble::there_but`); the running world keeps the notes so that it stays gone. Rocks that fall of themselves come by `Rubble::falls`, arriving as rubble from the belt was found to arrive.

### To see it without the engine drawing it

| | |
|---|---|
| Double-click `fall.bat` | Asks for a rock's number, then writes and opens `fall-<number>.txt`: what the rock is and holds, how it comes, what the air does to it, the hole, and where each thing it carried lies |
| `terracognita --fall 10` | The same from a command line |
| It also writes | `rock-<number>-in-the-belt.obj` and `rock-<number>-in-the-air.obj`: the body at its finest grade, with its colours, for any program that shows shapes |

### Not built, and whose it is

| What | Whose |
|---|---|
| **The body drawn in the running world**, flying, glowing, breaking | The drawing code. A body is corners and triangles with a colour each, the same as a plant's solid parts; it could go through the plants' drawing (`fs_plant`, "a solid mass") and so through the same light and the same filter of the look. Not tried: it needs a graphics card to look at |
| **The hole cut into the ground** in play | Through the volcanism line's door for ground that changes |
| **What was strewn taking its place on the ground**: glass barrens round a hole, crystals, odd soil where crust fell, iron to be found | The planetary line's ground. The fall says what lies where, in the ground table's own rows |
| Bodies of the sun's realm and comets as falls | Step F2 |

### Files, tests, what is weak

- **New:** `crates/worldgen/src/falls.rs`, `rubble/matter.rs`, `rubble/body.rs`; `docs/fall.bat`.
- **Touched in shared files:** `gravity.rs` (two rules, two constants, two lines in the list for the tool, four lines in the test of Earth's numbers); `lib.rs` (one line); `main.rs` (the option `--fall`).
- **Tests** (18 new): shares add up and come out the same; crust carries what the ground table holds, and a great piece is nearly all stone; iron is iron; every colour is a colour; each grade has its faces and is a closed skin; a body is as wide as it is said to be, holds less than a ball, and every face looks outwards; the same number gives the same body; through the air it is crusted black; pieces are smaller and each its own; the four real falls above; size decides the fate and a moon without air takes every grain; a slow shallow fall leaves its stuff and a hard one turns it to vapour, and all of it is somewhere; crust strews rows of the ground table; a rock called down is a fall and is gone from the belt; rocks that fall of themselves arrive as found.
- **Weak:** a body has one distance from its middle in each direction, so no holes and no overhangs. The shapes were looked at only in a quick picture made outside the engine, four great rocks, not through the engine's light or its filter. Small rocks, which should be more jagged, were not looked at. What a rock holds of rare things is set by hand. The rule for what stays solid in a blow rests on three found points for iron.

## Joined with volcanism, and wired in

The owner, 25 December 2026: "do the math on how an asteroid moves in flight, how it rotates, etc. its tail, you get it. the crater"; then "join it with volcanism", "wired in".

**The join.** The branch `volcanism`, as it stood at 12:00 on the day (`17fe00d`), is taken into `falls`. It already held `main` 0.40.0. Four files clashed, each because both sides had added at the same place, and both sides were kept: `CHANGELOG.md`, `lib.rs`, `main.rs` (the options), `gravity.rs` (the list of rules and the test of Earth's numbers). Nothing of the volcanism line's was changed in the joining. **This branch is not the volcanism line's branch and nothing was pushed to that.** It keeps working on its own; `falls` will want it taken in again.

### The flight (`falls/flight.rs`)

The research is section 12. A fall is now a flight with a table of moments: at any second since it met the air, where it is, how high, how fast, how much of it is left, how brightly it shines, and how far it has turned. From that:

| Asked of a flight | Gives |
|---|---|
| `at(seconds)` | That moment, read off the table without stepping |
| `place(seconds, radius)` | Where the body is, in metres from the world's middle: for whoever draws it |
| `turn(seconds)` | How it lies: its turning in space, and the air's spinning of a small body |
| `brightest()` | When it shines brightest and how bright, as a rank |
| `trail(seconds)` | The stretches of glowing air and smoke behind it, each with its width and how faded; it outlasts the body |
| `flame` | The colour of its fire |
| `Fall::onto(...)` | A fall aimed to strike a given place |

### The hole (`falls/scars.rs`)

`Crater::shape` is the crater as a figure: bowl, rim and blanket; for a wide one the flat floor, stepped walls, and a hill or a ring of hills; the blanket thrown ahead of a slanting fall. A world keeps the list of its craters (`Fallen`), each with its place, the way the body flew, and the moment it was dug.

### Where it is wired into the world, and into volcanism's work

| Wire | How | Where |
|---|---|---|
| **The ground** | The world's height adds the craters of every fall that has happened by the moment asked, as it adds each volcano's mountain and its lava. A crater is there from its fall on and not before, on every copy of the world, a moon's ground too | `terrain.rs`: `ground` is now the made ground (`made`, unchanged) plus `fallen.relief` |
| **One clock** | Craters use the clock that lava uses (`set_years`) | `terrain.rs` |
| **Ground that changes in play** | A crater says where the ground has changed, by the door running lava uses, once its fall has struck; the program makes that ground anew | `Fallen::take_changed`; `app/src/planet.rs`, in `lava()` |
| **Heat** | The melt on a young crater's floor glows through the same `Planet::heat` that makes lava glow, and cools in days to centuries by how thick it lies | `terrain.rs`: `heat` |
| **New rock, and what grows on it** | A crater and the thick of its blanket are new rock: `young_rock` says so, and the volcanism line's rule for plants returning to lava (`takes_root`) then holds for craters with no line of its own | `terrain.rs`: `young_rock` |
| **A fall on a world** | `Planet::strike(fall, sky)`: reckons the whole fall by the world's own pull, reads off the ground whether it comes down on land or in water, and sets the crater | `terrain.rs` |
| **An event in play** | The key **M**, or the button "A rock falls" in the panel beside the eclipses: one of the belt's unlisted rocks, 300 m, comes down 40 km east of the watcher. The note says what it is, in how many seconds it strikes, and how wide and deep the crater will be | `app`: `window.rs`, `panel.rs`, `planet.rs` (`bring_down`) |

**Touched in the volcanism line's file, `terrain.rs`:** one field (`fallen`) set in both makers of a world; `ground` split in two as said; four lines at the top of `heat`, its old body now `heat_of_lava`; four lines in `young_rock`; new `fallen()` and `strike()`. Nothing else.

**What it costs.** A world without craters, which is nearly every world nearly always, pays one read of a counter for each height asked. With craters, each one within reach of the place costs its figure twice. Not measured on the owner's card.

**Not wired yet:** dust and smoke of a fall into the volcanism line's ash (`Volcanoes::ash`); the melt as a body of lava that runs (`running.rs`); a quake; the blast on plants; the sea's wave; the crater's own ground covers (glass, the strewn stuff). And nothing of the flight is drawn: when a rock is brought down in play, the sky shows nothing, and after the seconds told the ground has its crater.

**Tests** (21 more): the flight runs down and forward and is the same whoever asks; Chelyabinsk's brightness and length; a pebble is a shooting star and a grazer takes its time; a slow body keeps more of itself; it flies a great circle the way it is headed; a great rock turns as in space and a small one is spun; the trail glows high, smokes lower and outlasts the body; the fire's colours; a bowl's figure; what is thrown out is about what was dug; a wide crater's floor, walls, hill and ring; a slanting fall throws ahead; a crater is on the world from its fall on and says where it changed; a young crater glows and is new ground; **a rock called down onto a whole world digs its ground**, with its floor as deep as told, a hill in its middle, heat, new rock, the changed ground reported, and a copy of the world showing the same.

**Not checked, plainly:** none of this has been seen running. There is no graphics card here, so the program was built and its tests run, but the key, the button, the note and the ground being made anew round a crater were never watched. The first thing to do on the owner's machine is to press M and go and look.

## What this line is, and what it takes over

| | |
|---|---|
| **Covers** | Every body that falls onto the world or a moon: dust, stones, iron, asteroids, comets, and what the belt of rubble sheds. Their paths, how often, what the air does to them, how they look, what they leave: stones, pits, flattened forest, craters, glass, dust on the air |
| **Branch** | `falls` |
| **Writes its plans and results in** | this page; `CHANGELOG.md` under a heading of its own |
| **Takes over, if the others agree** | From the astronomical line: "what fell" as a list in code (`astronomy.md`: "not begun"), and bodies that fall in, which `working-together.md` lists as owed by it. From the volcanism line: nothing; the two great falls as craters stay step 2b, and this line hands it the shape and the numbers |
| **Does not touch** | The two great falls' story (when, how large, why): the astronomical line's and the owner's. The moons, the belt's look, the sun. Rain, snow, lightning. Volcanoes |

## The one idea

**Everything that falls is one row in one list**, and one page of rules says what becomes of it:

    when, where, from which direction, how wide, of what, how fast, at what slant

- A grain in tonight's shower and the fall that ended the builders are the same kind of row.
- The list is not stored and not stepped. Like the eruptions in `volcano.rs`, any stretch of time can be asked for, and the same seed and moment always give the same rows (rule 4). A minute of sky and a thousand million years cost the same to ask.
- The page of rules takes the world's pull and air and never Earth's (`docs/gravity.md`). So a moon without air, a heavy world and a world of thick air each get their own sky without a line of code of their own.

## Three clocks, one list

| Clock | Asks the list for | Used for |
|---|---|---|
| **The Ages** (when a world is made) | Every fall great enough to leave a mark or a pulse, over the world's whole history | Craters stamped before rivers are cut; dark and cold pulses; the labs' dated list of what befell |
| **The year** (the running world, far) | Tonight's showers by the calendar; how busy the sky is this hour | The streaks in the sky |
| **The moment** (the running world, near) | The few bodies that are in the air over the watcher now | Fireballs, flares, trails, stones that land, a burst, a crater |

## Where bodies come from

Four sources, each a row in a table of sources, not a case in the code:

1. **Stone and iron from the sun's realm**: from any direction, 17 km/s in the middle, more in the morning sky.
2. **Comets**: each one a path round the sun. A comet is seen in the sky when near; its dust is a shower on the days the world crosses its path; it can itself hit.
3. **The belt of rubble**: slow, shallow, along the belt's line. This world's own.
4. **The break of the moon**: the two great falls and the heavy rain of rubble after them, given by the astronomical line as rows and a curve.

## Steps

Each is written into `CHANGELOG.md` before it is built, with how to tell that it worked. Order by the rule of `game-plan.md`: what a later step would have to redo comes first.

| # | Step | Done when | Draws? |
|---|---|---|---|
| **F1, built** | **The page of rules** (`crates/worldgen/src/falls.rs`). Energy; strength from heaviness; slowing, breaking and spreading in the air, stepped once for a body (a few hundred steps); the four fates; the hole: width, depth, rim, blanket, melt; what it does around itself by distance: fire, quake, blast. All from `Pull` and the world's air. New rules of gravity go into `gravity.rs` (least speed of arrival; where bowls end) | Tests hold it to Chelyabinsk, Tunguska and Meteor Crater within the bounds the research found, and say plainly where it misses (the one great crater: a third too small). On a moon without air everything hits. A tool, `cargo run --example fall`, prints the fate of any body on any world | No |
| **F2** | **The list.** How many of each size, as a setting (Earth's) times a curve through the Ages (heavy at the start, steps where something broke up, the pulse after the moon's break). The belt's share. Showers from comets' paths: date, radiant, speed, strength. Where on the world, with more on the morning side. The two great falls taken in as rows from the astronomical line, not invented | The same seed and stretch of time give the same rows on any number of threads. Counts by size agree with the research's table. A world's calendar of showers can be printed | No |
| **F3** | **What the Ages keep.** The dated list handed to the labs of life (`Land::events`, the sea's `Ages`) with size and place, so that it is no longer dice. A pulse of cold and one of warmth for `sea::heat`, beside `lava_flood`. Dust, soot and sulphur for whoever keeps the air | The labs run on a world's own falls. Agreed with the plant and ocean lines first | No |
| **F4** | **Craters as stamps.** One function: a profile across a crater from its width, the world's pull, its age and what it was dug in; the blanket; wear by age. Given to the volcanism line for step 2b and to the moons. How many survive follows from the age of the ground (terranes have ages) | The two great falls stand as worn rings with lakes; old ground carries a few ghosts, young ground none; rivers ring them without being told | Through `terrain.rs`, which is the volcanism line's while it works: handed over, not written into |
| **F5** | **The night sky.** Streaks by the list: place, direction, speed, length, colour by what the body is made of and how fast, a train behind the fast ones. Showers with their radiant. All as one small drawing of at most some dozens of streaks | A watcher counts the research's numbers: 2 to 16 an hour by hour and season, more in a shower, all of a shower pointing back at one place in the sky. Cost measured on the owner's card | Yes: a new `meteors.wgsl` |
| **F6** | **Fireballs.** Flares where the body breaks; pieces flying side by side; a trail of smoke that the high winds twist; light on the land and moving shadows through `flash_sum`; seen by day when bright enough. The belt's long slow grazers | A fireball every few nights; a belt grazer crosses the sky in tens of seconds along the belt's line | Yes |
| **F7** | **Comets in the sky.** A head and two tails, the gas tail straight away from the sun, the dust tail curved back along the path; low in the dusk or dawn for weeks | The tail points away from the sun on every night of its passage; the comet's shower falls on the days the world crosses its path | Yes |
| **F8** | **Stones that land.** After a fireball: dark flight by `Pull::falls`, an oval of strewn stones with the largest furthest along, pits, the stones themselves to be found: stone, iron, mixed | Stones lie where the fall says, the same on every visit | Small: stones as ground objects |
| **F9** | **A burst and a crater in play.** Forest thrown down outward from under a burst and left standing right beneath it; fire; a crater cut into the ground through the same door the volcanism line builds for cones and fallen roofs; the blanket; a quake for the list of quakes; a wave if it falls in the sea | A called fall of 50 m lays a forest flat and digs nothing; one of 300 m leaves a crater 5 km wide that can be walked into, without a stall | Yes; with the volcanism and planetary lines |
| **F10** | **The world after a great fall in play.** Dark, cold, the red sun: given to the air and warmth as numbers; they draw it | | With the astronomical line |
| **F11** | **Moons.** The same list on a body without air: flashes on a moon's night side seen from the planet; fresh pits underfoot on the follower | | With the astronomical line |
| **F12** | **What craters grow**, with rock (geology step 5): lakes, crystals and ores from hot water, barrens of glass, iron in the soil, the thin layer in cliffs | | With the planetary line |

F1 to F3 are numbers only and touch nobody's files but the labs' door. They can be built at once.

## What it may cost

Set before building, measured after (rule 9):

| | Bound |
|---|---|
| Asking the list for the watcher's sky | Once a second at most; under 0.1 ms |
| Stepping one body through the air | Once, when it enters; under 0.1 ms |
| Streaks drawn | One drawing of at most 64, no texture |
| A crater in play | Through the volcanism line's door; its bound |
| Memory | Under 1 MB until craters in play |

## Files

| Files | Whose |
|---|---|
| New: `crates/worldgen/src/falls.rs` and `falls/`; `crates/worldgen/examples/fall.rs`; `crates/render/src/meteors.wgsl`, `meteors.rs` | This line |
| `gravity.rs`, `gravity.wgsl`: new rules added as `docs/gravity.md` says | Shared |
| `seed.rs`: one entry at the end, `Falls` | Shared; the volcanism branch has added none, so 15 is free today |
| `sea/heat.rs`: one more maker of a `Pull`, beside `lava_flood` | Ocean line's; asked first |
| `descent/evolve.rs`: `Strike::Impact` to carry size and distance | Planetary line's; asked first |
| `falling.wgsl`: nothing. Only `flash_sum` is read | Astronomical and planetary |
| `terrain.rs`, `plates.rs`: nothing. The crater function is handed over | Volcanism line's |

## Asked of the other lines

| Of | What |
|---|---|
| **Astronomical** | **Three things the reckoning of this world's sky found** (research, section 10), each yours to settle: (1) a ring of rubble all round the green moon's path is swept up within years; what lasts is two swarms, so the band is either dust that the swarms keep making, or something else holds it; (2) the quarter of the old moon that is in no moon cannot have been loose rubble: a fiftieth of it reaching the world is a ball of 500 km; (3) with the green moon's weight hidden by its shell, a ring lasts a hundred times longer and the swarms stand elsewhere, and the engine does not have the shell yet. Also: the glints of the belt drawn from the list of rocks. And the two great falls as rows: when, where, how wide, of what, **how fast and at what slant**. This matters: 30 and 40 km at 11 km/s and 45 degrees give basins of about 230 and 290 km, close to the 240 and 310 in `astronomy.md`; the same bodies sinking in from a low round orbit at 8 km/s and 10 degrees give 115 and 150 km. The belt: how much it holds, its plane and sense of turning, how fast it sheds, and the curve of its thinning since the break. Whether this line may take "what fell" in code |
| **Volcanism** | Its door for ground that changes in play, when it stands; whether it wants the crater function as a stamp like its cones. Its list of quakes, to add to |
| **Planetary** | Plants thrown down by a blast, and burnt: a door for it, as lava has. The join, when the owner says |
| **Ocean** | A pulse for a great fall beside `lava_flood`; what a fall in the sea does to what lives there |
| **Lighting** | Whether a fireball may cast shadows by its maps, as lightning does |

## For the owner to decide

1. **How busy is this sky, and how restless is the belt?** Proposed: Earth's own rates for what comes from the sun's realm, and on top the belt's slow, shallow fireballs as this world's mark. As physics has it, the swarms are calm and a great rock leaves once in 200,000 years. If the belt is to change while one plays, it must be younger or more stirred than that: one number.
4. **What is the band across the sky?** The reckoning says two swarms, with at most a thin band of fresh dust between. Is a full bright ring wanted all the same, and if so, what holds it?
2. **May a great fall happen while playing?** Proposed: by chance at the true rates, which means stones now and then, a burst once in centuries of play, and a crater never; and a button in the panel that calls a fall of any size at any place, to watch and to test.
3. **Comets:** proposed that one stands in the dusk or dawn for some weeks every few years, and a great one about once in ten, each with its own shower on its own days of the year.

## Log

- **25 December 2026, night.** Joined into `volcanism` at the owner's word. That line took the seed number 15 for its layers of rock on the same day, so `Falls` is now 16: the belt's great rocks are other rocks than those this page's examples name by number. The counts, sizes and shares hold; a given number is another rock.
- **25 December 2026, noon.** Committed and pushed at the owner's word. Then: the flight, the turning, the trail and the crater's figure; the branch `volcanism` taken in; craters wired into the world's ground, heat and new rock, and into the program by a key and a button. Research section 12. On the joined code: all 242 tests of the world generator pass (13 are set aside by their own lines, as before), and the program's 16; `cargo fmt` clean; `cargo clippy --locked --all-targets -- -D warnings` clean with the two rules of the newer compiler set aside, as below. Not run: the windowed self-test, the benchmarks, anything that needs a graphics card.
- **25 December 2026, later still.** Built at the owner's word: what a rock holds, its body, the rules of a fall (F1), the door for an event, and `--fall`. Research section 11 written. All 186 tests of the world generator pass, 18 of them new. `cargo fmt` clean; `cargo clippy` clean with the same two older rules set aside as in the entry below. **Not checked:** the program's own tests and the windowed self-test; `fall.bat` on Windows; anything drawn by the engine. Nothing committed; nothing pushed.
- **25 December 2026, later.** At the owner's word, this world's own sky was reckoned (research, section 10), from the engine's numbers by way of the almanac: 630 grains of rubble followed among the four moons. Built: the almanac and the list of the belt's great rocks. `cargo fmt` clean. All 168 tests of the world generator pass, the ten new ones among them, and the test that forbids a pull of one's own. `cargo clippy --locked --all-targets -- -D warnings` was run with a newer compiler than the project's (1.100 for 1.95): it stops on two rules that the older one does not have, in `descent/sea.rs`, `descent/evolve.rs` and `render/src/planet.rs`, none of them this line's; with those two rules set aside it is clean. **Not checked:** the program's own tests and the windowed self-test (no graphics card here); `almanac.bat` on Windows; the tools that reckoned section 10 are not in the repository. Nothing committed; nothing pushed.
- **25 December 2026.** Read `working-together.md`, `game-plan.md`, `gravity.md`, `geology.md`, `astronomy.md`, `landforms-and-deep-time.md`, and the headers of the volcanism branch's new files. Research written. The rules of section 5 and 6 of the research were stepped outside the engine and tried against four falls; the numbers stand in the research. Not checked: listed at the research's end. Nothing built; nothing pushed.
