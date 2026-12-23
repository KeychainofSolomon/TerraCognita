# Grass in other games, and what we take

Looked up on 23 December 2026, when the forest floor was built.

| Game | What it does | Source |
|---|---|---|
| Breath of the Wild, and the method behind it | Very simple shapes. Only the upper corners of a grass shape move; the lower ones stay on the ground. Gusts are a pattern that scrolls over the land with the wind | Pelzer, "Rendering Countless Blades of Waving Grass", GPU Gems, chapter 7; several rebuilds of the look by others |
| Ghost of Tsushima | Each blade is made on the graphics card. Blades are gathered into clumps that share height, colour and direction, because evenly random grass looks unnatural. Far away, fewer and wider blades. Wind is scrolling noise | Wohllaib, "Procedural Grass in Ghost of Tsushima", GDC 2021 |
| Star Citizen, planet technology 5 | Ground cover in tiles that follow the terrain, blades upright against gravity, and a meadow lit as a mass of fibres rather than as a flat surface | Public guides to its "Genesis" presentations, 2024 and 2025 |
| Queen's Domain | Nothing found on how its grass is made; a reference for the look only | |

## What we take

1. **Bend from the foot.** A plant's corners move by the square of their height above its foot. Nothing slides over the ground.
2. **Gusts that travel.** A pattern that moves with the weather's own wind, the same wind that the sea and the clouds use.
3. **Clumps.** Flowers stand in clumps of a few metres; grass height varies in clumps.
4. **One mass.** Low plants take the light as the ground they cover does.
5. **Wider when fewer.** Tufts are wide enough to close over the ground at the number we can afford.

## What we leave

Single blades made on the graphics card (Ghost of Tsushima draws tens of thousands): our tufts are cards with blades drawn on them, which suits the look and costs far less. Grass that bends away from feet and wheels: later, when there is something that walks or drives.
