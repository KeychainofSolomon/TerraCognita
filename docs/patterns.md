# Patterns: one framework for the surfaces of living things

**Status on 24 December 2026: the core is built and tested on the branch `ocean`, in `crates/worldgen/src/pattern.rs`; nothing in the world or the labs uses it yet.** See "What is built" at the end. Written first as a plan so that the other lines know what is coming and need not wait or build the same thing. Asked for as: "build the framework which will allow what we've been doing so far to be automated on the engine level: mathematically sound texture patterns suited to the lifeform's shape, informed by evolutionary principles", with the limit that in play nothing evolves, so nothing may be reckoned then that would not change what is seen.

## What it replaces

So far every surface was written by hand: three barks on land, 29 skins in the sea, each its own routine. That does not carry over to kinds that a lab brings forth by itself. The framework makes a surface from **a short list of numbers that a line inherits**, so any kind, of any kingdom, gets one without anyone writing a routine.

## The three parts

**1. A pattern is one of eleven ways a surface is made, plus a few numbers.** (Six at first; five were added the same day for more variety.) They are the ones living surfaces are really made by; the hand-written skins and barks each fall under one:

| Way | The mathematics | Makes | Covers so far |
|---|---|---|---|
| **Spots and stripes** | Two substances, one spreading faster, set each other off (reaction and diffusion). Leaves waves of one fixed width | Spots, stripes, mazes; coat patterns | brain coral, pigment |
| **Packing** | Units bud where there is room, each keeping its neighbours off | Cups, scales, warts, honeycomb, plates | most corals, stars, cucumbers |
| **Laying on at a rim** | A growing edge adds layer on layer | Growth lines, ribs, flared scales; tree rings | shells, scutes; bark in part |
| **Branching** | Channels that grow towards what they drain or feed, and join | Veins, canals, nets | sea grass, sponges, sea fans |
| **Buckling** | A skin that grows faster than what it lies on must fold, or split | Ruffles, wrinkles, furrows and plates | kelp blades; **bark** |
| **Segments** | The same piece again and again along an axis | Rings, joints, lattices | worm tubes, bamboo coral, glass sponge |
| **Spiral** | Each unit set a fixed share of a turn from the last, so that it finds the widest gap | Overlapping scales, cones, seed heads | new |
| **Cracking** | A stretched or drying skin tears; each crack ends on an older one | Elephant hide, crocodile head, cracked bark and mud | new |
| **Fibres** | Strands along a flow, each ending in a tip | Hair, bristles, feather barbs, stringy bark | new |
| **Rosettes** | Waves that start at points and stand as rings, whole or in arcs | Eye-spots, rosettes of spotted cats, lichen rings | new |
| **Scutes** | Plates that grow at their edges, a line a season | Tortoise shell, armour plates, pineapple skin | new |

The numbers: the width of its figures **in real millimetres**, how far apart, how regular, how high, one whole number (ribs, plates of a cup, arms: counts that jump), and how much it runs one way.

**2. The shape decides how the pattern comes out.** This is the part that makes it fit the body, and it is known mathematics: a pattern has a width of its own, and a body part has a girth. Where the girth is smaller than the width, no pattern fits: plain. A little larger: only rings around it fit. Larger still: spots. Very large against the width: fine and even, as good as plain from afar. (This is why a spotted cat can have a ringed tail and never the reverse.) So the same inherited numbers give rings on a thin stalk and spots on the wide body it carries, with nothing chosen by hand. The grower tells the framework what each part is: a tube with its girth, a cap, a rim that grows, a blade, a sheet.

**3. Descent, under pressure.** A child's numbers differ from its parent's by the rules already found for the sea and written in research/sea.md: by shares and together (what gets larger gets coarser); within wide bounds that grow stiff near their ends; counts jump, sizes slide; a line passes from one way of making to another only along known kinships (cups → honeycomb → maze; never cups → veins). The place pushes: dim light makes figures smaller and wider apart; hunters raise relief; a larger body keeps its figure width, so it carries more figures, not larger ones.

## Generation and play

Everything above happens **while a world is made**. At the end each kind's pattern is **settled**: its numbers are rounded to steps one could see, the shape rule is applied, and what is left is a plain picture of the same make as the skins of today (how light, which way it leans, a tone, where it is open). Two kinds whose settled numbers are alike share one picture. In play nothing of the framework runs: the engine has pictures and uses them as it does now. Nothing is kept that play does not show.

## What this asks of the other lines

- **Nothing must change now.** Barks and skins stay as they are until this is proven on the sea.
- **Land lab:** a `Member` would carry a pattern for bark and one for leaf. Bark falls under buckling (furrows, plates, peeling), with laying-on for rings. If you add bark kinds meanwhile, go on; they will be read in as points of this space.
- **Both labs:** descent of patterns is one function taking the parent's numbers and the place. Call it where a child is made; do not write another.
- **Renderer:** the pictures of a world become a list made at its generation instead of a fixed set. The slot in the shader stays one texture array.

## Open, and said plainly

- Colour is not part of this yet; only form. Colour should follow light (see research/life-unlike-ours.md).
- The pictures are flat tiles laid on the body by the grower. Patterns that must know the whole body at once (one eye-spot, a stripe down the back) are not covered.
- Not yet measured on a real world: how many different pictures it ends up with.

## What is built

`pattern.rs`: `Pattern` (what a line inherits), `child` (descent in a place), `settle` (fit to a part: plain, rings or figures; rounded to what can be seen), `bake` (the picture, of the make of the sea's skins), `of_skin` (the 29 hand-made sea skins as points of this space). A sheet of all eleven ways on parts from a thread to a trunk: `cargo run --release --example patterns -- patterns.ppm`.

Measured: about 5 ms a picture. After 60 generations relief stands at 0.77 where a line is hunted and 0.22 where it is not. 1,000 kinds on three parts each, 3,000 parts, need about 1,500 pictures.

Weak points, said plainly:

- **How many pictures:** about 1,500 in that test, some 100 MB, which a graphics card holds easily; a real world has fewer kinds than the test. Memory is not the limit. The limit is that the engine gives the card its skins as one stack, which holds 256 pictures unless more is asked for (most cards allow 2,048); beyond that, several stacks. That is wiring, and no reason to round more coarsely.
- The ways are simpler than the hand-made skins. Packing, branching, buckling and waves look right. **Laying on at a rim is weak**: ribs drown the growth lines. Hand-made shells are better for now.
- Waves are the first stage of the real process (a sum of waves of one length, then all-or-nothing), not the process run to its end. It gives the right kinds of figure at a five-hundredth of the cost.
- `of_skin` maps by kinship of making, not by likeness: a baked picture is not yet a stand-in for the hand-made one.
- Not done: the labs calling `child`; the grower telling `settle` its parts; the renderer taking a world's own list of pictures; bark and leaves of the land.
