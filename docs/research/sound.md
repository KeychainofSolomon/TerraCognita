# What a world sounds like

27 December 2026. Read up for `sound.rs`, and how it is made.

No sound is recorded and none is laid down at a place. The world is asked what
happens around the ears, and that is heard. So whatever is added to it later and lets water
fall, stands in the wind or walks is heard without anyone seeing to it.

## The laws

| What | Law | From |
|---|---|---|
| Speed in air | 331 m/s and the root of the warmth | textbook; thunder and rooms go by it |
| A bubble's note | pressure and density over its radius; 1 mm in water rings at 3.3 kHz | Minnaert, 1933 |
| Water that falls, how loud | a hundred-millionth of the power it loses becomes sound (1.3 in 10⁸) | set so that a great waterfall (90 dB at 50 m) and a brook (50 dB at a few steps) both come out |
| Surf | the same, with the power of the waves by height squared and period | wave energy |
| Wind past a thing | sings at a fifth of the wind over its thickness | Strouhal, 1878 |
| Wind in leaves | some 16 dB for each doubling of the wind | near the sixth power |
| A room | rings by its volume over its wall and what that takes | Sabine, 1922 |
| A volcano | with the fourth power of its column's height, as what goes up does; steam alone only hisses near by | jets, and the usual law of plumes |
| Air between | takes high sounds first, by the square of their height | so far thunder rolls and near thunder cracks |

Owed to guesswork, and marked so in the code: how much of a wall's sound a
passage loses (8%), what feet sound like on eight kinds of ground, lava's grumble.

## How it is made

- `sound.rs`, first half: the laws. Second half: `Ensemble`, which makes
  48,000 samples a second of noise through bands, some hundred small bubbles
  and drops, rolls of thunder, and a room of four delays that feed each other.
  It costs 2 to 3% of one core with everything at once.
- `planet/ears.rs`: asks the world, two places in each picture, so that no
  picture waits. 0.06 ms in the middle, 0.2 at most, on a slow machine.
- **Lightning and thunder belong together.** Which storm cell flashes when is
  worked out with the dice of the shader, number for number (`dice.rs`), so
  a flash that is seen is heard, as late as it is far. How hard it rains there
  is read from a map on the graphics card for the picture and reckoned anew for
  the ear; at the edge of a storm the two may differ.
- `speaker.rs`: a thread of its own hands the samples to Windows.
- To the ear, loudness is squeezed: a brook must still be heard beside a gale.
- Under water all from the air is dull. Snow swallows. Where there is no air,
  as on the moons, there is no sound at all.

## Held against recordings (27 December 2026)

The owner brought thirteen recordings. They were measured (how much there is of each
pitch, how it swells, how alike the two ears are) and not taken over: no sample
of them is in the game. What they changed:

| Recording | It showed | So |
|---|---|---|
| Drops in a cave | one clear note, 1055 Hz, from the same place every 0.85 s | each place that drips has its own note and an even beat |
| Shallow river, great river, Niagara | loudest at 1000, 500 and 60 Hz; the great river bright, Niagara dark | bubbles grow by the fall and hardly by the depth |
| Wind in a desert, soft wind | one note, some 100 Hz wide, that wanders between 340 and 930 Hz; gusts | it howls where it is bare; gusts lift loudness and height together |
| A storm | rain far darker than ours | less hiss |
| Kilauea | next to nothing over 300 Hz, a steady shudder. (From a film for falling asleep to: the sound may have been worked over.) | darker, steadier; the crackle of its skin is from the literature |
| The same three, by their flicker | in thirds of an octave each swells and sinks by itself, 4 ms (high) to 32 ms (low) long: strongly in a brook, hardly at all in Niagara | **running water is made of this alone** (`Texture`): 21 thirds, how loud and how much each flickers, from brook to river by power and to a fall by height. Bubbles by their formula, one by one, twittered, and are out: the owner heard it at once, and said to take the river itself for the example |
| Wading | a swash of a third of a second about 500 Hz | slower, darker steps in water |
| Waves on rock and pebbles | 9 to 14 s from swell to swell; rock dark, pebbles bright | not told apart yet |

Since then also: water comes from as wide as it is; high falls are deeper; what
the land hides sounds dull (Maekawa, 1968); falls are looked up by themselves
within 2.5 km, so that none is missed (`Rivers::falls_about`).

## Not done

Rocks that roll, what falls from the sky, creatures, voices, music;
the thunder of volcanoes; echoes in the open; waves on rock, sand and pebbles told apart.
It was checked by numbers and by pictures of its pitch over time, and not yet in
the game on Windows.
