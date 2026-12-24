# Patterns: one framework for the surfaces of living things

**Status on 24 December 2026: plan, being built on the branch `ocean` in `crates/worldgen/src/pattern.rs`.** Written first so that the other lines know what is coming and need not wait or build the same thing. Asked for as: "build the framework which will allow what we've been doing so far to be automated on the engine level: mathematically sound texture patterns suited to the lifeform's shape, informed by evolutionary principles", with the limit that in play nothing evolves, so nothing may be reckoned then that would not change what is seen.

## What it replaces

So far every surface was written by hand: three barks on land, 29 skins in the sea, each its own routine. That does not carry over to kinds that a lab brings forth by itself. The framework makes a surface from **a short list of numbers that a line inherits**, so any kind, of any kingdom, gets one without anyone writing a routine.

## The three parts

**1. A pattern is one of six ways a surface is made, plus a few numbers.** The six are the ones living surfaces are really made by; the hand-written skins and barks each fall under one:

| Way | The mathematics | Makes | Covers so far |
|---|---|---|---|
| **Spots and stripes** | Two substances, one spreading faster, set each other off (reaction and diffusion). Leaves waves of one fixed width | Spots, stripes, mazes; coat patterns | brain coral, pigment |
| **Packing** | Units bud where there is room, each keeping its neighbours off | Cups, scales, warts, honeycomb, plates | most corals, stars, cucumbers |
| **Laying on at a rim** | A growing edge adds layer on layer | Growth lines, ribs, flared scales; tree rings | shells, scutes; bark in part |
| **Branching** | Channels that grow towards what they drain or feed, and join | Veins, canals, nets | sea grass, sponges, sea fans |
| **Buckling** | A skin that grows faster than what it lies on must fold, or split | Ruffles, wrinkles, furrows and plates | kelp blades; **bark** |
| **Segments** | The same piece again and again along an axis | Rings, joints, lattices | worm tubes, bamboo coral, glass sponge |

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
- Not yet measured: how many different pictures a world ends up with, and what that costs in memory.
