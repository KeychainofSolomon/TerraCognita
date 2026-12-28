# Painted squares: the look of the ground

The owner, 26 December 2026: "it it just me or does the terrain texture feel off. does it match our overall vibe?" Then, with eight pictures: "initially my idea was this. leaning a bit more ff9. can you look into how the shadows and lighting in ff9 vibe are accomplished. and also the 'texture' feel", and: "basically, a hybrid between the two". The two are Queen's Domain (2026) and Final Fantasy IX (PlayStation, 2000).

This replaces point 7 of [soft-look.md](soft-look.md) ("smooth, blurred ground instead of squares"). A first try blurred the squares; it was thrown away before anyone saw it.

## How it was done then

| | Final Fantasy IX | Queen's Domain |
|---|---|---|
| Light on figures | None. The colour in the texture is what one sees; light and shade are painted into it | Real light: a torch cuts through the dark |
| Light on scenery | A colour baked into every face, which tints its texture. That is where its shadows come from | Real light, seen through filters that imitate old consoles |
| Water, glows | See-through faces laid over the rest, some of them added on top | |
| Textures | Few colours each, from a small palette; hard squares | The same, on far finer shapes than a PlayStation could draw |
| The picture | 320 x 240, with five bits to a colour and an ordered pattern of dots | Low, with dots |

Sources: [what the game's files hold](https://github.com/LexouDuck/FF9rip); [the PlayStation's colours and palettes](https://martink-rsa.github.io/bitmapped/presets/ps1); [a review that names the engine and the filters](https://www.noobfeed.com/reviews/queens-domain-review).

Seen in the owner's own pictures, and not read anywhere: a soft dark smudge under each figure's feet.

## Measured from the owner's pictures

Brightness from 0 to 100. "Fine" is how much it varies from spot to spot.

| | Darkest, middle, lightest | Fine | Spread of colours |
|---|---|---|---|
| Queen's Domain, ground by the skeleton | 29, 51, 72 | 5.5 | 7.8 |
| Final Fantasy IX, floor before the plant | 11, 26, 51 | 5.2 | 9.2 |
| Final Fantasy IX, castle floor | 25, 45, 62 | 7.0 | 8.1 |
| Ours before, grassland | 26, 32, 44 | 3.0 | 5.8 |
| Ours before, stony desert | 31, 36, 45 | 1.3 | 1.9 |
| Ours before, dunes | 56, 62, 69 | 0.9 | 2.0 |

- **The dark is not the same colour made darker.** It leans to teal and blue; the light leans to green and to warm.
- **No square is alone.** Neighbours make up strokes, lumps, cracks and roots. Ours had one random shade to a square, which reads as static.
- **Squares have a true size.** Close by they are large, far off they are grain. Ours grew with distance and were as large on the horizon as at one's feet.

## What we take

1. **Squares of a true size**, 13 cm, with hard edges (`dab_at` in `planet.wgsl`). Every question about the ground is asked for the middle of a square. Where they would be smaller than a pixel they double, mixed square by square, so that no line shows.
2. **A hand that paints them**: strokes that lean one way here and another there, lumps, cracks with a lit edge, and a little that is each square's own.
3. **Six tones to a colour** (`painted`), from a cool dark to a warm light, and a drift between rust and moss, or rust and slate where it is dry.
4. **Pools of light and shade** many metres wide (`pooled`): smooth, and coloured. The real sun, shadows and lamps stay as they are and lie over it. That half is Queen's Domain's.
5. **Dots** come from the look Crunch, which has them already.
