# Making it fast

27 December 2026. What was read about optimising, what was tried here, and
what came of it. Before each change it is measured, and after it again.

## The rules that follow

1. **Measure first.** Nobody guesses rightly where the time goes. Below, the
   slowest thing in every picture was a volcano beyond the horizon.
2. **Do not do it at all**, before doing it faster. Whole lumps of rock with no
   wall near are passed over (79% of them); a thing known to be the same for a
   second is kept for a second.
3. **The same result, to the last bit.** The world of a seed may not change by
   being made faster. A quicker way is tested against the slow one.
4. **Look at the worst picture, not at the average.** Players notice the one
   that comes late: so the 99th in a hundred is measured beside the middle one.
5. **What a picture waits for** may not grow. What can take longer goes on a
   thread, or a little of it into every picture.
6. **Write down what did not help**, so that nobody tries it again.

## Measured on 27 December 2026

On two slow cores, without a graphics card. In milliseconds.

| What | Before | After | By |
|---|---|---|---|
| Tiles of a deep cave, a dozen of them | 340 at worst | 105 | empty lumps passed over; noise without its slope; edges told from four corners |
| A tile with nothing in it | 130 | 3 | the same |
| What the shaders are told, each picture, on land | 1.74 | 0.10 | the nearest volcano kept for a second, storms for a moment |
| All the processor does for a picture, on land | 2.7 | 0.8 | the same, and new: hearing, in it |
| Noise where nobody asks for its slope | 36 ns | 24 ns | `noise::value`; 69 places |

**Tried, and not worth it:** optimising across crates (`lto = "fat"`, one unit):
the ground no faster, cave tiles 4%, twice as long to build.

## On the graphics card

Read, and held against what the engine does:

- Upload with `write_buffer`, few submissions, no new buffers in each picture,
  groups by how often they change: the advice of wgpu's own pages. Done so.
- `discard` in a shader keeps the card from throwing hidden points away early.
  Leaves need it; ground, rock and cave walls have none and may not get any.
- Positions apart from the rest of a corner's data, for passes that only want
  depth. **Not done**, and worth trying for the shadows.
- Bundles of draw calls help the processor and may hurt the card (says AMD);
  there are too few calls here for them to matter.
- Shaders made while playing are the commonest cause of a stutter. Ours are
  all made before the first picture. Any new one must be too.
- A pattern with no loop in it: Direct3D's compiler unrolls loops, and one kept it
  busy for hours. Written out since.

**Owed:** all of this was measured without a real card. The benchmark of the
owner's computer has the last word on the caves, the snow and the ice.

## Tools

`TC_TIMES=1` with any `dev waters --of ...` view: what each part of a picture
costs the processor there. Examples `pace` (ground) and `tiles` (caves).
`cargo test how_long_noise -- --ignored --nocapture`. For which line of code it is:
`valgrind --tool=callgrind --toggle-collect='*Planet*::hew'` on an example.
In the game: the panel, and the benchmark.

## Sources

wgpu, *Dos and Don'ts*. AMD, *RDNA Performance Guide*. NVIDIA, *Analysing
Stutter* and *Stutter Avoidance* (2015). Epic, *Game engines and shader
stuttering* (2025). Nethercote and others, *The Rust Performance Book*. Lindell
and others, *BACON* (2021), on passing over empty lumps of a distance field.

## The length of a program (28 December 2026)

- A function called in two places is in the program twice, with all that it calls.
  Count the steps: translate the drawing code to HLSL (`naga`), compile it with
  `dxc -Fc`, and look at how long the listing is. The air was called at two places
  in the ground's program and made up two fifths of it.
- What a program can never need where it is used should not be in it. Give a
  function a constant word (`caves: bool`), and the compiler leaves out the rest.
- One `discard` anywhere, and the card can no longer leave out early what is
  hidden. Keep it out of the program for solid ground.
- Whole-number sums on signed numbers with several returns can stop the software
  driver of Windows altogether. Try new drawing code there before it is merged:
  the branch `windows-lab` does it.

