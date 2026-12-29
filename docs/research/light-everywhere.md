# The cave lab's light, for the rest of the world

The owner: "start thinking about bringing lighting standards up to snuff elsewhere
in the world". A plan. What of it is built is told at each point.

## What the standard is

1. Every light goes through one function for rock, bodies, plants and litter.
2. Each strong light throws its own shadow, and lights add up.
3. A shadow is crisp where a thing touches, and loosens with the way.
4. Water bends light, soaks it up by the metre, mirrors, and throws a net of it.
5. The air is part of the picture: drops in it are lit, and shaded.
6. Nothing shines without a cause.

## Where the world stands

| Rule | Under the sky now | What is missing |
|---|---|---|
| 1 | `shaded(lamps_at)` for ground, plants, beasts, figures; the sea has its own | the sea's floor and what swims take their light by themselves |
| 2 | sun or moon, whichever is stronger | fires, lava and glowing woods throw no shadow |
| 3 | yes, for plants, rock and creatures | - |
| 4 | soaked up, mirrored sky | no net of light on the bed of shallow water, nor on what stands over water |
| 5 | mist in the low ground, sunbeams | mist does not follow the warmth of water and air: `vapour.rs` could tell where |
| 6 | yes | - |

## In this order

1. *Built in 0.48.0 for the sea; rivers belong to the line that works on them now.*
   **The net on the bed** of shallow sea, lakes and rivers. `net_of_light` is there;
   the light that reaches a bed at depth d is gathered most where d is near the
   ripples' focus (`glimmer::focus`) and even below. By the sun's own strength and
   shadow. Two to four looks into noise, only where water is shallower than 12 m.
2. **The net on what stands over water:** trunks, cliffs, arches and undersides of
   ledges near a shore, by day. The same function as in a cave (`thrown_up`) with
   the sun for a lamp: its image lies under the water. Only within some 15 m of
   level water, and only on faces that look down or sideways.
3. **Dew and river mist by the clock.** Air cools at night and gives its water back:
   `vapour::Air::dew` against the ground's warmth (`warmth.rs` has it for every
   hour). Mist then lies over water that is warmer than the air, at dawn, and is
   gone by ten. Dew darkens rock and beads on it (`dewy`).
4. **One more light with a shadow.** The map of the torch is free under the sky. Give
   it to the strongest lamp near the eye: a lava mouth, a great glowing fungus. It
   sees 130 degrees, so a lamp in front of the eye needs it turned towards the eye.
5. **A torch to carry at night,** on a key. The owner decides.

Each with a picture before and after, its steps in the shader, and its time in
"Airliner benchmark.bat" and "areas-benchmark.bat" before the next is begun.
