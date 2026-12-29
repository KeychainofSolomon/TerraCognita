# Ice: what one sees in it, on it and from under it

## What it was read from

Photographs of clear lake ice (Lake Baikal, looked at from standing height and
straight down) and of divers under lake and sea ice, looking up. Measured
numbers for how much light ice and snow let through:

- Lake ice, four layers: 18.8 per metre for snow, 6 for white ice, 3.5 for
  slush, 2.1 for clear ice (Journal of Glaciology, cambridge.org, product
  10DE35E5BCC5546A17E561790D8608B9).
- Lakes of the north, 2026, the middle of many: 8.96 for snow, 4.35 for white
  ice, 0.79 for clear ice (Geophysical Research Letters,
  iris.unitn.it, Donini and others). These are the ones used.

What the pictures say:

| Seen | What makes it | Here |
|---|---|---|
| Clear ice is as dark as deep water | little is thrown back on the way | `under`, dimmed by `ICE_TAKES` twice: in and out |
| White lines on top, pale curtains under them | cracks are walls that go down through the ice | `ice_walls` |
| Plates of gas, one over the other like coins, in swarms | gas that rises from one spot and freezes in night by night | `ice_plate`, six deep |
| A haze of tiny beads, seen from close by | air that the water held | `ice_plate` at 12 and 6 cm |
| Wide milky bands beside thin white lines | cracks that lean far over | `leans` |
| Drifts with sharp edges, drawn out one way | wind | `drawn` in `ice_lies` |
| Milky places | air in the ice | `IceLies.milky` |
| From below: a blue-green glow, brighter over one's head | red is taken first; aslant the way is longer, and the face mirrors | `ice_from_below` |
| From below: dark patches | snow lies on the ice there | the same `ice_lies` as from above |
| From below: dark flat pools with sharp edges | air that rose and lies under the ice | `pools` |

## Is a hole darker than the ice round it?

From above, yes: water throws back some 6 in 100 of the light, ice half of it or
more. From below it depends on the angle. Straight up through it is the brightest
place, for nothing takes the light away. More than 49 degrees aside, smooth water
throws all light back: one sees the deep in it, and it is darker than the ice,
which has air in it and glows every way. Ice without air behaves as water does.
Ponds of melted snow on the ice let through 4 to 6 times as much as bare ice
(par.nsf.gov/biblio/10656384), and are bright patches from below.

All of it by the light there is: sun by its height and under clouds, moon, sky at
dusk, and by night the lamp that a diver carries.

## How a crack is found without stepping

Ice breaks straight. A crack is an upright plane in a cell of a grid, with
kinks, that runs out towards the cell's edge; nine grids of five sizes lie
across each other. If the line of sight goes in on one side of the plane and
comes out on the other, it met the wall, and the two distances say how far down.
One throw of the dice a crack, not a march through the ice.

(The first try took a line of equal value in a slow noise for a crack. It looked
like a small river, was wide where the noise was flat, and cost some ten times
as many throws.)

## Holes and gaps

Each plate of the ice has a chance of 7 in 100 to be gone (`GONE` in frost.rs,
`ICE_GONE` in planet.wgsl). What its shape follows:

- Floes broken by waves are angular, with straight sides (cir.nii.ac.jp,
  East Antarctic coast, 2019). Here: five sides.
- Their number by size goes with the power of about -2: four times as many of half
  the size (PMC9464514). Here: one plate to a cell, in grids of 64, 32, 16 and 8 m.
- Ice loaded from above cracks like a star first, with some 60 degrees between the
  rays, and round it after (tests on lake ice by Frankenstein, 1963). Here: rays that
  run out from each hole.
- Ice under pull opens in long slits. Here: one plate in three is drawn out.
- Half of the larger plates are not gone but cut loose, with a gap round them.

The same formula is asked by the picture and by whoever walks: what looks like a hole
is one. One sees how thick the ice is on its broken wall.

## What changed besides the picture

Ice on the sea was ground all the way down: whoever dived under it was put on
top. Now it is ground from above, and from below a lid (`Place.lid`).

## Weak points, and what was not checked

- The ice on the sea is 1.6 m thick everywhere; on lakes and rivers it is as
  thick as `frost.rs` says.
- There is no view from inside a lake or a river yet, so none from under their
  ice. The sea has it.
- Ice has no edge above the water. A plate that is loose does not move or tip.
- Beasts do not know of the holes yet.
- What swims under the ice is not seen through it from above.
- Drawn by a program and not by a graphics card: the time it costs is not known.
