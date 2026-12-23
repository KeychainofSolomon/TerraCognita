# Handover: branch `lighting`

23 December 2026. Not to be merged into `main` yet: its cost on the development PC is unmeasured.

**Started from** `astronomy` at `c7b26fb`, joined with `main` up to `b09d2bc` (0.23.1). So the air by formula, true brightness, the glow, the new sun, the moons and the sheet clouds of `astronomy` are all in it, as far as they were pushed. Not in it: `main`'s `f21e5e6` (plants in two passes), and anything of `astronomy` after `c7b26fb`, which was not on the server.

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
