# Bark

Asked for on 23 December 2026: "the tree bark is very bland. are you able to simulate that with code too?", to suit each kind of tree, with about three textures that belong together.

## What real bark does

Bark is a dead skin around something that grows, so it has to give way. Field guides sort trees by how it does: smooth, with pores, cracked, scaly, or torn into ridges and furrows. One tree can show several stages at once: old bark at its foot, young bark on its upper branches.

- https://extension.unh.edu/blog/bark-great-way-identify-trees-winter
- https://dendro.cnre.vt.edu/dendrology/primer_bark.htm
- https://www.discoverwildlife.com/plant-facts/plant-id/how-to-identify-a-tree-from-its-bark

## What we do

Three pictures of 128 points, drawn by rule when the program starts (`crates/worldgen/src/bark.rs`): **furrowed**, **plated**, **fibrous**. Each holds how light a spot is, which way it leans, and a tone of its own for each ridge or plate. All three average to the same tone, so a trunk keeps its colour from far.

Each kind of tree has a row: which picture, how many metres it covers around and along the trunk, how deep, and a second colour if its young bark differs (pine is grey-brown below and orange above).

| Furrowed | Plated | Fibrous |
|---|---|---|
| Oak, elm, ash, willow, fallen trunks | Pine, spruce, alder, wild service tree, mangrove, tree fern | Redwood, sequoia, yew, swamp cypress, dead and drowned trees; shallow: teak, hazel, poinciana |

- Thin limbs are smoother than the trunk, and their figures smaller.
- The foot of a trunk is wider, and so are its furrows.
- Moss grows over it by the rule that was there already.
- The light rakes over it, because each spot leans its own way.

To see the pictures alone: `cargo run --example barks -- barks.ppm`.
