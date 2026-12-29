# Light, dark, water and air in a cave

What was built on the page "The beast cave", why, and what is not proven.
What of it is in the game stands in `docs/cave-checklist.md`. The page has its own drawing code; the rules
(vapour, wicklings, lonely rocks, legs) are in the engine.

## One rule for all things
- Every light goes through one function for rock, bodies, mushrooms, litter and
  hives. There is no light that comes from nowhere: where nothing shines it is
  black. Nooks get less of what comes from all round.
- Each light has its own shadow, and lights add up. So a shadow of the lantern
  is filled where the day reaches it.
- The lantern hangs in the cave, not on the camera. The camera has no say in
  where it is or in which lamps throw shadows.

## Shadows
- Rock and bodies are drawn as seen from the flame (1536 dots to a side). An
  edge is sharp where a thing touches the ground and loosens with the way.
- Seven of the glowing lamps throw shadows too, but by a coarse field and by
  balls for bodies: softer and less exact than the lantern's.
- The hole in the ceiling is a sun (sharp) and a sky as wide as the hole
  (soft). The ground under it throws green light back up.

## Water
- Light bends at the surface, and is swallowed by the metre: red first.
- From below: a round window with the whole cave in it, and past its rim a
  mirror of the ground. Shadows bend at the surface as well.
- The same 14 waves make the net of light, the mirror and the bending.
- The net has no edge and no least light: it sinks into the dark by the root of
  the light (de Vries-Rose). Glow worms and shining mushrooms make it too; the
  worms' net is guessed from three samples, not summed over all of them.

## Air
- `vapour.rs`: mist, steam, breath and wet rock out of how much water air holds
  (Magnus) and what falls out when two airs meet.
- Warmth of water and rock and the dampness for each country are guesses.

## Wicklings (`beast/delver/wickling.rs`)
- One hive to about each kilometre; tested: 974 m on average.
- Warm gold in peace. At war those that come to take burn blood orange, those
  that hold burn green.
- Whoever sees a queen goes for her before all others; she bites back. If a
  hunter takes her the hive raises another in a minute and a half; if foes do,
  the hive is theirs and grows a duke.
- Signals, dances, rest, alarm that runs on, scent roads, war, queen, duke.
- Weak: a road is made once and only renewed, not found by the gnats
  themselves. Wars happen only in a hall that somebody looks at.

## Not checked
- How fast the page runs on a real graphics card. It was only drawn by the
  processor here. If it is slow it takes fewer dots by itself.

## The torch, the corners, and fire seen from under water

- **Dark arcs and the band at the foot of the wall** were not a fault in the cave's shape. The rule that darkens corners asked along the direction of each flat face, so its answer jumped from one face to the next. It now asks along the direction of the rock as a whole, at five growing distances. One rule, for all rock.
- **Torch** (on when the page opens): orange light that breathes, trembles and sometimes ducks; redder when low. The light's place moves a few centimetres, so shadows tremble too. It is stuck in the floor, or stands on a small float over water. The white lantern is still there as a second button.
- **Fire seen from below**: each line of sight is bent at the surface as it is for the rock overhead, and then asked whether it goes through the flame, the stick, or the glow around it. The waves tear the flame into a broken path by themselves; nothing is painted on. Rock in between hides it. The Wicklings' lights are in the picture of what is overhead.
- Not there: sparks and falling drops seen from below; sound of any kind; no speed measured on a real graphics card. All of this is on the page only, not in the game.
- **From above the same**: the water's image of the torch or lantern was a painted glint. It is now the ray thrown back and put to the same question, so above and below answer to one rule. The lantern can be seen as a small lamp.

## A wormhole (a switch, off when the page opens)

