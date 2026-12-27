# What a volcano's ash and gas do to the weather's clouds

Looked into on 25 December 2026, for the step "A plume that is part of the sky". Each point says where it is from: **read today**, **general knowledge, not checked today**, or **reckoned here**.

## What was read today

From a study in *Atmospheric Chemistry and Physics* (vol. 26, 2026, pp. 9697 ff.; preprint egusphere-2025-6082) that ran a weather model over the first days of two eruptions, Holuhraun 2014 (no explosions, much sulphur gas) and La Soufrière 2021 (ash and gas), and from the works it reports:

- What a volcano sends up, sulphate and ash, are particles on which cloud drops and ice form.
- In cloud that the plume reaches, the drops become **many more and smaller**. Seen from space over Holuhraun in its first two weeks.
- Such cloud **throws more sunlight back** (it is brighter).
- **Less rain** falls from warm cloud: small drops seldom run together. An older proposal (Albrecht, 1989) follows from this: shallow cloud keeps its water longer and so **lasts longer**.
- Ash, where ice forms on it, **uses up the vapour**, so that fewer ice crystals form by themselves in the cold.

From a second work (Lin and others; seen as a summary only): **more thin ice cloud high up** after eruptions rich in ash, and none such after one poor in ash.

## General knowledge, not checked today

- A column brings up water of its own (from the melt, and from the damp air it draws in), which can fall near the volcano as rain full of ash.
- A cap of cloud can form on top of a rising column.

## What the engine does with it

Under the plume, by how much of it hangs over a place (`ash_above` in `falling.wgsl`; ash counts in full, a plume of steam and gas for a third):

| What | In the engine | From |
|---|---|---|
| Cloud that is there closes up and lasts | the two lower sheets hold up to 0.6 times more cloud | read today (the direction); the number is **reckoned here**, to be seen and no more |
| It is brighter | their sunlit sides up to a quarter brighter | read today (the direction); the number reckoned here |
| More thin ice cloud after ash | the high sheet holds a veil where ash hangs, below the plume's own height | read today (the direction); the number reckoned here |
| The plume takes the clouds' sun | `smoke_shade`, the same shadow that falls on the land | follows from the plume's own thickness |

## Not done

- **Less rain** under the plume. Rain is told for the camera's place by the weather map, which does not know of volcanoes. It belongs with storms as things with a life (game plan, 11.3a).
- **Rain of ash and water** by the volcano, and a cap of cloud on a column.
- The other way round: an eruption does not change the weather that follows.
