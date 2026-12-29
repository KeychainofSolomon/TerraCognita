# The great fall, read and held against Earth

29 December, branch `boulders`. The owner asked: clips from several sides, the
shape of the land read in numbers, real falls beside it, and whether the land
round the fall supports its being there. Plain words; what was not checked is
said at the end.

## What it was held against

The Horseshoe Fall of Niagara: an edge of 670 m, 57 m high, some 2,400 m3/s
today (more before water was led off), a pool of about 35 m under it. A cap of
hard dolomite lies on soft shale; the shale is worn out from under it, the cap
breaks off, and the fall goes back up the river, leaving a gorge. Looked at:
pictures from the air, from the boat below, and from the bank at its edge.

Ours (`cargo run --release --example scan`): an edge of 389 m, 70 m high,
some 8,000 m3/s, so 21 m3/s over every metre of edge, where Niagara has 4 to 9.

## The shape, in numbers

| | Ours | Earth | Verdict |
|---|---|---|---|
| Rock | limestone above, mudstone below | hard cap on soft rock | right: this is why a fall can stand there |
| Edge from above | 102 m further up the river in the middle than at the banks | a horseshoe | right |
| Face | 75 to 88 degrees | upright, and hollow under the cap | steep enough; **no hollow under the cap** |
| Pool | 13 m into the bed, 19 m of water, 60 m long | about half as deep as the fall is high | too shallow: **now 29 m into the bed** |
| River above | 5 m deep, 6 m/s, 22 m/s over the edge | rapids for a kilometre above | smooth; no rapids |
| Below, 60 m on | walls of 65 to 120 m on both sides | a gorge as wide as the fall | right |
| Below, 200 m on | level land, no walls | the gorge goes on for kilometres | **no gorge**: the fall stands at a step in the land, with a bay of 100 m eaten into it |
| A second fall | one stands 1.2 km up the river, in a gorge 90 m deep | Niagara has rapids there | fine |

So the land does support the fall, as a river coming over the edge of a tableland
(the falls of Iguazu stand so). What it does not show is its past: a river of
that size has gone back kilometres, and that road should lie open below it as a
gorge. That is the largest thing lacking, and it is a matter of the river's
valley (`rivers.rs`, `eaten_back`), not of the water.

## What the pictures showed, and what was done

1. **Dark bars down the water** were shadows of trees and stones on the edge,
   black on the sheet. Light goes about among drops: a shadow on falling water
   is a pale one now.
2. **A pale wall along the top of the bank** beside the fall, seen from the
   side: not found out. Three guesses were tried and each changed nothing in
   the picture (the fall's body drawn between far strands; a film of water
   painted white; the sheet mirroring the sky). What is left: it is the cap of
   pale limestone itself, standing as a cliff over the dark mudstone, drawn
   without beds or shade from that far. The three changes stay, since each is
   right by itself.
3. **Green from top to bottom.** A thick sheet does stay green longer than a
   thin one (ours is thick), but its lower half was grey. What is all torn is
   white through and through now.
4. **Hardly any spray.** A cloud stands over a great fall, higher than the fall
   itself. For falls of great strength the spray now stands 1.4 times as high
   as the fall, wider and thicker; small falls are as they were.
5. **No foam below.** Under a fall it boils white, and foam goes down the
   river in lanes for some of the fall's breadths. Painted now, by the same
   lines that the spray is hung on.
6. **The whole river streaked white.** It was white wherever it was fast. Water
   breaks where it is as fast as a wave on it (Froude's number near 1): shallow
   and swift. A river 5 m deep at 5 m/s stays smooth. It asks that now.
7. **Torn water in pieces**: a kit of seven shapes cut by rule (scraps, ropes,
   a lump, a drop), up to 6,000 a fall, each going down its strand by the clock
   alone; at the foot drops and thin ropes are thrown up.

## Still lacking, in order of weight

- The gorge below (above).
- The hollow under the cap, with the water falling free before it. (A matter
  of hollows in rock: the caves are another line's.)
- Rapids above the edge, and the smooth green shoulder where the river bends
  over. From the bank above one sees the river end and nothing of the bend.
- From above, foam and river are nearly of one colour: the river is full of
  silt and pale. A silty river is brown (Iguazu in flood); ours is beige.
- Close by, the pieces of torn water are too coarse: metre-wide leaves.
- Blocks fallen from the cap at the foot of the walls beside the fall.
- The pale wall of point 2.
- A red line where the cliff's shadow ends on the water (seen from the foot).

## Rock formations beside it

Looked at again the same night: a tor of granite (stacked rounded blocks, loose
ones about its foot) and a group of spires. Both read as what they are. The
tor's blocks are too much alike, two balls on each other; a tor on Earth is
flat cakes of unequal size, split along level cracks. Not changed.

## Found on the way

- `every_river_falls_from_its_spring_to_the_sea` fails on this branch: 19,029
  places of 919,398 lie level without being in a lake (2.07 in 100; the test
  allows 2). Without the rivers that are older than their mountains it is 9,371,
  and the test passes. That work also changed the greatest river from 85,528 to
  56,399 m3/s and the longest from 5,545 to 4,094 km. Cause not found yet.
- `main` has gone on in the same places of the drawing code (how squares of
  paint are counted and laid, 10 places in `planet.wgsl`). Joining is a choice
  between two ways of laying paint, and the owner's to make. What was already
  worked out for the join lies in the notes of this line, not in the tree.

## Not checked

Anything on a real graphics card (the higher spray costs more steps of the
same count spread wider; the foam costs a loop of twelve for every dot of
river). The fall in flood and at low water. Night. Small falls after the
change to the pool.
