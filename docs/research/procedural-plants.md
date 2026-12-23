# Procedural plants: what is done today, and what we take

Asked on 23 December 2026, after the first trees of 0.19.0: "we can do better than this! look into procedural plants grown in beautiful ways". Our own judgements are marked as such. Sources at the end.

## Why the first trees look as they do

0.19.0 grows trees by rewriting rules (L-systems): a tip becomes a stem, two side branches and a new tip, three times over. Every tree of a species has the same build, branches do not know of each other or of the light, and foliage is a few dozen spiky lumps. That is the method of 1990.

## The three ideas that came after

| Idea | In short | What it gives |
|---|---|---|
| **Space colonisation** (Runions, Lane, Prusinkiewicz, 2007) | Scatter points where the crown may be. Branches grow towards the points near them; a point that is reached is used up. Branches compete for space instead of following a recipe | Crowns that fill their space evenly, branches that never cross, and a shape that can be steered by where the points are: a wind-pressed crown is a lopsided cloud of points |
| **Self-organising trees** (Palubicki and others, 2009) | Every bud is judged against the others. It grows if it has light or space; the tree sends its resources to the buds that do best; shaded branches are shed | The difference between a tree with one dominant trunk and one that divides into great limbs comes out of one number. Trees in a forest grow tall and bare below, a lone tree grows broad, by themselves |
| **The Weber and Penn model** (1995), and its descendants | A tree as up to four levels of stems, each described by a short list of numbers: how many, how long, at what angle, how they curve | Compact species descriptions. The basis of most tools since, and of a 2025 method that grows trees on the graphics card every frame |

## What production does on top

- **The structure is grown, the look is dressed.** Tools grow a skeleton by one of the methods above, then give stems smooth curves and taper, and hang foliage on the twigs.
- **A crown is shaded as one soft body.** The common trick: light each leaf as if it sat on a ball around the crown, not by its own flat face. The crown then reads as one lit volume with a bright and a dark side, instead of noise.
- **Detail by distance**, as in our own plan.

## What we take (our judgement)

1. **Grow by competition, not by recipe.** Space colonisation for the skeleton, with the self-organising idea of sending growth where the light is. It is the method the flora plan already names for broad trees.
2. **The surroundings are the cloud of points.** Wind presses it to one side; neighbours cut it off below; a slope tilts it; poor soil shrinks it. One tree, many forms, and each fits its place. This is the flora plan's table of surroundings, made real.
3. **Stems as bent, tapering limbs** whose thickness follows from what they carry (the rule goes back to Leonardo: a limb is as thick as its branches together).
4. **Foliage as layered masses, lit as one body.** Clusters hung on the twigs, each a flattish pad, shaded by the crown's own roundness. For our drawn, low-fidelity look that means clear tiers of light and dark, like an engraving of a tree, not a ball of noise and not spikes.
5. **Many more variants, grown for their places.** A few dozen skeletons per species, chosen by how open, windy and old the place is.

What we leave: photographic leaf cards with see-through textures (they cost much and fight the drawn look), and growing trees on the graphics card every frame (needs features our target does not rely on).

## Sources

- Runions, Lane, Prusinkiewicz, "Modeling Trees with a Space Colonization Algorithm", 2007: https://algorithmicbotany.org/papers/colonization.egwnp2007.html
- Palubicki and others, "Self-organizing tree models for image synthesis", 2009: https://www.algorithmicbotany.org/papers/selforg.sig2009.html
- Weber and Penn, "Creation and rendering of realistic trees", 1995: https://history.siggraph.org/?p=118727
- Kuth and others, "Real-Time GPU Tree Generation", 2025: https://diglib.eg.org/items/93fc78c0-71fa-4511-8564-a7e5268bf27a/full
- On shading a crown as one body: https://cremuss.artstation.com/projects/Vyz12R
