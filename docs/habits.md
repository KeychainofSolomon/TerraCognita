# Habits: who eats whom, when, and with what

How the creatures live. Code: `crates/worldgen/src/lives.rs` and `lives/`.
Everything here is a rule or a row of a table (`lives/table.rs`); no creature
has a script of its own.

## Guilds

Ecologists group animals by how they get their food, not by whom they descend
from. "Predator" and "prey" are not kinds of animal: most are both.

| Here | Their word | Who |
| --- | --- | --- |
| Apex | apex predator | white-tailed eagle |
| Hunter | mesopredator: hunts, and is hunted | lizardfolk, kestrel, goshawk, tawny owl |
| Scavenger | scavenger | roc, condor |
| Opportunist | omnivore | human, jackdaw, herring gull |
| Gleaner | invertivore: picks up what crawls | cliff squatter, rollback, starling |
| Fisher | piscivore | grey heron |
| Grazer | grazer: what grows on ground and in water | bog horse, mallard, greylag goose |
| Browser | browser: leaves and twigs | horned beast, silverleap |

(The table in `lives/table.rs` decides; a test holds that no row is empty.)

## What follows from it

- **How much it must eat** comes from its weight (Nagy, 1999: free-living
  animals; cold blood needs a small part of what warm blood does), **how fast it
  is** from its weight (Hirt and others, 2017), **what is worth hunting** from
  its weight and guild (Carbone and others, 1999).
- **Whether a hunt can be won** is reckoned (`takes`): can it be caught, can it
  be held, what does it defend itself with. Nobody is "the prey of" somebody by
  decree. The roc therefore takes people, and people hunt the roc in bands.
- **A day** (`lives/day.rs`) is lived by need: sleep, bask, drink, feed, search
  for the dead, lie in wait, stalk, chase, flee, hide, stand guard over young.
  Those with cold blood bask 5.3 hours a day where it is cool and 0.8 where it is
  hot. In a month all nineteen live, and 64 of 254 hunts are won.

## Weapons and blows

Humans and lizardfolk (`lives/arms.rs`, `lives/fight.rs`): bare hands or claws,
flint knife, club, stone axe, thrusting spear, javelin, sling, bow.

- **Four directions**: left, right, from above, thrust. Drawn back while held,
  struck when let go; the longer drawn the harder, up to full force, and a fifth
  more if held on two seconds longer. Held on beyond that it only tires.
- **A guard** turns aside what comes at its side. Taken within the last two
  seconds it turns a blow aside whole, and the answer to it comes at once and
  with full force. Later it only softens. On the wrong side it does nothing.
- **A blow is work**: joules from the strength of the body, shared by the weight
  of arm and weapon, by where it lands on the swing, and by which end: a handle
  that hits does little. Heavy weapons are slow to draw and cost breath; on a
  world that pulls less they are quicker.
- **What is thrown** flies as a thing of its weight, with drag and wind: javelin
  16 m/s and 27 m, sling 31 m/s and 58 m, bow 43 m/s and 124 m.
- Cold blood in the cold draws and strikes slowly.

## In the first person

`crates/app/src/walker.rs` turns the mouse into directions; `beast/hands.rs`
builds the hands round what they hold; `render/src/figures.rs` draws them, by the
light, shadows, clouds and air that everything else has. Whole creatures
are drawn by `render/src/beasts.rs`; the two are to become one.

What is seen is what hits: hand and weapon stand where the fight says they are.
A blow that meets a trunk ends there. What is thrown sticks in the ground or in
bark and stays, the last twenty-four of them.

Walking (G): **X** takes up the weapon and puts it away, **C** the next weapon,
**N** human or lizardfolk. Mouse looks; left button held draws, let go strikes;
right button held guards. The way the mouse goes as one presses picks the side;
at rest, the side one steps to; else from above.

## The eleven birds

`beast/fowl.rs`. Built twice: the first were one bird in eleven coats, and the
owner said so. The second time each was put together against photographs, for its
stance, girth, neck, skull, beak, legs, tail, and what is drawn on which feather:
the grey shawl of a jackdaw, bars on a goshawk's breast and its white brow, the
faces of an owl's feathers, a drake's collar and the blue mirror in its wing, the
white panels of an Andean condor.

- Wings reach what was measured, to a hundredth. Weight and wing come from
  `lives/table.rs`.
- They lean into turns with the head held level, as the roc does.
- A bird preens: `Paint::clean` keeps old dirt and running colours off it. For
  every other creature it is 0, and all of them, the roc among them, came out dot
  for dot as they were.
- New for all: `strokes`, lines laid in a skin by hand, beside the spots.

## Weak points

- **Two sets of habits.** Those that walk the world live by `beast/nature.rs`,
  `range.rs` and `ways.rs`; the guilds, needs and days told here are reckoned
  and tested, and move nobody yet. They are to become one: the guild and the
  hunger from here, the ways of going from there.
- **Nobody can be struck.** One's own hands meet trunks and not yet the
  creatures that walk by.
- **The roc and the birds are not in the sky yet.** Insects, fish and small beasts are counted as food
  and not drawn.
- The weights and wings of jackdaw, tawny owl and condor are handbook figures
  from memory, and so are the sling and the bow. Hirt's and Carbone's formulas
  were not looked up again.
- The hands were seen only in pictures made without a graphics card, and nobody
  has yet played with them.
- The birds do not walk yet, and their folded wings do not open step by step.

## Sources

- Photographs: the articles on each of the eleven on Wikipedia, and Wikimedia
  Commons for birds on the wing. None is kept here.
- Directions, guards and answers: the help pages of Mortal Online 2.
- Spears thrown by trained throwers: Milks and others, 2019.
- Weights and wings: Pennycuick and others, 2013, table 1.
- Energy: Nagy, 1999. Speed: Hirt and others, 2017. Prey: Carbone and others,
  1999.
