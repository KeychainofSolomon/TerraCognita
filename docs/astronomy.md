# Astronomy and light

Plan, log and results of the astronomical line. Rules and file ownership: `working-together.md`.

**State on 24 December 2026, for whoever joins this branch.**

- **This branch holds the lighting line as well.** The owner agreed to that on 24 December. So joining `astronomy` into `main` also brings shadows, sunbeams, mist, mood and bark, which wait for the owner's benchmarks. **Not to be joined before those.** `main` up to 0.32.0 is in it.
- **Ready:** the sun and its history; true brightness and air; the moons of today; low, painted clouds; rain, snow and lightning; the follower to walk on; a year with warm and cold halves; snow and rain on plants; snowflakes, each of its own shape.
- **Touched in other lines' files:** `shade.wgsl` and `shade.rs` (see "Joined with the lighting line"); one line in `fs_plant` (`on_plant`); `terrain.rs` and `patch.rs` for a moon's land.
- **Worlds come out differently** wherever the lighting line's bark is new; `GENERATOR_VERSION` is the planetary line's to raise.
- **Not checked:** anything on the owner's card since the join; anything in motion. Snow on plants and shadows cost time in every frame and have not been measured.
- **Next:** gravity; the share of leaves that a season leaves (see "Seasons").

## Changed by the owner today

1. **The moons come closer in** than the 354,400 km written in `working-together.md`.
2. **The builders are ancient.**
3. **This line also tells the sun's history.**
4. **This line also draws the sun, and brings lighting as a whole up to date.** This changes the split of files; see "Needed from the planetary line".

## The shared clock

Years since the world began; today is 4,540 million. Proposed, for the planetary line to answer here:

| Event | Million years since the beginning | Before today |
|---|---|---|
| World and moon formed | 0 | 4,540 |
| First crust | 150 | 4,390 |
| Seas | 250 | 4,290 |
| Supercontinent whole; the builders | about 4,285 to 4,290 | 250 to 255 |
| The moon breaks | 4,290 | 250 |
| The two falls; the builders end | within 0.1 of the break | 250 |
| Moons round, ring thin, first life there | 4,300 to 4,400 | 240 to 140 |
| Today | 4,540 | 0 |

The builders must be this old for two reasons: their cities have to ride drifting continents apart, and life on the moons needs time after the break.

**Answer of the planetary line, 23 December 2026: agreed.** The plates have no history yet: they give today's boundaries, speeds and the trails of hot spots (44 million years long), and nothing they say contradicts this clock. When the plates are told through time, they will start from one continent at 250 to 255 million years before today and drift to today's map, so that the builders' cities ride apart. Two things follow for that step and are noted in the roadmap: at today's plate speeds (0.3 to 90 mm a year) 250 million years is ample to open oceans; and first crust at 150 and seas at 250 million years leave the early world to be told later, with nothing built on it yet.

`Subsystem::Sun = 14` exists since 0.24.0. Moving the sun to it changes the sun's look, so that is left to this line.

## The moons of today

**Built, 23 December 2026**, in `heavens.rs` (numbers) and `moons.wgsl` (looks). True sizes and distances:

| Moon | Share of old moon | Radius | Distance | Month | Width in the sky | Tide on open sea |
|---|---|---|---|---|---|---|
| **A**, green: seas, algae, forests | 50% | 1,379 km | 210,000 km | 11.1 days | 0.75° | 1.10 m |
| **B**, fire: sulphur, lava, plumes | 10% | 806 km | 90,000 km | 3.1 days | 1.03° | 2.78 m |
| **C**, the follower, shares A's orbit, a sixth ahead: dust and craters | 8% | 749 km | 210,000 km | 11.1 days | 0.41° | 0.18 m |
| **D**, the far one, tilted 16° and oval: cracked ice | 6% | 680 km | 600,000 km | 53.5 days | 0.13° | 0.01 m |
| Lost: fell, flew off, or faint ring | 26% | | | | | |

Earth's moon is 0.52° wide and raises 0.36 m.

**The first proposal did not hold.** It had B with 22% at 132,000 km, C with 14%, and D with 9% at 300,000 km. A simulation in which sun, planet and moons all pull at each other lost a moon within a year. Of what was tried after that:

- B must be light and near. With at most 15% of the old moon, at 75,000 to 120,000 km, 94 of 96 families lasted the 400 years they were tried for.
- B in step with A (two turns for one, or three) did not last. So the step that was to keep it warm is gone; see problem 1.
- D must stand far out. At 500,000 km it was lost after 7,089 years; at 600,000 km it stayed.
- The family above, and a variant of it, lasted **300,000 years**, the longest run made. That is not proof for 250 million.

In that run A stayed between 208,000 and 211,000 km, B 88,000 to 92,000, C 204,000 to 215,000, D 577,000 to 649,000. C wandered between 40° and 84° ahead of A. No two came nearer than 112,000 km. The program draws fixed ovals instead; a test repeats sixty years of the simulation.
## Problems found, and what is proposed

**1. Volcanoes.** The heat from kneading falls steeply with distance. B, at 90,000 km on an orbit 1.8% oval, gets about 0.23 watts per square metre with its own heat; Earth gives off 0.09, Io about 2.5. So B is some two and a half times as fiery as Earth, a tenth of Io. A, C and D are quiet.

