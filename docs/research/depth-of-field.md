# Research: depth of field, as the eye has it

Looked up and reckoned on 24 December 2026 by the planetary line. Nothing here is built.

**Asked by the owner:** "we're missing some sense of depth of field i think in-engine", then: "i want some gentle depth of field like how it is irl, not too sloppy and overreliant on bloom effects, look into how that's accomplished as i dont want to compromise our game's visual aesthetic".

## The answer in short

1. **The eye's blur is one formula.** The angle over which a point is smeared is the width of the pupil times the difference between where the eye is focused and where the point is, both counted as one over the distance in metres. Nothing else enters. (Reckoned from the thin lens; the sources below give the same for cameras.)
2. **It is small, and it is all near.** With a pupil of 4 mm, looking at the horizon, a thing 10 m away is smeared by 1.4 minutes of arc, which is about what the eye can tell at all. Only what is within a metre or two of the face is visibly soft. Looking at something at arm's length, the whole far world is soft, and equally so from 10 m to the horizon: far blur has an upper bound, near blur has none.
3. **So real depth of field tells nothing about a landscape.** A mountain 5 km off and one 50 km off are equally sharp. It separates what is at hand from the rest. What tells distance in a landscape is air (paler, bluer, flatter with distance), shadow, and things growing smaller and closer together. Those are other work: the lighting line's shadows and mist, and detail that reaches far (`docs/game-plan.md`, 11.4a).
4. **Under the Crunch filter it is smaller still.** Crunch draws 360 lines over 60 degrees: one of its pixels is 10 minutes of arc. A true eye's blur reaches one such pixel only for things nearer than about 1.4 m when one looks far, and comes to about 2 pixels for the far world when one looks at something 0.7 m away. That is why it can be gentle and true at once: most of the time it does nothing.

## Numbers

Blur as an angle = pupil width * |1 / focus distance - 1 / distance|.

| Pupil 4 mm, eye focused at | Thing at | Blur | In Crunch pixels | In pixels of a 1080-line picture |
|---|---|---|---|---|
| the horizon | 10 m | 1.4 arcmin | 0.14 | 0.4 |
| the horizon | 3 m | 4.6 arcmin | 0.5 | 1.4 |
| the horizon | 1 m | 14 arcmin | 1.4 | 4 |
| the horizon | 0.4 m | 34 arcmin | 3.4 | 10 |
| 2 m | the horizon | 6.9 arcmin | 0.7 | 2 |
| 0.7 m | the horizon | 20 arcmin | 2.0 | 6 |
| 0.7 m | 3 m | 15 arcmin | 1.5 | 4.5 |

The pupil is about 2 mm in sunlight and up to 8 mm in the dark, so all of this halves at noon and doubles at dusk. The engine already has an eye that opens in the dark and narrows in glare (`develop.wgsl`: `fs_eye`). The same number can be the pupil: then blur follows the light by the rule the eye follows, and no setting is needed for it.

## How it is done in a picture

Every method used in games works on the finished picture and its depths:

- For each pixel, the size of its blur is reckoned from its depth by the formula above.
- The picture is halved, and each pixel gathers colour from its neighbours within its own blur.
- Two faults are known and each has a known cure. A sharp thing in front must not bleed its colour into the soft ground behind it: a neighbour that is nearer and sharp is not gathered. A soft thing in front must spread over the sharp ground behind it: near blur is widened before gathering.
- What is in front of the focus and what is behind it are kept apart, since they fail differently.

What makes depth of field look cheap, and what is left out here on purpose:

- **Bright discs** where lights are out of focus (the lens look, "bokeh"). An eye in daylight does not show them. A plain soft gather, no shapes.
- **Large blur.** A cap of a few pixels. Film-like blur of tens of pixels is a lens of 50 mm wide open, not an eye.
- **Blur that pumps** as the middle of the picture crosses an edge. The eye takes about a third of a second to a second to refocus; the focus distance is eased over that time.
- **Glow.** This has nothing to do with bloom and adds no light.

## Where it would sit, and what it would cost

- **Order:** after the scene is drawn in its true range of light, before glow and the fitting to the screen (blur must be of light, not of fitted colour), and before the retro filter shrinks the picture, so that the filter's pixels and dots stay hard. Depth of field softens the world, never the look.
- **Focus:** the depth at the middle of the picture, eased over time. Later, whatever is held or aimed at.
- **Cost:** half a picture, one pass of some eight to twelve looks, one more to lay it back. Small beside the sky. Not measured.
- **Files:** `develop.rs`, `develop.wgsl`, `target.rs` (the depth must be readable there). The astronomical line's.

## What would do more for depth, in this look

In order of effect, by judgment and not measured:

1. Shadows and mist (written, on the lighting branch, not joined).
2. Detail that reaches far (planned, not begun).
3. Air: far ground paler and flatter than now.
4. Under the one-bit and line looks, lines that thin with distance: the drawn picture's own way of saying "far", as an illustrator does it.
5. Depth of field as above: the last of these, and the only one that says "this is at hand".

## Sources

- Demers, "Depth of Field: A Survey of Techniques", GPU Gems (2004): https://developer.nvidia.com/gpugems/gpugems/part-iv-image-processing/chapter-23-depth-field-survey-techniques
- Hammon, "Practical Post-Process Depth of Field", GPU Gems 3 (2007): https://developer.nvidia.com/gpugems/gpugems3/part-iv-image-effects/chapter-28-practical-post-process-depth-field
- FidelityFX Depth of Field, manual: https://gpuopen.com/manuals/fidelityfx_sdk/techniques/depth-of-field/
- Sprague and others, on the blur the eye meets in daily life and what it tells of depth (2016): https://pmc.ncbi.nlm.nih.gov/articles/PMC5015925
- The eye's numbers (pupil widths, what blur is just seen) are from general knowledge and were not looked up one by one; the table is reckoned from the formula.
