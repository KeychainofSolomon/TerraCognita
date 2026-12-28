# Fourteen walls and falls, read for their shapes

28 December 2026, branch `boulders`. The owner, after a first page that only named the pieces: "did you analyze the 3d topology of the images i sent you?" It had not been done. Then: "you should do what you did for prior terrain enhancements for those, on the map level and on the boulder level", and "account for gravity and erosion systems going into them, rather then retroactively".

Read as `mountains-read.md` was. Sizes are by eye, from people, paths and trees in the pictures; angles are read off flat pictures. What the places are is guessed (`steep-rock.md`).

## Map level: the wall as a whole

| Picture | Profile, from the foot up | Plan | Sizes, against the wall's height H |
|---|---|---|---|
| Path under a wall | Apron of wood at 40 to 50 degrees; sheer wall; the ledge as a cut of 0.03 H; above it the wall leans out by 5 to 10 degrees | A convex buttress, its front turning by some 90 degrees within the picture | Upright corners every 0.1 to 0.2 H |
| Dark gorge | Two walls of 70 to 90 degrees facing each other; ribs climbing slantwise | Zigzag: spurs from both sides cover each other | Spurs 0.3 to 0.5 H apart |
| Slot fall in a table land | Level top with a square edge; 85 to 90 degrees for 0.6 to 0.7 H; green fans below at 35 to 40 | A corner cut back into the edge, about as deep as wide | Upright pillars 0.05 to 0.15 H wide |
| Sandstone wall with cloud | Two or three tiers of cliff, each 0.1 to 0.25 H, wooded slopes of 35 to 45 between | Headlands with square corners, bays between them 1 to 3 H wide | Tiers keep one height all round |
| Falls one walks behind | The wall leans out over a hollow as deep as 0.2 to 0.3 H; the pool is round | A half bowl | Hollow 0.4 to 0.6 H high |
| Tufa from above | Steps of 0.2 to 1 H with a lake behind each; the front bulges out | Barriers across the valley, bowed downstream | Falls 0.05 to 0.2 H apart, 20 or more side by side |

## Boulder level

| What | Sizes and shape |
|---|---|
| The ledge | 2 to 3 m deep, 2.5 to 4 m to its roof; its floor nearly level, its edge broken in steps of a bed's thickness |
| Beds beside it | Thin ones of 0.1 to 0.3 m in packs, thick ones of 1 to 3 m between. The packs lie back by 0.3 to 1 m, the thick ones stand out |
| Under a roof | It rises in steps, each a bed that broke off: 0.3 to 1 m up and as much out |
| Blocks at a foot | Many of 0.5 to 2 m, few of 3 to 6; edges sharp where they fell lately, round and mossy where they lie in water |
| Cave of a stream | Scoops of 0.05 to 0.3 m all over, sharp rims between; round in section, wider than high |
| Shaft | Two joints that meet at a right angle make its corner; beds show as level lines all round |

## What was measured

Which way the lines of each picture run, counted over the part that is rock: against an even share (1.0).

| | Level, within 12 degrees | Upright, within 20 | Between, 25 to 60 |
|---|---|---|---|
| Path under a wall | 0.8 | 1.5 | 0.9 |
| Dark gorge | 0.7 | 1.2 | 1.0 |
| Shaft | 1.4 | 1.1 | 0.8 |
| Slot fall | 0.5 | 1.8 | 0.8 |
| Wall behind the first fall | 0.8 | 1.9 | 0.7 |
| Sandstone wall | 1.7 | 0.7 | 0.9 |
| Iceland | 0.3 | 2.4 | 0.6 |
| **Ours before, four walls** | 1.1 to 1.6 | **0.6 to 0.9** | 0.9 to 1.2 |

The same weakness as last time: plants, water and shadow are counted with the rock.

**So:** the rock in the pictures is ruled by upright lines, or by level ones, and little lies between. Ours had no upright lines at all, and everything between.

## Two faults that this found

1. `rock::worn`, which makes steps of hard and soft beds, let the step go "where the ground is as steep already". So the steepest ground was the smoothest. Now what has fallen does not lie on ground steeper than it rests at, the step is nearly all wall, and there is room for it.
2. The ground knew no upright cracks. `joints.rs` gives them: three sets of planes, at 460, 150, 48 and 16 m.

## How gravity and erosion go in, and not over it

- How far a crack has opened, and so how deep a gully lies along it: `erosion::opens`, by rain, frost and hardness.
- How far blocks stand before one another and how steep their fronts are: by the rock's hardness and the world's pull. On a light world they stand taller.
- The cracks come before the beds are worn, so ledges run level round every buttress.
- Ledges, noses and tongues in cliffs are laid into the block before `hewn.rs` lets weather and weight at it. What does not hold falls.

## Costs

0.9 of 9.5 millionths of a second for a point of steep ground (one core of the workshop's machine, two other programs running).

## Weak points

- Seen from the ground the great humps under the buttresses are still round. The crests come from noise and know no hard bed.
- The planes stand on the planet's own axes, bent by noise. They do not yet follow a mountain belt.
- Not looked at: moons, the sea floor, a world of another pull.