**This cannot last, and is not solved.** Kneading also makes the orbit round. At this heat B's orbit would be round in roughly 200,000 years, and B cold, unless something keeps stretching it. In step with A it could be kept oval, but such families did not hold together. Until a better answer is found, today is a **hot spell**: something stretched B's orbit not long ago, and between such spells it is dark. That is chosen, not worked out.

**2. How the pieces got there.** To be torn apart, the moon must pass within about 18,400 km of the planet's centre. Left alone, the pieces settle near 37,000 km. Tides then push them outward, and 250 million years is enough to reach the distances above. But the push is paid for by the planet's spin.

**3. The day was short.** If the spin alone paid, the day just after the break was about **9 hours**. D cannot have been pushed as far as 600,000 km by tides; it was thrown there. If the sun's pull paid part, it was longer. This matters to weather (more belts, smaller storms) and to the builders. To be settled by simulation.

**4. Why the orbit went wrong.** The sun can draw an orbit out this far only if it stands steeply on the plane of the planet's own orbit, about 75° or more. Earth's moon stands at 5°. So this moon must have been tipped early in its life. That is allowed, but chosen.

**5. The break itself may end the builders.** At 18,400 km the whole moon raises the sea by up to about 3 km at each pass. It would drown most coasts and plains before anything falls. The two falls would then be the last blow, not the only one.

**6. What fell.** Two bodies of about 30 and 40 km make basins of some 240 and 310 km, as `world-theory.md` asks. They would end harvests and most large life, not all life. A body near 190 km would boil off the upper sea; near 440 km, all of it. So the two must be small pieces, far smaller than the lesser moons.

**7. Air.** Worked through since, and stricter than first written here. See "Air on the moons" below.

**8. Tides today** reach 4.1 m in open sea when all moons and the sun line up, against half a metre on Earth. `[tides] strength` now stands at 1.0, the true value.

## Air on the moons: answers to `research/moon-air.md`

The owner's idea, "air is being made as fast as it's lost", was worked through. **It holds, on one condition.** First estimates: ground at 270 K, above it air of one even temperature, nitrogen, loss by warmth alone.

**1. How cold must the top of A's air be?** This decides everything.

| Top of the air | Loss at a quarter of a bar |
|---|---|
| 150 K | 5 kg a second |
| 165 K | 200 kg a second |
| 180 K and warmer | The air streams away: 5,000 to 20,000 kg a second |

The best that nature shows near the sun, with air almost wholly of carbon dioxide, is about 220 K on Mars and 250 K on Venus. So a few percent of carbon dioxide are **not** enough: A would be in the fast case, and its vents could not keep up.

**If something holds the top at 165 K, the balance is real.** A's vents would give perhaps 100 to 300 kg a second. Loss grows a little faster than the air's thickness, so the air settles by itself at about 0.15 to 0.35 bar: thin as on high mountains. That is the owner's balance, and it repairs itself.

**2. Shelter.** With a magnetic tail like Earth's, A spends about 25% of its orbit inside it, B about 42%.

**3. The shared ring of gas.** Weak. Sunlight charges the lost gas, and it is swept off, in weeks; A would need years to gather it up again. It gets back about 1%. It may glow faintly, but it does not feed C.

