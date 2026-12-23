# Astronomy and light

Plan, log and results of the astronomical line. Rules and file ownership: `working-together.md`.

**State on 23 December 2026.** The owner has agreed to the lighting plan and to this line taking over the lighting code. How green the lesser moons are is still open. Built so far: the sun's history and look, and steps 1 and 2 of the light (true brightness, true air). The rest is planned.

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

## The moons of today

Worked out by hand formulas, not yet by a simulation. The true sizes and distances:

| Moon | Share of old moon | Radius | Distance | Month | Width in the sky | Tide on open sea |
|---|---|---|---|---|---|---|
| **A**, the great one | 50% | 1,379 km | 210,000 km | 11.1 days | 0.75° | 1.10 m |
| **B**, the volcanic one | 22% | 1,049 km | 132,000 km | 5.5 days | 0.91° | 1.93 m |
| **C**, shares A's orbit, a sixth ahead | 14% | 902 km | 210,000 km | 11.1 days | 0.49° | 0.31 m |
| **D**, tilted and oval, goes its own way | 9% | 779 km | 300,000 km | 18.9 days | 0.30° | 0.07 m |
| Lost: fell, flew off, or faint ring | 5% | | | | | |

For comparison, Earth's moon is 0.52° wide and raises 0.36 m. B goes round exactly twice while A goes round once. That step keeps B's orbit oval, and the oval keeps it warm.

## Problems found, and what is proposed

**1. Volcanoes.** The heat from kneading falls steeply with distance. At 354,400 km it is about a million times less than Io's. At 132,000 km, B gets about 0.03 watts per square metre with an orbit 2% oval, and 0.13 with 4%. Earth gives off 0.09, Io about 2.5. The tide that B raises on the planet can only pay for about 0.03 over the long run. So **B is volcanic in the way Earth is: some vents, lava fields and plumes, stronger in some ages. It is not a second Io.** A, C and D are quiet.

**2. How the pieces got there.** To be torn apart, the moon must pass within about 18,400 km of the planet's centre. Left alone, the pieces settle near 37,000 km. Tides then push them outward, and 250 million years is enough to reach the distances above. But the push is paid for by the planet's spin.

**3. The day was short.** If the spin alone paid, the day just after the break was about **8 hours**. If the sun's pull paid part, it was longer. This matters to weather (more belts, smaller storms) and to the builders. To be settled by simulation.

**4. Why the orbit went wrong.** The sun can draw an orbit out this far only if it stands steeply on the plane of the planet's own orbit, about 75° or more. Earth's moon stands at 5°. So this moon must have been tipped early in its life. That is allowed, but chosen.

**5. The break itself may end the builders.** At 18,400 km the whole moon raises the sea by up to about 3 km at each pass. It would drown most coasts and plains before anything falls. The two falls would then be the last blow, not the only one.

**6. What fell.** Two bodies of about 30 and 40 km make basins of some 240 and 310 km, as `world-theory.md` asks. They would end harvests and most large life, not all life. A body near 190 km would boil off the upper sea; near 440 km, all of it. So the two must be small pieces, far smaller than the lesser moons.

**7. Air.** A and perhaps B could hold a cold, heavy air for long. C and D probably lose theirs. Proposed: seas and forest on A, thin air with hardy life on B, and C and D dry, or with ice and life under it. **This is less green than was wished**, and is the owner's choice.

**8. Tides today** would be up to 3.4 m in open sea when all moons line up, against half a metre on Earth. The setting `[tides] strength` stands at 3.0 and would make that 10 m. It should go to 1.0 with the new moons.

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

**Still weak:** dusk after sunset is greyer than it should be. Night has not been tuned. The eye's adapting has not been judged in motion.

## Order of work

1. Real brightness, then real air. *(Built.)*
2. A simulation of the break, to check the moons above.
3. Moons through time, tides and the length of the day.
4. Shadows, then light from the sky.
5. What fell; heat and air of each moon.
6. Shafts of light.

## Needed from the planetary line

- An answer to the clock above.
- **Leave the lighting code to this line**: `fs_sky`, `air_color`, `grade` and `sun_share` in `planet.wgsl`, the new `sun.wgsl`, and later shadows. If work is under way there, say so here first.
- Merge soon: this branch touches `planet.wgsl`, `render/src/planet.rs`, `render/src/lib.rs` and `app/src/planet.rs`, in few and small places.
- A `Subsystem` entry for the sun. Until then it borrows a far corner of the moon's.
- When the new moons are ready: `[tides] strength = 1.0`, and `[moon]` settings for several moons.

## Not checked

The moons' orbits as a system over time; air loss beyond a first estimate; anything on the development PC or on Direct3D 12.
