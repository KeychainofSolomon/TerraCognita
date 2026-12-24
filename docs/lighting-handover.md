# Handover: branch `lighting`

23 December 2026. Not to be merged into `main` yet: its cost on the development PC is unmeasured.

**Started from** `astronomy` at `c7b26fb`, joined with `main` up to `b09d2bc` (0.23.1). So the air by formula, true brightness, the glow, the new sun, the moons and the sheet clouds of `astronomy` are all in it, as far as they were pushed. Not in it: `main`'s `f21e5e6` (plants in two passes). Nor in it: what `astronomy` gained after `c7b26fb`. *Corrected: this page first said that nothing newer was on the server. It was; the copy here followed `main` only and did not see it. The branch `lighting-joined` holds it.*

It covers steps 3, 4 and 5 of the light in `astronomy.md`. Please do not build those again.

| Part | How | Where |
|---|---|---|
| Shadows of plants | Three depth maps of 2048 points: from the sun or moon to 34 m and to 230 m, and one from straight above for what stands overhead. The rim softens with the height of what throws it. Plants bend by the same `plant_point` in the picture and in the maps | `shade.rs`, `shade.wgsl` |
| Shadows of land | Six height maps of 256 points, 2 km to 2,000 km wide, drawn from the loaded ground; at most one a frame. Each pixel walks 14 to 20 steps towards the light and keeps the narrowest gap | the same |
| Sky light in hollows | Openness worked out from each height map when it is made; the map from above for trees; corners from the picture's depth | the same, `openness.wgsl`, `mist.wgsl` |
| Mist and sunbeams | In a picture of half size: 26 steps along the view, to 1,100 m, each asking the maps above whether light reaches it; then smoothed over squares of 4 by 4. The scene's alpha holds the distance | `mist.rs`, `mist.wgsl` |
| The look "Gloaming" | Brightness from the physics, hue chosen for day, dusk and night. Looks without a `Mood` keep natural colours | `look.rs`, `mood.wgsl` |
| Bark | Three pictures drawn by rule | `bark.rs`, `research/bark.md` |

**Where a join will meet:** `lamps_at`, `mirrored_sky`, `fs_ground`, `fs_plant`, `fs_sky` and `through_air` in `planet.wgsl`; `haze_color` in `air.wgsl`; the colours in `clouds.wgsl`; `Globals`, where `look` is now 16 long and `lights` is new; the drawing order in `render/src/planet.rs`.

**To keep when joining:** the scene's fragment functions return `keep_far(distance)` in alpha, and the sky returns 0. Light on a surface goes through `shaded(lamps_at(...), ...)`. Group 3 belongs to the shade; in group 2, numbers 3 to 5 belong to the mist, 6 and 7 to bark.

**Tested:** the shadow of a mountain against plain geometry, 819 of 824 places right (`crates/app/tests/shadows.rs`). **Not checked:** cost on the PC, motion, Direct3D 12. More in `CHANGELOG.md`.

## The join, checked by eye

23 December 2026, `lighting-joined` at `82f5f3b` against `lighting`: eleven pictures of 1600 x 900 through Crunch and Gloaming, the same places and moments, on a software renderer with Vulkan.

| Pictures | Difference |
|---|---|
| Fungal forest at night; valley at night; slope in the morning and at dusk | None, to the last pixel |
| Wood at noon and by moonlight; valley at noon; trunks of ash, sequoia and willow | At most one pixel in ten thousand by more than 8 steps of 255; none by more than 15 |
| Valley at dusk | 1.1% of pixels by more than 8 steps, strewn evenly, none that the eye finds. The same in every repeat, so the join causes it: the whole picture is brighter by 0.05 of 255, which tips single dots of the Crunch pattern over to the next step. Where that comes from was not traced; one of the few points by which the eye measures brightness would be enough |

Shadows of plants and land, hollows, mist, sunbeams, bark and sky are as they were. Nothing had to be changed.

**When taking such pictures:** `--light-study` looks for each hour from where the last picture left the clock. The same picture asked for in another list falls on another day, with other clouds. Compare only runs with the same `--only`.

**Not checked:** the other looks and styles, the other ways of drawing the ground, motion, Direct3D 12, speed.

## After the first walk on the development PC

The owner, 23 December 2026, through Crunch and Gloaming at 2560 x 1369, Vulkan: 60 frames a second in a rainforest, 6.6 to 7.3 ms on the graphics card with 28,000 plants drawn. Night and day liked. Two complaints, both dealt with in `mist.wgsl` and `shade.wgsl`:

- **The sun burnt out half the sky by day.** The great glow is to belong to sunrise and sunset. `high_sun` holds the glare back from 8 degrees up, fully from 18; below that nothing changed. It is part of the last mist pass, so with mist and hollows both off it does not apply.
- **Shadows flickered.** The gaps for flecks of sun were 6 cm wide where a point of the far map is 22 cm: they blinked whenever a leaf stirred. They are now about a third of a metre. The switch between the near and the far map is now a slow change. Measured in a wood over 0.4 s (`cargo run --release --example flicker`): pixels that blink clearly went from 1.75% to 0.19%; without any shadows it is 0.13%. Not measured: while walking.
- **Slabs of cloud with straight edges** (seed 261585, 3.8 km up, on the owner's AMD card with Vulkan). Never seen on the software renderer. The change of 0.24.1 was in that build and did not cure it. The cause lies in `random3`: a decimal hash so sharp that one step of rounding gives another number. `blotches` asks for a shared corner as `i + offset` from either side; a driver may turn `(i + offset) * k` into `i * k + offset * k`, which rounds differently at some corners, and the two cells no longer meet. Counted: 26% of corners change by more than 0.01, 6% by more than 0.1. Written out that way by hand, the software renderer draws the same slabs at the same spot; in `weather.wgsl` it draws none. That the driver does so was not looked at directly.
  Clouds (`clouds.wgsl`) and the light between the stars (`mood.wgsl`) now use `puffs`, a hash of whole numbers. Weather stays where it was; the shapes of single clouds are new.

**For the planetary line:** `blotches` and `ground_blotches` in `planet.wgsl` still have the fault, and with them the sea ice, the ground's patches, moss, mist, the moons and the sun; it may show there as straight edges or odd squares on the owner's card. `random3` has twins in `ground.rs` and `biome.rs` that must give the same numbers. A cure that changes no number: work out the corner in whole numbers first, `random3(vec3f(vec3i(i) + offset))`, since a driver cannot take that apart.