**4. May A be volcanic?** Mildly. With an orbit 4 to 8% oval (today's is 0.3%, so it is quiet) its heat is 0.01 to 0.04 watts per square metre, up to nearly half of Earth's. The tide can pay for that only if the planet's seas brake it well. B stays the fiery one.

**5. Water.** If the air is cold enough at middle height to freeze water out, as on Earth, A loses centimetres in 250 million years. If not, some 40 m. The seas survive either way.

**B cannot keep air** at any temperature tried, from 130 K up: only what its plumes renew.

**Decided by the owner, 23 December 2026: A is green, with seas, algae and forests.** Physics alone would give A about a hundredth of a bar, as our own Moon once had. So one exception is made, and stated: **a high haze, given off by A's living things, keeps the top of its air at about 165 K.** All else follows from the sums above: thin mountain air of 0.15 to 0.35 bar, and a deep hazy sky.

**What the forests do.** They cannot hold the air in by standing over it: a canopy is some hundred metres up, and air is lost thousands of kilometres higher. They keep it in other ways:

- *They feed the haze.* Trees on Earth give off vapours that sunlight turns into blue haze; the algae of the seas do the like. Forest and sea hold the lid together. On Earth such haze stays low; that A's reaches the top is part of the exception.
- *They keep the water.* Shade, damp air under the canopy, and rain used again and again keep water low, where it cannot be split and lost.
- *They make the oxygen.*
- *They also work against it.* They eat carbon dioxide, which cools the top as well. Too much forest thins the lid. So forest, vents and haze hold each other in balance, as the owner wished.

If the living things die, the lid warms and the air is lost.

**How they would look.** At an eighth of Earth's weight a trunk can carry far more, and water climbs far higher. Trees several times as tall as Earth's are reasonable (a guess, not worked out).

## How the moons are drawn

One code for all four; their numbers decide. The green moon has seas with drawn-out algae, forests near water, deserts inland, clouds, and a haze that reaches past its edge and glows as a ring with the sun behind it. The fire moon's lava glows at night, and its largest volcanoes throw fountains that show at the edge. In the planet's shadow a moon turns red.

**Moonlight** on the ground comes from all moons that are up, added together, from the middle of where they stand.

**Cost, on a software renderer at 1280 x 720:** a moon that fills the whole picture adds about 40 ms to 100. In an ordinary view it covers a few thousandths of the sky, and elsewhere a pixel is done after one comparison for each moon. Not measured on the development PC.

**Still weak.** From the ground, in the soft look, the moons are only some 25 dots wide, and the green one shows as a plain pale ball. Shading uses one light for all moons, so things never have two moon shades. A moon does not darken another. No landing on them yet.

## The sun through time

Built in `crates/worldgen/src/heavens/sun.rs`.

| | At the beginning | Today |
|---|---|---|
| Light and warmth | 72% | 100% |
| Radius | 89% | 100% |
| Surface | 5,620 K | 5,772 K |
| One turn at its equator | 3.5 days | 24.5 days |
| X-rays and hard ultraviolet | about 120 times | 1 |

- `Sun::at_age(years)` gives the table's numbers for any age.
- `Sun::activity(clock)` says how spotted it is, in cycles of about eleven years.
- `Sun::spots(clock, turn, tilt)` lists its spots, which are born, turn with the sun and fade.

**For the climate:** at 72% light, a planet with today's air would freeze over. Earth did not, most likely because of thicker greenhouse gas. The planetary line needs an answer to this.

Established: the brightening (Gough 1981), the slowing (Skumanich 1972), the fading of hard light (Ribas and others 2005). Fitted: the radius. Simplified: the first hundred million years, and a sun that stands upright.

## The sun's new look

In its own file, `crates/render/src/sun.wgsl`. A disc that burns orange towards its edge, boiling cells, sunspots, arches of red gas on the rim, and a corona that is drawn out at the equator in quiet years and stands all round in busy ones. By day the lit air drowns the corona, as it should.

**Cost.** A pixel far from the sun is done after one comparison. On a software renderer at 1280 x 720 the whole sky took 68 to 73 ms with it and 69 without in the normal view, so no difference can be told; through the telescope 78 to 84 against 71. Not measured on the development PC.

**Still weak.** From the ground the sun is small and its new detail barely shows. Spots have their true size on the disc, and show only through the telescope or on a low sun. The colour does not follow `at_age` yet.

## Light as a whole

**What was missing at the start.** Nothing casts a shadow except clouds and moons. Colours are cut off at white, so nothing can be brighter than paper. The air's colour is mixed by hand. Light from the sky is one flat value.

**Which example to follow.**

| | Fits us | Does not |
|---|---|---|
| **Star Citizen** | One moving sun over whole planets, real air, orbit to ground | Its ray-traced bounce light: too dear for our budget |
| **Spyro Reignited** | Colour: warm light, coloured shade, clear shapes | Levels lit by hand, one at a time. We have a planet and a moving sun |
| **Astroneer** | Closest in kind: planets, day and night, little or no texture, so light, shape and colour carry the picture | Softer and friendlier than our art direction |

**Proposed: Star Citizen's method without ray tracing, Astroneer's economy, Spyro's colour in the shade.** The two-ink rule of `art-direction.md` stays in charge of the final look.

| Step | What one sees | Budget on the PC |
|---|---|---|
| 1. Real brightness | The sun and lava truly glare and bloom; eyes adapt from cave to noon | 0.5 ms |
| 2. Real air | Blue noon, red dusk and blue distance from one formula, from ground to orbit. It follows the sun's age and colour | 0.5 ms |
| 3. Sun and moon shadows | Mountains throw shade across valleys; trees and rocks stand on the ground | 2.0 ms |
| 4. Light from sky and ground | Blue shade, warm bounce off sand, dark hollows | 1.0 ms |
| 5. Shafts of light | Sunbeams through cloud and mist | 0.5 ms |

Together 4.5 ms. `world-theory.md` allows 2.0 for shadows and 2.5 for sky, air and weather; clouds already use part of the latter, so step 4 or 5 may have to draw on the reserve of 2.2. **These are targets, not measurements.** Each step is measured on the PC before the next begins, and each can be switched off.

### Steps 1 and 2: built, 23 December 2026

**Air.** `crates/worldgen/src/heavens/air.rs` holds the formulas and their tests, `crates/render/src/air.wgsl` follows them for each pixel. Nothing is painted by hand any more: blue noon, red low sun, blue distance and the blue edge seen from orbit all come from how air scatters light. `Air::table` says how much sun and sky light reach the ground for each height of the sun; ground, sea and clouds read it, so an evening turns all of them gold together.

**True brightness.** The scene is drawn with light that may be far brighter than white. `develop.rs` and `develop.wgsl` turn it into a picture: a glow around what dazzles, eyes that adapt within about a second, and bright fire that goes from orange to yellow to white. The grade of `look.rs` comes last and is unchanged. The looks now tint the natural sky by their `air_day`; `air_dusk` is no longer used.

**Settings:** `[light] glow` and `[light] eyes`; 0 switches either off.

**For the planetary line:** `air_color` and `grade` are gone. Use `day_at(sine of the sun's height)` for light on a surface, `haze_color(up, dir)` for mist, and `air_seen(from, dir, reach, steps)` for the sky in a direction. Colours that a shader returns may exceed 1.

**Cost, on a software renderer, whole picture against the version before:** from no difference to about 20% more in most views; from orbit about 55 to 65% more, but part of that is the new clouds, which were joined in between. Not measured on the development PC; this must be done before step 3. The budget is 1.0 ms for both steps.

**Tested:** air's length along a slanting ray against the known value; blue by day and red at dusk; no more light arrives than the sun sends; light grows with the sun's height.

**Established:** scattering by clear air and dust, ozone. **A reasoned guess:** light scattered more than once. **Chosen for the look:** air drawn 14 km high instead of 8; shade darker than in truth (0.45); from orbit part of the blue veil over land is left out, so that the lands keep their colours.

**Dusk, better the same day.** Two causes. Ozone was mixed evenly into the air; it is now a layer high up, as in nature. A test holds the sky overhead blue and the west red with the sun 2, 4 and 6 degrees down. In the picture that alone changed little: the colours were right but too dark to be seen as colours. The eye now opens further in the dark (up to 2.6 times, was 1.55), which also makes the night a deeper blue with more stars.

**Still weak:** high up, the dusk sky is still a little pale. The eye's adapting has not been judged in motion.

### First benchmark on the development PC, 23 December 2026

Version number 0.16.1, 1600 x 900. That number belongs both to the main line and to this branch joined with it, so **it is not known whether the new light is in these figures**.

| Graphics card, average | Direct3D 12 | Vulkan |
|---|---|---|
| Landing | 13.1 ms | 11.2 ms |
| Car | 21.9 ms | 16.8 ms |
| Low jet | 24.8 ms | 19.4 ms |
| Stormy sea | 5.5 ms | 5.5 ms |

One frame may take 16.7 ms. In 0.5.0 the car took 1.3 ms, in 0.9.0 3.9 ms.

**Done about it:**

- *Nearest land first.* Patches were drawn in no order, so land was coloured and then hidden by nearer land. On the software renderer this saves 40% in the car and 27% in the jet. The picture does not change.
- *The benchmark now says what costs what.* At the end of the flight it leaves out one thing at a time: clouds, air, what lies on the ground, glow; and draws one small picture.

**Suspected, to be settled by that list, and for the planetary line:** `land_color` copies the whole table of covers for every pixel (`var layers = LAYERS`), which may explain why Direct3D 12 is slower than Vulkan; some six million triangles are sent for 1.4 million pixels.

### Second benchmark on the development PC, 23 December 2026

Version 0.21.1 joined with this branch: new light, soft look, painted clouds, four moons, sixteen kinds of tree. 1600 x 900.

| Graphics card, average (first benchmark) | Direct3D 12 | Vulkan |
|---|---|---|
| Landing | 8.7 ms (13.1) | 3.9 ms (11.2) |
| Car | 5.0 ms (21.9) | 2.7 ms (16.8) |
| Low jet | 10.8 ms (24.8) | 4.5 ms (19.4) |
| Stormy sea | 2.8 ms (5.5) | 2.5 ms (5.5) |

**The frame fits again**, in 16.7 ms with room to spare. What costs what, at the end of the jet's flight:

| | Direct3D 12 | Vulkan |
|---|---|---|
| Everything | 11.35 ms | 4.52 ms |
| What lies on the ground | 9.00 ms | 2.22 ms |
| Clouds | 0.71 ms | 0.53 ms |
| Air | 0.32 ms | 0.28 ms |
| Glow | 0.08 ms | nothing measurable |
| All pixels instead of 448 lines | 11.1 ms more | 4.7 ms more |

Clouds, air and glow together stay near 1 ms. The ground was four times as dear on Direct3D 12 as on Vulkan.

**First try, and it was no improvement.** Each pixel made its own copy of the whole table of covers. The tables were put into the card's memory instead, where a pixel reads only the rows it needs. On the software renderer that was 15 to 25% faster. On the development PC (third benchmark):

| What lies on the ground | Own copy | In memory |
|---|---|---|
| Direct3D 12 | 9.00 ms | 7.61 ms |
| Vulkan | 2.22 ms | 4.21 ms |

A little better on one, much worse on the other. **Lesson: the software renderer says nothing about how a real card likes to read a table.** An earlier note here blamed an old shader compiler on Direct3D; that was wrong, the program uses the new one.

**Now the card is asked.** `ways.rs` lists six ways to say the same thing: tables copied or in memory; the sums over all covers as loops or written out row by row (`ground::shader_sums`); with or without the guard against endless loops that the graphics library adds, which may keep the compiler from unrolling them. A test holds that all six draw the same picture. The benchmark times all six on both systems, after the journey. Until it has answered, the first way, own copies, is in use.

For the planetary line: `planet.wgsl` reads tables as `tables.layers[i]` and so on. A function that does so needs a line `// Reads: layers.` before its first use, and the two sums between the marks `[amounts` and `[seats` must stay the same as in `ground::shader_sums`; the test finds it if not.

Longest single frames were 24 ms on Direct3D 12 and 30 ms on Vulkan: rare hitches, cause not looked for yet.

**Until the frame fits again, no shadows are added.** *Later the same day the owner asked for them. Steps 3, 4 and 5 are built: see `research/light-and-mood.md` and the change log.*

**The main look is now the soft one**, 448 lines high: see `research/soft-look.md`. It holds a request for the planetary line: rivers, cliffs and canyons.

## Weather

Given to this line by the owner on 24 December 2026: "i dare say weather is also your ballpark, so maybe we could get our first weather effects through you into the engine".

**Built, 24 December 2026**: rain, snow, lightning, wet ground (`falling.wgsl`).

- **Where.** The weather map says, in its last channel: in the heart of a mass of cloud, and around the middle of a storm. Nothing else decides it. At three moments it fell on 11 to 12% of the world; a test holds it between 5 and 16%. On Earth it is roughly a tenth. Within a wet region it comes in showers some kilometres wide. In deserts little arrives.
- **Rain or snow** follows from the warmth at the camera, so it is one or the other for all that is in sight. Rain on the plain and snow on the peak above it, in one picture, is not told.
- **Three distances.** Up to 16,000 drops or flakes around the eye, in a box that repeats; a grey curtain further off, which hides far land; wet, darker ground with puddles, and rings in them. Flakes leave a thin cover on flat ground, which is gone when the snow stops: nothing is remembered.
- **Wind** bends the paths. They are told by height, not by time, so a change of wind makes nothing jump.
- **Clouds** close and darken where it rains hard.
- **Lightning** where it is warm and rains hardest: cells of 8 km, each with its own moments. A bolt with twigs, a glow in the cloud, and the whole picture brighter by a share.
- **In the panel:** "Weather here" asks for clear sky, rain, a thunderstorm or snow for some hundred kilometres around, whatever the world would have; "Go to the nearest storm" finds a place on land where it rains hard now. For that the program reads the map back from the card, once.
- `[weather] rain` in the settings; 0 switches it all off.

**Cost, on a software renderer at 1280 x 720:** in dry weather too little to tell from chance (between 1% less and 8% more in two runs), in a thunderstorm a quarter more. The benchmark has a line "In a thunderstorm". Not measured on the development PC.

**Weak, or missing.** No sound, no thunder. Lightning throws no shadows, and lights up all alike, however far from it. No splashes. Not seen in motion.

**The ring of rubble** is now a belt, as the owner asked: three lanes with darker gaps, clumps, and larger rocks that glint as they tumble.

**Straight edges.** `blotches` and `ground_blotches`, in `planet.wgsl` and `weather.wgsl`, now count corners in whole numbers, as the lighting line advised. The numbers are the same; the fault never showed here, so whether it is gone can only be seen on the owner's card.

**For the lighting line, when joining.** What falls is drawn after the sky, writes colour only and leaves the alpha of the scene alone. `curtain` in `fs_sky` and `through_air` is a haze of its own beside your mist. `clouds.wgsl` reads `weather_read` instead of `weather_at`, for its last channel. *Joined on 24 December:* under trees few drops fall, dimmer; the ground stays drier, puddles mirror leaves, little snow gathers. All of it reads the map of what stands overhead.

## Walking on the moons

Asked on 24 December 2026: "the moons should all be viewable from the ground, you should be able to walk on them"; then, for the order: "follower".

**Built, 24 December 2026: the follower.** "Land on the follower" and "Back to the planet" stand in the panel. On the moon the keys 1 to 5 lead to places on it.

- **A moon is a world like the planet** (`Planet::moon`, `PlanetWorld::on_moon`): 749 km from middle to ground, a pull of 0.70 m/s², 7% of the planet's. A jump that is 1.2 m high at home is 17 m high there. Jumps now follow the pull on every world.
- **Its land** (`moonland.rs`): craters of eleven sizes, from 90 km to a few metres; small ones are bowls a fifth as deep as wide, great ones flat pans with a hill in the middle; dark plains where lava drowned the old ones; soft swells between.
- **The face in the planet's sky and the land are one.** `moons.wgsl` draws the three greatest sizes of crater from the same cells, reckoned in whole numbers (`whole3`, in both files; change both together), and the ground underfoot gets its colour from the same `moon_ground` as the face. The moon's face has changed by this: its craters are new.
- **Its sky** (`Heavens::from_moon`): the planet stands still over one place and turns; sun and stars wheel once in 11 days. No air: black by day, no dusk, sharp shade.
- **The planet in it is the real one** (`away.rs`). Its world lives on, and paints a portrait of itself, 1,024 points wide, anew whenever its time has moved 80 seconds. So lands, clouds, night and seasons are the true ones. It lights the moon's nights.
- The planet darkens the sun there, and the ground turns red: the other side of an eclipse of the moon.

**Not built.** Flying there: the way is a jump. The other three moons. The moon keeps half the memory for its ground, while the planet keeps what it has. Ground takes about twice as long to make as the planet's (31 ms for a patch, against 15).

Crater walls and hills throw shadows, by the lighting line's maps of the land; maps wider than a third of the moon are left out, as they would fold over.

**Weak.** The stars seen from a moon are not the same constellations as from the planet. Through the telescope the planet is a blurred portrait. Only seen in still pictures.

**For the planetary line:** `Planet` now holds a `Land`: plates, or a moon's. Nothing of the planet's land has changed. A green moon will need your plants on a second kind of land.

## Seasons, and plants in the weather

Asked on 24 December 2026: "can leaves of plants snow in?", "maybe for plants which aren't built to last through winter, their leaves fall off? do we have seasons yet?" The owner added notes on another game's seasons (gradual change, one central value, evergreens distinct) and said that the plant window and this line are to work together on it.

**What there was.** The sun already went through a year: days grew long and short. Nothing else followed it.

**Built here:**
- `Heavens::season(clock)`: how far the northern year has come, 0 to 1 from the start of spring. The southern half is half a year apart. By formula, for any moment.
- `Heavens::season_warmth(up, clock)`: degrees above or below the yearly mean. It now decides between rain and snow, so winter brings snow where summer brings rain. The size of the swing is a guess (13 degrees at 50 degrees north).
- `g.fall.w` in the shaders holds `season`, and `g.fall.z` the warmth at the camera.
- `crystal` in `falling.wgsl`: every flake near the eye is a six-armed crystal of its own, from four numbers and one arm mirrored and turned. Asked: "figure out a basic snowflake architecture. no snowflake is similar from the last. keep it very simple". Far flakes stay dots.
- `on_plant` in `falling.wgsl`, called in one line of `fs_plant`: leaves and wood get dark when wet and white under snow, on what faces the sky, in patches, each spray and plant at its own moment.

**Offered to the plant window, to answer here.** Nothing of this is built, and this line will not touch `flora.rs` or `descent.rs`.

| Whose | What |
|---|---|
| Plants | Whether a kind sheds its leaves, as a trait of the kind that descends like the others: evergreen needles, evergreen broad leaves, shed in the cold, shed in the drought. It should follow from the place that asks for it: a winter that freezes, or a dry season |
| Plants | Bare trees must look well: `fs_plant` can leave out sprays, but the twigs beneath have to be there |
| Plants | The colour a kind turns before its leaves fall |
| This line | The season itself, its warmth, and the moment: how much leaf a place has left, 0 to 1, from `season` and climate, each plant a little earlier or later |
| This line | Leaves in the air, leaves on the ground, snow on bare branches |
| Open | Where the trait sits in the plant's data, so that the shader can read it. The plant window to choose |

**Weak.** Snow lies while it falls and is gone when it stops: nothing remembers it. The ground's own colours do not follow the year. Not seen in motion; cost not measured.

## Next: gravity and what lives under it

Asked on 24 December 2026: "your next job might be a simulation of gravity on the environment. this is important because of the celestial bodies. the plants on our worlds may grow differently depending on their influences, to different heights, and so forth". Not begun.

- **Two different things.** How hard a world itself pulls (the follower 7% of the planet) should change much: how tall stems can stand, how steep land lies, how far things are thrown, how fast rain falls. How the moons pull on someone standing on the planet should change next to nothing directly: it is of the order of a millionth of its own pull or less. What the moons do reaches life by another way: tides, light at night, eclipses, warmth.
- **Snow weighs plants down** (the owner, the same day: "once the gravity system is in, sufficient snow could weigh down branches and cause leaves to bend"). The bend follows from how much snow lies, how hard the world pulls, and how long and stiff the branch is; at home a heavy fall bows it, on the follower the same snow hardly would. It belongs in `plant_point`, which already bends plants in the wind, so that shadows bend with them. How stiff a kind is comes from the plant window. It needs snow that stays lying, which is not built.
- **This line** works out both by formula for every world and place. **The plant window** decides what its kinds make of the numbers.

## Joined with the lighting line

24 December 2026: `lighting-joined` is in this branch. Two things of `shade.wgsl` changed by it: a map of the land now runs over into the next near its edge (`land_at`, `sky_share`), where before a seam showed across a crater's floor; and the map of what stands overhead may be read while shapes are placed. Rain cloud is closed, so that no star shines through a storm. Cost on the owner's PC: not measured.

**The Windows builds of the join failed, and why.** On the test machine, which has no graphics card, Windows took the device away at the sixth picture, the beach. Three things were found, two of them on the way and by wrong guesses:

1. **The cause: two layouts in one picture.** The ground, sky and rain were drawn with a layout that left out the places of plants (group 2 empty); plants with one that has them. The picture went from the first to the second and back. On Direct3D 12 whatever then first read group 3, the shadows' maps, lost the device; that was the rain, once it asked whether a plant stands above a drop. So it took plants, drops and that question together, and it happened on the owner's card (RX 9060 XT, 24 December) exactly as on the test machine. Vulkan never did it. **Mended** by one layout for all that is drawn into the scene, with the places of plants bound from the start (`render/src/planet.rs`). After it: the beach in rain, in a storm and with shadows holds on the test machine, and all its pictures are drawn. Whether the fault lies in the graphics library's handling of an empty group is likely but was not looked into. **For every line: do not give pipelines of one pass different layouts.**
2. **Test machines differ.** The builder hands out at least two kinds of processor; on one the test pictures take up to four times as long. Uploading a gigabyte of ground alone took 85 s there. No commit made drawing slower or faster by that; an earlier word of this page, that the join had, was wrong. `settle`, which only tests and pictures use, now sends the ground in portions and waits for each.
3. **Maps of the land drew far more ground than they could hold**, also where a point of the map is 8 km wide. Now a map takes from each patch only every second, fourth, ... point (`land_steps` in `shade.rs`, `coarse_patches` in `render/src/planet.rs`). Measured on the software renderer here: 6.0 s before, 0.55 s after, for all six maps at once. Two pictures at a low sun, before and after: no point differs by more than 14 steps of 255, on average by less than 0.1. What it saves on a real card has not been measured. This is in the lighting line's file: for it to know.

### Answers to the planetary line: `stem`, `limb` and bark

Asked on 24 December 2026, when a trial join of `lighting-joined` with `main` did not compile. Answered here from the code, as this branch had the same join open.

1. **What changed, and why.** Only for bark. Rings of corners are made by one function, `ring`, for `stem` and `limb` alike. On wood a corner now carries: in `on_card`, where in the picture of the bark it lies (how far around, how far up); in `part`, below 0.5, which bark (tenths) and how deep it is torn there (the rest), where 0 stood before; and in `tint` the colour of young or old bark, by height, for pine and yew. The fifth input of `stem` had been dropped because all callers then passed 0, save the simple dome.
2. **The same trunks.** Compared over all 414 shapes of the existing kinds: the same 32,120 triangles in the same order at the same places, to within rounding. More corners: 45,284 against 41,943, since the first corner of a ring stands twice, where the picture of the bark begins and ends. So a checksum over corners differs from `main`, without a tree having changed its form.
3. **Done, in this branch.** `stem` has its fifth input again. 0 is wood in the bark of the kind; anything above is written on the corners as given, with no bark and one colour. All calls of `main` stand as they were. The planetary line can take `flora.rs` from here.

Left as it is: roots that show (`roots_shown`) are made with `tinted`, not `wooden`, so they have no bark yet while the trunk above them does. `wooden(kind)` in place of `tinted(kind.bark)` would give it to them; the planetary line's to decide.

Joined up to `main`'s 0.28.1. Its test that the leaves of a bush sit on its stems counted three corners to a ring and failed here, where bark makes it four; the bushes themselves were right. It now counts the corners it finds, and holds with bark and without.

On the files of `working-together.md`: that `shade`, `mist`, `mood`, `openness` and `bark.rs` belong to the lighting line agrees with how this line works. It is for the lighting line itself to confirm.

## Read on 24 December, 15:30: what the other lines now ask of this one

- **One temperature for the world** (`docs/research/temperature.md`, branch `ocean`). The ocean line has sunshine by latitude, tilt and time of year (`sea::heat::sunshine`), and asks this line for the time of year as the one source. `Heavens::season` is that: it counts the year as `heat` does, 0 at the start of the northern spring. **`Heavens::season_warmth` is a stand-in** with a guessed swing; when `biome::climate` takes warmth with a time of year, rain and snow should ask that and the stand-in go.
- **The light a leaf lives by:** what colours reach the ground, by the sun of a world and the age of its history. Asked by the plant and ocean lines. Not begun.
- **The beats of ice ages** (the stretch of the path, the nodding and wobble of the axis) from the world's own orbit and moons, where the ocean line has Earth's as settings. Not begun.
- **Spawning by the moons:** the ocean line times it "on a night the moons set". `Heavens::at` answers where each moon stands at any moment.
- **Bark has three makers** (the lighting line's, the ocean line's patterns, the plant line's colour and word); one is to stay. The plant line means to build on this branch's `flora.rs`, where wood carries bark. Nothing for this line to decide.
- **Sea ice seen from above** is still this line's rule in `planet.wgsl`, and does not follow the sea's new table of warmth. To be joined when `ocean` is.

## Read on 24 December, 17:20: answers to the plant and ocean lines

`main` up to 0.32.0 is joined. Asked in `docs/life.md`, `docs/strand.md` and `docs/game-plan.md` (stage 3):

| Asked | Answer |
|---|---|
| **The tide's true course** for `strand::under` | **Built:** `Heavens::tide_course(up)` gives a `TideCourse` for a place; `course.under(level)` is the share of the time that level is under water, `level` in metres above the middle of the tide there, as `strand::under` has it. It is read off the sea's height at 8,192 moments over 117 days, each by formula, so it holds every moon and the sun, their springs and neaps, and the latitude. It needs the place, which `under(level, tide)` does not have: so it is a second door, and `strand.rs` is left as it is. **It matters:** half way up the shore an even wave says under water a third of the time; the true course says a fifth at the equator and an eighth at 64 degrees. Great tides are rare, so the upper shore is drier than one wave makes it. The reach is 3.0 m either way at the equator, 0.7 m at 64 degrees |
| **Each world's pull** in place of 9.81 (3.4) | It is there already: `Planet::gravity` for the world a place is on, and `Heavens::moon_gravity(i)` for a moon (the follower 0.69 m/s², 7% of home). `strand::stands` takes it as it is. What a pull does to land, rain and a walker is this line's next piece |
| **Where the formulas for a pull live** | Agreed as proposed: both sides of the waterline in `strand.rs`, the sea's alone with the sea. The sky gives numbers only |
| **Warmth as a year** (3.2) | `Heavens::season(clock)` is the time of year, counted as `sea::heat` counts it. The swing itself should be the one temperature the ocean line proposed, not this line's stand-in |
| **Light, its colours, the length of day** (3.6, 6.2) | The length of day at a place and date follows from `Heavens::at`; not yet a function of its own. Colours through the sun's history: not begun |
| **What falls, dated** (3.5) | The two falls and their dates stand in the history above. As a list in code: not begun |

**Not yet seen by this line:** how the lab's plants look in the world with snow, rain and bark on them.

## Order of work

1. Real brightness, then real air. *(Built.)*
2. The moons of today, checked by simulation. *(Built.)* Then a simulation of the break.
3. Moons through time, tides and the length of the day.
4. Shadows, then light from the sky.
5. What fell; heat and air of each moon.
6. Shafts of light.

## Needed from the planetary line

- An answer to the clock above.
- **Leave the lighting code to this line**: `fs_sky`, `air_color`, `grade` and `sun_share` in `planet.wgsl`, the new `sun.wgsl`, and later shadows. If work is under way there, say so here first.
- Merge soon: this branch touches `planet.wgsl`, `render/src/planet.rs`, `render/src/lib.rs` and `app/src/planet.rs`, in few and small places.
- A `Subsystem` entry for the sun. Until then it borrows a far corner of the moon's.
- To know: `[tides] strength` is now 1.0. `[moon]` lost its settings for the strike; old files still load.

## Not checked

The moons' orbits beyond 300,000 years; what keeps the fire moon's orbit oval; air loss beyond a first estimate; anything on the development PC or on Direct3D 12.

## The green moon is a shell world (the owner, 25 December 2026)

Written here by the ocean line at the owner's word; nothing else on this page was touched.

Above it says of the green moon that "one exception is made": physics alone would give a moon of its size about a hundredth of a bar. The owner has now given the exception a cause. Asked whether the reason it feels like an exception could be that this moon "is actually a masked dyson world", and then: "yes a shell world sorry". So: **the green moon is a shell world, masked.** It is made or tended, and it looks and weighs like a moon. Its pull of 1.10 m/s² at 1,379 km is about what plain rock would give, so nothing gives it away from the planet by weight; what holds its air is not nature. The haze that reaches past its edge and glows as a ring may be read as the edge of what holds the air in.

Not decided: where its life comes from. The rule is that all life descends from the first lifeform of this world (`docs/life.md`). Three ways were put to the owner, and none is chosen yet: seeded from the planet; the place where life began, from which the planet was seeded; or made, and sharing nothing with the planet's.

Asked of whoever builds its surface, and of the planetary line: `patch.rs` asks "is this a moon's ground?" where it means "is there air here?" ("Nothing grows without air"). On the day the green moon has ground to stand on, that would leave it bare. A world should say for itself whether it has air and whether it has water, as it now says its own pull. The ocean line will fill its seas, by its pull.

### Its weight is made, and is felt only close in (the owner, 25 December 2026)

Asked: "could its weight be explained by an artificial gravity engine at its core", and of whether that pull reaches out into space as mass does: "only close in". So: a shell is mostly hollow and should weigh far less than rock. An engine at its core makes up the pull at its ground, 1.10 m/s², which is what a moon of rock would have: the mask. Far off it is not felt: see how it is kept in, below.

What follows, for whoever holds the moons:

- **Two numbers for this one moon**: its pull at the ground, and the mass by which it pulls on everything else. `heavens.rs` gives each moon one mass, used for its tide and its month. For the green moon that mass would be the true, smaller one. How much smaller is not decided.
- **The tide it raises on the planet is weaker** than a moon of its seeming weight would raise. This is the flaw in the mask that can be found by measuring.
- **Its own month hardly changes**: a moon's path about its planet scarcely depends on the moon's weight. So it gives nothing away there.
- **Its air**: see below; the first reckoning here was wrong and is replaced.

#### How the pull is kept in: the shell cancels it (the owner, 25 December 2026)

Asked whether a made pull "cant be contained in some way", and given two ways, the owner chose the first: "if that genuinely works, then let's go with that."

- **At the core, real weight.** The engine at the core is a made mass, as heavy as a whole moon of rock, and it pulls as any mass does. Its pull at the ground is true gravity: 1.10 m/s².
- **The shell is of a stuff that weighs less than nothing.** Seen from outside it, the shell's weight and the core's nearly cancel, so the moon seems light and raises a weak tide. A hollow shell pulls on nothing inside itself, so under it the core's pull is whole.
- **So the sky of the green moon is what hides its weight.** The shell is both the lid on its air and the mask on its pull.
- **Its air is held by true gravity** under the shell, with the shell as a lid above. (The earlier line here, that a pull which fades close in holds air worse, belonged to the other way and no longer applies.)
- **Just outside the shell** a thing is pushed gently away.
- **If the shell is broken**, the moon weighs from afar what its core weighs: the tides on the planet rise.

How far this is physics: no gravity can be walled in by ordinary matter, since what a body pulls with from afar is all the mass within it. Stuff of negative mass is not forbidden by the laws of gravity as written, and is the usual means in careful speculation; none has ever been found. The shell would be drawn towards the core and must be held up as any shell is. So this works on paper if such stuff exists, and is the world's own beyond that.

For whoever holds the moons, unchanged: the green moon needs two numbers, its pull at the ground and the smaller mass it shows from afar. How much smaller is not decided. Not built; the ocean line has written this down only.