- **The space**: Ellis, 1973. ds² = −dt² + dl² + (a² + l²)·(sphere). a is half the throat's width, 0.55 m here; l is the way to the throat, below zero on the other side.
- **The light** goes the straightest way there is. A ray that would pass the middle at h sweeps in all ∫ h dl / √((l²+a²)(l²+a²−h²)). Nearer than a it falls through; farther off it stays on this side, bent; just at a it circles, and there all of the cave is seen again and again in thin rings.
- **Checked** in `geo.py`: the page's twelve steps against a light path followed step by step, and against the closed form (a whole elliptic integral). They differ by less than 1 part in 1000.
- Two mouths in one cave, each the other's back door. Water mirrors them. The torch's light falls through: what meets one mouth's disc comes out of the other.
- **The two sides are sewn turned over along the level line from mouth to mouth.** Like to like came out mirrored; point to opposite point came out upside down. This way up stays up and left stays left, and along that line one goes straight on.
- **The rim**: a dot of the picture is a narrow beam, not one ray (James, von Tunzelmann, Franklin and Thorne 2015 render that way). Near the edge a beam fans out over the whole cave, so its colour is the mean of five rays over the fan. The endless repeats melt together; the circle itself is exact.
- **Water** is met by bent rays as by straight ones: the ray stops at the surface, part is thrown back, part goes in, bent and soaked up. The first version went through to the bed and showed a brown disc from above.
- **Small lights** are laid on in layers, those behind a mouth before it, so that it bends them. The flame no longer leaves its stick.
- **Mouth within mouth**: each mouth has two cubes, one shown and one being made, so each round holds the other mouth as it was a round before, and so on without end. Each is about a tenth as wide as the last with the mouths 1.9 m apart, so about three can be told apart.
- **Not true to it**: the bend is faded to nothing between 4.2 and 6 half-widths, where it is under 3 degrees. Where two mouths lie near, each bends as if alone. What comes out of the far mouth is spread evenly to all sides. Shadows and light on the walls near a mouth are not bent. Each frame renews both cubes, or one by turns if the machine lags; on a slow one a third of a cube, and then seams can show where the torch flickers; each mouth deeper lags one round more. Bodies on the screen are found along the bent ray in the live picture, so these do not lag.
- An Ellis wormhole has no weight and pulls nothing at rest, so gravity stays as it was. Creatures neither go through it nor go round it. Not measured on a real graphics card.
- **Tested with animals behind it.** With eye, mouth and animal in one line the animal is a whole ring round the mouth. Theory puts the ring 127.9 dots from the middle, the picture 129; a second animal, 126.1 and 130. Before this the bent ray set out from the wrong point, and rings of near things were up to 6 parts in 100 too wide; now under 1.
- "Line up an animal" keeps the eye in line with one as it walks.

## The gate it stands in

- **Whose it is**: the ancient builders'. Shape from their great ring (`built.rs`), order from `builders-order.md`, signs from `tongue.rs`, all on `main` and only read here: dark stone in stones and slabs that reach further out one over the other, a chain half a metre high at the foot, the name of where it leads over it, a saying along the ring, all else plain. Where the stone is gone its frame of black crystal shows.
- **What it says is true.** Over it: what the place behind is (ruin cave, lake cave, fire cave, ice cave, mushroom forest, or cave). Along the ring: *within, light turns; far off a gate is*. On both faces. No new word or rule was needed.
- **The bending stays in the gate.** The opening is 2.5 times as wide as the throat. The bend is that of Ellis up to 1.5 half-widths and has died away at 2.44, just inside the stone; and what is bent is seen through the opening only, from whatever side. So what stands behind is a ring only within the gate.
- **As grand as the cave lets it be**: six sizes, the largest that finds two places to stand is taken. In water it stands on piers.
- **Not done**: animals walk through the stone, as the cave's own knowledge of what is solid does not hold it. The frame is not bent by its own mouth, and is not seen from inside its own mouth. It is on the page only; the piece should go to `built.rs`, which is another line's file.

### Which way up a gate joins (decided by the owner, 27 December 2026)

- **The gate finds out for itself which way it is.** It asks gravity at each of its two ends and joins them so that down meets down. Nobody sets it by hand.
- **On the ground of a world or moon it is therefore upright**, unless there is a stated reason for it not to be. Only the exception is told.
- **Where nothing pulls**, it goes straight on from every side (`Join::turned` in `gate.rs`).
- So it is one rule and not two kinds: with a down at both ends, `Join::level`, along the line through the frame; each end by its own down, so a gate on a moon and one on the world each stand upright where they are.
- This takes the place of the choice of 25 December in `docs/portals.md` ("turned about, as in a glass ball", for every gate). That page has a line about it; `gate.rs` belongs to another line and is not changed.
- Open: an end that hangs where nothing pulls, joined to one on the ground. Proposed: the end on the ground decides, and the other takes its up from it.
- On the page both gates already join upright, but by a fixed rule; the asking of gravity is not built.
