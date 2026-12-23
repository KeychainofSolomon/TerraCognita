# Working on TerraCognita in two places at once

Two lines of work run side by side. This page says who does what, which files belong to whom, and the rules both keep. Read it before changing anything.

## The two lines

| Line | Covers | Branch |
|---|---|---|
| **Planetary** | Everything on and in the planet: ground, sea and other liquids, weather and clouds, plates, volcanoes, rivers. All drawing, the window, the panel, settings, the build | `main` |
| **Astronomical** | Everything in the sky that shapes the world: the moon and what became of it, orbits, tides through time, the length of the day through time, what falls from the sky | `astronomy` |

The astronomical line produces numbers and tests. It draws nothing. When a part is finished and tested, the planetary line merges it and connects it to the picture.

## Rules for both

1. **Commits** are made as `Sanaris`, with an empty email address (`git config user.name Sanaris`, `git config user.email ""`). No other name of a person, tool or company appears anywhere: not in commits, code, comments or documents. Check every change for this before committing.
2. **Write it down before building it.** What is wrong or wanted, what will change, how to tell that it worked. Results are added afterwards, including what went wrong and what is still weak. Say plainly what was not checked.
3. **One congruent system.** No special cases bolted on. If a thing can be a row in a table or follow from the planet's own numbers, it does.
4. **By formula, not by stepping through time.** Any moment can be asked for without working out the ones before it, wherever that is possible. The same seed and the same moment always give the same answer, whatever was asked before and on however many threads.
5. **Earth's values are settings**, never fixed in the code.
6. **Plain words** in comments and documents. The owner of the project is not a programmer and reads them.
7. **Tests** for every rule that can be tested. `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass before anything is handed over.
8. Seeds: every part has its own entry in `Subsystem` (`crates/worldgen/src/seed.rs`). Entries are added at the end and never renumbered.

## Files

**The astronomical line owns:**
- `crates/worldgen/src/heavens.rs` and anything new beside it for the sky (for example `crates/worldgen/src/heavens/…`)
- `docs/astronomy.md`: its own plan, log and results. It does not write in `CHANGELOG.md`
- Tests for the above

**It does not change:** anything under `crates/render`, `crates/app`, `crates/streaming`, `config/`, `.github/`, `CHANGELOG.md`, `Cargo.toml` versions, or any other file in `crates/worldgen`. If it needs something there (a setting, a `Subsystem` entry, something drawn), it writes the need into `docs/astronomy.md` under "Needed from the planetary line".

The sky is drawn in `crates/render/src/planet.wgsl` from what `heavens.rs` provides through `crates/app/src/planet.rs`. Those stay with the planetary line. So: keep what `heavens.rs` offers today working until the new form is agreed, and add the new beside the old.

## What has been decided about the sky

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

## What the astronomical line is to build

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

Both lines tell the world's history on one clock: years since the world began, with today at the end. The planetary line will tell plates, volcanoes, seas and climate on it; the astronomical line the sky. A slider in the panel is to play both together. Agree the clock first: write the proposed ages of the main events (first crust, seas, the builders, the moon's break, today) into `docs/astronomy.md`, and the planetary line will answer there.

## Handing over

When a part is done: push the branch, and write at the top of `docs/astronomy.md` what is ready, what it offers (names of the functions and what they answer), what was not checked, and what is needed from the planetary line.
