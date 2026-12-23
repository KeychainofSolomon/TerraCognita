# Art direction

**Newer than the rest of this page (23 December 2026):** the owner chose a low-fidelity, soft and pale main look. See [research/soft-look.md](research/soft-look.md). Where the two differ, that page holds.

**Requirement:** the engine must be able to produce the mood described here, from ground level to orbit. It is tested from Phase 1 onwards, not added at the end.

This is drawn from a reference board of dark fantasy illustration: engraved cityscapes, woodcut and stippled prints, moonlit watercolour forests, and inked night scenes. The references are other artists' work. They guide mood and technique only; they are not stored here and are not to be copied.

## What the references share

| Quality | What the engine needs |
|---|---|
| Large dark shapes frame a lighter centre | Strong silhouettes; light behind things more than on them |
| Depth in flat steps, each paler and bluer | Mist in layers, not only an even haze |
| One small, warm or pale light in a dark scene | Mostly dark lighting; glow kept rare so that it matters |
| Three to five colours per picture | A palette per place and hour, applied to everything in view |
| Visible hand: hatching, stipple, dripped ink, paper grain | Marks made in the materials and lighting, following the surface |
| Dark ink lines around trees, stone and leaves | Outlines that thin with distance |
| Old, tall, organic forms | Twisted trees, steep rock, overgrown ground |

## The two-ink rule

Later references (a violet cave lit by a camp fire, a black-green forest under an amber moon, a teal glade with golden lights) differ in colour and share one construction. That construction, not any one of their colours, is what the engine follows:

1. **Black is the largest area.** Shade is not a darker version of the colour; much of it is simply black.
2. **One dark colour fills the rest of the shade.**
3. **A single accent, opposite to it, is kept for what is lit**: fire, moon, glow. It is scarce.
4. **Grain lies over everything**, as on paper or a print.

Any pair of colours can fill the rule, so palettes are pairs: main colour and accent. In the engine a look is such a pair plus the numbers for black, contrast, mist and grain (`crates/render/src/look.rs`).

What a colour grade cannot give, and what those pictures also depend on: drawn lines and flat areas of tone (the second half of the style experiment), and lights inside the scene such as fires and glowing plants (they come with flora and settlements).

## The ground rule

Everything that lies or grows on the ground follows four rules. They are built into one routine, so that no kind of ground can break them by accident.

1. **Nothing is chosen, everything has an amount.** A cover is never "here or not" by a rule. Its amount rises and falls smoothly with climate and terrain. Only the terrain itself (a coast, a cliff) draws a sharp line.
2. **From near, patches; from far, a share.** Close up, a cover takes ground in ragged patches. Where its patches would be smaller than a square of the picture, its share is mixed in.
3. **Patterns have a true size.** A crown is four metres, not "some squares". A pattern melts into its average colour before its figures become smaller than the squares. Nothing scales with distance without end.
4. **Squares are a share of the picture.** So many to its height, on any screen and with any retro look.

Single squares of another colour are used sparingly and in lumps: strewn evenly, they read as static.

## Two families of technique

1. **Engraving and print:** black and one or two colours, hatching and dots carry the shading.
2. **Ink and watercolour:** soft washes of colour, dark outlines, paper texture.

Both can share one system: a wash of palette colour, a layer of marks, and a layer of lines, each adjustable. Pure engraving is no wash and strong marks; watercolour is the reverse.

## Palettes

The first specification named greens, black, turquoise and burgundy. The references are wider, so a single global palette is not enough. Palettes belong to climate, season and hour:

| Palette | Main colours | Accent |
|---|---|---|
| Deep forest | Black-green, moss, teal | Turquoise glow |
| Violet dusk | Plum, indigo, blue-green | Pale gold |
| Moonlit | Blue-black, slate, grey-green | White moon |
| Autumn | Rust, crimson, brown | Pale mist blue |
| Underworld | Black, burnt umber, dried-blood red | Cold white-green |
| Engraving | Black, bone white | None, or one colour |

## Hard problems

- **Marks that hold still.** Marks fixed to the screen seem to slide over the world; marks fixed to the ground become dense noise far away. They must be tied to surfaces and change scale without visible jumps.
- **From orbit.** Trees become forests and then patches of colour. Marks must be redrawn for each scale: hachures for mountains, stipple for forest, as on an engraved map.
- **Dark but readable.** The player must still see where to walk.

## How it is tested

At the end of Phase 1, a fixed set of views (ground, hillside, 10 km, orbit) is drawn in at least two palettes and one engraving style, and a camera flight between them is checked for flicker and sliding marks. The same views are repeated in every later phase.
