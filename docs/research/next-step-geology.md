# Next step: how the land gets its shape

Phase 2 replaces the placeholder terrain (layers of noise) with land that has causes. This note compares ways of doing that. Nothing here is built.

## What is wrong with noise

Noise makes relief without reasons. Mountains do not form chains along the edges of continents, valleys do not drain anywhere, coasts have no shelves. Most of what still looks plain in the biomes comes from this: there are no river plains, no rain shadows, no cliffs.

## The approaches

| | Approach | What it gives | Cost and risk |
|---|---|---|---|
| A | **Better noise.** Warp and sharpen what exists | Quick improvement in looks | Still no causes. A dead end for rivers and climate |
| B | **Plates by formula.** Divide the globe into plates, give each a drift; where they meet, the kind of meeting decides: collision makes ranges, one plate diving under another makes a trench and volcanic arc, pulling apart makes rifts and mid-ocean ridges | Mountain chains, island arcs, shelves and deep sea in the right places. Fits the world atlas (worked out once, about 4 km per cell) | Moderate. One moment in time: no history, so no worn-down old ranges unless added by rule |
| C | **Plates through time.** Let the plates of B move for hundreds of millions of years, with collisions, rifting and new sea floor (Cortial and others, "Procedural Tectonic Planets", 2019) | The most convincing continents: old and young ranges, break-up, plausible coastlines | Large. Many special cases. Worth it only once B shows its limits |
| D | **Uplift against rivers.** Take an uplift map (from B or C) and let rivers cut it down by the stream power law of geology (Cordonnier and others, 2016; an analytical version, 2024) | Valleys that branch like trees, watersheds, river courses, plains. Everything rivers, lakes and climate need | Moderate to large for a whole planet at once. The 2024 method avoids stepping through time |
| E | **Amplification.** Refine the coarse result near the observer so that rivers and ridges stay where the atlas put them (Peytavie and others, 2020, already in the world theory) | Detail down to the metre that agrees with the atlas | Moderate. Needed with any of B to D |

## Recommendation

B, then D, then E, each a working version:

1. **B** into the world atlas: plates, their meetings, an uplift map, sea-floor age. Far views change at once: chains and arcs instead of blobs.
2. **D** on the atlas: rivers and valleys. Rain from the existing climate decides how hard they cut; later, mountains decide where rain falls.
3. **E** in the local refinement, so that near views follow the atlas.

C stays possible afterwards without undoing B: B's plates are C's starting state.

## Open questions for the owner of the project

- How old should the world feel: young and jagged, or old and worn? It sets how strongly rivers win over uplift.
- Should worlds be Earth-like in their share of land and sea, or should that be a setting?
- The broken moon: should fallen pieces have left marks (great craters, the glass barrens)? That would give the strange regions a cause.
