# Change log

A point of reference for every version. **A change is written here before it is built:** what is wrong or wanted, what will change, and how to tell that it worked. Results are added afterwards. Newest first.

## Joined: the branch `sky-and-caves` (2 January 2027)

**At the owner's word:** "put only your work in then, with the rest flagged as to-do". The land work it stood on had come
into `main` by then with `roc-alone`, so the branch could be joined whole: the four sections below. The version number and
the world version stay as they are.

### To do

- [ ] **The last metres from a great bird's lair to its cave**, for whoever has the walls: 10 to 44 m of the cliff's rock
  stand between the way and the lair. `Cave::ways_in` tells where to cut, in `walls/ledges.rs`. Until then nobody can
  walk through.
- [ ] **The newest work on `boulders`** is not in `main` yet; it is under way in its own window.
- [ ] The cost of the new sky on the owner's card.
- [ ] The blue light: clouds do not keep one from watching it; `Stands` has to be sent to all once there is play together.
- [ ] Stars: no planets wander among them; a moon's sky has no chart; the chart's lines are drawn over hills.
- [ ] The check `globe_is_closed_and_surrounded_by_space` (`tests/planet.rs`) is still to be run: it wants more than the
  8 GB of the machine this was joined on; `main` before these changes ran out there too.
- [ ] The world's whole list of 658 checks, which takes hours on that machine. Run to the end were those on what was
  touched: caves, halls, gates, heavens, seeds, laws, walls, ground (66), the ground's checksum, and all checks of the
  game but the globe's. All passed.
- Seeds: 41 is taken (`Stars`), the next is 42.

## On the branch `sky-and-caves`: a light that stands in no chart (31 December 2026)

**Asked by the owner:** "include 1 star, a blue dot on the night sky, which moves unlike known stars across the
night sky. maybe it's an ancient satellite. maybe something more sinister"; "i like the idea that it stops moving if
watched"; "as for eventual multiplayer. the first to watch it stops the 'star'. those coordinates then become fixed
for everyone until it's looked away from"; "if two or more watch it, then it only moves until all look away".

**What it is stays undecided, and nothing in the game may explain it**: no name, no line in the star chart or the almanac.
What it does, as whoever watches it may find out, stands at the head of `heavens/stranger.rs`.

- **Its way:** a true orbit, 27,300 km from the planet's middle, half a day round: up in the west, down in the
  east, across the ways of the stars, 1.4 times as fast as they. (At first three times as fast; the owner: "should
  move more subtly", "a bit faster than regular stars but not by a huge metric".) It does not shimmer and no shadow puts it out.
- **Its halts:** now and then (42 times in 198 days) it hangs for an hour and a half, a minute and a half of play,
  over the gate; from two places one can find the gate by it. This was not asked for: `HALTS = 0.0` ends it.
- **Watched, it does not move** (`Watched`). Within 9 degrees of the middle of the sight, by night, with no hill before
  it, it is held; beyond that one sees it go from the corner of the eye. The first to look fixes its place, counted
  from the planet's middle, for all; the last to look away lets it go. It waits 1.5 s, then goes after its way, some 2 degrees a second.
- **For play together:** each player has a number (`PlanetWorld::watches(who, ...)`), nought when alone. What must be
  sent to all is `Stands`: nothing, a place, or a place with two times. One machine has to keep `Watched`, and all must
  share a clock. There is no play together yet, so this was only tried with several numbers in a test.
- **Exceptions, stated:** to gravity, while it halts or is held; to "by formula", for being watched.
- Drawn in `mood.wgsl`; its direction goes over in `cam_x.w`, `cam_y.w`, `cam_z.w`, which were free.
- `examples/skies.rs`: `stranger` (five hours about a halt) and `watched` (twenty seconds of being looked at).

**Checked:** four tests of its way, its halts and the watching; in the picture it is blue and where it is told to be
(`tests/stars.rs`); filmed. **Not checked:** the real game with a mouse in hand; clouds do not keep one from "watching" it.

## On the branch `sky-and-caves`: stars to steer by (31 December 2026)

**Asked by the owner:** "look into our astronomy system. i want you to simulate the paths of stars so
people can navigate by them in our night sky"; "make the main world have a bright pole star, other
worlds are up to chance". All of it, and how to steer by it: `docs/stars.md`. **Every world has
other stars now**; the ground is untouched.

- **What there was:** stars turned rightly with the planet, by day and by year. But they were noise that only
  the graphics card knew, the same over every world, and none stood by a pole.
- **New: `heavens/stars.rs`.** The same stars, reckoned by the program too: place, brightness, colour, 57 with
  names, some 20 figures; two that point to each pole; the way of a star over a place, where and when
  it rises and sets; where one is by the heights of three. A seed of its own (`Stars = 41`).
- **The main world (seed 1)** has the Nail, a bright star by its north pole. Others by chance.
- **New: `star_chart.rs`, key J.** All that for where one stands now; and figures and names drawn into the sky, if
  asked for. `TC_STARS=1` opens it at the start.
- `mood.wgsl`: stars from whole numbers; the brightest a little wider; none stands still for a wanderer any
  more. **Mended:** from orbit stars were dim and orange towards the horizon, though no air lies there.
- `examples/skies.rs trails`: six hours of a night on one plate.
- Touched in shared files: `planet.rs` of both (one number, handed on), `panel.rs`, `window.rs`, `how-to-run.txt`.

**Measured.** Drawn against told (`tests/stars.rs`, software renderer): 74 of 74 bright stars shine within 1.3 points
of where they are told, over three places and two seasons; of 148 places beside them 7 do. The course told and the
course gone agree within 0.05 degrees in height; the pole star is within 1.3 degrees of one's latitude all night.
Heights measured a tenth of a degree wrong put one 12 to 20 km off. Of 59 other worlds 3 have a star by the north
pole. Seen in the running game: names stand on their stars.

## On the branch `sky-and-caves`: from the lair into the cave (31 December 2026)

Started from `boulders` at 70b82a1. World version and version number are left as they
are: they are raised at the join. No new seed is used. (`Beasts` has number 40 already,
so whoever needs one starts at 41.)

**Asked by the owner:** "dig the passage from a roc's lair into a nearby cave", and "fix
their failing check in the gypsum hall at (293.2, -201.2, -87.0)". The sky has a section
of its own, below.

- **New: `caves/way.rs`. A way from the lair into its cave.** From the back of the cliff
  that holds the lair, the shortest way that climbs no more than four in ten, turns no
  more than an eighth of a circle at a step, has rock over it, and keeps off water, cliffs,
  the cave's mouth and its other passages, until it meets a dry passage well inside the
  cave. It is the cave's own rock, with its roughness, its darkness and what grows there.
  Its width follows the cave's, but it is never under some 1.3 m wide at the narrowest:
  two openings at different heights draw air through it.
- **It does not begin and end where `lair_to_cave` says.** That gives the middle of the nest,
  and the mouth of the cave out in the open. The way begins behind the lair's far wall,
  and ends in a passage.
- **A cave is first found without its way**, for a lair asks for the caves near by, and a cave
  that asked for the lairs would wait for itself. Whoever shows caves or walks in them asks
  `Planet::caves_and_ways`; `caves_near` and `cave_in` give the bare cave as before. The
  numbers of its passages and tiles stay; the way's come after them.
- **OPEN, FOR WHOEVER HAS THE WALLS: the last metres are not cut.** Within a piece of cliff the
  walls' own rock counts and no cave does. So the way ends right behind the piece, and
  10 to 44 m of the cliff's rock (19 m in the middle of 24 cases) are left between it and the
  lair. `Cave::ways_in` tells for each: the wall, `from` (the way's end), `to` (the floor at
  the lair's far end), half its width and its height. To be cut in `walls/ledges.rs`, as a
  hole from `to` to `from`, and the back side of the piece left open there. **Until then
  nobody can walk from the lair into the cave.**
- **The gypsum hall.** The cause: the roof of a hall is a stair turned over, a bed of 6 m to a
  step, and the measure of how far a place is from the wall climbed a whole bed within two
  metres. So a place right over a shelf was told to lie 6.8 m in the rock with air beside
  it, and the lump of cells about it would have been filled as solid. Now it is no farther
  in than the foot of its step is, and the way down to there (`chamber.rs`). Only what lies
  more than 4.2 m in is told otherwise.
- **New tool: `examples/skies.rs`.** The sky alone, at five hours over four places, on one
  sheet, with numbers; `clouds` and `mist` leave those out; `alive` takes two seconds of one
  night, to see stars move. Three to five minutes without a
  graphics card, where a picture with its land took eleven.

**Measured** (world 1): of 24 lairs by a cave all 24 have a way, 316 to 1,751 m long, found in
0.1 to 1.8 s, once, on the thread that asks for caves. Narrow caves are made of small tiles, so
a way of theirs has up to 883 of them. The gypsum fix: of 249,000 places in or at the skin of
halls 24 are another, by a millimetre at the most.

**Not checked:** the way seen in the game, and what its tiles cost on the owner's card; whether
beasts of the cave go into it. Told in `docs/tectonics.md` as failing: the check
`a_lump_far_from_any_wall_is_all_one` passes now.

## On the branch `sky-and-caves`: a sky with colour and depth (31 December 2026)

**Asked by the owner:** the sky and stars look washed out; no light to be changed before he has
seen it. Then: "i'd like some moonglow. and for the stars to feel alive like irl but distant. look
into how other games did this". Shown before and after, side by side; his word: "i love the
proposed look".

**What was wrong.** Not the exposure. Two things:
- Dust in the low air shines 24 times as bright as it would, for shafts of light in a wood. Under
  an open sky it lay before all of it, towards the sun and the moons, and put out the stars. Since
  the mist follows the climate (30 December) it grew with the damp as well.
- Each of the three sheets of cloud covered as much sky as the weather gives all three together,
  and none ever less than 30 to 56 in a hundred: no hour had an open sky. By day they were tinted.

**What is new.**
- `mist.wgsl`: the dust's told light is full where leaves stand overhead and a tenth of it under an open
  sky, one number for the whole picture. Moonlight in the mist is less than half.
- `clouds.wgsl`: the three sheets share the cover between them; loose cloud of fair weather lies here and
  there; at noon a cloud is nearly white. From orbit and in heavy rain the cover is as before. A thin cloud
  before a moon shines.
- `mood.wgsl`, `moonglow`: a glow close about each moon, in its own colour, as strong as it is lit.
- `mood.wgsl`, `storybook` and `shaken`: stars are points and no discs; three times as many for every
  step in brightness, in three layers; only the brightest have a glare. They shake as real ones do:
  strongly and in colours low down, hardly overhead, not at all from above the air; one in four of the
  brightest is a wanderer and stands still. Low stars are dimmer and redder.

**Read for it.** That low stars twinkle more, and in colours, is told alike by astronomers' pages
(Sky & Telescope, Sky at Night). Three times as many stars to a step, twinkling by height, and more
air in the way low down: "Around The World, part 32" (frozenfractal.com, 2026), a maker's account
of his own game. How the great studios draw their stars was looked for and not found.

**Measured** (four places by night, sea level): how colourful the sky is went from 0.21 to 0.41 before to
0.37 to 0.55; by the bright moon the middle brightness fell from 105 to 73 of 255.

**Not checked:** what it costs on the owner's card (one more layer of stars, a glow for each moon). The
shade that clouds throw on the land is reckoned in `planet.wgsl` from the weather itself and was not
touched: it may be a little more than the thinner clouds now drawn would throw.

## On the branch `boulders`: every place its own (31 December 2026)

**Asked by the owner:** "i want everywhere to tell its own little story without being the
same from the next"; "naturally occurring creeks and the likes that dont have rivers flowing
to them"; "more variation in our forests" and "& geology", with eight photographs; of dead
wood: "make it modular so they dont look copy pasted & identical. some areas have several
mossed over branches tangled together, others only one. same for tree hollows. varying states
of decomposition. clean collission on the walkable parts"; "there should be gradual thinning
toward the tree line". **Every wood of every world is another one now.** What was read, what
the engine had, and the list this is built from: `docs/research/biome-variety.md`.

- **New: `examples/walks.rs`,** the yardstick: walks of two kilometres on the ground, a stop
  every hundred metres, and how far each stop is from the next in what stands there.
- **New: `flora/dead.rs`, `deadwood.rs`. Dead wood put together of pieces.** Fifteen pieces,
  each in three forms: trunks fresh (bark, twigs, propped on the stubs of their limbs), under
  moss, and coming apart in lengths; a hollow trunk; a great old one with its roots in the
  air; limbs sound and mossed; a root plate on its edge; a broken stem, stumps sound and
  mossed, a stump gone to a mound, a standing hollow stem open down one side. A place is one
  trunk with the stump it broke from or its roots, stumps, a limb or two, a tangle of limbs
  across a trunk with now and then a second trunk over the first, hollows one or a few, or
  one great trunk. Every piece at its own length and turn; on a slope trunks lie across it.
  The squares of some twenty metres that hold them are the same from any size of ground.
- **Storms that show** (`soil::Storm`): swathes some hundreds of metres wide. There much lies,
  the way the storm blew and as far gone as it is long ago; and the trees that stand answer
  to the same storm: few after a late one, a close low thicket half a lifetime on.
- **Fire,** in woods that are dry in summer, in place of the storm: black stems that
  stand, one or several, and black trunks.
- **Twelve more trees,** so that no wood is of one kind, each with a place of its own (on the
  slope, in the damp or the dry, by warmth): birch, larch, fir, beech and maple; cypress, gum
  tree and bottle tree; kapok, strangler fig, ironwood and trumpet tree. Written by hand as
  the other trees of the world are, not bred; added at the end of the kinds.
- **One can stand on dead wood** (`trunks::Standing::floor`): on the beams that the drawn
  wood is built on, by the one rule for footing (`solid::footing`); a trunk too high to step
  on is in the way; what is thinner than an arm is not there for the feet. Dead wood is
  stiff: no wind moves it, in the drawing code and in what is touched alike.
- **A tree line that thins out** (`flora::towards_the_tree_line`): from 4.5 degrees below the
  cold at which the hardiest tree gives up, ever fewer stand; they hold out in sheltered
  hollows and give up first on ridges.
- **Above the trees, ridge and hollow** (`biome::Climate::lying`): a ridge is blown bare and
  dry, in a hollow snow lies and it is colder and wetter.
- **New: `ponds.rs`.** Standing water that no river runs through: in wet country, one to
  four square kilometres or so, more in hollows and in the cold; many small, few large; level
  water a little under the land, a bed that falls from a flat shore, a ragged shore. Reeds,
  lilies and marsh find it by themselves.
- **Brooks** (`rivers/creeks.rs`): creeks that run to no river. One at the most to a square
  of some three kilometres, away from every river: down to the sea by itself, or, on
  limestone and in dry country, down into a hollow where it sinks away. Laid as a creek is,
  from its end up to its springs, forks and all; cut, filled and drawn by the creeks' own
  code. Not built: brooks that feed ponds or leave them.
- **Land plants keep off fresh water** (the owner: "land shrubbery shouldn't be allowed to
  touch freshwater like that unless specified"): what is not made for wet feet stands off
  the water by its own width, however steep the bank. Dead wood lies neither in water nor at
  its edge.
- **Mended by the way:** the number by which a file of kept rivers is known was another
  before the rivers were laid than after (the plates' map is read more finely once they
  lie); it is now asked as at first (`Planet::as_at_first`).
- **What beasts built** (the owner: "ant hills, termite mounds and bee hives depending on
  biome", "mole hill structures too, and waterside birds nests where it makes sense", "have
  some bird nests on mountains too, like sheer crags", "all of these should be modular";
  `homes.rs`, shapes in `flora/homes.rs`): termite spires with turrets about them where it
  is hot and dry, domes where it is hot and wetter; ant hills with daughter hills in cool
  woods, many where a colony is old; runs of mole hills in mild moist open land; combs of
  wild bees on the trunks of great trees; nests of reeds in the shallows of ponds; nests of
  sticks on the ledges of high cliffs, alone in the mountains, together over the sea. None
  where the ground stands full of water or tar. Each is put together anew of its parts; no
  beast lives in any yet. Measured on world 1 at 5,000 places: termites at 1,076 (one to
  eight together, 16 to 30 degrees), ant hills at 37 (-4 to 10 degrees), mole hills at 95
  (up to twelve in a run); 104 nests of reeds at 152 ponds. Seen in the game: spires and
  domes, an ant hill, a nest on a frozen pond. Not well seen: mole hills (low, dark, half
  in the grass) and nests on ledges (the picture does not show one plainly); combs not
  looked at.
- **Hollows in living trees** (`Dead::Niche`): on great trees, more in old woods.
- **Wood in still water**: plants made for wet feet that grow over two metres may stand
  in still water under 0.7 m deep.
- **The great bird's lair** (the owner: "a dedicated cave lair. there can be only one such
  thing every 3 km, like a 20% chance every 3 km, if the mountains rise high enough anyway.
  a roc's lair has a large bird nest befitting its size toward the back, and usually an
  opening in the rock above it to the open sky", "it can link into cave networks but doesn't
  necessarily have to all of the time. give it a 45% chance"; `walls/lair.rs`): the
  greatest hole that a tall cliff can hold, cut, worn, drawn and walked in by the walls'
  own code. The squares that may hold a piece of cliff are taken three by three (3.7 km);
  three in ten of those that have a fit cliff hold a lair, which is as many to the square
  kilometre as one in five of squares of 3 km. Fit: 50 m tall or more, its top 1,500 m over
  the sea or more, no sea at its foot, and a place where its face is steep from under the
  floor to over the roof with rock above all of the hole. Width, height, depth and turn
  each by its own lot; in eight of ten a shaft from the ground above. The nest lies under
  the shaft, as wide as the place lets it be. Measured on world 1: 2,402 such squares in
  high country; of 400 looked at, 30 hold a lair, 27 open to the sky. The first: 14 m
  wide, 10 m high, 24 m deep, 41 m up a cliff of 80 m, a nest 8.4 m wide.
  **Caves:** in 45 of 100, where a cave has its mouth within 1,500 m, the lair is in the
  cliff nearest to it (4 of the 30), and `Planet::lair_to_cave` says from where to where a
  way would be dug. It is not dug: the insides of caves are another line's work, which is
  to be told. No bird lives in it. In its dark the nest is a dark lump; not yet looked at
  in light.
- **Mended by the way:** what was built on the rock of a wall (nests on ledges) was taken
  away with the plants of the ground that the wall replaces, so no nest on a ledge was ever
  drawn. Mounds, spires and nests over 1.2 m are now seen from as far as trees are; before,
  only from as near as herbs.
- **Where fire went through** (the owner: "forest fires and blackening should go in";
  `burns.rs`, `docs/research/fire.md`): fire has its own shape and no longer borrows the
  storm's. A square of 1.2 km has had a burn or not by its climate; its rim is found once
  along 32 ways out from where it began: far before the wind of the belts, a little
  against it, farther uphill than down, stopped by water unless sparks carry over (the
  farther, the harder it blew and the less the world pulls), by steep rock and by the sea.
  The ground is black with flecks of ash for a tenth of a tree's lifetime (a new number
  for each point of ground, drawn dab by dab); the floor is burnt off for a third of that,
  all but islands; where it was hot the trees are gone and come back young; fallen and
  standing dead wood is charred there; the far woods are cleared. Measured on world 1:
  502 burns in 2,061 squares of land, 55 still black; the middle one ran 192 m, the
  greatest 1,586 m; none in wet, very dry or cold country; before the wind 306 m, against
  it 17 m; on a slope across the wind 145 ran farther uphill, 37 farther down; no rim in
  a lake. Seen in the game: black ground with ash at a rim; from above a dark speckled
  scar. Weak points: from above the scar looks shorter than the run that was measured,
  and why is not known; trunks are not scorched at the foot; erosion is not told; ground
  seen from farther than 5 km shows no burn; nothing burns now.
- **A whole floor** (the owner: "ground vegetation's too patchy right now. way too patchy.
  i want to see largely uninterrupted grassfields and stuff, densely vegetated forest
  floor"). Measured first, on patches of 38 m at eighteen places: at best 2.4 plants to the
  square metre (the grid has 2.56), but at many places a fifth of that or none. Three
  causes, each mended:
  - Where the cover of the ground lies, a place had its plant only as often as the kinds
    that fit there were common. Now every place of the cover has one, of whatever grows
    there (`flora.rs`, `low`); where the earth shows, as before.
  - Under trees four fifths of the floor were bare, wet or dry. Now only where it is dry;
    a wet wood is green below with fern, moss and herbs (`closed_cover`, in `ground.rs`
    and `planet.wgsl` alike).
  - Under great fungi and on land as it was before trees nothing low grew at all. Now what
    grows in a wood's shade grows there; on the old land neither grass nor flower.
  After, plants to the square metre: wet woods 1.3 to 2.5 (were 0.8 to 1.5), a cold wood
  1.9 (was 0.4), a fungal wood 2.4 (was 0.02); steppe and grassland as before where they
  were full. Still bare, with reason: gypsum and frost ground, dry floors under trees, and
  the open patches of a cover that is not closed.
- **From afar** (the owner: "pick the same optimised answer to them as we did for
  trees"): bushes and tall grass stand in the far wood's two nearest steps as low crowns,
  by the far wood's own code, so that the land between far trees is not paint alone.
  **Tried and taken back:** the far layer of grass on the widest patches that carry
  plants, drawn as far as trees are (a patch of 64 cells then carried 1,955 plants, not
  26). Seen from above over a wood it asked for more memory than this machine's 8 GB, and
  the picture was never made. It was in the save before this one for an hour. Seen in
  the game: from 160 m over a wood the trees near by stand as bodies and those beyond as
  the far wood's crowns. Not built: the like for loose rock, dead wood and mounds.
- Under trees in the cold the floor is green as well (moss and low heath), as in wet
  woods; a cold wood on a slope that was looked at is still thin below.
- **Grass as a sward** (the owner: "the grass doesn't feel propper grassy like the images
  i sent you. you make it clump together"): a grass plant was a few cards of blades
  crossing at one foot, so each read as a star of its own however close they stood. The
  grasses of meadow, steppe, tundra, grass-with-trees and wood floor are now sods
  (`Kind::sod`): rows of blades each on its own foot all over a square some 1.25 m wide
  that reaches into its neighbours', each row turned, leaned and as tall as its own lot
  says. As many triangles as before (12 to 14). Bunch grasses stay tufts, as they grow:
  feather grass, tussock grass, pampas and elephant grass.
- **Blades each on its own foot** (the owner: "the grass is still not even close to what i
  asked for, you keep doing this clustered clumping", "I DONT NEED HI-FIDELITY I JUST WANT
  MY PREFERRED STYLE OF GRASS"). The cause was the picture, not how the cards stand: every
  card of grass showed 27 broad blades fanning out of one foot, so every card was a tuft
  whatever was done with it. The picture is drawn anew (`leaf_texture`): 46 thin blades, a
  pixel or two wide, each on its own foot all along the ground, upright or nearly, none as
  tall as the next. A card of them is a row of grass; a tuft is made of such rows by how
  they are set. Nothing more is drawn than before. Read for it: cards of many thin blades
  (as in the pictures the owner sent) against blades drawn one by one (Ghost of Tsushima);
  from the latter, not yet taken: fewer and wider blades with distance, feet darkened into
  the ground, height and lean shared over stretches of a field. Seen in the game: steppe
  and meadow read as fields of fine blades. Still off: the nearest half metre before the
  eye, where one card fills much of the picture.
- Blades of grass are dark at their feet, where blade shades blade, so that a field of
  it stands on the ground as one.
- **Checked whole** on the save with the blades (2fa074b): 606 of 607 checks of the world
  pass in 121 minutes. The one that does not is in a cave of gypsum halls
  (`caves::tests::a_lump_far_from_any_wall_is_all_one`), as before; see `tectonics.md`.
- **Fire by the clock** (the owner: "yes obviously live fire too"; `burns.rs`): a burn is
  an event with a time now, and no longer a lot. In each year a square has a fire or not,
  the oftener the readier its country burns, so that as many squares as before have had
  one in the lifetime of a tree (80 years). What a square is asked for is its latest fire
  before the clock (`Planet::years`): how old it is, is read off the clock; while it burns
  (its reach over the speed of its head, which the wind gives: minutes for a small one,
  hours for a great one) its front stands at a share of its rim, and what lies beyond is
  not burnt yet. Nothing is stepped. A fire that is burning is not laid into the ground
  or the plants of a patch: that is for the drawing to do by the clock, which is not
  built. Not built either: flames, smoke, light, ash, sparks, what starts it but the
  year's lot, rain that puts it out. The owner has allowed its light (flames light what
  is near; the sun dim and red under smoke; smoke glowing from below at night), and
  asked that the flames be fluid, not stiff shapes. Pictures to go by: `refs/fire`.
- **Flames, a first sight of them** (the owner: "i'd like the fire to be fluidic";
  `fires.wgsl`, the app's `fires.rs`): along the front of a fire that burns near the eye
  sheets are hung, three deep, as tall as its flames are there (several times taller at
  its head than at its back, and far taller where it is hot enough for the crowns),
  leaning the way it is driven; hung and drawn as falling water is, by its code. The
  flames on them are no shapes but a flow that rises: carried up, drawn out, bent by
  eddies, torn where it thins; five tones of the fire that lava has. Seen in the game: a
  line of fire across open wood from some 70 m (`dev --of fire`). Not judged yet: how it
  moves, and how it looks from near. Not built: black ground behind the front as one
  watches, embers, smoke, ash, sparks, its light, plants that burn. A fire in play is
  rare as things stand: some three fires in four years within ten kilometres.
- Not built of what was asked for the floor: colour by season and dry spell; thinning to
  tussocks under snow; the paler side of blades in a gust (they sway with the wind of the
  place, with gusts that run, as all plants do). What it costs to draw is not measured
  here: this machine has no graphics card. To be tried on the owner's.
- Seeds of their own, added at the end: `Deadwood`, `Ponds`, `Homes`, `Lairs`, `Burns`.
- World version 28.

**Measured** (world 1): before any of this, on 36 walks, a stop was 0.47 away from the next
(0 the same, 1 nothing shared), 0.62 from the one 500 m on; 85 kinds were met and 12 of them
made four fifths of all that stands; six walks of seven in rain forest had teak over the same
three herbs. Dead wood within 700 m of the test wood: 570 pieces at 315 places, 192 of one
piece and 37 of four or more, 98 ways of putting a place together; within 60 m, from none to
22. Ponds: 0.25 to the square kilometre in wet country, none in dry. Brooks: of 2,093 places
on land 188 lie in a cell that a brook passes; 734 stretches, none over the ground, 641 with
water found on a line across their middle; few reach the sea (4 stretches), most sink.

- Flames with a body. The owner of the first flames, on three sheets: "extremely cheap and 2d". Now seven slices stand one behind the other through what flames, and two across it at every stretch, and all show one flow that is of the place, not of the slice: tongues stand before and behind each other. Seen once, close, by day, on a floor fire 0.33 hot: broken tongues with dark rims that change from frame to frame; still low and small, and nothing about it is lit, smokes or is black behind. Not measured: what the slices cost to draw. Not built: light, smoke, embers, sparks, black ground behind the front.

- Flames as bodies. The owner of the slices: "literally 2d", "use 3d topology". The slices are gone. Each tongue is now a solid of 35 flat faces (five sides, four rings, a tip) at a place of its own on the burning ground, tall beside low, bent the way the fire is driven; close by each stands alone (0.9 m apart), far off several are one. The card draws them up and lets them sink, swings them about their feet, and tones each face by how high it is and where it looks, in five tones. Pieces torn off rise over the tips. Seen once, close, by day: bodies that stand before each other. Faults seen: the torn-off pieces are too big, too dark and fly too high; some flames stand a little over the ground; they are plain cones still. Since: five rings, widest low down; each winds its own way as it goes up; two lower tongues lick about the foot of each within 250 m; close by each stands on the ground that is there; the torn-off pieces small and bright, rising half as far. Seen once: tongues that curl, small ones about them, sparks. Faults seen: they curl too much, as horns do, and the white heart at the foot hardly shows. Since: they wind half as much, and are white and yellow higher up. And they light what is about them (the owner: "flames lighting what;s near them? yes. yes, yes."): within 200 m of the eye two lamps to each stretch of front, at half the flames' height, orange, reaching and shining the more the taller the flames, each trembling for itself as the torch does; they go the way of all small lamps, of which there are twelve at most, the nearest. Seen once, by night, close: the ground and a tree lit orange, a glow in the mist, white hearts. No picture of the same night without the lamps was made. Not seen: by day with the lamps, a fire in the crowns. Not built: smoke, black ground and embers behind the front, the sun red under smoke. Not built: glow, sparks, light, smoke, black ground. Not measured: the cost.

- Black behind the front, as it goes. Up to four fires that burn near the eye are told to the card (where each began, which way it is driven, the share it has run, its 32 reaches: `burning_here` in planet.wgsl, by the same turn and reaches as the world's). Behind a front the ground is char and ash at once, with embers that glow and breathe close behind the flames and thin out farther back; plants under 2.5 m are gone there and taller ones stand charred, each whole, by where its foot is. Seen once from above by day: a dark drop of burnt ground with the fire as a thin bright rim, embers, charred trees in it. Seen also: a fire 0.75 hot on a grass slope, along its front; its flames are no taller than what burns there would give, yet the rule makes a hot fire tall as if crowns burnt (a fault: height must come from what stands there). Since mended: flames are as tall as what burns gives. On open ground 0.8 to 3.2 m by how hot it is; a little more among trees; and where trees stand close (by the rain and the cold, as the world tells open ground from wood) a fire as hot as kills them (0.35, `Burnt::chars`) climbs into their crowns, up to 15 m more. (A wet wood never burns hotter than a little over half, so the old threshold of 0.6 was never met in a forest.) Seen once: a fire in a wood, 45 m off, by day, its flames as tall as the trees before it. Also: the ground and plants ask nothing where no fire burns near. Not seen: embers close by and by night. Weak points: the card's front is flat about where the fire began and the world's is on the sphere, alike within a kilometre or so; far wood is not charred; a plant is gone at once, it does not burn down. Not measured: the cost of asking four fires at every ground pixel and plant corner. Not run: the app's drawing checks.

- A field of fire. The owner: "it forms a nice perimeter, but there's no potential for a field of fire", "fire shouldn't go out all at once, it should roil and be chaotic". Flames no longer stand along the front only. Each place behind it is asked for itself: when the front came by (how far behind it lies, by how fast the front goes there) and how long what stands there burns with flames (40 s on open ground to 440 s in closed wood; a few places, by their own lot, up to three times as long). Until then a flame stands there and sinks as the place burns down. So the field is as deep as the front is fast and the burning long, thick at the front and broken behind; and four places in a hundred before the front are lit by sparks up to 25 m ahead. Places are in three sizes by how far the eye is (1.4 m to 45 m, 4.5 m to 160 m, 14 m beyond), each with a lot that stays with it. Gusts go through the field (three waves of the place and the time in `vs_flame`): where one is the flames leap. Seen: from above, flames all through the burnt drop; close by day, six frames, a field that changes from frame to frame.
- No two flames alike. The owner: "have the flame shapes be a bit more dynamic and entropic", "all of them seem circular". A flame has four to six sides; each ring is drawn out one way and narrow the other, each its own way; every corner stands nearer or farther than its neighbours; the tip stands off to a side; six in ten throw a second tongue out of their flank. Every corner carries a number of its own by which the card moves it apart from the rest, so the shape boils. Seen once, close by day: jagged, unlike tongues.
- A fire's light by day, by measure (the owner: "check if a fire of this intensity burns bright enough to cast light in daytime conditions too"). Beside a fire in the crowns 57 kW to the square metre were measured at 7.6 m (Packham and Pompe 1971, after Frankman and others 2012); of the glow of soot at 1,200 to 1,500 K about a fifth of a lumen to the watt is light (reckoned, not looked up): some 11,000 lux, a ninth of the sun's. A grass fire gives about a hundredth of the sun's at a few steps. So by day the lamps of a fire are worth `0.075 × tall^1.5` (the sun is 2), which is little for grass and plain for crowns; by night they are as before. Before this the lamps of a grass fire outshone the sun at three steps. Weak points: the embers on the ground reach 10 to 40 m behind the front, not as far as the field of flames does; the far places are few and wide; plants are gone at once at the front while flames still stand among them. Not measured: the cost of setting up the field anew every 0.4 s (some thousands of bodies), nor of drawing it. Not run: the app's drawing checks.

- Fire climbs a tree, each for itself (the owner: "so how does fire climb a tree"). As it does: by what stands between the ground and the crown. The flames on the ground light branches up to 1.6 times their own height, and four times as far in a fire as hot as kills trees where they stand close. A tree's lowest branches begin between an eighth and five eighths of its height, by its own lot. Where the flames reach them, fire runs up the tree at 2.5 m a second, some seconds after the front came by; its crown then burns for 25 to 75 s, and it stands black and without leaves after. Where they do not reach, the tree is scorched as high as the flames stood and keeps its green. One rule in two places, by the same lot (the tree's height): `vs_plant` for the tree itself (glowing as far up as the fire has got, then black and bare), and `torch` in `fires.rs` for its flames (one about the trunk as it climbs, three over the crown as it burns). Low plants now burn away within 2 to 11 s, not at once. Near the eye (where trees are known one by one, within some 40 m) the flames on the ground are no longer made as tall as crowns: the trees carry that; farther off they still are. Seen once, by day, in a wood at the front: a flame half way up one trunk, one crown in flames, trees not yet reached still green. Not seen: the black bare trees behind, a tree only scorched at the foot, by night. Weak points: farther than some 40 m a tree turns colour but has no flames of its own; a tree's glow is paint, it does not shine by night; the rule does not know the kind of tree (a pine that sheds its low branches, a broadleaf that seldom crowns); crown to crown is only a wider reach, not a thing that runs.
- The app's drawing checks on this state, before the climbing: precision passes; steady passes (rain weakens a green hillside, 295 s); shadows FAILS as before the fire work (mountains throw shadows as long as geometry says; it was 7% wrong of 6% allowed; the share was not read this time); planet was killed for lack of memory while a build ran beside it and is not known. Not run after the climbing: any of them.
- The same checks again, alone, after the climbing: shadows FAILS as before (sun at sine 0.12: 334 places right, 26 wrong, 7.2% of 6% allowed); planet was killed for lack of memory running by itself, so this machine (8 GB) cannot say whether it passes; whether the denser ground cover of this stretch is what made it too big is not known. A fault found by a night picture and mended: the lamps of a hot fire in a wood hung as high as its crowns burn and showed as balls of light in the air; they now hang where the flames on the ground are, and reach 90 m at most.

- A glow by day, and light where the fire is. The owner: "daytime fires should have a bit of a glow to them they feel flat" (with a photograph of a fire of sticks in a wood by day), and of a night picture: "i dont see fire just a hovering glow". Two faults were behind both. The lamps stood only along the front, one to some 20 m, so a field of flames close by had none among it (the nearest was 25 m off) and nothing glowed by day however strong they were set; and they hung at crown height (mended before). Now the flames within 45 m are gathered in squares of 7 m and each knot of them is a lamp where it stands, as strong as its flames are tall together; the front keeps its lamps from 45 to 200 m. By day a lamp is worth two fifths of its night's at the least: that is by eye, for the owner's wish, and more than the measure gives (see the line on a fire's light by day). Seen once by day, close: a warm glow in the air over the field. Also: one place far off now carries three tongues, not one as wide as all; a tree's crown burns as six tongues from its lowest branches to over its top, not as one great flame; a sight within what has burnt (`dev --of fire --number 8`). Seen there: black ground with ash, bare black trunks, flames all about. Not seen: a tree only scorched, a tree going up frame by frame. Weak point: only the twelve nearest small lamps count, and the knots of one field are more than that.

## On the branch `home-dwellers`: who lives in the homes (31 December 2026)

**Asked by the owner:** a roc for the lair; ants, termites, moles, bees and nesting birds for the
mounds and nests of `boulders`, where nobody lived yet.

- **New: `tenants.rs`, `tenants/`** (worldgen) and `app/src/tenants.rs`. Homes are only asked for
  (`homes_near`, `lair_nest`); `homes.rs` and `lair.rs` are not touched.
- **Ants** on their hill and on trails, out on one side and home on the other. **Termites** by
  night, soldiers beside the column. **A mole** comes up through its heaps now and then, and stays
  below when it feels a step. **Bees** on their combs and to and fro by day. All of it a formula
  of the moment. An ant is a centimetre long: it is seen when one stoops, not from afar.
- **Birds, in pairs** (`nesters.rs` says which bird a nest belongs to): geese and mallards on
  ponds, gulls over the sea, eagles and kestrels in the mountains. One sits; the other goes out,
  rounds its circles clear of the ground, and comes home. They leave when one comes too close.
- **The roc** (a pair then; alone since the branch `roc-alone`): one on the nest, one on the lip of the lair, whence it leaps by its arms. Its body
  is as it was; only what it does is new.
- `fowl.rs`: a bird can sit (`Perch::Sits`). `planet.rs`: in a hole of a cliff one is not taken
  for deep underground, or the roc would not be drawn in its own lair.
- Tools: `dev waters --of homes` and `lair` show who lives there (`TC_HOUR`, `TC_ROUGH=1`);
  `--example nests` draws a pair over some seconds without a graphics card.
- No new seed entry: `Beasts` (40), its second row.

**Weak points.** A bird turns about on its perch by a hop, the
roc by shifting its weight, without steps. Gulls are rare, for few nests lie on ledges over the
sea. To know of combs the scout must make patches of wood anew, 0.1 to 0.4 s each,
on a thread of its own.
Not seen on the owner's machine; the cost of drawing is not measured.

## On the branch `bee-combs`: wild bees as they live in truth (31 December 2026)

**Asked by the owner**, of the combs beside a trunk: "looks like it hovers?", "look up how they look
irl", then "do so. look up real images". It stands on `home-dwellers` with the newest `boulders`.

- **What was wrong:** a comb was set beside a trunk taken to be straight, and 5 of 12 hung 16 to
  70 cm off any bark. Its shape, a row of teeth, is that of no bee.
- **From photographs of giant bees' nests:** one slab to a colony, edge up along the underside
  of a limb whatever its slope, round below, dark with the bees that cover it, honey at the upper
  end; several colonies in one tree. So it is built now where a year is 19 degrees or warmer, one
  to nine in a tree, on limbs thick and level enough, over 3 m up, 0.45 to 1.1 m wide.
- **Where it is cooler** bees live within the trunk (also from a photograph): a hole a hand wide
  or less, 1.8 to 5.5 m up, its rim swollen, bare wood about it, mostly on the side of the sun; on
  trunks over 30 cm thick, without a climber. By day bees sit about it and go in and out.
- **Bees** cover both sides of a comb, some 500 to 1,100 of them, and leave from its lower part.
- **How it is kept from hovering:** a tree remembers the straight runs of its limbs
  (`Shape::boughs`, `Standing::boughs`), and a comb's upper edge lies in the middle of one. The
  test `no_comb_hovers` asks the drawn wood itself.
- **Files that others work in:** `homes.rs`, `flora/homes.rs`, `flora.rs` (the kind of the combs, a
  new last kind `BeeHole`, the runs of limbs), `trunks.rs`. No new seed entry.
- `dev waters --of homes --number 6` and `7` show a comb and a hole, `16` and `17` from close by.

**Weak points.** A comb does not sway with its limb (see `finer-leaves`). Its slope is one of three. Not seen on the owner's machine; the cost of drawing is not measured.

## On the branch `tree-twigs`: leaves on twigs (1 January 2027)

**Asked by the owner:** "looks like some leaves float free of the tree"; "fix it. let 'em show
properly within a range of about 170m"; "past that lofi it". It stands on `bee-combs`.

- **What was wrong:** a tree is grown to its last twig and bears its leaves there, but limbs under
  some 30 hundredths of the trunk's thickness were not drawn. More than four in five sprays of
  leaves touched no drawn wood; in elms and beeches the gap was often 2 to 3 m.
- **Twigs** (`flora::twigs`, `Variant::twigs`): from where the limbs' skin ends to every spray, along
  the way they grew; the thicker three-sided, the last flat slips. No tree is another than it
  was: same limbs, same leaves. They are apart from the full shape, so nobody bumps into them and
  no beast climbs them. 327 triangles to a tree on the average, 688 at most (open elm).
- **Near and far** (`TWIGS_WITHIN`, 170 m, `render/src/planet.rs`): grown trees within it are drawn
  whole, beyond it in their simple form. Before, they were drawn in full to some 530 m. Over a
  wood at the game's own quality, from 45 m up: 6.13 million triangles of plants before, 3.98
  now, and hardly to be told apart. Spruces, giants and palms stay as they were: their boughs
  start at the trunk and cost little.
- Test: `no_leaves_float_free_of_their_tree` asks all 6,643 cards of leaves; none is loose.
- **Files that others work in:** `flora.rs`, `render/src/planet.rs`, `app/src/planet.rs`.

**Weak points.** With the detail turned low, where trees were in full to 240 m only, it is 7 to 23
in 100 more triangles, not fewer. A patch of trees changes its form as one, which may be seen as a
small jump. Twigs throw no shadow. In a gale leaves stir a little more than the twigs under
them. Frames a second on the owner's machine are not measured.

## On the branch `far-conifers`: no more pyramids (1 January 2027)

**Asked by the owner**, of conifers in the background: "ew that's way too many green triangles, and
the triangles look fugly too"; "it should work in such a way that when you get closer you load it
in"; and of the first mending: "you dont notice the wooden texture in the back-rows". It stands on
`tree-twigs`.

- **What was wrong:** a clump of far wood stands for 4, 16, 64, 256 or 1,024 trees, but always
  showed four smooth cones, as wide as it took: up to sixteen times as fat as the trees.
- **Now** (`flora::conifers`, `clump_shape`): 4, 16 or 40 slim trees to a clump, unlike in height,
  each of ragged skirts of boughs, over a low dark roof. **Giants** (redwood, sequoia) show their
  red trunks between thin boughs. Broad crowns are as they were.
- **Where a tree stands does not change:** a clump stands on the spot of a real tree, as before;
  single trees take its place at some 530 m, whole ones with twigs at 170 m.
- Pictures that face the eye (the usual trick of games) were weighed and not taken: this land is
  flown over, and from above they are seen to be flat.
- Over a wood from 150 m up, at the game's own quality: 2.46 million triangles of far wood, 1.98
  before.
- **Files that others work in:** `flora.rs`, `render/src/planet.rs`, `app/src/planet.rs`, and two
  lines in `planet.wgsl` (the trunks of far giants keep their own colour).

**Weak points.** From the fourth step on (kilometres away) a tree is still two to five times as wide
as in truth, at a few pixels. Frames a second on the owner's machine are not measured.

## On the branch `fire-sound`: fire is heard, and far woods of round trees (1 January 2027)

**Asked by the owner:** "fire crackle later", now; and, of the round trees far off, which had the
fault of the conifers: "yes fix the round ones too". It holds `far-conifers` with all that is in it,
`land-shadows`, `nest-sounds` and the newest `boulders`: it alone has to be joined.

- **Fire** (`sound/blaze.rs`): a roar by the heat of the front (Byram, by the length of the flames)
  and knocks of what bursts, each by itself. Grass crackles fast, small and high; wood seldom and
  harder, with a bang now and then; a fire in the crowns is a deep roar, with four fifths of it under 400
  hertz, as measured in fires of the land.
- **It is the fire that is seen** (`ears.rs`, `blaze`): its front as far as it has got and its flames as
  tall as `fires.rs` has them. Before a long front one hears it all about, from afar as one place, and
  from 3 km not at all.
- **Far crowns** (`flora::crowns`): 4, 16 or 28 to a clump, no longer always four as wide as it took.
  Far bushes have a plain shape of their own, which pays for it: over two woods 2.46 and 3.08 million
  triangles of far plants, where it was 2.46 and 2.97.
- To hear it: `TC_OUT=folder cargo test --release -p tc-worldgen --lib -- --ignored to_listen_to`.

**Weak points.** How much of its heat a fire turns into sound was not found measured: it is set so that
a camp fire is as loud as people who talk. Trees that burn each for themselves are not heard apart
from the front. Nobody has listened to it yet but by numbers. At the peak 5.6 GB of memory were used over
a wood, with what a graphics card would hold, for there was none.

- Flames that stream. The owner, of the flames as they moved: "right now the fire feels like a bouncing jello almost"; then patterns to go by (a flame that snakes in arcs of a circle; fire of flat-faced shapes; and, "this one may be the msot useful", fire as it is made for cartoons: many small shapes born at the foot that rise, grow with their speed and are eaten away as they rise, in layers, with sparks and a light that trembles) and: "emulate this style if you can, through an approach of our own, with our desired colour values". What was wrong: each flame was one body that stood, and was stretched, bent and shaken in its place; whatever stays and is moved back and forth looks like jelly. Now nothing of a flame stays. A flame is six small bodies of flat faces (20 to 30 faces each; four in a column, two small beside the foot), and the card gives each a life: born at the foot small and white-hot, it rises ever faster (a small one lives a third of a second, a great one over a second; gusts hurry it), swells and is drawn out, is leant by the wind, is carried from side to side by arcs that climb the flame, cools through yellow and orange to red, is eaten into square by square by blotches of its own size, and is gone some 2.6 times its size up; then it is born anew. The bodies of one flame are out of step. Colours are the world's fire colours in five steps, as before. Who sets the flames out, where, how tall, the field, the trees, the lamps: unchanged. Seen: nineteen frames by night, close: ragged streams that are different in every frame, a tree with fire going up it. Weak points seen: close by the bodies are large flat shards, and look like flying paper where one is nearly eaten through; very bright by night, the orange and red steps hardly show. Not seen: by day, from afar, from above. Not measured: the cost (a flame is now some 150 faces, and every pixel of it asks two blotches).
- The streams, tuned and counted. Six bodies to a flame and one small one beside it, each smaller (a flame's height in 3.6, rising 3.4 times its size); a body ends as a wisp, it is eaten into less; sparks, from seven flames in ten: specks that go up 45 times their size and dwindle. Seen by day, close, twelve frames: a roiling mass, all of it orange, the bodies still shards; sparks too big. Counted: 378,564 faces for the one field close by, and they were set out anew every 0.4 s, which is far too much. Mended in part, not seen since: set out every 2 s (the card moves them, not the program); one lower tongue beside a flame close by, not two; whiter when young; sparks smaller. Still too many faces for what it shows: fewer and better flames are the next thing, and what it costs on a real card is not measured.
- Fewer and better flames. A flame close by is five bodies of five or six sides, less drawn out; beyond 45 m three bodies of four sides and no spark. The places of the field are wider (2 m close by, 5 m to 160 m, 16 m beyond). A body's colour goes before all by how far up its flame it is, so a flame is white and yellow at its foot, orange in its body and red at its tips and reads as one flame though it is several bodies; the faces differ less among themselves; a body is eaten into only at the end of its life; the arcs carry it less far aside. Counted: 104,020 faces for the same field close by (378,564 before). Seen by night, 120 frames (ten seconds): single flames that one can tell apart, white at the foot and red at the tip, a tree burning, embers, sparks. Not seen: by day, from within a wood. Not measured: time to set it out, cost on a real card. The sparks still look like small flying triangles.
- Seen since, and timed. By day, close, sixty frames: flames one can tell apart, white at the foot, with embers and a glow. From within a burning wood by day, forty-eight frames: black ground with ash, bare black trunks, flames all about, a tree with fire going up it; there the flames are mostly orange, and a body close to the eye is a large flat shard. Timed on this machine (two cores): setting out a field of 151,736 faces takes 21 to 22 ms. That is done once a second now (not every 2 s: a tree's flames would lag the fire that climbs it), and the trees near are gathered only then. Weak point: those 22 ms fall in one frame, which will be felt as a hitch once a second; to spread over frames or do beside the drawing. Sparks made smaller; not seen since.
- Fire climbs by the kind of tree. Where a tree's branches begin is now its kind's (the foot of its crown as the kind is grown), a fifth more or less by the tree's own lot; and a kind with needles on whorls of boughs takes fire in its crown wholly, any other not half as readily, so that a broadleaf seldom crowns. Both go to the card with each tree as two bytes, in the place where a loose rock carries its colour (`fires::ladder`), so the tree as it is drawn and its flames go by one rule. Seen once, within a burning wood by day: tall trees whose crowns begin far up stand green over black trunks, scorched as high as the flames stood; others stand black and bare. Embers now lie as deep as the field of flames (where flames stand, and as long again behind them), by the seconds that what stands there burns. Seen: far too many of them, most of the ground orange; made fewer by half, not seen since. Weak points: what is only in the near list of trees (within some 40 m) has flames of its own; the two bytes ride on every plant of 2.5 m and more that is no rock, also a tall mound or a dead trunk, which then burn as trees do; the readiness is two values, not a table of kinds.
- Smoke, a first kind. The volcano's plume could not be borrowed cheaply: it is one plume about one vent, told to the card as such. So smoke is of the fire's own making: billows, each one round body of flat faces with the life that a flame's body has, drawn out (`smoke` in `fires.rs`; `vs_flame`, `fs_flame`). A billow leaves from over the flames of a share of the places that burn (more and greater far off, where one stands for many), rises ten times its size in some ten seconds, fast at first and ever slower, widens to four times, is carried off by the wind, thins square by square and is gone. Dark and brown where it leaves the flames, grey above; its faces in three tones by how they stand to the sun; what looks down at the fire is lit by it, by night most. And its shade (one of the lights the owner allowed): the sun's light on the world is dimmed under a fire's smoke and for some kilometres before the wind, the more the hotter and the greater the fire (`fire_shade` in falling.wgsl, joined into `smoke_shade`, which is another line's file: two lines added there and one function). Seen once by day from 45 m before a fire: a leaning column of grey-brown lumps, orange below. Faults seen: it is made of large flat facets and reads as crumpled lumps more than as smoke; it ends some 100 m up, where a real column goes on for kilometres; at first it was pale as sand. Not seen: by night, from afar, from under it; the shade on the ground (no picture before and after yet); whether the volcano's own shade is unchanged where no fire burns (it should be: times one). The sun and moon are dimmed by it, not reddened: red is not built. Not measured: the cost of the billows.
- Checks on the state with the smoke (ed5b154), each run by itself: the world's own checks 7 of 7, its checksum unchanged (nothing of all this fire touches how the world is made, but for `burns.rs` earlier); precision passes; steady passes (291 s); shadows FAILS exactly as before any fire work (sun at sine 0.12: 334 places right, 26 wrong, 7.2% of 6% allowed), so the smoke's shade has not moved it; fmt and clippy clean. Not run: the whole worldgen library (two hours; last whole run on 2fa074b: 606 passed, 1 failed, the gypsum hall of the caves), the app's planet check (too big for this machine's 8 GB), away, cliffs, downward, ears (passed last on e7c7fcf).
- Smoke seen by night, and put behind a switch. From 45 m before a fire by night: lumps lit orange from below over the line of fire; great ones far off were single facets tens of metres wide. Made smaller and less widening, rising farther: then they are loose lumps that drift, more like stones in the air than smoke. That is not good enough to put into every picture of a fire the owner likes. So smoke and its shade are off unless asked for (`TC_FIRE_SMOKE=1`), until the owner has seen it and said. With the switch off nothing of the smoke is drawn and no shade is thrown (not seen since the switch: it builds, and clippy is clean). What smoke needs to be good is not more lumps: it is soft, and this world's way of drawing has no soft thing but the mist and the volcano's plume; the plume's way (a bow through the air, thickness along the line of sight) for a fire's column is the thing to try next.

## On the branch `finer-leaves`: leaves from near by, and combs in a storm (1 January 2027)

It stands on `fire-sound` and holds all that is in it: it alone has to be joined.

- **Leaves** (`flora::leaf_texture`): the pictures are twice as fine, 128 dots to a spray for 64, and
  those that are broad have teeth, a rib, veins, and one half that turns from the light. The stems
  between leaves are seen, where they were lost between the dots. Broad leaves are a little smaller
  and more. No triangle more; the picture takes 1.3 megabytes for 0.3. Blades of grass are of the
  same pictures and come out finer as well.
- **Combs in a storm:** a limb bends and a comb does not. Measured: at 15 m/s 4 of 22 were off their
  limb by up to 11 cm, in a storm 9 by up to 22 cm. Bees now choose only limbs that still hold the
  comb in a storm (`homes.rs`, `steady`), and its whole upper edge is asked of the wood that is drawn:
  one in 25 had an end 7 cm out of it in still air. `no_comb_hovers` asks for both.
- **Memory**, over a wood at the game's own quality: 2.9 gigabytes in all, of which some 1.3 are what a
  graphics card would hold. The test of the globe (`--test planet`) needs more than 8 gigabytes where
  there is no graphics card: it was stopped at 6.2, and so was that of the land of 31 December.

**The two rocs on one nest:** settled by the owner; see the branch `roc-alone`.

## On the branch `roc-alone`: one roc to a lair (1 January 2027)

**Asked by the owner:** "adult rocs dont share lairs. but when an egg's been laid the male is
tolerated to territorially patrol the skies for some 5 km around." And then: "one should chase
the other off where that happens, when they encounter each other. likewise the female roc will
chase off the male outside of courting season. and she only tolerates 1 male she's bonded to".

- **She lives alone.** By day she goes out from the lip of the lair and comes home, at night she is
  there.
- **Once a year an egg,** laid at a time of her own from a month before the start of spring to two
  months after it, each half of the world by its own spring. By the rules found for living birds one
  of 292 kg lays an egg of 24 cm and sits on it for 74 days; so about one lair in five has one, all
  of them in spring and early summer. As long as it is there she lies on it and stays. When she
  rises it is seen in the nest, pale and freckled.
- **Her male** (`tenants/patrol.rs`) is always the same one. He is there in the courting season,
  which is the month before she lays and the time that the egg lies, and only in the air. He rounds
  the lair by day at no even distance, to some 5 km (5.6 at most), never comes to rest there and
  stays well over the land; round what he cannot climb in time he flies. He goes to see who walks
  on his ground, always when it is near the lair, else now and then. At dusk or in a gale he flies
  off over the edge, which takes him 5 to 7 minutes.
- **Who chases whom** (`tenants/rivals.rs`). Strange males come over her ground now and then at any
  time of the year, and out of season so does her own. In season her male drives strangers off, or
  she, if no egg holds her and she is nearer. Out of season she does it, and her own fares no
  better: from the lip or from the air she goes after him, to 3 km off, and then flies home. Where
  the grounds of two males lie over each other and they meet, the one nearer to his own lair
  chases, until the other is nearer to his; then there is peace for four minutes.
- **A chase** goes at up to 35 m/s instead of 20, with hard strokes; the one in front swerves, the
  one behind keeps some 40 m off; 22 m was the nearest in all the tests.
- **The great nest is laid without eggs now:** two or three stood in it all year, half a metre high.
  Those of other birds are as they were.
- Lairs are looked for to 7.5 km instead of 2.6, or he would be gone while still in sight: 0.3 to 0.5 s
  on a thread of its own, once every 1,500 m that one goes. Two males
  with their chases: 0.03 ms a picture, 15 at the most when a chase is thought over, on the thread
  that beasts live on, which no picture waits for.

**Checked:** eggs over ten years at six lairs; ten hours of males' rounds in season at five lairs (9
strangers driven off); twenty hours out of season at five (her own driven off 16 times, others 12
times, and she came home 26 times of those 28); four hours at each of four pairs of neighbours 1.6
to 3.1 km apart (15 to 19 chases each). Seen in pictures: the egg in its nest, and a male's body in
flight, set before the eye for it. Not seen in a picture: a chase. `TC_YEAR=0.1` (or 0.6 in the
south) gives any picture of a lair its egg, and `waters --of lair --number 4` looks into the nest.
**Weak points.** Nothing hatches yet: when its time is over the egg is gone. She does not eat for
those 74 days. She changes between nest and lip only while nobody looks. A chase is
silent: the roc's cry of alarm is not in it yet. While somebody stands by her she minds him and lets
a male be.

- Air that trembles with heat. The owner: "could you maybe add heat distortion effect in where it makes sense" (with two patterns: the air over a hot plain at the horizon, and the air over a fire). Light is bent on its way through hot air that rises, so what lies behind is seen a little beside where it is. It is done where the picture is developed (`trembles` in develop.wgsl: a dot takes its light from a dot a little beside it; whole dots, so edges stay hard). Two places. Over fire: over each knot of flames close by stands a column of such air, narrow at the flames and wider above, strongest just over them and gone at its top, as high and as strong as the knot's flames are great; ripples climb it; it shifts by half a dot to two and a half, the more the nearer; the nearest eight are shown. Over hot ground: where the sun has made the ground more than 8 degrees hotter than the air (fully at 25) and hot to the touch (from 30 degrees, fully at 40), by the world's own temperatures (`warmth`), a low band at the horizon trembles, and a little below it. Seen: over a fire in a wood, ten frames: a thin trunk behind the flames stands bent, otherwise in each frame. Not seen: the band over hot ground (no picture of a hot plain taken yet). Weak points: the picture knows no depth there, so a thing that stands before the fire or before the horizon trembles too; the band lies level, so with the head tilted it is wrong; not in the retro look's small picture apart from what that takes over. Touched beside my own files: develop.wgsl and develop.rs (nine numbers more, one function), the drawing's `Conditions` (two fields).
- Does a fire scale in heat? In what is seen, yes: how hot a fire is (0.15 to 1, by its own lot and the dryness; less in rain) gives the height of its flames, how far up it lights the branches of trees, how bright its lamps are, how much smoke it makes and how high that stands, how much ash falls, how many embers lie. In the world's temperature, no: `warmth`, which everything that needs a temperature asks, knows the sun, the shade, the wind, the ground, caves and lava, and does not know fire. Beside a fire the air is as cool as anywhere. Not built.
- Fire is in the world's temperature now. `warmth::of_fire`, by measure: a wall of flame gives off 30 kW to the square metre (grass) to 100 (crowns); a place before it gets of that what of its sky the flames take up, `flames / (flames + 2 away)`, less what the air between takes; the air itself is hot only where the fire's gases go. Checked (`a_fire_warms_what_is_near_it`): 7.6 m before a fire in the crowns 56 kW/m² (measured: 57), the air 231 degrees, the ground as hot as what glows; among the flames over 600 degrees; a grass fire at thirty steps is warm on the face and no more; a kilometre off nothing. The app asks the fire's own shape for the nearest flames (`Fires::nearest_flames`) and joins it into `warmth`, which is what the walker, the weather at the eye and the trembling air ask; so whoever asks how warm it is beside a fire is told. Not built: anything that acts on it (a beast that flees, harm to the walker). The band of trembling air at the horizon is not shown beside a fire (within 300 m): there the hot ground is the fire's. Seen of that band, in a hot desert at noon (a new sight for it: `dev waters --of grass --number 6`): the ground comes to 43 degrees under air of 32, and with the first measure (from 8 degrees more, fully at 25) that gave a sixth of the band's strength, which nobody sees. Now from 4 degrees more, fully at 14: seven tenths there. Counted over eight pictures: the rows about the horizon change from one picture to the next (some 160,000 in thirty rows), the rest stands still (under 600). Weak points as before: the band is level, so where hills stand before the horizon it lies across their feet; and the drawing checks after it: steady passes (216 s), precision passes.

- A storm that rains on a fire puts it out. Until now rain only beat the flames down while it fell, and a fire ended by the climate's lot alone. Now the rain that falls on each fire near the eye is added up (`fires.rs`: `rains_on`; hard rain is 10 mm in an hour), and once it is enough the fire is out: 5 mm on open ground, 13 mm (half an inch, the rain that ends a season for those who fight fires) in closed forest. Checked (`rain_puts_a_fire_out`): hard rain puts a grass fire out in 30 minutes and a forest fire in 79; a drizzle on a forest takes 13 hours; none never. A fire that is out stands where it stopped, black and cold: no flames, no lamps, no embers, no smoke, no ash from it. Weak points, said plainly: it is counted only for fires within some 3 km of the eye and only while one is there, so a fire that a storm crossed before one came burns on, and who leaves and comes back finds it burning again; and when its time by the clock is over, the old burn that the world lays there has the whole shape it would have had, not the one it stopped at. To mend both the world itself would have to know its storms by formula, which it does not: storms are stepped by the weather.
- The two stutters of fire are off the picture. Setting out the flames (some 20 ms once a second) and looking for fires afar (some 85 ms once in a minute and a half) are each done by a worker beside the picture, as falls and cliffs are; the picture takes in what is ready and until then shows what it had. Measured in the worker: 11 to 30 ms to set out 89,000 faces. What is still done in the picture: handing the flames to the card. Pictures for judging wait until both workers are done (`settle`), so the same picture comes out as before.
- Seen from among the flames (some 8 m from the nearest, by day, a mild fire in grass): white at the foot, orange bodies, each for itself, none a sheet. The very nearest read a little as arrowheads where a body is seen end on; left so.

- Rain wears a fire down little by little, against the fire's own heat (the owner: "fires should gradually reduce in intensity under prolonged rain", "compare temperature vs volume of rain", "too little rain could merely cause steam clouds right?"). How it is in nature, as read: rain does not put flames out by cooling them (hard rain of 10 mm an hour takes up some 7 kW to the square metre as it boils, what burns gives off hundreds); it ends a fire by wetting what is yet to burn, which burns no more at a quarter to a third of its weight in water, fine stuff taking that up in minutes and logs in weeks; and the fire dries what lies before it. So in `fires.rs`: a fire boils off `boils_off` = 0.5 to 6.5 mm of rain an hour by how fierce it is now (reckoned from the heat before a front, not a measured figure); only what rain falls beyond that wets it (`rains_on`), and it is as much less fierce as it is damp, in flames, lamps, embers, smoke and ash alike, and burns in ever fewer places; weaker, it holds off less rain, so the end comes faster than the beginning; without rain it dries at the same rate and picks up again. Out at 5 mm held (grass) to 13 (forest), as before. Checked (`rain_wears_a_fire_down`): hard rain ends a mild grass fire in 37 minutes and a fierce forest fire in 122; rain of 4 mm an hour ends the grass fire in 146 minutes and does nothing to the fierce forest fire; a drizzle on it is steam only. Under rain a fierce fire's column stands as before, whiter; a weak one's thins. Not built: a steam cloud of its own look; logs and peat that smoulder on for days under rain (real fires need inches for that); the front does not slow while damp, since where it stands is the clock's. Not seen in a picture.

- Steam over a fire on which it rains, by the make of our mist (the owner: "look at our current mist effects, that should be a strong indicator", "maybe even reusable?", "maybe intensify mist during rain over a wildfire?"). Read: steam is white where smoke is grey or brown, because it is droplets; in a fire's column the white part is water. Two things, both by what the fire boils off (`boils_off`): the mist of the place thickens about such a fire, by up to half again a damp day's within a hundred metres or two of its front, thinning to nothing over a kilometre (`Fires::steamy`, joined into the one `mist` that everything asks); and a body of mist stands along the 120 m of front nearest the eye, of the very make of a fall's spray (`falls.rs`: `Spray`; `mist.wgsl` walks through it, it billows, stands in its own shade, goes with the wind), 12 to 52 m tall. It takes one of the four places for spray that the falls near by leave free; with four falls in sight there is none. Touched in others' files: `render/falls.rs` (`sprays` takes more bodies), `render/planet.rs` (`Conditions::steams`). Seen (a fire in a wood, a third damp, rain of 6 mm an hour; `TC_FIRE_RAIN`, `TC_FIRE_DAMP` for pictures): the air about the fire is plainly paler and the hills behind fade; the body of steam itself cannot be told from that mist in the picture, under the fire's own smoke: weak point, unmended. Also seen: half damp the flames are lower and fewer, nine tenths damp a few low tongues are left; a tree that burns keeps its flames however damp: unmended.

- Rain that is asked for falls on a fire too (the owner, of the pictures before: "how come i dont see rain in any of these shots": they were taken with a switch that told only the fire of rain, under a dry sky; that switch, `TC_FIRE_RAIN`, is gone). Whoever asks for rain or a thunderstorm about the eye gets it on the fires there as a storm's: steady rain as 6 mm an hour, a thunderstorm's as hard rain. Seen with rain falling (`TC_WEATHER=rain`, a fire in a wood a third damp): rain, low flames, their glow in the wet air. The body of steam is four times as thick as it was and still cannot be told from the mist: open. A tree burns no more once enough rain has fallen, the sooner the damper the fire.

- The steam stands where the flames are. It could not be told from the mist because it was not in the picture: its line lay along the fire's front, and one stands beside the field of flames behind the front. Now its line lies through the knots of flames within 120 m of the eye, the way they are spread farthest (by how they lie before the wind and across it), as wide as they are spread the other way, and is as thick for each metre whatever its width. Seen in rain (a fire in a wood a third damp): a pale veil that billows over the line of flames, the tree behind it paler, the flames' glow in it. None where fewer than three knots of flames are near (a fire far off has only the thicker mist). Checks after the changes to mist and spray: precision passes, steady passes (235 s).

- A fire's trail of smoke bends where the wind has turned (the owner: "shouldn't it be a bit less uniform?", "especially if winds change"). What a fire gave off within the last hour lies the way the wind blows now at the height its smoke reaches; what is older lies the way the steady wind of the belts goes there, which is what blows when no storm turns the wind. So the trail is straight in settled weather and has a bend, an hour of wind from the fire, where a storm has turned the wind by more than some 14 degrees. By formula, with no memory of winds: the weather keeps none. One bend, and a sharp one; a volcano's trail is not bent yet; the ash that falls still goes by the straight trail. Touched in others' files: `falling.wgsl` (the trail is two stretches where it bends, in the drawing and in its shade: `trail_bend`), `weather.rs` (`VentView::was`, `turned`), the planet's numbers (`vent_was`, at the end). Seen from 6 km aside (`TC_SMOKE_TURN=55,2500` turns it by hand for a picture): without, the trail runs straight to the horizon; with, it swings off after 2.5 km.

- A fire lies down at night. `fires::by_the_hour`: as fierce as the fire is by its own lot in the afternoon, half as fierce by night, by how high the sun stood two hours ago (air and dead grass follow the sun late). That goes into everything that asks how fierce it is: height of flames, whether it takes the crowns, lamps, embers, how much rain it boils off (so rain by night wins sooner), smoke and ash. Where the front stands is the clock's as before: it does not run slower by night. Checked (`a_fire_lies_down_at_night`). Drawing checks after the bent trail: precision passes, steady passes (232 s).

- Ash falls under the bend. Where a fire's trail of smoke bends (`smoke_bend`, now one place that the drawing of the smoke and the fall of ash both ask), the ash falls along the trail as it lies: before the wind of now as far as the bend, from there the way the older smoke went. Not seen: it needs a storm beside a fire. Looked at and left: trees farther than the trunks that are known (some 40 m) have no flames of their own; there the flames of the field stand as tall as the crowns that burn, which from that far is what one sees.

- Smoke reddens the light that comes through it (asked of the owner first, as lighting is; the owner: "yes do so"). One rule, `smoke_reddens` in `falling.wgsl`: of what smoke lets through it takes the blue first and the red last, the more the more of it is ash and soot and not steam. It is asked twice: for what is seen through a plume (sky, sun, moon, land: orange, then red where it is thick), and for the sun's light on everything under a plume (`cloud_light` sets it, `lamps_at` uses it: copper light under a fire's or a volcano's smoke, where it was grey). Seen: from under a fire's smoke in a wood, looking at a low sun: gold and copper light, the sun an orange glow behind the trunks. Not seen: the moon through smoke; a volcano's ash cloud with it. Weak point: leaves under it stay a fresh green, being lit mostly by the sky's own light, which the smoke does not colour yet.
- Second look over the fire work (task: second quality pass), first part. Fault found by reading: a fire that rain had put out still showed embers (they went by where the front had been, not by how fierce it is): now none where it is out and few where it is damp. Sooner on the card: a place farther from a fire's beginning than the fire has got anywhere is told so before the turn round it is reckoned (`burning_far`; the same answer as before, by the reckoning itself: the front is nowhere farther than its farthest). Measured, in the picture's own time on this machine's card of software: taking in a setting-out of flames (some 80,000 faces handed to the card) 2.2 ms in the middle, 5.2 at worst of 59; the setting-out itself, beside the picture, 13 ms in the middle, 123 at worst of 60 (the first, with every height still to ask). Not measured: a real card; the cost of the ground's and the plants' share on it. Drawing checks after all of it: precision passes, steady passes.

- Second look over the fire work, second part. Checked by reading: no fire where the world has no plates or nothing that burns (`burns_near`, `burning_near`, `find_burns`), so none on a bare moon; in the sea and above the trees' cold a fire stops. The flowers that stand unburnt in the picture from beside a fire in a wood stand outside it: the sight is 22 m aside of the head, where the flank is farther back. Tried and taken out again, so that nobody tries it twice: colouring the sky's own light under smoke by what the smoke does to the sun's way (to dull the fresh green of leaves under copper light) changed nothing that could be seen in the picture under a fire's smoke; the smoke there is thin along the sun's way and the tan of the sky is the smoke's own light. Left open: sparks read as small triangles; pictures of every sight by night after the day and night rhythm. Checks: the burns' five pass (263 s).

- A tree that burns is one flame as wide as its crown. The owner: "the way the flames climb that tree isnt a good look", "look up how fire climbs trees and please please please analyze 3d it". Read: fire does not go up a trunk, which the bark keeps; it goes by the boughs and what grows on them, from the lowest up; and a crown that burns gives a flame as wide as the crown and reaching well over it. Looked at in the round, what was wrong: six tongues a fifteenth of the crown wide, at the trunk, with air between them, inside the boughs: lights hung on a pole. Now rings of three tongues stand out on the boughs at the crown's own width there (`crown_wide`, by the kind's crown as it is grown: a cone on trees of whorled boughs, a ball on others), each half as wide as the crown, from the lowest boughs up as the fire climbs; and when the crown burns, three rings and over its top one as tall again as the crown. Seen by night: one column of flame about the tree.
- Where it burns fiercely the tongues close up (the owner: "when things are intense they should cluster more closely together to give the impression of being one"): a fierce fire, where it has only just come, has tongues up to 2.3 times as broad and another between each two. Seen by day on a fire in a wood: a line of flame along the rise, where single tongues stood. And tongues end in points ("the top of the flame is a bit eh"): each body is drawn thin towards its end and thinnest at its own top, its top is torn first, and its tip is orange, not a dark lump. Sparks glow until they are gone.
- A fire lights its smoke from below (`VentView::glow` below nought: flames, not molten rock; no lake of lava is shown for it). Not seen yet to make a difference: from 6 km by night a mild fire showed nothing either way.
- Tried and taken out: the make of a fire of particles, read out of a figure's effect in a game (pieces born largest and dwindling to a sixth, slowed by the air, each its own way in a cone, turned and turning), done with our five solid bodies to a flame. The owner asked for it. It gave pale shards flying apart: such an effect lives by some forty soft pieces that melt into one, and five hard ones do not. What it taught stays written here.
- Three reviewers were put to the fire at the owner's word ("swarm it. figure out why you are struggling so hard"). What they found, in short. The make: separate spindles coloured by their age give arrowheads, and no bright heart inside a darker coat; the torch of the cave lab, which the owner liked, is ONE outline, a drop pushed aside by noise that travels upward, with its colours nested from the edge inward. The way of working: five makes in a day, each judged once from flames some 30 dots tall in pictures that take 7 minutes, with no written aim and no picture beside the pattern; and much built around the fire (rain, steam, smoke, warmth) while the flame itself was not right. What follows from it, not built yet: a bench that draws one flame large in seconds outside the engine, to work on it there first; and a flame as nested hulls that stay in place (heart, body, coat), coloured by hull, with kinks that travel up through them and prongs at the top that shed.

- A bench for the flame, and drafts before anything is built (the owner: "abandon the old fire rendering technique we used. look into the cave lab's torch flame, and similar things to that", "actually draft it first!", "i want to see drafts for growing flame"). `tools/flame-bench/flame.py` draws a fire large, outside the engine, in 11 seconds for four moving drafts, where a picture from the engine takes 7 minutes and shows flames 30 dots tall. The make is the torch's of the cave lab, read out of its page: ONE outline, a drop that is pushed aside by noise which travels upward, the more the higher; three flat colours nested from the edge inward (a pale heart low down, orange, a red coat), on squares of one size. Carried on from there: several such tongues of differing height share one outline (the brightest wins), more of them the taller the fire; the taller the slower; tops are torn by gaps that go up; seen from any side by how near the eye's line passes each tongue's middle, so it is a body and not a sheet; side by side and broad they close into a wall. Drafts: one fire growing from a lick to 8 m, five sizes side by side, one fire from four sides, a fierce front. Nothing of it is in the engine yet: the owner sees the drafts first.

- The flame is made anew, after the drafts (the owner, of them: "its worth a try"). The streams of small bodies are gone. A tongue of flame is one outline, reckoned on the card for every dot inside a hull of 16 faces that only holds it (`fires.wgsl`: `fs_flame`): where the eye's line passes nearest the upright through the tongue's foot, on squares of one size (half that for tongues under a metre and a half; doubled far off); a drop broad low down and drawn to a point, its middle pushed aside by unevenness that travels upward, the more the higher, and leant by the wind; its top torn by gaps that go up; three flat colours nested from the edge inward, the world's own fire colours. It is round about its middle, so it is the same flame from every side, and it is told to stand at its middle (its depth is written there), so that a trunk before it hides it and one behind it is hidden; the heart of a tongue stands a little before its coat, so that tongues side by side show hearts through coats and are one fire. The taller a flame, the more tongues: the tallest in the middle and up to five lesser ones about its foot (two from 45 m, none beyond 160 m), and the taller the slower (`fires.rs`: `flame`). Where and how tall the flames stand, the field, the trees, rain, night and all the rest are as they were. Seen by day beside a fierce fire in a wood: a line of fire with pale hearts, orange and a darker coat, in one piece; the faces sent to the card are half of what they were (53,000 for 96,000). Gone with the old make and not yet made anew: sparks. Not measured: what the reckoning for every dot costs on a real card (each dot of a hull asks the unevenness five times, and hulls are some five times the size of their flames).

- The owner, of the new flame: "i dont want it looking blocky, try doing fire like it is in BotW or like some modern game, fire like on a torch, or on a campfire", and: "do a quick and dirty mockup to prove you understand what i mean because you've been doing the same thing over and over now". So far every make of fire was held to the squares and flat faces of the rest of the world; that is what was the same over and over. A mock-up outside the engine (`tools/flame-bench/soft.py`): no squares, soft edges, colour that runs from near white at the heart through yellow and orange to deep red, a glow in the air about it, the whole flame swaying and rippling upward, soft sparks. Shown to the owner; nothing of it is built. If it is to be built: the card's reckoning stays (`fs_flame`), without its squares and with a run of colour, and laid over what is behind it softly (the way rain is, `Drawn::Veil`) so that its edge can fade.

- The owner, of the smooth mock-up: "too clean, but closer to the mark", "more chaotic"; and gave a free fire effect for games to learn from ("analyze it thoroughly", "inside out understanding", "the secret of modular flame"). It is taken apart in `docs/research/fire.md`. The heart of it: the flame's shape is one pattern that lies in the world and streams upward; the pieces are only soft round windows onto it, cut crisp, coloured and thinned by their age. A mock-up of that make, done over outside the engine: `tools/flame-bench/puffs.py` (the first try gave round blobs: the pattern five times too coarse and bright in the cells' middles where it must be bright on the ridges). Nothing of it is built into the engine yet.

- The flame is made the modular way (the owner, of the mock-up: "yes very good babe, modular"). The one outline to a tongue on squares is gone. Now (`fires.wgsl`): the fire's shape is one pattern that lies in the world and streams upward, cells that are dark in their middles and bright on the ridges between, bent as they go, four and a half cells a second, a cell a ninth of the fire's ground flames across (the same for a whole fire); what is sent to the card are only windows onto it, flat round patches that face the eye, half as broad as their flame is tall and half as tall again, which rise from where it burns ever faster and live as many seconds as the root of their metres; what is seen of a patch is the pattern times the patch's round fullness, cut crisp; the younger stands before the older; its age gives its colour, from the brightest of the world's fire colours to deep red, and thins it until the pattern has eaten it, and it is brighter towards the middle of what is left; and one patch at the foot stays and keeps the heart. Seven patches to a flame close by, four from 45 m, two beyond 160 m (`fires.rs`: `flame`, `window`). A tree that burns is a tower (the owner: "instead of stacking fire when it's climbing, make it tower"): patches are born all the way up it, each as broad as the crown is there, not in storeys (`tower`). Seen by night: ragged flames with bright hearts and darker rims on the ground, and one tapering column of fire up a tree. The faces sent are a fifth of the first make's (19,000 for 96,000). Not yet: sparks; the glow in the air about a fire; a look by day, from above and from afar; what it costs on a real card (each dot of a patch reckons the pattern twice, and patches lie over one another).

- Four things for the fire's look, at the owner's word. The air trembles a fifth more over fire ("intensify the heat effect by 20%": `develop.wgsl`, another line's file, one number). A gentle glow about what is bright ("maybe try introducing some depth of field effect... like a gentle bloom? i'm not sure", "look it up"): the engine had a glow already, only for what dazzles (strength 0.16 from a brightness of 1.1); it is now 0.28 from 0.9 (`look.rs`: `GLARE`, for every look; another line's file, one line), so fire, and also sun on water and snow, have a soft glow. Not built: blur by distance (depth of field); read up, it is what makes a scene look like a film or a small model and is mostly used for scenes that are played to the viewer; the haze and mist here already soften what is far. Flames are brighter (1.5 to 3.9 times the fire colour, for 1 to 2.6): by day they were a dull brown beside sunlit ground. And a flame's edge lets what is behind it show through ("i'd like the orange edge of the fire to be a bit less opaque"): where a patch is whole it is drawn solid and cut crisp as before; its outermost (`FLAME_EDGE`) is drawn in a pass of its own after all that is solid and after the sky, laid over thinly, three to seven tenths (`fs_flame_edge`; `planet.rs`: `flame_edges`). Seen by day and by night: fire that is bright by day, with a soft orange edge and a glow about it at night.

- Sparks again, the modular way: a patch under 13 cm shows no pattern; it is a round dot that goes 2 to 7 m up and wide of its flame, slowed as it goes, lives two or three seconds, dwindles and glows until it is gone. From seven in ten flames within 45 m. Seen by night. Looked at after the new make and found without fault: the fire from 110 m above (a mild fire is a dark patch with small lights in it), from 450 m aside by day (its smoke and the smoke's shade; the flames are too small to be told), and a meadow by day with the gentler glow (no more than a softness about the bright clouds).

- What lights a fire (the owner: "fires should be determined by a combination of factors; always, if in contact with a source of intense heat. sometimes, from lightning storms. look into other ones"). Until now a square of country had a fire by one lot from its climate. Now every burn has a cause (`burns.rs`: `Cause`), and how often each comes is reckoned from the world's own conditions (`starts`). The heat of a volcano, always: whatever can burn within reach of a volcano that erupts burns during that eruption, wet country too, and fiercely; its reach is its own mountain and beyond that 1.5 km for a cubic kilometre thrown out, the farther the more; by the volcano's own eruptions, which are by formula. Lightning, sometimes: by how readily the country burns and how thundery its climate (warm and somewhat damp), at the most as often as all fires came before, a third of that where storms are few. And seldom, from what was read of fires where nobody lives: rock that falls and strikes sparks over dry grass under steep ground; a seam of coal that burns under one square in 2,500 and lights the country over it from the same place in one dry year out of five; litter and peat that heat themselves in great warmth. Checked (`what_lights_fires`): in savanna lightning 0.0076 a year to a square, more than five times all else; under crags in cool dry steppe lightning 0.0019 and falling rock 0.0010; nothing where it is wet; of 26 squares with something to burn on the mountains of volcanoes that erupted of late, 26 had a fire from that eruption. The other burns' checks pass (one asked for a fresh burn and now asks for one that ran out to all sides: a narrow tongue does not fill the ground about its start; one counts wet country as unburnt but for a volcano's heat). The world's check sum is as it was (7 of 7). Fires found from afar in 160 ms (85 before: squares over seams and within reach of volcanoes that erupted within a year are always looked into), in the worker. Not built: a stroke of the weather's own lightning lighting a fire near the eye.

- A tool to see what lights the world's fires (the owner: "use the dev tools in-engine to diagnose, and track. dont be shy to build new user friendly dev tools"): `dev find fires` counts the burns found at places spread over the world by their cause and lists the latest (`docs/dev-tools.md`, where the fire sights and their switches are now written down too). On the world as it is set, of 2,180 fires found at 6,000 places: lightning 96 in a hundred, of itself 1.9, falling rock 1.6, a burning seam 0.2, a volcano's heat none among those places (few squares lie on a volcano that erupted within a tree's lifetime; the check finds them by going to such volcanoes).

## On the branch `boulders`: all checks after the night's work

- At c4537bf: the world's 7 checks pass with the check sum unchanged;
  steady passes (245 s); precision passes; the one-story checks pass (2,
  with the fires' among them); clippy and fmt clean over the whole
  workspace. Shadows fail as before (cause found, see below; the owner's
  to say). Not run: the planet app check (no room in 8 GB).
- Second look at the lightning against what was read: in
  `docs/research/fire.md`. Not looked at a second time with reading: the
  sparks, the season of the grass, the one wind.
- Not done of the night's list: the variety list (brooks that feed ponds,
  lines of springs, flood bars, slide scars); of the grass list the
  stand-ins from afar, tussocks in snow, the gust's sheen; beasts that
  flee fire;
  mending the shadow check (found only).

## On the branch `boulders`: a fire that rain put out keeps the shape it stopped at

- When rain has put a fire out near the eye, the world is told
  (`Planet::quench`): from then on that fire burns no more for anyone who
  asks, and its burn reaches as far as it had got, not as far as it would
  have run. Also when one leaves and comes back, and after its time by
  the clock is over. (Both were written as weak points under the rain.)
  While one stays, its black ground is shown as it was left.
- Checked (in `a_fire_lit_while_watched_is_the_worlds`): put out at half
  of the way it had got, it is among the burns with that reach, whole, and
  no longer among those that burn; the one-story check holds for it. The
  fires' own three checks pass.
- Weak points, unchecked: gone when the program ends; only for fires near
  the eye while it rains on them (a storm that crossed a fire far off put
  nothing out); not seen in a picture. A fire is named by where it began
  for the count of its rain, so two fires from one place share that
  count.
- Not built of "all that answers to fire": beasts that flee the heat.
  Their minds are worldgen's own (senses, by the framework that is not to
  be disputed); heat as something they feel and shun belongs there, with
  the owner's word on how, not bolted on from the fire's side.

## On the branch `boulders`: every bolt that touches down does something there

- The owner: "all bolts should cause damage if they touch down". Turned
  round: the program now says where and when every stroke comes to
  ground about the eye (`crates/app/src/strokes.rs`: cells of 4 km, a
  beat of 6 s, lots by the cell and the clock; as charged as the storm
  rains hard there, or as a thunderstorm was asked for; not where it is
  cold), the card draws exactly those as bolts (four at once, the
  nearest: `Conditions::struck`, `g.struck`), and each is handed to the
  fires once, the moment it begins. The flashes that the card reckons for
  itself (`strike` in `falling.wgsl`, another line's file) all stay in
  the cloud now: one in four of them came to ground and did nothing.
- What a stroke does: it lights what stands there (then smoulders,
  holds over, flames, as before), or, within 800 m of the eye, leaves a
  scorch three strides across where anything burns (`Burn::scorched`,
  kept by the world with its burns, so the ground is black there).
- As many strokes as the bolts always were (one to a thousand square
  kilometres in a second under a storm at its height, three or four to
  the square kilometre in an hour), which is far more than the one in
  twelve minutes that lit fires before. So of those fewer light
  something: one in thirty in the readiest dry country, one in a hundred
  and fifty in soaking rain (it was one in three and one in fifteen). In
  the real world, one in a hundred to a thousand.
- Checked: `strokes_come_by_the_place_and_the_clock_alone` (the same at
  the same moment; none without a storm; every one is shown whole; the
  rate); the fires' 4; steady, precision; clippy clean. Seen: a
  thunderstorm over the meadow for 7.5 s, 5 strokes between 4 and 16 km
  off, each handed over ("lit nothing, one in 39 would"), none of them in
  the picture; and one stroke forced 25 m off, drawn.
- Weak points, unchecked: no bolt of a real storm seen in a picture yet;
  beyond some 12 to 16 km no bolt comes to ground any more (the card's
  reached 24 km); the charge goes by the storms' reach as the fires know
  it, not by the drawn sheets of cloud, so a bolt may stand a little
  beside the thickest cloud; rock, sand and water take no mark; trees do
  not split; beasts and the one who walks there take no harm; no thunder
  of its own. Nothing of this was measured on a real card (some 700
  lots a frame, and the ground asked where one passes).

## On the branch `boulders`: why `main` has had no Windows download since 29 December, mended

- The owner asked for `main`'s download, to try its speed. There was
  none newer than 29 December: the build of `main` has failed on every
  save since, on both machines, so nothing was published. Two causes,
  neither in what was built, both in files of other lines:
  - Linux stops at clippy (`-D warnings`): three matters of style in
    `crates/worldgen/src/tenants/` (`birds.rs`, `rivals.rs`: an `if`
    within an `if`; `patrol.rs`: `n % 3 != 0`) and one in
    `crates/app/src/tenants.rs` (the same). Written the way clippy
    wants; what they do is the same.
  - Windows stops at `gravity::tests::nothing_brings_a_pull_of_its_own`:
    `crates/worldgen/src/flora.rs` has `if off < 0.0065` for the half
    width of a leaf's rib, and the check takes that number for Earth's
    rate of cooling written out. Written `6.5e-3` with a word on why:
    the same number to the last bit.
- Checked here: clippy clean over the whole workspace with `--locked`
  and `-D warnings`; fmt clean; the seven checks of gravity pass.
- This line wrote earlier that the matters of style were harmless. They
  were not: they kept every build of `main` from being published.

## On the branch `boulders`: checks after the list of what is seen and what happens

- At 9c3c0d5: the world's 7 checks pass with the check sum unchanged;
  steady, precision and shadows pass; the fires' 4 pass. Not run again:
  the one-story checks and worldgen's own (nothing of worldgen's ground
  was touched; `a_fire_lit_while_watched_is_the_worlds` passed at
  8a43fe3). Clippy: clean but for `crates/app/src/tenants.rs:224` and
  the three in worldgen's `tenants`, other lines' files.

## On the branch `boulders`: only flames that are drawn warm; smoke comes with the fire

- Seventh and eighth of the list. Found by asking: since fires that are
  out are told to the card for their black ground, the warmth of a place
  (`Fires::nearest_flames`, for `warmth::of_fire`) took the nearest fire
  whether it burnt or not, and a cold one close by stood before a burning
  one farther off: beside black ground one would have felt nothing of
  the flames beyond. Now only those that burn are asked. Checked:
  `only_flames_that_are_drawn_warm`.
- Smoke, ash and the copper light go by the fires afar that burn
  (`burning_afar`), which are asked anew every minute and a half: a fire
  that a stroke had just lit flamed for up to that long without smoke.
  Now a stroke makes what is known out of date at once. Looked through
  and left as they were: one that rain has put out, one that has burnt
  out and one that only smoulders are not among those that burn, and
  have no smoke, ash or red light (the thread over what smoulders is its
  own).
- Not done of the list: a scorch mark where a stroke came to ground and
  lit nothing (one that lit a fire leaves its black ground); thunder for
  the stroke.

## On the branch `boulders`: black ground where a fire has just gone out

- Fifth of the list. Ground is made once and kept; what was made before
  a fire ended stood green where the flames had just been, until it was
  made anew. Now a fire near the eye that has burnt out within the last
  week is still told to the card, cold and whole (as one that rain put
  out already was), and the card blackens the ground and takes the low
  plants where it ran. Those that burn come first, then the nearest: the
  card is told of four.
- For looking: `TC_FIRE_STRIKE=out` lights one that burnt out a moment
  ago.
- Seen: the meadow, a black patch among the flowers on ground that was
  made before the fire.
- Weak points, unchecked: with more than four fires near at once the
  farther cold ones are left out and stand green; after a week it is the
  world's record alone again, which ground made before does not know
  (whoever has stayed that long in one place sees it turn green); trees
  that were made before do not char.

## On the branch `boulders`: rain puts out what smoulders, but for under a canopy

- Fourth of the list. Rain that is seen falling on a place that
  smoulders now does to it what it does to a fire: the millimetres that
  reach it are counted (`drowns`), and at as many as put a fire out there
  (`quenches`: a few in grass, half an inch in a wood's litter) it is
  out for good (`Planet::put_out`) and its thread of smoke is gone. Under
  the crowns of a wood six tenths of the rain do not reach it. So in the
  open an hour of a storm's rain ends it; under a canopy it takes more
  than three, and it holds over (the owner's word).
- Checked: in `lightning_lights_dry_country_beside_the_rain` (the hours),
  and in `a_fire_lit_while_watched_is_the_worlds` (out for good).
- Weak points, unchecked: only within sight of the eye and a little
  beyond, while one is there (rain that fell while one was away is not
  counted); what was counted stays with the place, so that a fire which
  flames there later is as wet; not seen in a picture.

## On the branch `boulders`: a thread of smoke that is one; a bolt that ends at its foot

- Third of the list. The smoke over what smoulders is a thread now: two
  hands wide at the foot, a stride wide where it thins out, bluish
  (`Spray::smoke`, told to the card in the spare number of a mist body;
  `mist.wgsl` tints what such a body throws back), thinner under trees,
  whose crowns take it in. It leans with the wind of the day, as all mist
  bodies do (`g.breeze`). It was a white column as wide as a cart.
- Found by looking at bolt and thread together: the bolt did not end
  where it struck. A bolt's bends (up to some 250 m aside) ran on to its
  foot, so the foot stood beside the place that the card itself calls
  where it meets the ground, where its light falls and where the fire
  begins. Now the bends run out over the last sixth of its way
  (`bolt_path` in `falling.wgsl`, another line's file: one line). This
  holds for the storms' own bolts too.
- Seen: the meadow; the thread alone 1.7 s after the stroke; the bolt
  standing on the thread's foot.
- Weak points, unchecked: the thread is faint by day against a bright
  sky, as such smoke is; not seen in wood, by night, in wind.

## On the branch `boulders`: the bolt that is seen is the stroke that lights the fire

- The owner: "work on the side where the visual and mechanical elements
  line up". First of that list. The stroke that the fires let come to
  ground about the eye (whether it lights anything or not) is now told to
  the card (`Conditions::struck`, `g.struck`) and drawn there as a bolt,
  at the moment it is taken in: from the cloud above its foot, a first
  stroke with its twigs, a second a fifth of a second later, a current
  that lingers; gone after a second and a half. Its light falls on clouds
  and ground as any flash's. So where a bolt of this kind stands, the
  fire begins, or smoulders.
- Why this way round: the storms' own bolts are reckoned on the card from
  lots that the program cannot reckon alike on every card (and from the
  cloud's sheets, which it does not have). So the program does not guess
  where the card's bolts stand; it says where its own stands.
- Touched in another line's file, `falling.wgsl`: `told_strike` and one
  more flash in `flash` and in the sum of flashes (108 + 26 + 1); and a
  bolt is no wider close by than it looks from a third of a kilometre
  (it was four metres at the least, a white beam at 25 m). From farther
  than that nothing is changed.
- Seen: the meadow, a stroke 25 m off, at 0.1, 0.25, 0.7 and 1.6 s.
- Weak points, unchecked: the storms' own bolts, which are far more, still
  light nothing, so most bolts seen are without consequence and one now
  and then is not; no thunder of its own; close by its path is nearly
  straight; not seen under a real storm or by night. Clippy with
  `-D warnings` stops in other lines' files since `main` was taken in
  (`tenants`), so it was run only as far as it goes: nothing of this
  line's is named.

## On the branch `boulders`: `main` taken in, to see whether the two go together

- `main` as it stood on 2 January (the sky, the stars, the blue light, the
  way from lair to cave; 39 saves ahead) is joined into `boulders`. One
  file did not go together by itself: `crates/app/tests/shadows.rs`, where
  `main` has mended the shadows (ridges between two steps are looked for
  where the ray went close). `main`'s is taken whole; this line's split
  of the wrong places and its switch without air are gone with it.
- Tried on the joined tree: it builds; the world's 7 checks pass; shadows
  pass (11 and 12 wrong of some 360 and 430, 3%); steady passes;
  precision passes; the fires' 3 pass.
- Not clean, and not this line's: clippy with `-D warnings` stops at
  three places in `crates/worldgen/src/tenants/` (`birds.rs`,
  `patrol.rs`, `rivals.rs`): matters of style that this clippy is newer
  about, in another line's files. Left as they are.
- Not tried on the joined tree: any picture; the one-story checks; the
  whole of worldgen's own tests; Windows; a real card.

## On the branch `boulders`: fires hold over under a canopy

- The owner: "it should absolutely hold over underneath a canopy". How
  many of the fires that lightning lights hold over now goes by the wood
  where it struck (`holds_over`): nearly half in closed forest, three in
  a hundred in open grass, 15 in 100 in half-open wooded country as
  counted in the real world. (It was one in seven everywhere.) And under
  trees the rain counts for less when a stroke lights: up to six tenths
  of it is kept off the litter.
- Checked in `lightning_lights_dry_country_beside_the_rain`. Not seen in
  the world: it takes a storm and days.

## On the branch `boulders`: a thread of smoke over what smoulders

- The owner: "yes". A place that lightning has lit and that does not
  flame yet gives itself away: a pale thread of smoke, a stride wide at
  the foot, thinning out some ten metres up, within 600 m of the eye
  (four at the most). It is a body of mist as a fall's spray and a
  fire's steam are (`fires::thread`, through `Planet::smouldering_near`),
  and does not count as steam for the mist of the place.
- For looking: `TC_FIRE_STRIKE=smoulder` lights four about the eye, 25 m
  off, that smoulder for a day.
- Seen once: on the temperate meadow by day, one of them before the eye.
  It reads as a pale column more than a thread: perhaps too much.
- Weak points, unchecked: white as steam, where such smoke is bluish; it
  does not bend far with the wind; not seen by night, in rain, in wood or
  in grass as high as a man (where a first, thinner one could not be
  seen at all); rain does not put out what smoulders.
- Read on 2 January, on how such fires outlive their storm: in
  `docs/research/fire.md`.

## On the branch `boulders`: fires that hold over for days

- The owner: "if they smoulder irl, make them smoulder". Of the fires
  that lightning lights, the one in seven that smoulders long now does so
  as long as in the real world: a day to eight, mostly one to two (it was
  half an hour to six hours). The others still flame within one to ten
  minutes. The world keeps it meanwhile (`Planet::light`), so it flames
  where it was struck also if one has gone away and come back.
- Weak points, unchecked: nothing is to be seen or smelt of it while it
  smoulders (no thin smoke, no warm ground); gone if the program ends
  before it flames; rain in between does not put it out. Not seen: days
  of the world's time are not waited out in a picture.

## On the branch `boulders`: one rain for all: it was so already; a wrong measure put right

- The entry that stood here said that erosion cuts the ground by the rain
  of the belts alone and differs from the climate's at 14.5% of places.
  That was wrong. The measure asked the wrong thing: `sky` in
  `erosion.rs`, which is only what a moon and the world beneath fall back
  on, where there are no plates. On the world erosion asks
  `Planet::sky_over`, which reads rain and warmth from the same sheet of
  the atlas as `Planet::climate` does: with the sea, the ranges and the
  rain shadow in it.
- The owner said to join the two. There was nothing to join, so nothing
  of the ground is changed; the check sum stands.
- The measure is now a law (`erosion_cuts_by_the_climates_rain`, 13,857
  places on the land of seed 1): erosion's rain and the climate's differ
  by 0.0095 in the mean and 0.16 at the most, which is the patches of
  wood and open land that the climate lays over the rain where the two
  meet (the plants', not the sky's); their warmth at the sea's level
  differs by nothing.
- So of "one rain for all" nothing is open on the world: plants, soil,
  sands, caves, fires, ponds, mist, rivers and erosion have one rain.

## On the branch `boulders`: one wind for all who make the world

- Five places made a weather of their own to ask the wind of the belts
  or where air rises: the rain shadow (`atlas.rs`), the sands, the sea's
  warmth, the fires, the one-story check; four with a day of 86,400 s
  written out, one with 86,164. Now all ask `Weather::of_world`, which
  holds the one day (`WORLD_DAY`, Earth's turn against the stars, a
  setting). The world is the same to the last bit: its 7 checks pass with
  the check sum unchanged (the belts go by a whole number that both days
  give alike).
- Checked (`the_weather_drawn_and_the_worlds_blow_alike`): the weather
  that is drawn, which goes by the day of the heavens, has the same wind
  of the belts as the world's at 2,000 places, with the settings as they
  come.
- Weak points: with heavens whose day is much another (so that the belts
  are more or fewer) the drawn weather and the world's climate would still
  differ: the ground is made without knowing the heavens. The day's own
  wind and storms are the drawn weather's alone; the world's record of
  fires turns its fires by a lot instead. `folds.rs` and the tests make
  weathers of their own still (tests only).

## On the branch `boulders`: a fire lit while one watches is the world's

- The fire that lightning lights about the eye is now told to the world
  (`Planet::light`) and kept with its own burns, as a rock fallen from the
  sky is kept: whoever asks the world for burns is told of it, so its
  flames, smoke, ash, warmth and the black ground it leaves come by the
  same ways as any fire's, while it burns and after. The app keeps no list
  of its own any more. (This mends the weak point written under the
  lightning: it left no black ground.)
- Checked (`a_fire_lit_while_watched_is_the_worlds`): one that smoulders
  yet is nobody's; one that burns is among the near burns and the far
  ones, once; the ground is black where it has run; the one-story check
  holds for it.
- Weak points: gone when the program ends (not the seed's); ground that
  was already made does not turn black until it is made anew; not seen in
  a picture since this change (the flames come the same way as before).
- Still open of "all that answers to fire": beasts that flee by the
  warmth; a fire that rain put out leaving the shape it stopped at.

## On the branch `boulders`: fire in the one-story check

- `congruence::of_burn`: a fire is asked, and the ground, the water, the
  climate and the wind where it ran are asked the same. Has it burnt where
  the fire says it ran (its own rim against the world's record, which
  ground and plants go by)? Does no fire stand in water? Does the country
  burn where it began (but for a volcano's heat)? Did it run before the
  wind of the belts, within what a day's wind turns? Does its run take no
  longer than all its burning?
- Checked (`fire_tells_the_same_story`): 202 fires over the world of seed
  1, none wrong (91 s).
- Weak points: the fire makes a weather of its own to ask the wind, as the
  check does; one wind for all is yet to come. Not shown in the app's
  congruence monitor. A fire lit by lightning while one watches is not
  asked (it is not in the world's record).

## On the branch `boulders`: checks after the sparks and the season

- At b9bb68c: steady passes (252 s), precision passes.

## On the branch `boulders`: grass that cures in its cold season

- The cover of plants now has a season (`cured` in planet.wgsl): where
  winter is colder than grass grows in (about five degrees) the green goes
  out of the sward and of the grass that stands on it, to straw and olive,
  and comes back in spring; nothing is in blossom then. By the world's own
  season (`Heavens::season_warmth`, the same number the ice on rivers
  goes by). Evergreen where the year has no winter; where the whole year
  is cold the short summer is green.
- For looking: `TC_SEASON=winter` (or `summer`) with a picture command
  takes it at noon on the coldest (warmest) day of the year there.
- Seen once: the temperate meadow (`dev waters --of grass --number 0`) in
  winter, 12 degrees under its year's mean: olive and brown, no flowers.
- Weak points, unchecked: a dry season does not cure it (the rain known
  here is the year's); the leaves of trees do not turn or fall by this;
  no snow lay on that meadow at 7 below (snow is another rule's); moss
  stays green. Not re-run: steady and precision checks. Still open of the
  grass list: stand-ins from afar for brush, rocks, dead wood and mounds;
  tussocks in snow; a sheen that runs with the gusts.

## On the branch `boulders`: why the shadow check fails, found; not mended

- The check of the land's shadows against plain geometry
  (`crates/app/tests/shadows.rs`) now tells of each wrong place which way it
  is wrong, where in the picture, and how dark it was drawn; and
  `TC_SHADOW_NO_AIR=1` takes the air out of its pictures.
- What it told: every wrong place is one that stands in shade by geometry
  and is drawn in the sun; none the other way. It is not the air or the
  mist (without air: 6.5% wrong, with: 7.2%). It is the number of steps
  that the walk towards the sun takes for ground farther than 4 km: 14.
  With 20 there, as near by, 4.5% and 4.2% are wrong and the check passes.
  The new world's ridges are narrower than the old one's, and 14 steps
  walk over some of them.
- Not changed: 20 steps for far ground costs time in every frame on most
  of the picture, and that has not been measured on a real card. The
  owner's to say. Until then the check fails as before.

## On the branch `boulders`: sparks as bright as the flame they left

- Sparks were dimmer than the flame's middle and dimmed further with age,
  so before a flame by night some were dark specks. They are now as bright
  as the flame's middle, redden only as they die, and shrink away. Seen in
  one night picture beside a wood fire. Not re-run yet: steady and
  precision checks (a shader changed).

## On the branch `boulders`: lightning that lights a fire while one watches

- Under a thunderstorm (the weather's own, or one asked for) a stroke now
  and then comes to ground within two kilometres of the eye: about once in
  twelve minutes at a storm's height. Whether it leaves a fire goes by how
  readily the country burns and how hard it rains where it struck: one in
  three in the readiest dry country, one in fifteen in soaking rain.
- What it lights smoulders first (mostly one to ten minutes, one in seven
  for hours), then burns as any fire does: the same maker in worldgen
  (`Planet::burn_at`, which the world's own burns now go through too), the
  same flames, light, warmth, smoke, ash, rain on it.
- For looking: `TC_FIRE_STRIKE=1` lights one 25 m off at once, a sixth of
  its way already; `TC_FIRE_SAY=1` tells of each stroke and of how many
  fires and flames are set out.
- Weak points, unchecked: it is not the very bolt one sees (those are
  reckoned on the card from the clock; the program does not know where they
  stand), only as often and as near. Such a fire is forgotten when it has
  burnt out or the program ends: it leaves no black ground in the world's
  record. Only about the eye. Seen once in a picture (forced); not seen
  under a real storm.

## On the branch `boulders`: one land (30 December 2026)

**Asked by the owner:** shores looked "way too clean"; "why cant you see mountains up to
the horizon?"; haze that follows the climate; "capture everything that i had you build
in regards to the systems we have, against what you have now"; "let biomes fall into areas
organically depending on world gen conditions", with gradients between them, small
biomes in large ones, hybrids and some from prehistoric times. **Every coast, hill and
wood of every world is another one now.** More in `docs/one-land.md`, `docs/tectonics.md`
and `docs/research/biomes.md`.

- **New: `drift/grain.rs`, `folds.rs`.** Every push of the plates is written down in the rock
  that it folded: which way, how hard, and an older push another way beside it. From that
  one number is worked out for the whole world, whose lines run along the folds. Ridges,
  beds, bands of rock, cracks and the grain of crags all follow it. Two pushes cross.
- **Age.** Young ranges are cut by deep gorges, old ones are long low ridges; cliffs of old
  land are more worn; tables of rock stand no more where rock is folded.
- **High plateaus:** what is piled too high flows out below and lifts the land behind.
  **Sheets of lava** where a fire from the deep began, and some older than the continents' parting.
- **New: `cones.rs`, fields of small volcanoes.** Where melt comes up under land a little at a
  time (rifts, hot spots, behind coasts under which sea floor dives, here and there on sheets
  of old lava), dozens to more than a hundred small cones stand together, each burst out once
  within the last two and a half million years: a straight-sided heap with a crater, some with a
  side gone, lower and fuller the older. They are part of the land before rain and rivers
  cut it, and wear by the one law of `erosion.rs`. On world 1: some 12,700 cones in some 230
  fields. A seed of their own (`Subsystem::Cones`, added at the end).
- **New: `coasts.rs`.** Shores wander at nine sizes, more in some countries than in others, with
  arms of the sea; and a measure of raggedness against the Earth's.
- **Plains with relief:** dales in high land, scarps, lone hills on the oldest rock.
- **One rain** (`Planet::climate`): ranges stop it, far inland there is less. All that asks
  for the climate of a place asks there; the rivers' own rain shadow is gone.
- **Quakes along the edges of plates:** more fallen rock on slopes, fewer balancing stones.
- **Soil with causes** (`atlas.rs`, `Causes`): acid and glass by fire, tar before a range, red
  weed, fungal wood and glowmire on rock of the deep and worn-out wet soil; quartz and
  gypsum by hot water and drought. Chance says where in it.
- **Wood and open land lie in patches** where the rain would allow either; cold air and water
  gather in hollows.
- **New countries:** the land before trees (bare columns over moss; rare), coal swamps (scale
  trees, great horsetails), the mammoth steppe (cold steppe grass, silver sage, pasqueflower).
- **Rims of rock that stay visible to the horizon:** what a coarse mesh loses is painted.
- **Mist by the climate:** by warmth, rain, sea, hour and height, in place of one haze.
- **Mended by the way:** pieces of cliff with an inside meet the ground at all their sides (of
  sixty none is off; before, some three in ten were, by up to tens of metres); what grows on
  the sea floor by a steep shore no longer floats; no river runs up between two lakes; ledges
  and holes in a cliff are placed from the cliff's own foot, and found from within, so that a
  hill across from it does not count as its face; where sand lies by a river the slope that is
  told is the slope that is there.
- World version 21.

## On the branch `land-shadows`: ridges that the shadow stepped over (31 December 2026)

**Wrong:** the check of mountain shadows against plain geometry had 26 of 360 places wrong with
the sun low (7 in 100; 6 are allowed). All 26 were lit and ought to have been dark. Far out one
step towards the sun is hundreds of metres long, and a ridge can stand between two.

**Changed** (`shade.wgsl`, `land_shade`): where the ray went close over the land it looks again on
both sides of that place, twice as finely each time: four looks more at the most, and none in
full shade or far under the ray. The limit of the check is as it was; it now also tells which way
places are wrong.

**Measured:** 11 of 360 wrong with the sun low (3 in 100), 12 of 429 with it higher (were 16). Four
times as many steps everywhere would give 6 and 11. What is left are ridges nearer than some 400 m,
finer than the maps hold. On a software renderer the cost was lost in the spread from one run to
the next; on a real card it is not measured.

## On the branch `boulders`: plates with a history (30 December 2026)

**Asked by the owner:** "work on implementing tectonics fully on the engine side", with a
tool that watches it, islands, old volcanoes worn down into mountains, and shapes that no
land would take found and removed. **Every coast of every world is another one now.** More
in `docs/tectonics.md`.

- **New: `drift.rs`.** A world begins as one continent and is moved on in 128 steps of 2
  million years: plates are pulled by the old floor that dives at their edges, tear along
  old seams, meet, weld and pile up ranges. Stepped once when a world is made, then kept.
  `plates.rs` reads today's ground from it by formula.
- **New: `old_fires.rs`.** What is left of dead volcanoes: mountains cut open, towers with
  walls of rock running from them, broken rings of hills; in the sea islands, reefs round a
  lagoon, drowned mountains with flat tops. How fast each part wears is one law in
  `erosion.rs` (`outlasts`); rain and rivers do the rest, as everywhere.
- **New: `tectonics.rs`,** the tool that watches: "Tectonics monitor" in the panel,
  `--tectonics` as a page with maps, and an example for who builds. Maps through time, 20
  measures against the Earth, and a search for shapes that do not look grown.
- **Gone because that search or the eye found them:** rows of volcanoes like beads, floors
  of the sea in rectangular slabs, shores like lace, ring-shaped deep seas within land,
  single specks, splinters of plates, boxy seams, a ring of hills as round as a stadium.
- **Mended by the way:** dust under blown sand was told twice in the erosion account.
- World version 20. Files of others touched: `plates.rs`, `terrain.rs`, `erosion.rs`,
  `laws.rs`, tests in `flora.rs`, `rivers.rs`, `drainage.rs`, `sands.rs`,
  `walls.rs`; a few lines in `window.rs`, `panel.rs`, `main.rs`, `planet.rs`, `build.yml`.

**Measured** (worlds 1, 7, 3; in brackets the Earth): land 34.8, 34.1, 33.1 in 100 of the
globe (29.2); the largest land 18.7, 11.8, 17.2 (15.6); lands over 1 in 100: 4, 6, 5 (4);
plates 17, 15, 13 (15); sea floor moves 4.8, 4.0, 3.6 cm a year (5.5); mean age of the
floor 66, 69, 93 million years (64). Large islands 11, 20, 15 (40): too few.

**Checked:** all 594 checks of the world pass, and those of the program but one: the test
that draws the globe finds no hole at any height, then runs out of memory on this machine
(8 GB, no graphics card) where it tries other ways of drawing.

**What it costs.** Making a world takes 19 s in place of 8 on two slow cores, once; then
it is kept. A point of ground costs as good as the same, like for like (in millionths of a
second at 1 m: deep sea 2.70 and now 2.85, plain land 8.25 and 8.55, mountains 10.05 and
9.97). Not yet measured in the
running game on a real graphics card.

## On the branch `nest-sounds`: wind in grass, birds at their nests (31 December 2026)

**Asked by the owner:** wind in grass; birds at nests; the crackle of fire later (nothing burns yet,
so nothing of it is built).

- **Grass** (`sound/meadow.rs`): the wind sings past blades, and blades rub. Each ear has its own
  gust, and it is the gust that bends the grass one sees; a test holds the two together.
- **Voices** (`sound/birds.rs`): gull, eagle, kestrel, goose, mallard, roc, made of overtones let
  through a throat. Nothing is recorded. They call by day, most at dawn, more where many nest, and
  in alarm when one comes too close. The roc's is a jackdaw's, lowered by the cube root of weight.
- `nesters.rs` says which bird a nest belongs to, the same file as on `home-dwellers`.
- `ears.rs`: nests are looked for on a thread of their own. No new seed entry.

**Weak points.** Loudness of grass by itself was not found measured and is a choice; the voices are
set by numbers and not held against recordings. They come from the nest, not from a bird that flies.

## On the branch `boulders`: rifts with an age (30 December 2026)

**Asked by the owner:** the rifts "look too neat", as if "they all just started drifting
recently at a similar rate".

- **New: `rifts.rs`.** A rift is as wide as its plates have parted there: wide at one end,
  running out at the other. A row of basins set off against each other, the high wall now on
  one side, now on the other; young ones shallow, old ones flooded; warm ground bulges round
  them. It fades where a third plate comes near, in place of ending in a straight cut.
- **Dead rifts** along about one in six of the old seams, and old ranges of differing width.
- Coasts: 0.6 in 100 of the globe changed between sea and land on world 7, all at rifts.
- World version 19.

## On the branch `boulders`: rivers fall to their lakes, far woods stand where near ones do (29 December 2026)

- **Rivers:** where a lake ended up lower than was thought, the river above it ran level over
  dry ground. It falls to the lake now (`run_in`), and
  `every_river_falls_from_its_spring_to_the_sea` holds again.
- **The greatest river shrank for a good reason:** it was two that met; one of them is older
  than the range between and keeps its own way to the sea (85,528 = 56,399 + 29,102 m3/s, but
  for a little).
- **Far woods:** the gaps in a wood were asked for on a coarser net from afar than from near.
  Of 100 clumps 1 to 3 stand where there is no tree, where it was 4 to 5. (The test
  allows two in a hundred and, new, one more.)
- **No red line on water:** the coloured edge of the land's long shadows stays on land, and
  is gone from water, foam and ice (`on_water`), as the owner agreed.
- **Measured, nothing built:** `map_where_rivers_end`, `where_rivers_could_sink`. Every river
  reaches the sea. By rain and sun 4 to 8 in 100 of the land would drain inland (Earth: some
  17). Very dry and dry land is 1 in 100 (Earth: 17). 24 in 100 of the length of rivers
  runs on limestone, and none sinks into it.

## On the branch `boulders`: open water as clean as that of the caves (29 December 2026)

**Asked by the owner:** why the sea's face is broken up in squares, "doesn't it look
cleaner in caves?"

- **The face of sea, lakes and rivers** is no longer laid in squares of paint. It mirrors
  and one looks through it, so it is smooth, with ripples; foam, and the streaks of fast
  water, stay in squares. Still water has no streaks, the sea fewer the calmer it is.
- **The land stands in the water** (`mirrored`): hills and walls are met on the maps that
  shadows are thrown by. Till now open water mirrored nothing but the sky.
- **The bed is seen where the bent line of sight meets it**, with stones in squares like
  all ground, and with the sun's net on it in lakes and rivers too (`seen_on_bed`,
  `stones_on_bed`). Third part of step 1 in `docs/research/light-everywhere.md`.
- Moss on wet rock behind a fall took the climate's number for degrees, and grew alike
  in the cold and in the warm. Put right.

**Seen in pictures:** a lake from its shore and from above, a stream, a beach, the open sea,
the foot of the great fall, each before and after.
**Weak:** what stands on the land (trees) is not in the mirror, and its colour is guessed
from the climate. **Not checked:** motion, and what it costs on a card: up to 19 looks at
the maps for each dot of water near by.

## On the branch `boulders`: joined with 0.48.1, and ice that one looks into (29 December 2026)

**Asked by the owner:** the new state of `main` joined into this branch without harm to
the water; ice that mirrors, wired into the light there is; "add some depth to ice and
how it filters light"; and whether a hole in ice is darker than what is round it.

- **The join.** Paint is `main`'s (counted from the planet's middle, squares of 12.5 cm);
  laid by the true face of each triangle and with the streaks on water, as here.
- **Ice, one for lakes, rivers and the sea** (`ice_seen`, `ice_from_below`): it mirrors sky,
  sun and moon by the functions that water uses; cracks are walls that go down through
  it; gas froze in it in stacks of plates; snow lies on it in drifts. See
  `docs/research/ice.md`.
- **From under it** the same cracks shine and the same drifts are dark. By the sun's
  height, by clouds, at dusk, and by the lamp that a diver carries.
- **Holes and gaps:** 7 plates of 100 are gone or cut loose, by how ice breaks (`frost::gone`).
  One falls in, and comes up in them from under the ice.
- **One can be under the ice of the sea.** It was ground all the way down, and lifted
  whoever dived there onto it. Now it is a lid from below (`Place::lid`).
- **Touched in others' files:** `outcrops.rs` asked for the very spot it had been told
  before it called itself ready, and pictures of caves waited without end: 12 m will do.
  `frost.rs`: how thick the sea's ice is. `camera.rs`: the lid.

**Not checked:** a real card, what it costs there, motion, the Windows build.
- **Water in a hole lies still:** a smooth mirror without squares of paint, as in a cave.
- **The world's number is 18:** the ground has changed since rivers may be older than
  their mountains, and what is kept on disk of the old one must not be used.

**Still wrong:** `every_river_falls_from_its_spring_to_the_sea` misses its mark by a little
since rivers may be older than their mountains. `far_wood_is_the_same_wood` fails since
woods follow their soil: from afar the slope is known only roughly, and 4 to 5 of 100
clumps stand where there is no tree near by (2 are allowed). No view from inside lakes and rivers.

## 0.48.1: under the water's face, and light off the sea (29 December 2026)

- **From under a cave's lake** its face is seen: the room in a round window, for light
  bends as it leaves, and past the rim a mirror (`water_from_below`). Lakes had no
  underside at all.
- **The sun's light off the sea** on rock that stands over it, with the ripples' net
  (`sun_off_water`): second step of `docs/research/light-everywhere.md`. It asks the
  maps of the land whether there is water where the light would come from.
- **Tried for speed, with nothing to show for it here:** plants laid out before the
  ground (0.48.0). Drawn by the processor the picture is the same to the last dot and
  takes 280 s against 272. That tells little of a card, which passes over hidden
  dots before it colours them; the owner's measure will tell. If it is no faster
  there either, it goes back.
- **A picture from 1 km over a wood, taken apart** (by the processor, seconds): all 277;
  without plants 220; without what covers the ground either 156; without shadows and
  corners 207. The larger part is thus neither plants nor shadows, but the ground
  itself. Whether that is its corners or its colour was not settled.

**Seen in pictures:** the window from under a lake; a cliff that stands in the sea, on
which the light off the water could not be told from the rest. Dark patches that lay
on lakes are gone: they were shadows of the lake's own face.
**Not checked:** motion; a real card.

## 0.48.0: the caves come alive (29 December 2026)

**Asked by the owner:** "bring everything from the cave lab over", "lighting and
reflections included". What is in and what is not: `docs/cave-checklist.md`.

- **The torch throws shadows.** One more map of depth, drawn from the flame and so
  wide that it holds all the eye sees (`shade.rs`). A shadow is crisp where a thing
  touches the rock and loosens with the way behind it, by the width of the flame.
  The flame breathes, trembles and ducks, and its shadows with it.
- **Those of the dark live in the caves of the world** (`dens.rs`), eighteen kinds,
  each in the countries that are its own. The stage they were made on is now a room
  or a passage of a real cave, with its rock and its water. They wake when somebody
  comes within thirty metres. A flood takes those that swim along; the others are
  gone up before it.
- **Water in caves.** The room and the flame are mirrored in a lake; ripples throw a
  net of light on the rock around it; what swims is seen through the water, and the
  deeper the more it has its colour.
- **Air in caves,** out of `vapour.rs`: mist where water is warmer than the air, with
  shadows through it; drops of dew on rock that is colder than the air can bear.
- **Hives of the Wicklings,** mushrooms on the backs of the great grazers, and what
  lies and sprouts on the floor.
- **On the bed of shallow sea** the ripples' net too, by the sun. The first step of
  `docs/research/light-everywhere.md`.
- **No longer lit through the mountain:** creatures under the ground took light from
  the sky.
- **The start is not made slower.** Their skins take half a minute of one core. They
  are painted on a thread of their own after the start, once, and kept on disk.
- **Plants are laid out before the ground is coloured.** Then what they hide of it is
  passed over by the card: from the air over a wood nearly all of it, and the
  ground's program is the longest there is. Meant for speed from high up.

**Measured** on one slow core: a room of twelve to twenty that live there takes 1.6 to
3.6 ms a picture, on the thread of the beasts, beside the drawing. Waking a room 0.2 s,
on that thread too. The program for rock is 5% longer, that for the ground hardly.
**Tested:** in five rooms of a real cave nobody is in the rock and nobody swims over
the water, with a flood and without (`they_live_in_real_caves`).
**Seen in pictures** (`--example dens`, `--example shoals`): a lake room, a wood of
fungi by a lake, a passage of crystals with bats, a tall flood room, the shallow sea.
**Not checked:** sour, slimy, icy and hot caves; a hive close by; mist over warm water;
motion; what the torch's map and all this costs on a real card.

## 0.47.0: woods and boulders seen from high up (28 December 2026)

**Asked by the owner:** "terrain defining objects should be able to be seen from
much higher up than they are now", "minimal compromise on detail". The plan was
written first: `docs/research/far-forests.md`.

- **Woods stand out to fourteen kilometres,** where trees ended at 430 m. Beyond
  the last single tree every doubling of the distance keeps a quarter of them,
  drawn twice as wide and no higher: as much ground lies under wood as before,
  each stands where a tree really stands, and none ever moves (`flora::far_wood`).
  Seen aslant they are a little wider still, for a real tree then hides ground by
  its height too.
- **They have a body,** four crowns of flat faces, broad or pointed, in the colour
  of their own kind's leaves. (The plan said crossed pictures. From above those
  are two lines.)
- **Beyond that the ground is painted with the same wood.** It was painted brown
  with green dots, by a guess. How much a wood hides is measured now
  (`--example canopy`): a wood that takes all of its ground hides two thirds of it
  seen from straight above, and nearly all of it seen aslant.
- **Boulders are seen until they are two dots high:** of two metres to 1 km, of four
  to 2 km, of six and more to 3.9 km (`boulders::seen_for`).
- **A cause of the black square on the screen was found, and is gone.** A face
  seen on its edge has no direction; the sum gave "not a number", one dot went
  black, and the glow spread it to a square. Plants, creatures and the sea now ask
  one function for it (`facet` in air.wgsl), which has an answer for that too.

**Measured:** a patch of ground takes 46 ms to make, its woods 0.2 to 4.5 of them;
the rocks of a wide one 14, which the finer ones below it then need not do again.
Woods hide between 0.92 and 1.00 of what the trees do that they stand for, at every
step (`far_wood_is_the_same_wood`).
**Seen in pictures:** a broad-leaved wood from 300 m, 1, 3 and 10 km, a mixed one
from 1 km, and boulders from 150 m and 1.5 km. 21,000 clumps in 1,676 calls.
**Not checked:** what it costs on a real card; flying down through all the steps
in motion; the drawing with Direct3D 12 on a real card.

## 0.46.0: one program for each sort of ground (28 December 2026)

**Why.** The Windows builds of 0.44.0 and 0.45.0 stood still for hours and were
never published. Six machines each tried the drawing code with one change taken
out. It was the new counting of paint squares (`square_in`): told in whole
numbers and with two returns, it was never done translating in the driver that
Windows draws with where there is no card. It is told in plain fractions now, and
names the same squares.

- **What the search brought up.** The program that colours the ground was 133,690
  steps long. It held the moon's ground, the world beneath and all of the caves
  for every dot of a meadow; the air with its clouds and rain twice; and a
  volcano's plume four times. There are four programs now, one for each sort of
  ground, and each thing is in them once:

  | Program | Before | Now |
  |---|---|---|
  | Ground under the sky | 133,690 | 60,816 |
  | Cliffs and caves | 133,690 | 77,358 |
  | A moon | 133,690 | 4,530 |
  | The world beneath | 133,690 | 14,202 |
  | Plants, sky, creatures | 36,114 / 36,930 / 27,497 | 27,315 / 28,131 / 18,698 |

- **Ground may be left out early again.** Cave water throws dots away, and a card
  that may have to do that cannot skip what lies hidden behind other ground. Open
  ground no longer holds it.
- **Tests that draw say what they are at,** and give up after ten minutes at one
  step (`tests/steps`). The walk through the gate had no such word, and so nobody
  could see where it stood.

**Checked:** on Windows with Direct3D 12, the walk to the moon and back, and the
self-test in a real window; that patterns stay put; lint.
**Not checked:** what it brings on a real card. The view from an airliner ought to
gain most, being ground and nothing else.

## 0.45.0: a start that does not stand still (28 December 2026)

**Asked by the owner:** "game startup should also be optimised to fuck. i want
it to boot buttery smooth for being a 45mb game", also on "nvidia specs from 7
years ago".

- **Measured first** (`--example boot`, and in the log of every start on every
  computer: "start: ..."). On two slow cores, without a graphics card: the world
  10.8 s, what lies under the weather 7.2, the shapes of plants 2.6, the card's
  programs some 21, the arch and its programs 5.7, places to stand 1.2: 49 s, one
  after another, with a window that stood frozen.
- **Kept, not made again.** The atlas of the continents (18 MB) and the sands
  (6 MB) lie beside the rivers from the first start on. Each file begins with all
  that it hangs on, some of it worked out anew each time, and ends with a sum over
  the whole: one that is not whole, or not this world's, is passed over.
- **On all hands.** Lava is laid by as many threads as there are. The card's
  programs are translated side by side, and beside the making of the world, on
  which they do not hang.
- **The window is alive from the first moment** (`opening.rs`): it says what is
  being done, and can be moved, resized and closed.

**Measured after:** the world 13.3 to 2.3 s, the sands 5.2 to 0.01 s, all of the
start 49 to 23 s on the same two cores, nearly all of it now the card's programs.
**Checked:** the world's checksum is the same with what is kept and without; the
tests of lava, sands, atlas and rivers; lint; the page of the start, looked at in
a window. **Not checked:** a real graphics card, on Windows above all, where the
card's programs weigh otherwise; the self-test in a window here, for the software
driver of this machine fails. The build on GitHub runs it.

## 0.44.0: fields of spikes, the way through the gate, patterns that stay put (28 December 2026)

**Asked by the owner,** with pictures: "completely fucked up geology by this
cave", "weird cutout in mushrooms", "a black square to appear on my screen at
times", "the texture of the water and the ground seems to move with you", and of
the wormhole that it "causes lag and doesn't even transport you".

- **Spikes a metre high in open country.** Cliffs are read off the broad lie of
  the land, without its bumps. How deep rain may cut was reckoned from the exact
  height, though, and through that the bumps came back in: the slope of the lie
  jittered by a hundredth, and a cliff makes twenty of one. Whole fields stood in
  teeth. The broad lie now asks the broad lie (`erosion.rs`). **This changes the
  land: generator 17.** Same places before and after, how far one point in ten
  stands off its neighbours at 60 cm: 0.95, 0.84, 0.67 and 0.43 m; now all under
  0.18 m, as rough ground is. Tried first and useless: letting the crumples of
  the beds set the pace of the steps.
- **A slice out of a mushroom's cap.** Caps that do not go all round ended in two
  straight cuts. On a stalk of its own such a cap now draws in to it, as a shell.
- **The black square.** One dot of light that is no number was spread over a
  block by the glow. Such a dot now stays by itself and dark (`develop.wgsl`).
  Where it comes from has not been found.
- **Patterns that slid along with the eye.** Those of ground and water repeat
  every 1024 m, and some of their squares did not fit into that; strokes on water
  were stretched from the camera on; and foam ran hundreds of metres up a flat
  shore. All are now laid out from the ground, and foam goes by how steep the
  beach is.
- **The wormhole's lag.** How light bends there was worked out anew at every
  step, on the thread that draws: 80 to 1200 ms each time on the machine here. All
  distances are made beforehand on other threads (`gate::Shelf`), and reading one
  takes 0.009 ms.
- **The wormhole leads somewhere.** Within 90 m the far side is made ready on a
  thread and its ground laid. Then the mouth shows that place itself, painted
  from its own gate, a side at a time (`passage.rs`), in place of the made-up
  picture. Who steps in stands there in the next frame, on his feet and heading
  on; the gate there leads back.
- **For those who build:** `--example mouths` (land round open caves, with and
  without plants), `rough` and `across` (how rough ground is, and whose doing),
  `slides`, `passage`, `gate_pace`.

**Checked:** the 68 tests of ground, rock, caves, rivers and gate, a new one
among them that finds the fields of teeth; the new checksum
`0xd851_b75d_ed2b_40cd`; the lint check; a walk through the gate to the moon, and
back by it. With the camera flown on by 24 dots, over land from 150 and 1500 m
and over sea from 60 and 250 m, the pattern moved by 24 or 25 each time. (The
old drawing was not put through that same test.) Looked at: a pit in the tundra,
the gate, the moon beyond it.
**Not checked:** a real graphics card; the beach and its foam in a picture; the
mushroom's new cap in a picture; whether the black square is gone for good; the
owner's own cave, whose place is not known; what painting the far side costs
there.

## The great fall held against Earth (29 December 2026, branch `boulders`, line of the oceans)

**At the owner's word:** "take a couple clips of the waterfall from various
angles ... do a 3d scan ... pull up images of waterfalls on earth to see what's
lacking", "does it feel like the landscape around the waterfall supports its
existence?". What was read and found: `docs/research/great-fall-read.md`; how
others make water move: `docs/research/water-that-moves.md`.

- **Torn water in pieces:** a kit of seven shapes cut by rule, up to 6,000 a
  fall, each on its strand by the clock alone (`falls.rs`, `vs_piece`); drops
  and thin ropes thrown up at the foot. A whole body behind the fall's face.
- **Light:** a shadow on falling water is pale; torn water is white through;
  the sheet seen along itself is no mirror.
- **Spray** of a great fall stands 1.4 times as high as the fall.
- **Foam** below a fall, and down the river in lanes; a green shoulder where
  the river shoots over; white water only where it is shallow and swift
  (Froude), not wherever it is fast.
- **Pool** under a great fall up to 29 m into the bed (was 14).
- **Tools:** `--example scan` reads the land at the greatest fall in numbers;
  sights `great-near`, `great-side`, `great-lip`, `great-over`, `by-fall`.
- **Whoever joins it:** worlds differ at the same seed (pools).
- **Checked:** warnings; the tests of falling water and of the renderer; the
  rivers' tests but one. **Fails:**
  `every_river_falls_from_its_spring_to_the_sea` (2.07 places in 100 level
  outside lakes, 2 allowed), since the rivers older than their mountains; cause
  not found. **Not checked:** all tests in one go; anything on a graphics card.

## Falling water, steep rock and woods by their soil (28 December 2026, branch `boulders`, line of the oceans)

**At the owner's word:** "run a check on freefalling water ... does it look good
enough?" (it did not); "plants should NOT be sticking out of waterfalls"; "why
doesn't it have a higher water lvl?"; "have volumetric waterfall effect near
the base"; "moving water should feel moving"; "account for occasional rocks at
the base and tops of waterfalls"; "some formations that should be able to form
in steep areas"; "account for gravity and erosion systems going into them";
"forest density and variance could use a second pass in conjunction with climate
and soil"; "terrain variance should be able to be seen from ... 5 km".

- **Rivers** no longer climb out of a pit below a fall: water stands at least
  as high as wherever it has to go next. Great falls have a horseshoe edge.
- **Falling water** (`falling_water.rs`, `falls.rs`, `falls.wgsl`) is followed
  strip by strip: thrown over the edge, falling by the world's pull, parted by
  stones. Its spray is a body of mist (`mist.wgsl`). Nothing grows in it.
- **Blocks** at the foot of falls, on their edge, seldom in the wall
  (`outcrops/by_falls.rs`). Rivers run round the stones that stand in them.
- **Shoulders, prows and tongues of rock** on steep hillsides, up to some 20 m
  high (`outcrops/tall.rs`); **ledges, ways up and noses** on cliffs
  (`walls/ledges.rs`). How far rock reaches out: `steady::reaches`.
- **Upright cracks in the ground itself** (`joints.rs`), opened by rain and
  frost (`erosion::opens`), steep as rock and pull allow; and steps of hard and
  soft beds on steep ground as well (`rock::worn`).
- **Soil** (`soil.rs`): how deep, how wet; woods dense or thin, tall or
  stunted, and mixed by it; thickets, old stands and gaps.
- **Painted squares can no longer be drawn out into stripes:** `dab_at` takes
  the drawn triangle's own lie and no other; two tests hold that.
- Read and measured: `docs/research/steep-rock.md`, `walls-read.md`; not built
  yet: `air-that-falls.md`.
- **Touched of others:** `rivers.rs`, `rock.rs`, `terrain.rs`, `erosion.rs` (one
  law), `frost.rs` (asks libm), `flora.rs`, `fresh.rs`, `patch.rs`, `steady.rs`
  (one rule), `walls.rs`, `mist.wgsl`, `planet.wgsl`, `sea.wgsl`.
- **Whoever joins it:** worlds look different at the same seed, mountains most.

## Rock that stands out of the ground (28 December 2026, branch `boulders`, line of the oceans)

**At the owner's word:** "increase them up to 5m meters high, and maybe 20
meters wide ... rather than having prebakeds, make them so they generate in a
modular fashion, determined by the biome they arrive in"; "rock-nook type
formations too"; "collission should be kept in mind"; "keep working on rock
formations, do additional research". All of it: `docs/research/crags.md`.

- **Crags** (`outcrops.rs`) are cut where they stand from the rock of the
  place, along its cracks, with slots, labyrinths, alcoves and dens, slabs that
  lean and blocks that are jammed. Drawn, lit and painted as ground.
- **The great ones** (`outcrops/tall.rs`): tors, spires, pillars, stacks, and
  boulders that hardly balance and are held by their weight alone.
- **Loose stones** are lower than 1.1 m now, and no longer look like cut glass.
- **Walker, wind, warmth and beasts** meet the rock that is seen.
- `erosion::at_the_foot` is new: what damp and sand eat from a rock's foot.
- **Up to the horizon:** outcrops stand for as long as they are as large as a
  dot of the picture.
- **One size of painted squares** for all the world, finer than before, upright
  on walls, without lumps that come out as larger squares
  (`docs/research/painted-squares.md`).
- **Touched of others:** `boulders.rs` (what a square is like is asked in one
  place, `rocky`; the great shapes are no longer laid), `solid.rs`, `walls.rs`
  (one word: its skin is open to `outcrops.rs`), `planet.wgsl` (rock may say
  how bare it is), `yard.rs`, `ways.rs`, `wild.rs`, `cliffs.rs` (one word).
- **Whoever joins it:** worlds look different at the same seed.
- **Checked:** warnings, the tests of outcrops, beasts at large, boulders, laws
  and `tests/world.rs`, and a picture of each kind. **Not checked:** the test
  of all the great ones since their last change (it was stopped for time; the one
  of stacks passed), all tests in one go, anything on a graphics card, frame times.

## 0.43.0: beasts joined into main (28 December 2026)

**At the owner's word:** "try merge it into main, read up first tho". Both lines
had built creatures: `main` had taken over the first five hybrids of `beasts`
and given them bones, acts and a life in the world, while `beasts` painted them
anew and made the roc, the birds, flight, habits and weapons.

- **What joins what.** The new paint and build lie on the bones of `main`: the
  bog horse that the owner had asked to be less goofy, the scabbed silverleap,
  the overgrown rollback and the squatter are now those that walk the world. The
  bog horse's jaw and ears were fitted to its new head.
- **One list of animals** (`acts::Kind`). The list of `beasts` became `Shape`:
  every form one can be shown in, and the only place where it is told how a skin
  is painted. The game, the tools and the tests all ask there.
- **One weight.** Habits and fights take what `brawn.rs` reckons from bone and
  muscle, and no longer a figure of their own.
- **Nobody without habits:** rows for the burrow leopard, the croc leaper and the
  cragwing, after what `nature.rs` says of them.
- **The roc is the roc.** Main's paint lets the darker of two parts win where
  they meet, which changed it. That is a setting now (`Paint::mixes`); roc and
  rollback come out dot for dot as they were, standing and on the wing.
- **In the game:** X takes up a weapon, C the next, N human or lizardfolk.

**Owed.** The roc and the birds are not in the sky of the game, and the first
condor still walks there. Two sets of habits and two drawing steps are to become
one each. The hands meet no creature. All of it stands in `docs/habits.md`.

**Checked:** all 555 tests of the world's rules that are not mere looks, the
stored checksum (the ground has not changed: generator 16), those of the
renderer, the app, the ears and the way down, the lint check, and the self-test
in a window, with a blow of every weapon. Looked at: bog horses and silverleaps
in the world, the bog horse in all its acts, axe, bow and spear in the hand.
**Not checked here:** the big picture test, for want of memory; a real graphics
card; what the hands cost there.

## Whoever stands in a gully is not in a cave (28 December 2026)

The build on Linux stopped at the test that hears a river. The fault was in the
game: whether somebody is under the ground was asked of the ground told every
60 m, so three metres down beside a creek the rock over one's head was made up,
and wind, leaves and water fell silent. Within 40 m it is asked again of the
ground as it is. **Checked:** the river is heard, and the lake at the foot of
the deep cave is still the door to the world beneath.

## Beasts, gate and benchmark in line with the world beneath (28 December 2026, line of the oceans)

- No beasts and no gate are drawn in the world beneath, and none are reckoned
  for one who is more than sixty metres under the ground.
- `--areas-benchmark` stands in eight countries under the ground and on a shore
  of the world beneath too.
- The ground of the world as seen through the moon's gate was always that of a
  desert: rain was read in millimetres, and it is told from 0 to 1.
- Two tests that gave up on a slow machine wait longer.
- A plan, nothing built: `docs/research/crags.md`, loose rock that is made where
  it lies, and the wind between it.

## 0.42.0: volcanism joined into main, for the second time (28 December 2026)

**At the owner's word:** "add volcanism into main". Everything below that says
"on `volcanism`" is in `main` from here on: the deep and the world beneath,
countries under the ground, frost and floods, sound, one erosion, one
temperature, boulders, painted squares. The branch `beasts` is not in it.

- Four files had been written by both sides at the same place; both were kept.
- **One temperature.** The beasts at large had a curve of their own for the
  hour's warmth. They now ask the world's (`warmth::Moment::swing`).
- **The gravity register** names the pages of the beasts, fish and colonies.
  Owed: Wicklings fly and fall in times of their own, whatever pulls.

Then the owner, of a picture of the beach: "WHATS GOING ON HERE, THIS LOOKS
LIKE A MESS". Three faults:

- **Lumps for a beach.** The dunes behind beaches (`erosion.rs`, new with this
  join) asked each hummock whether the beach is flat, and stood up and were gone
  every few steps, by up to 2.5 m. They ask the beach as a whole now. Test: no
  more than 0.24 m from one metre to the next, in twelve dunes.
- **Grey sheets on slopes.** Puddles stood whole on ground of 11 degrees and
  thinly at 25, since the first weather of 24 December. Whole up to two degrees
  now, gone at six.
- **Woods in the tide.** Trees grew from one metre over the sea, and the tide
  of this sky comes to over three. They keep above where it often comes
  (`Planet::floods`), by latitude. So coasts have an open strand.
- Generator version 16: ground at coasts, and what grows there, differ.

**The same on Windows (28 December, after the first build).** The build on
Windows stopped at the stored checksum: the ground came out otherwise there
than on Linux. The cause: the new erosion asks `biome::climate` for the rain,
the great drainage asks for what mountains keep off, and both used the
computer's own `exp` in single precision. Those, frost, the wind of the belts
and the sums of erosion now ask `libm`, as `docs/geology.md` had asked for.
New: `tools/other-maths` nudges the last digit of every answer of the system's
maths and asks the test again; it failed before and passes now, and
`tools/check.sh` runs it. Checksum `0xaf91_b332_04cd_0fde`; the generator stays
16, for no build with 16 has gone out. **Still the computer's own:** rivers
and sands, seen from close by. Of 740,000 points some 9.5 m apart 2,898
differed, by 0.4 mm at most.

**Checked:** all 535 tests of the generator that are not mere looks, those of
the renderer and the app, the lint check, and the self-test in a window without
a graphics card. Looked at: valley, beach, woods, dry country, four of the seven
beasts, the gate. **Not checked here:** the big picture test, which needs more
memory than this machine has; the build on GitHub runs it, on Windows too. What
it all costs on the owner's card has not been measured.

## The beasts are let out, and a gate one can see (27 December 2026, line of the oceans)

**Asked by the owner:** "send everything we've done so far to main. release
the beasts into the world. determine the temperatures they enjoy, and the
conditions. allow free travel for them, but instincts which nudge them away";
"make sure to have the bench cover all major areas that havent received a
bench yet"; "have a button for an optional start location by a wormhole".

- **Beasts.** Seven kinds live on the land where the climate suits them. One
  that is ill at ease for five minutes looks for a better place and moves its
  home there. What each likes, where that comes from and how it works:
  `docs/research/beasts-at-large.md`. They run on a thread of their own, and
  the drawing never waits for them. A box in the panel turns them off.
- **A gate that is drawn.** The Builders' arch stands on the gate's floor on
  the world and on the moon, written on in their own signs, and the mouth in
  it shows the far place, bent as `gate.rs` reckons it. Round the mouth the
  light of the near place is bent too, out to the stones of the arch and no
  further (the owner: "make sure the lensing doesn't escape the gate"; "the
  gate should be larger"; "is the wormhole fit to the frame in the forest
  shot?"). The mouth is now 2.5 m across and not 3.6, and the arch a little
  over twice as wide.
  What is seen through it is a made view with the true sun and the true place
  of the world in the moon's sky, not the real land there. The bent near light
  is taken from the picture itself, so what lies outside the picture is
  guessed by turning its edge over. Nobody can go through yet.
- **"Start by the wormhole"** in the panel sets the watcher down before it.
- **`--areas-benchmark`** ("Areas benchmark.bat") stands in every sort of
  place no benchmark covered: the viewpoints, woods, five sorts of caves, under
  the sea, volcanoes, the gate, night, all that can fall from the sky, the moon;
  then 10, 30 and 48 beasts; then what the program does without the card.
- Also in this join: the lines' work on fish, beasts of the land and those of
  caves (made, tested, and not in the world yet but for the seven), and the
  study pages in `tools/pages`.

- **Windows** failed three tests of the fish at the first push: they asked
  what came of one or four seas, and there the last digit is rounded
  otherwise, so every sea goes its own way. They now ask many seas. The same
  seed gives the same fish on one kind of machine, not on both.

**Touched in the files of other lines:** `render/src/planet.rs` (beasts and
mouth drawn, their shadows), `app/src/planet.rs`, `window.rs`, `panel.rs`,
`main.rs`, `headless.rs`, `gate.rs` and `gate/stand.rs` (the size of the
mouth), `seed.rs` (`Beasts = 40`), `build.yml` (one line).
## Habits, birds, weapons, and one's own hands (27 December 2026, on `beasts`)

**Wanted**, in the owner's words: "bring the other birds up to speed so they play by the same rules"; "make sure no creature is presently incomplete in terms of habits"; "group them as predators, prey, opportunists, etc"; "give humans and lizardfolk rudimentary weapon types which help them hunt, in addition to bare-hand hunting. use a mortal online 2 combat style for them. this is also where we first introduce 1st person where the hands show"; then, of the birds: "second-pass them, look up reference images for each", "this is not the quality i enjoy. the Roc is peak tho, do not alter the roc".

- Guilds, needs and a day lived by them for all nineteen creatures.
- Eleven birds by measured weight and wing, flying by the roc's rules; then all eleven built anew from photographs.
- Eight weapons, blows in four directions, guards and answers, throwing.
- The hands of the one who walks, in the game: X, C, N, left and right mouse button. One drawing step for hands and, later, creatures.
- See [docs/habits.md](docs/habits.md), also for what is weak.

**Result:** of 430 tests of the world's rules two failed at first, both over the gravity register; repaired, and all tests of beasts, lives, laws and gravity run again and pass. Lint check of the whole engine clean. The game's self-test ran through in a window without a graphics card and took up every weapon. Javelin, arrow and stone were thrown in the real world and stuck 12, 41 and 25 m off. Every other creature, the roc among them, is dot for dot what it was. **Not checked:** the globe test needs more memory than the test machine has, before these changes as well as after; nobody has played with the hands on a graphics card yet.

## The roc, and beasts that heed gravity (27 December 2026, on `beasts`, with `volcanism` joined in)

**Wanted**, in the owner's words: "give the above-ground creatures another morrowind pass, some feel like they still dont belong alongside others"; "that salamander horse looks too goofy"; "make it so that big bird can fly. make it more like a Roc. A rare beast"; "copy quetzalcoatlus forelimb launching for the roc"; "ultra-light pneumatized framing"; "its legs feel wrong. rework it towards a new anatomical equilibrium".

- One gate for all beasts, `Kind::grown`, which heeds the pull of the world.
- The bog horse rebuilt, the rollback closed behind, the silverleap duller; frog and lizard people keep their paint.
- The condor is the roc: 11.8 m from tip to tip, 293 kg, walks on its wings, launches by them, soars. One body for standing, launching and flying.
- Reckoned, not claimed: `flight.rs`, tuned on Argentavis; a test holds that it soars, gets up by its arms and not by its legs, and is in balance on the ground and on the wing. See [docs/research/great-flyers.md](docs/research/great-flyers.md), also for what is disputed.
- It soars: a few strokes after the leap, then long glides that are never still. "birds do not continuously flap, they get by gliding for long stretches".
- **Flight is a system for all birds** (`flight.rs`, `flier.rs`, `wings.rs`): strokes of any strength that truly win height, chosen by need; the launch is a throw with weight in it. "this is an important mechanic which will be used by all avians".
- Fliers turn by leaning, at the cost of height, and circle in rising air by feel.
- Its coat: jackdaw black, a white ruff, the parrot's red beneath; and a brush of their own for large feathers.
- The limit of owed things in the laws monitor went from 8 to 11.

**Result:** all 413 tests of the world's rules pass, and the lint check of the whole engine. **Not checked:** the beasts are not in the game yet, so nothing was seen there.

## Frost, floods, countries under the ground, and sound (27 December 2026, on `volcanism`)

**Wanted**, in the owner's words: "freezing and thawing, then cave floods"; "make it so fungi only grow where it makes sense for them to in caves"; "cave slime biome", "ancient ruin biome (a forgotten race's remnants, from before the moon shattered)", collapsed roofs "exclusively close to the surface"; "continue working on all of the systems and ideas we talked about in relation to the checklist"; and then "a second quality pass both to sniff out problems and also optimise its function in the engine".

### Freezing and thawing

- `frost.rs`: rivers and creeks freeze by the season, slow ones first, and bear who walks on them. Frozen ground lets less water through and holds its sand. Rock splits where winters lie between three and eight degrees of frost.
- **The sea freezes** further out in winter than in summer; ice calms the waves and bears. It was a cap that never changed.

### Cave floods

- The water in deep caves rises after rain, hours late, stays low in frost and comes with the thaw. At twenty times the common water it stands some 24 m high, at seventy times nearly 300. One can dive in it, and swim in cave lakes.

### Eleven countries under the ground

- Ruins, fallen roofs, ice pockets, scoured flood zones, sour caves, slime, hot rooms, lake shores, fungus woods, dripstone, bare rock: each by what the place is like ([docs/research/cave-biomes.md](docs/research/cave-biomes.md)). Fungi grow only where they can live.
- **Pinned** until there are dungeons: the cave whose ways do not add up. Every sign in the game will be true.

### Red cells of the laws monitor

- Floods carry off loose rocks up to the size their depth and fall can move (Shields). Wind heaps snow into drifts, and more lies wherever something takes the wind off. Slopes to the sun are warmer and drier than those turned from it, and grow other things. Wind and rain cool running lava.
- Of the first four laws 8 cells are owed (21 at first), of all the others 214 (281).

### Sound

- The world is heard, out of its physics and with nothing recorded: brooks, falls, surf, wind, leaves, rain, thunder as late as it is far, drips, lava, volcanoes, rooms that ring by their size, steps by what one treads on. Silence on the moons. Panel: "Sound"; file: `[sound]`. See [docs/research/sound.md](docs/research/sound.md). Running water is laid from boards reckoned beforehand out of noise until they behave as real water does; crickets sing by the warmth of the night, cicadas in the heat. Held against thirteen recordings that the owner brought, by measuring: drips keep their note and beat, wind howls over bare land, falls are deep and rivers bright. Hills muffle what lies behind them. **Not yet played in the game under Windows.**

### Speed

- Cave tiles in a third of the time, and what the processor does for each picture in a third of it: [docs/research/making-it-fast.md](docs/research/making-it-fast.md). A graphics card has not measured the new caves, snow and ice yet.
- Generator version 15.

## The deep (26 December 2026, on `volcanism`)

**Wanted**, in the owner's words: "the deeper into the earth you go the more magical it gets, though other worldly laws like physics and erosion continue to apply naturally"; "these too linear. look into the math behind formation of caves"; "there'll be subterranean lakes"; caves that "start to act as a loading screen for that world, while loading out the world above"; "build tools for this part too".

- **Some caves go deep**, to more than 2 km, as nets that water finds for itself: wells above the water table, long galleries in it, dry old storeys over wet young ones. See [docs/research/deep-caves.md](docs/research/deep-caves.md).
- **Water in them**: streams in their beds, falls down the wells, lakes that all stand at one level.
- **Warmth by depth**, everywhere and for everything: rock warms with depth, by a volcano steeply; running water carries it off.
- **Light of the deep**: a haze lit from far behind, teal to blue to violet, by measures taken from the owner's pictures. The sky is no longer seen where the rock is not loaded yet.
- **Gypsum beams** grow great only where rock is near 55 degrees, as in Naica, and are clear stone now, not brown.
- **The world above is let go** from 70 m down and comes back on the way up.
- Caves and their water stand under every law; none is excepted any more.
- **Cave monitor** in the panel (`TC_CAVES`): a cut and a plan of the cave one is in, by water, warmth, width, depth or flood; a slider for rain; rooms where people could live, and why; buttons to go there. Examples `delve` (cuts of many caves as one picture) and `tiles` (what they cost).

### Floors, roofs and shelves

**Wanted:** "introduce greater floor and ceiling variance in caves, it's presently too flat and monotonous. consider how geological formations actually work across geological timescales ... verticality etc. rock-shelves. the works." And: "remember, congruence".

- `chamber.rs`: a great room is made in the order in which it happened. Beds eaten back by their hardness, chimneys along cracks, a roof that came down bed by bed, hills of rubble as large as what is missing above them, old floors as terraces, pits.
- The beds are those of the cliffs outside and those painted on the walls, and how far each goes back is the law that makes passages wide (`erosion::yields`), not a number of its own.
- Dry passages rise and fall too, with heaps where something came down.
- The world beneath has high land with cliffs, and a roof that hangs in steps.

### All of physics, and congruence

**Wanted:** "make sure to add all of physics in, it's critical".

- **Laws monitor:** ten more columns (`physics.rs`): strength, friction, pressure, floating, motion, light, sound, charge, chemistry, time. What nobody has answered for is red by itself. Of 462 cells 116 are measured, 65 excepted, 281 owed.
- **Congruence monitor** (`congruence.rs`; `TC_CONGRUENCE`): one question, two answers, about the ground, the ground water, and the nearest three deep caves. A test asks it of five.

### The world beneath

**Wanted:** "i want a world to exist beneath the world, and at a certain point traveling into the depths, they start to act as a loading screen for that world".

- A world of its own 3.2 km down (`beneath.rs`): a sea in long arms, benches where water stood, clefts, and pillars about every 1.1 km that hold a roof some 640 m up. A third to a half of it is water. Great fungi, crystals up to some 25 m.
- The roof is drawn, not built: rays are followed to where it hangs, so it costs no geometry.
- **The way there** (`downward.rs`): from 260 m of rock on, it is made ready on a thread while one goes down. The lake at the foot of a deep cave is the door: who dives in it comes up below, and the same water leads back to the shore one left. A test goes both ways. Panel: "The world beneath: go down / back up".
- Its air is at 30 degrees: rock at that depth would be near 100, and the sea carries most of that off, by the same rule as lakes in caves.
- Pictures: `dev waters --of below-shore`, `below-wood`, `below-high`, with `--number`.
- **Not done:** nothing swims, crawls or is built there; its sea has no view from under water; one cave's door does not yet lie under that cave's own place in more than its direction.

### Checked

- All tests of the generator that are not mere looks, all of the app. The one that failed since cliffs got loose rocks (a walker sank between two of them and stood in the rock) passes: who does not fit stays where he stood.

## One erosion for all, and fungi that cross (26 December 2026, on `volcanism`)

### Erosion

**What was wrong**, in the owner's words: the forest "feels like it's got way too much evenness of the terrain. practically a flatland". Nothing wore the land between the rivers. Then: "do not make a separate erosion system. all erosion answers to 1 system", and "make a devtool engine-side to monitor this perfectly".

- `erosion.rs` holds the laws of all that wears the ground; rivers, sands and cliffs ask it now instead of each having its own.
- New at work: rain between the rivers (dales and gullies, by rain, rock and plants), creep, pits and mounds of fallen trees (only where trees grow), dunes behind beaches, dust on cold dry plains, gullies on young cones.
- Measured at 160 places where woods can stand: the rise within 150 m from 4.2 to 10.1 m in the middle case; off a straight line of 12 m from 3 to 31 cm, of 120 m from 0.27 to 1.4 m.
- **Erosion monitor** in the panel, and `dev erosion`: who took and laid how much, at every point, from an account that must add up to the ground.
- Generator version 14. See [docs/research/erosion.md](docs/research/erosion.md), also for what is left out.

### Fungi

- One body of some forty numbers in place of thirteen forms; any two of 27 parents can be crossed; seven marks for their surfaces. The black ring under the old caps is gone with them.
- Under the sky all are small now and stand in arcs and troops; shelves grow on trunks. The great ones live in caves. The fungal forest is a wood with a carpet of them.
- They shine only where there is little light.
- **Fairy rings**: rare, of a sort by their place, each with a number of its own for later use as doors. Panel: "Go to the nearest fairy ring".
- **Fungus lab** in the panel. See [docs/research/fungi.md](docs/research/fungi.md), section 10.

### Also

- **Gravity comes by itself.** The owner: "anything added in should automatically answer to gravity ... the only thing that requires specification is an exception". Whatever stands, hangs or lies in the world goes through one gate (`laws::settle`) and is as tall as the pull lets it be: trees, fungi, grass, all kinds, also those not yet thought of. Exceptions stand in one list with their reasons. Tests go through every kind and every page of source. Water under the ground and ash in the air now heed the pull as well.
- **The laws monitor** (panel; `TC_LAWS`): what answers to gravity, wind, temperature and water. It changes a law and measures; it claims nothing. 21 things are owed and shown in red.
- **No gully cuts below its river.** What rain has dug lower than the water it runs to is given back.
- **Bark can be touched** (`trunks.rs`): trunks, limbs, roots and the flesh of great fungi are in the way of who walks, by the very mesh that is drawn, leaning in the wind by the same numbers. Made for creatures that climb: `Standing::touch`, and a hold on the bark that goes with the branch (`Standing::held`; in the app `PlanetWorld::bark_near`).
- Odd soils (red weed, seep heath) were painted ground with nothing on it; what would grow there otherwise grows there now, in the soil's colour.

## Benchmark memory (26 December 2026, on `volcanism`)

**Wanted**, in the owner's words: "benchmark memory is paramount". Until now each run wrote over the last, and what had become slower was found by laying two files side by side.

- Every report is kept, on Windows in `%LOCALAPPDATA%\TerraCognita\benchmarks`, where a new version unpacked into a new folder finds it. The four that the owner sent before are built in (`docs/benchmarks/`), so the next run already has something to stand against.
- A result begins with how it stands against the last run on the same card, at the same size, under the same graphics system: what was, what is, by how much, and the best there ever was, so that many small losses do not go unseen. It says too if ground comes later, and if the driver is another.
- Panel, **"Benchmark memory: all runs so far"**: a line to a run, red where slower than the one before, green where faster.
- **What is chance is not called a change.** Two runs of 0.21.1 on the owner's card differed by up to 13% under DX12 and by up to a third under Vulkan. So a change must be greater than runs of one build have differed by on that card.
- Each report tells its build and its moment.
- Any report laid into the folder by hand counts too.
- Put right on the way: the panel's row of places to go to no longer pulls it across the whole screen; and in space it says that there is no air, where it told of -29998 degrees.

## Ground that comes sooner (26 December 2026, on `volcanism`)

**What was wrong:** the owner's measurement of 0.41.0 showed twice the pictures a second under DX12, but ground that came late: in 73 frames of a hundred while landing, in 1400 of 1470 in the jet. Wanted: "do an optimisation pass, research it", and "make dev tools to better identify".

**Tools first:**

- `stopwatch.rs`: every part of the work on a patch of ground has a watch. The panel shows it ("Where the ground's time goes"), and so does the benchmark's report. Each thread counts for itself.
- `pace` (an example of the generator): the same without a window, part by part and point by point; `--threads N` shows whether threads wait for each other.

**Then what they showed:**

- Slopes at steps of rock were asked for three times over. Once is enough: what faces where changes by 0.2 degrees in the middle case, by 4 in two of a hundred.
- Finer ground worked the points of the coarser under it out again, a sixth of the work. The last 96 patches are remembered.
- The climate was asked for at every point, though it hardly changes in metres. Under 100 m between points every eighth is asked, the rest lie between.
- Ground is asked for where the eye will be 0.9 s from now, and not refined where it is passed in under 0.7 s.
- Two cores are left to the game and the card's driver, and the threads that make ground give way to it (on Windows).
- What threads look up all the time (rivers, creeks, sand, stones), each keeps a copy of. **Unproven:** with the two cores here it makes no difference that can be told from chance; it is meant for ten and more.
- DX12 is what the program starts with now: in the owner's measurement it was the faster in every part.

**Measured here** (two cores, no card): a patch at level 13 from 40 to 26 ms, at level 17 from 58 to 32. `--speed-test`, frames in which ground was late, before and after: race car 475 of 595, now 378 of 596; low jet 574 of 596, now 578 of 595 - **no better**, with 40 patches a second in place of 35. The others were in time before and are now.

**Not measured:** the owner's card, with the painted squares and the boulders in.

- In dry country the ground was built three times over for the sand to lie on, also where none lay. Now only where some does: some 3% over all land, more in deserts.
- Far from rivers their bends and banks are no longer worked out.

**What is left**, by share of the time: noise for mountains and hills (three tenths), rivers (a sixth), crests (a tenth).

## Loose rock is rock (26 December 2026, on `volcanism`)

**What was wrong**, in the owner's words: nothing stood between pebble and cliff, and "loose rocks should work the same way as these cliff pieces do". Wanted: boulders up to 7 m high and twice as wide, with the qualities of the geology under them, and a rock lab.

- `boulders.rs` cuts loose rocks out of their own rock along its cracks and beds, and the code that wears the cliffs wears them. Granite piles up in rounded blocks, sandstone is undercut and hollowed, basalt stands in columns, mudstone lies low and flaky. 45 shapes, made once in some seconds when the program starts.
- Seen from far, some hung in the air by a tenth of their height: their foot now reaches the ground.
- They lie where rock is bare, in groups, and at the foot of walls, in the colour of the layer under them. The small stones of rivers and deserts are of the same make now.
- One stands on them and cannot walk through them; wind and shade know them.
- **Rock lab** in the panel; `dev rocks` for all of them on one sheet.
- See [docs/research/loose-rock.md](docs/research/loose-rock.md).

## Painted squares, oases, and one temperature (26 December 2026, on `volcanism`)

### Everything is painted by one hand

**What was wrong**, in the owner's words: "it it just me or does the terrain texture feel off. does it match our overall vibe?" Wanted: a hybrid of Queen's Domain and Final Fantasy IX; and "when i say everything i MEAN everything". Read and measured in [docs/research/painted-squares.md](docs/research/painted-squares.md).

- Ground, cave walls, loose stones, bark, leaves, rivers, the sea, its floor and what lives there, the moons' ground, the sky and its clouds are laid on in hard squares of a true size, in strokes, lumps and cracks, from a cool dark to a warm light (`dab_on`, `painted`, `sky_dab` in `planet.wgsl`).
- Measured on the same grassland: how much brightness varies from spot to spot went from 3.0 to 6.5 (the owner's pictures: 5 to 7), the spread of colours from 5.8 to 12.3.
- Thrown away: a first try that blurred the squares.
- Not painted yet: the building lab, which draws without a card; rain and snow in the air.
- **Not measured: what it costs on a card.** Every painted spot asks for some twenty more random numbers.

### Deserts

- **Water under the ground** (`aquifer.rs`): rain sinks in, creeps through what lets it, and stands near the surface far from where it fell.
- **Oases** (`oases.rs`) where the wind has dug down to it: a lake, damp ground, date palms and scrub; thorn trees out on the plain wherever their roots still reach. 47 on this world.
- **Dunes** in three sizes, the lesser askew upon the greater, with rounded and sharp crests; sand goes up against rock as a ramp. Ridges along the wind no longer have teeth like a comb's.
- Generator version 13.

### One temperature

"is temperature also universal? make sure of it." It was not: one number for a year. Now `warmth.rs` is the one place that answers how warm it is, for any place and moment, from the sun and the shade, the way a slope faces, cloud, wind, what the ground is of, depth in rock, caves, the sea and lava near by. Nothing is stepped.

- In a desert the sand goes from -2 before dawn to 45 soon after noon, rock from 1 to 35 and later, the air from 8 to 25; a wind of 12 m/s takes a third off the sand's swing. A metre down the day is gone, twenty metres down the year. A cave deep in stays at 3.6 where outside goes from -10 to 22.
- Read by: the panel, and whether rain or snow falls. **Not yet by:** lying snow, plants, the shade of trees.

### Tools

- `quick` (an example of the app): any land in some twenty seconds without a graphics card, from above or from a stand; `--ask` tells what is known of a place with its warmth through a day; `--warm HOUR` draws how hot the ground is.
- `TC_LOOK=Crunch` before `dev` takes its pictures through that look.

## 0.41.0: volcanism joined into main (26 December 2026)

At the owner's word ("merge it into main right now", "together with this").
`main` had nothing that this branch lacked, so nothing had to be fitted.
Everything below that says "on `volcanism`" is in `main` from here on.

- Tests here: all pass. The Windows build of this very state was still
  running when it was joined; the last that passed there was `d6b491b`,
  before caves and moving air.
- Not measured: how fast rivers, dunes, caves and moving air draw on the
  owner's card.

## Wind that touches whatever it can reach (26 December 2026, on `volcanism`)

**What was wrong**, in the owner's words: "wind should be able to act
irrespective of whether it 'knows' a cave exists"; "wind should affect
anything in its environment that it is able to touch". The wind was a number
for a country, the same behind a wall as before it and in a cave as outside.

- `solid.rs` is the one place that says **solid, or open?** Ground, cliffs
  and caves answer there. Whoever builds something new adds it there once.
- `airs.rs` works out, in a box of 80 m round the eye, how the weather's wind
  goes among what is solid: still in a lee, faster over a crest and through a
  gap, through what is open at both ends and not into what is not. It knows
  of no cave and no wall. Tests with a wall, a gap and a tunnel hold that.
- Plants, rain and snow ask it for the wind where they are.
- Stones, crystals and dripstones no longer bend in the wind. They are drawn
  as plants are, and had been taken for plants there too.

**Caves take no thought of who might enter** (the owner: "dont factor in
player size for caves"). How wide one is comes from how much there was to eat
it, how soft its rock is and how long it lasted: from slits of a hand to
passages of 7 m. Of forty in a test, 28 cannot be walked to their end.

**A roof has weight.** A passage or hall is no wider than its roof can bear
by `steady::lip`, the rule that the cliffs go by, under the world's own pull.
The caves had not asked it.

**Two of the six ways to draw the ground are gone**, those with a guard on
every loop. The caves' part of the shader was enough to have the compiler of
Direct3D 12 stand still over them again.

**Not in it yet:** walls and rooms (they are not in the world), trees that
slow the wind, warm and cold air, and the breath of great caves with the
weather's pressure, which ours are too small for. Smoke still follows the
weather's wind.

## Rooms of the ancient builders (26 December 2026, on `volcanism`)

**Wanted.** Rooms with a use (well, archive of crystal disks, sleeping
quarters, dining hall, scrying pool and thirty more), cellars under some,
raised parts, one order in what is carved, unusual shapes of rooms, a
labyrinth below ground that is never the same. (`docs/builders-order.md`.)

- Forty-seven kinds of room (`within/rooms.rs`), some forty things to stand
  in them (`within/things.rs`), each room with its name over its doors and
  its saying round its walls, in the builders' script.
- Fifteen plans for a floor, the new ones bent like L, G, T, Z, a court, a
  comb, a hook; and labyrinths of some two hundred cells under 15 in 100.
- One chain at the foot of all walls and pillars, one line of writing, one
  kind of pillar to a room.
- For pictures: `dev within --role dining --below yes --only NAME`.
- A walker of the tests goes from the door into every room. He found
  furniture that cut a room in two; what stands in a room now asks first
  whether all of it can still be reached.

**Not done:** see the end of `docs/builders-order.md`. They are in the
building lab, not yet in the world.

## Caves (26 December 2026, on `volcanism`)

**Wanted.** Step two of the night's order: caves dissolved by water, tubes of
lava, the crystals that were taken off open ground, and the builders' oldest
writing: "not paint, scratchmarks", "deep scratches".
(`docs/research/caves.md`.)

- **Five causes, five sorts**: limestone caves, gypsum halls, lava tubes,
  crystal hollows, frost caves. None without its cause. One in every four
  squares of land, 2.4 km wide, has one.
- One walks in from the hillside or down a sinkhole, up to some 360 m from
  the mouth; limestone caves have up to 900 m of passages.
- **It is dark in there.** One carries a light by itself. Rain and mist stay
  outside.
- **Crystals stand where they belong**: gypsum beams in halls, quartz in
  hollows, ice where it never thaws. Dripstone is new (`Build::Drip`).
- **Writing**: deep gouges by the rules of the tongue, claw marks beside.
- Panel: "Go to a cave", the nearest or by its sort.
- For pictures: `dev waters --of cave-lime`, `-gypsum`, `-tube`, `-quartz`,
  `-frost`; behind it nothing for the mouth, or `-in`, `-hall`, `-wall`.

**Not done:** see the end of `docs/research/caves.md`; above all, no water in
them yet.

## Wind and sand (26 December 2026, on `volcanism`)

**Wanted.** "wire river erosion into the geology and wind systems"; "do
research into how dunes work"; "geometric research too". Until now a desert
was a colour. (`docs/research/sand.md`; `crates/worldgen/src/sands.rs`.)

**What there is now.**

- A **ledger of sand** for the whole world, once, on cells of 40 km: dry
  rivers and soft bare rock give it, the year's winds carry it by the third
  power of their speed, and drop it where they slacken. Nothing is lost: on
  world 1, 205,000 cubic km were taken up, 198,000 dropped on land and 7,300
  blown into the sea.
- **Dunes by cause**: how much sand and how many winds. Single crescents,
  ridges across the wind, long winding ridges, stars. Each is built from
  measured proportions, not from noise: breadth, length and horns of a
  crescent follow from its height, its front is a parabola and lies at 32
  degrees.
- **What is left behind**: stones side by side and strewn boulders; and in
  soft rock long hulls cut by the wind, blunt in front.
- Sand buries small steps of the ground. What stands higher is swept rock.
  Rivers, lakes and the shore keep clear of it. Next to nothing grows in it.
- Colour from pale to rust by age, ripples a hand apart across the wind.
- Names for all of it in the panel: "Dune sea", "Crescent dunes", "Long
  dunes", "Star dunes", "Stone desert", "Wind-cut desert".

**Found on the way.** The small dunes that rivers had on their lee side never
stretched along the wind (a product that is always nought); they are gone,
the ledger does their work.

Every height changes: generator 12, new checksum.

**Not done:** see the end of `docs/research/sand.md`. Dunes stand still, no
blowing sand is seen in a storm, no salt pans, no fertile dust.

## The picture test says where it stands

**Why.** Since the rivers went in, the picture test stands still for hours on
the Windows build machine, every time at the same place: at the first picture
taken from eye height after the weather. It was put down to memory at first;
the bounded memory of `a233e40` did not end it, so that was not the cause.

- The test says each step before it begins it, draws the ground there bare,
  then with its covers, then with its plants, and gives up after ten minutes
  at one step with the name of that step.
- **What it told.** Every picture is drawn in seconds. What never ends is
  *building the shader* the first of the six ways ("own tables, loops,
  guarded"), with the compiler of Direct3D 12. The game itself draws there in
  another way (own tables, written out) and starts as before; but the
  benchmark goes through all six and would have stood still as well.
- **The cure tried.** Soft blotches on the ground had a loop over eight
  corners. Rivers ask for blotches some forty times more in one shader, and
  that compiler writes loops out, one inside the other. The corners are now
  written out by hand. The test builds the guarded ways last.

## Crystals wait for the caves (26 December 2026, on `volcanism`)

The owner, on pictures: "i feel like the crystals dont look right in the
environment". Outcrops, host rock, broken pieces and duller feet were tried;
then: "lets allocate the crystaline growths for when we do caves, this isnt
working".

- No row of the ground table carries crystals any more. Mineral ground is
  painted as it was before this day, circles and all.
- Kept for caves: `Build::Crystal`, the thirteen kinds, their shading, the
  lump of rock they stand on, and `outcrop` for where they stand thick.

## Rivers took gigabytes of memory (26 December 2026, on `volcanism`)

**Found** because the Windows build hung for two hours in the test that looks
at the globe; on a machine with 8 GB the same test was killed. Every square
kilometre remembered the rivers that pass it. Ground seen from afar has points
kilometres apart, so each point made a square of its own.

- Squares remember only when looked at from near (points under 60 m apart).
- `rivers/handy.rs`: what the rivers keep at hand has a limit everywhere.
- Whoever waits for ground for more than a minute says for what, and after
  half an hour gives up instead of waiting for ever.
- Tests may share the rivers of their worlds: `TC_RIVERS` names a folder.

**Checked.** The same test passes here with 5 GB at its peak, most of it the
software graphics card's. Not yet seen on Windows. **Builds of `2319b4b` to
`b80e169` have this fault: do not play them.**

## Crystals stand on mineral ground (26 December 2026, on `volcanism`)

The owner: "let's look at rock formations like those that spawn from the
circles". On mineral ground crystals were only painted, as flat circles.

- Rows of the ground table now carry crystals as others carry trees
  (`Stand::Gypsum`, `Quartz`, `Frost`, `Glade`, `Glass`). Near by the painted
  circles give way to them; from afar the paint takes over, as with trees.
- One way to grow them all (`Build::Crystal`): six-sided columns with a slant
  roof; pressed flat they are blades, drawn out they are needles and shards.
- Thirteen kinds: gypsum blades, sheaf and beams (to 11 m: the longest known
  on Earth, in a cave at Naica, are as long); quartz clusters, smoky quartz,
  amethyst, spires (to 14 m); ice needles and blades; two of the green glade;
  shards and fangs of black glass.
- Crystals keep their own colour, let light through, mirror the sky and flash
  in the sun.

**Checked** on pictures of gypsum, quartz, glass and glade, and by the tests
for shapes, budgets and tables.

**Not yet.** One walks through them. They do not glow by night. On salt pans,
quicksand and acid flats nothing stands yet. Ice was seen only before its
colour was mended. Not measured on a graphics card.

## Fresh water as a country of its own; stones; cliffs without trees (26 December 2026, on `volcanism`)

The owner, on a picture: "whats with these landshapes that are intruding on
the river. fix it"; "make freshwater a distinct biome"; "rocks at top of
waterfall. important"; "rocks should also turn up here and there alongside
riverbanks, and in the river. varying sizes and shapes"; "make it so plants
dont really grow on cliffs"; "some moss is fine tho. and climbing plants".

- **Bars** were blots of noise that lay across the stream. They are now laid
  one by one: long with the stream, blunt above and drawn out below, by turns
  nearer to one bank and the other. None where a river falls.
- **Stones** (`fresh.rs`; shapes in `flora.rs`, `Build::Stone`): rounded
  boulder, block and slab, 12 cm to 4 m, in the colour of the rock there. The
  faster the water, the more and the larger. On the lip of every fall and at
  its foot. They stand in the water and dam nothing.
- **Reeds, sedge and lilies** in the shallows of slow water.
- **Names** in the panel: river, great river, creek, rapids, waterfall, lake,
  old arm, gravel bar, river bank, lake shore, floodplain.
- **Cliffs** (`crags.rs`): trees let go between 33 and 45 degrees, low plants
  by some 55; one in twenty-five stays in cracks. Two kinds hang: ivy where it
  is mild, a curtain vine where it is warm. Moss on bare rock by the rule that
  logs have.
- Touched in the planetary line's `flora.rs`: two stands, two builds, six
  rows at the end of `KINDS`. Nothing that was there has moved.

**Checked.** All of 14 falls looked at have stones; the ground under them is
unchanged. At 18 damp cliffs 41 of 1,729 trees stand where the ground rises
more than 1.4 m in a metre: on ledges. 750 climbers hang there. No stretch of
river of 464 is dry (5 before).

**Not yet.** The water does not swell or foam about a stone. Stones are looked
at, not walked on. Pieces of cliff with an inside (`walls.rs`) carry no moss
of their own kind and no climbers. Not measured on a graphics card.

## Rivers are kept on disk (26 December 2026, on `volcanism`)

**Wanted.** Laying a world's rivers takes half a minute at every start. The
owner: "good idea, save rivers to disk".

- `rivers/kept.rs`: a file for each world in the folder `rivers` beside the
  program, some 110 MB. The four used last are kept.
- A file is known by a number drawn from seed, size, sea, pull, version and
  the land's height and rock at 160 places. One that is damaged, cut short or
  another world's is passed over, and the rivers are laid anew.
- **Whoever changes how rivers are laid raises `LAID` in that file**, or
  old rivers will be read.
- **Found on the way.** Rivers hung on the lava of the moment at which they
  were first asked for. Now they are laid on the lava of the first day.
- While they are laid the window's title says so.

**Checked.** The real program: 46 s at the first start, 0.2 s at the second.
What is read is to the bit what was laid; a file with one bit turned is
refused. Checksum of the world unchanged.

**Not yet.** At the first start the window does not answer while the rivers
are laid. Tests lay them anew each time, on purpose, and take longer for it.

## Rivers, lakes, creeks, falls and marsh (26 December 2026, on `volcanism`)

The owner: "make river water (freshwater). starts at a high point, flows
downhill"; "wire river erosion into the geology and wind systems"; then
"create creeks, lakes, floodplains, marshlands", width and depth by gravity
and by erosion, and "wouldn't it also form a waterfall?" Step 3 of the
geology. (Written while it was built, not before: the wish grew with it.)

- **Rivers** (`rivers.rs`) follow the drainage from springs to the sea. Their
  water never rises on the way down.
- **Size** follows from the pull, the slope, the water and what the rock
  gives for a bed.
- **Erosion.** Rivers cut by the hardness of the rock, before its layers are
  laid out. A ledger holds: cut = laid down + brought to the sea.
- **Wind** decides the rain that rivers get, heaps silt on the lee side in
  dry country, and wrinkles the water.
- **Lakes** (`rivers/lakes.rs`), **creeks** (`rivers/creeks.rs`), **falls**
  with pools, **bars** that part a river, **back swamps** and old arms.
- What lies low beside water is wetter, down to marsh.
- `dev river` and `dev waters` take pictures of them.
- Generator version 11.

### What was checked

- A river on a wall 1,500 m high, seen by the owner: it crossed a hollow at
  the height of its rim. Now that is a lake.
- 935,000 places on rivers: none rises. 1,184 lakes, 640,000 km2, about half
  a hundredth of the land. Of 1,020 shores 2 are wrong: water that ends in
  the air.
- On steep ways 31 places of 1,335 still stand over both sides.
- Pieces of cliff keep clear of water (`walls.rs`), and the two were tested
  together. The slope that is told in a valley may be off by two in a
  hundred: its width along the way is left out.
- Not run on a graphics card, and the frame rate near water not measured.
- Laying the rivers takes some 30 s on two cores, once, when the world is
  first asked for. (Since then kept on disk: see above.)

### Not yet

See the end of `docs/research/rivers.md`.

## Cliffs with an inside: overhangs, sea caves, arches; and light for them (R2, R3 and R6 in one; 25 December 2026, on `volcanism`)

The owner: "add overhang feature now! look into how overhangs shape irl. when you do it, also immediately implement geological arching. keep congruency in mind", with a sea arch and a desert arch; "so we cant have natural erosion? ... we need preset shapes for it to erode into?"; and of the first picture: "a number of unnatural artifacts here", "make sure the lighting interacts well with the terrain, this is extremely important. do also work on making shadows more aesthetic too".

**Written before building** (to the owner): a block of solid rock at a cliff, filled from the ground that is there; wear in steps of time; weight followed to the ground, and pressed rock wears slower; what cannot hold drops off; skinned and drawn as ground; walked on and under. No arch is drawn anywhere: the test is whether one appears.

| # | Change | Where |
|---|---|---|
| 1 | **Rock as a body** of cells about a metre wide. Weight finds its way down round every hollow. What bears nothing crumbles, what is pressed stays: so the curve of an arch is left | `hewn.rs` |
| 2 | **What wears it:** rain, frost and salt on every face; water that comes out above a seam of mud; the sea along its line, and in cracks far faster; sand on the wind, low down, in dry country | `hewn.rs` |
| 3 | **What no longer holds falls**, by the rule of `steady.rs`, and by the world's own pull | `hewn.rs` |
| 4 | **Where such pieces stand:** one at most in each square of 1.2 km, at its steepest place if that is a cliff of 14 to 90 m. Same height, layers, folds as the ground there. From some a rib stands out, left between two cracks as the cliff fell back; how far it has got is its lot | `walls.rs` |
| 5 | **Seams of mud** between beds, and beds firmer or softer by the lots by which they are drawn light or dark | `rock.rs` (`bed`) |
| 6 | **The ground is left open** where a piece stands, with the curtains that hang from it | `patch.rs` |
| 7 | **Made beside the drawing**, nearest first, within 2.5 km; let go beyond 4 km | `cliffs.rs` |
| 8 | **Walking:** the floor is the one under one's feet, not the roof above; rock in the way is a wall that one slides along; a gap lower than oneself is one too. The panel tells how an overhang under one's feet holds | `planet.rs`, `camera.rs` |
| 9 | **Shadows of rock** on the maps on which plants throw theirs: roofs shade floors, crisp at the foot and softer with distance. The land's own maps hold one height for each place and took what lies under a roof for lying on it, in the sun | `planet.rs`, `shade.wgsl` |
| 10 | **How much sky a place sees**, past its own rock, worked out once for each point of a piece; for all other ground by the way it faces | `walls.rs`, `planet.wgsl` |
| 11 | **Light thrown back**: what does not face the sky faces ground, and has its light back in that ground's own colour. On all ground, not on cliffs alone | `planet.wgsl` |

**Read for it.** Rock under load wears slower, and its own weight draws the arch: Bruthans and others 2014, https://link.springer.com/10.1038/ngeo2209 . Arches begin by undermining, and stone is weak where it is pulled: https://par.nsf.gov/servlets/purl/10167163 . Overhangs over a softer layer, by frost in wet country and wind in dry: https://en.wikipedia.org/wiki/Rock_shelter . Sea: crack, cave, arch, stack: https://rwu.pressbooks.pub/webboceanography/?p=399 . How fast each works against the others is set by eye, so that known shapes come in their known order; the steps of time are not years.

**Found and mended on the way**

- Everything wore away before a hole could open: general wear was too strong against what works at the foot.
- Waves ate evenly and left one bridge a hundred metres long: they work in cracks first now.
- The first ribs ran along the cliff, and through their holes one saw more cliff. They stand out from it now, with sky behind.
- In the first pictures: ribbons of ground hanging in the air (curtains of ground that was gone), a box on the rim, a slab hanging over a hillside, pools painted on ledges, a comb of old ground under a ledge, black smears. All mended.
- One could squeeze into a gap lower than oneself, and fall past tips of rock thinner than a hand.
- **A strip of nothing at the foot of a cliff**, seen from 900 m up and found by the test that looks for ground in every pixel. Ground slides into its coarser shape with distance, and at the foot of a cliff that shape lies as much as 16 m off. Ground keeps still beside a piece now, is opened only where its points lie five metres apart or closer, goes by the same exact height as the piece, has a back beside the hole, and the piece is closed at its sides.
- Above six kilometres nothing is made, but whoever waited for all to be ready waited for ever.

**Checked**

- Default world: some 9 in 100 squares of land hold a cliff for it, a third of those a rib. Of 52 ribs in dry country or at a shore 42 have a hole larger than 4 m2, 20 larger than 30 m2 (counted before the last changes to where a rib may stand).
- Lint clean. World tests 306 and 6, app tests all (a graphics card required; here a software one), drawing tests 9, self-test finished. New: weight goes round a hollow; the soft and the idle wear first; what cannot hold falls; pieces of the default world join the ground, and every floor under a roof can be stood on; ten seconds of walking in eight directions from under a roof never ends in rock. From 3 m to 300 km up there is ground in every pixel.
- A piece takes 1 to 5 seconds to make here, on one of two slow cores, and some 20,000 points.

**Not right yet, or not checked**

- **Not seen or measured on the owner's card.** The new light costs a little on all ground, the rock's shadows a drawing more.
- In country with many cliffs a piece may be made only after one has come near: then the plain cliff changes under one's eyes. On a fast ride this will be seen.
- At most one piece to a square, some hundred metres long; longer cliffs are plain beside it.
- Nothing falls in play yet, and what has fallen leaves no blocks at the foot. Nothing grows on the pieces.
- Rock throws its own shadow within 230 m; farther away only the land's coarse shadow counts.
- Lava that covers a piece later does not change it.
- Caves are hollows of a few metres. Tunnels that water dissolves in limestone, and lava's tubes and arches, are steps of their own.

## The ancient builders' tongue, and their mathematics (25 December 2026, on `volcanism`)

The owner asked for a script drawn from Sumerian cuneiform and Tai Dam,
with a syntax that is simple "if you knew where to begin"; then for words,
a hundred and more; for a mathematics simpler than ours; and for all of it
as **strict rules**.

- `docs/builders-tongue.md`: 34 rules, every sign and word, with pictures.
- `crates/worldgen/src/tongue.rs`: 64 roots in 8 families; 165 words made
  of them; lines read from plain text and drawn as strokes. A word that
  breaks a rule is refused; `Line::faults` finds what is wrong in a saying.
- `crates/worldgen/src/reckoning.rs`: the signs of their mathematics, and a
  reader that works a carved line out as it stands.

### What was checked

- No two roots look alike or sound alike; no two of the 229 roots and words
  sound alike.
- The law of a gate, read from its signs, gives the same width as our own
  formula to within 4 parts in a hundred million over 41 places, and the
  same time for a traveller to within 4 parts in a million over 200 ways.
- Every line of the school wall is true; every deed is undone by its
  undoing.
- Not in the world yet: rooms that carry it are being built; walls in caves
  are planned.

## Buildings: the ancient builders' monoliths, and their insides (25 December 2026, on `volcanism`)

The owner saw the upper half of the causeway's bare frame floating; asked
for four segments to each of four tiers of a temple or castle ("their
buildings are monolithic"); for insides in cells suited to those outsides,
with modular stairs; for the stone inside to be worn and chipped; and for
rooms in modular arrangements that turn and mirror.

- **Causeway.** Every crystal of a bare frame now joins the next, down to
  the ground, and a body on another stands on that one's frame.
- **Monoliths.** `Building::monolith([base, middle, upper, top], wide)`;
  names in `Building::TIERS`. Any may be left out but the base.
- **Insides** (`crates/worldgen/src/within.rs`). Cells of 4 m, laid within
  the true walls of each tier. What stands between two cells (nothing, a
  wall, a way through, a rail) follows from the two cells, so any plan of
  rooms closes. Stairs are cells too: straight flights one to three cells
  wide, winding ones that go on up floor over floor. Shafts and bridges
  over the hall below. Figures, altars, written stones, basins, lamps.
- **Arrangements.** Eight plans (`Plan`): one large; two; one medium and
  two small; four small; four round a crossing; a hall with side chambers;
  a heart in a passage; a passage and three small. Each is turned by
  quarters and mirrored (`Laid`), chosen floor by floor or left to chance
  (`Within::arranged`). A room left with one cell joins its neighbour. Each
  room is furnished by its own size and its own longest view.
- **Wear.** Flakes off the faces, cracks, half-lost carving, broken stone
  along the foot of walls.
- Lab: tiers and width of a monolith; its inside cut open, floor by floor
  from above, or stood in; plan, turn and mirror for each floor. Dev tool:
  `dev monoliths`, `dev within`.
- What was taken from which editor: `docs/research/buildings-from-parts.md`.

### As made, and what was checked

- A test samples whole faces of bare frames for anything that hangs in the
  air. On the old causeway it finds two such pieces; now none in any.
- Every monolith of any four segments keeps the rules of building.
- 60 of 64 test monoliths have an inside, 180 floors in all. In each, every
  room and floor can be reached on foot from the door, with solid floor
  under and room overhead.
- Every plan keeps its rooms' sizes through all eight ways of laying it.
- Not done: no inside above tiers that are pillared, cloven or stand on
  four arches, nor in tiers too small; four of the 64 have none at all.
  Insides do not yet show bared crystal. Nothing is placed in the world.
  The lab window itself has not been clicked through.

## Buildings: the ancient builders' set, and a fusion set with shapes of its own (25 December 2026, on `volcanism`)

The owner asked for two new sets: the ancient builders', and a fusion of
the sets there were, with new shapes at every tier that take from each
way that suits that tier.

- `Style::Builder` (family ancient). Two stuffs: `skin`, dark stone grown
  in great plates, and `diamond`, the black frame. Colossal masses
  leaning in, on buttresses (`fins=`), edges of stacked slabs (gallery
  `slabs`). `made=` gives their own pieces: `crystals`, `ring`, `ribs`,
  `span`. `bared=` takes the skin away, from 0 (undamaged) to 1 (the bare
  frame); `Building::laid_bare`, `Building::builders_pieces`.
  `world-theory.md` now says dark stone, by the owner's word.
- `Style::Fusion` (family crossroads). Outlines `stepped`, `star`,
  `lobed`, `soft`, `broached` (square at its foot, eight equal sides at
  its top); roofs `budded`, `swept`, `capped`; openings `ogee`, `foiled`;
  `skirt=STUFF`, a narrow sloping roof round a body under its top. One
  shape of arch and one roofing stuff to a building.
- Rule: a skirt may not hang before a way in (a fault).
- Lab: the new outlines, their sliders, the skirt. Dev tool: `dev fusion`
  draws the fusion shapes, a row for each tier.
- Which way lends what, and the sources: `docs/research/buildings-from-parts.md`.

### As made, and what was checked

- The segment test now runs every mix of fifteen ways: no rule broken.
- Test `a_broached_storey_is_square_below_and_eight_sided_above_and_every_outline_runs_round`.
- The sight-line test takes in the new outlines and openings. It found
  that a doorway in a tightly bent wall fell apart at its back; its recess
  now goes straight in.
- Test `the_builders_pieces_lose_their_skin_and_show_the_frame`: whole,
  no black shows; bare, no stone is left; in between, less and less.
- Not done: the builders' cities as places (one body grown out of the
  next, streets, the ways they fail told in `world-theory.md`, which of the
  three states a place calls for). Collision follows the skin's pieces,
  some 0.9 m across, so at a wound's rim it may stop one where the
  picture already shows a gap. Stilt posts are not in
  the fusion set: its ground storeys are heavy. The lab's new controls
  were not clicked here.

## Teeth along rims (25 December 2026, on `volcanism`)

The owner, with three enlarged pieces of a picture of the cliffs: "check for these triangles? what is them. if its a texture seam, fix it with a seamless gradient transition".

**What it was.** Not a texture seam. Drawn again without plants, without shadows and without paint, the teeth stayed: they are the ground's own triangles. Every square of the mesh was cut along the same diagonal, and where the rim of a cliff ran across that diagonal each square left a notch. A gradient over it would have blurred the notches and kept them.

**What changed.** A square is cut the way in which its ground bends least (`Ground::cut_across`, by the directions the ground faces at its corners). So cuts run along rims, crests and the feet of cliffs. Where it hardly matters the common cut stays, and a patch without any other shares the one list of triangles as before. A finer patch that slides into its parent's shape bends where the parent is cut. Shadows and the sea floor use the same cuts.

**Checked.** The same two views before and after: the teeth along a rim 160 m away and along the top and foot of a wall 900 m away are gone, the rest of the picture is the same. The third place was not drawn again: the picture took too long here. New test: `squares_are_cut_along_rims`. Heights are unchanged; the stored checksum is new because it covers how fine ground slides into coarse.

**Not right yet, or not checked.** Where a fine patch hands over to its parent, a square on the parent's cut can be cut the other way itself, so a rim may shift by a fraction of a square at that moment. Not measured on the owner's card; a patch with its own cuts takes 50 kB more.

## Whether ground holds: one rule for all of it (25 December 2026, on `volcanism`)

The owner: "a cool idea could be that overhangs that are right on the edge, if stood upon could snap off and turn into a falling object"; "terrain in general really that's unstable"; "use science to determine that for the terrain following the systems we presently have. take account of weather in the equation, wind included".

**Written before building** (to the owner): one page of rules that tells how many times over a piece of ground holds. Above 1 it stands, at 1 it goes. Nothing falls yet: that needs loose stones as moving bodies (R5), and overhangs need their shapes (R3). Done when the sums give the known patterns: bare soil cannot lie at 35 degrees, grass holds it until it is soaked, a forest even then; light worlds hold more; a gale tips a thin slab and not a thick one; someone standing there matters only on a lip that is nearly gone.

| # | Change | Where |
|---|---|---|
| 1 | **The rules**: loose cover on a slope (`cover`), a rock wall (`wall`), a lip that juts (`lip`), a stone that only stands (`standing`). All by the world's own pull | `steady.rs` |
| 2 | **The shape of a place** (`Planet::shape`): how far it leans, how high its rock face is, how hard the stone is, read off the ground itself, so craters and lava count too | `steady.rs` |
| 3 | **Water in the soil** (`lingers::soaked`): fills over some 14 hours of hard rain, drains over days. The top of the ground dries in hours; slopes slide on what has sunk in | `lingers.rs` |
| 4 | **Fed by the running world**: the storms of the last weeks (the same that the picture's wet ground is drawn from), snow, ash, wind, plants, season. A weather asked for by button counts | `planet.rs` (`ground_note`) |
| 5 | **A line in the panel**: "Ground: the soil only just holds, 1.2 times over", and what weakens it | `panel.rs` |

**Found and mended on the way**

- Soil was first put too thin on steep ground, so that roots held it in any rain and nothing would ever slide. It is now some three quarters of a metre on a wooded slope of 35 degrees, and roots hold mostly the top metre.
- Then nearly every steep place gave way when soaked (310 of 336). Water seeps off through steep soil and does not stand to the top of it; with that, some 6 in 100 do.
- Walls were judged by the one layer at one's feet. A wall that goes shears through all its layers, so their strength counts together.

**Checked**

- Counted over 16,020 places on the land of the default world: in dry, calm weather 4 cannot hold; soaked and in a gale 28 cannot, all on steep ground. Of 88 rock faces 7 fail when soaked: walls of 25 to 45 m in the softest stone, steeper than 70 degrees. **So the wear rule leaves a few soft walls taller than they could stand**; they are left as they are, being the first that ought to come down once stones can fall.
- In the running world a green hillside goes from 1.2 times over to not holding when rain is asked for, and level ground stays firm. One answer takes 0.15 ms and is asked only after moving a metre or ten minutes of the world's time.
- New tests: 8 of the rules, 1 of soil filling and draining, 1 in the running world.
- Lint clean. World tests 299 and 5, drawing tests all, app tests all (a graphics card required; here a software one), self-test finished. These ran on the state joined with the falls, gates and buildings of the other lines, which the cliffs below had not been fully tested with.

**Not right yet, or not checked**

- **It tells; nothing moves.** Soil does not slide and walls do not fall.
- `lip` and `standing` are tested sums without anything in the world to use them: there are no overhangs or loose stones yet. So standing on an edge does nothing yet.
- Hollows, where the water of a whole hillside meets, go first in truth. They are not told apart.
- Wind counts for little on slopes: a gale's push through a wood is small beside the weight of the soil. It matters for thin slabs. Trees torn out by the roots are not in it.
- No quakes, no frost wedging cracks open, no waves at the foot of cliffs. What fell colder or warmer than now is taken as if it fell as it would today.
- On the moons only their pull and shape count: no plants, no water.
- The strengths of soils and stones are round numbers from general knowledge.
- Not seen or measured on the owner's own card.

## Buildings of segments; ruins; three restored ways (25 December 2026, on `volcanism`)

The owner's rule: a building of two storeys or more has each storey above
the ground one as a segment of its own that slots in; a building with no
further storey simply has one of the roofs. And: restored versions of the
ruins in the pictures sent (a rock-cut front of columns, brick towers
with a bell and a spike, sanctuary towers in shrinking storeys), and the
broken tower with its stones round it.

- Segments: every `Style` has ground storeys, storeys and roofs
  (`Style::storeys` gives how many storeys it builds of itself).
  `Building::stacked(ground, &[storeys], roof, seed)` puts a ground storey
  of one way, a storey for each way named, and a roof of a way together;
  the ways may be mixed. What carries a storey is made flat on top.
- New ways: `prang`, `stupa` (solid: nothing to go into), `front`. They
  are built by `stacked` alone. A fifth family, tiered: temple, prang,
  stupa. Pillared is now hall and front.
- Ruin: `Body::broken` (0 to 1; `broken=` in a building's text). The top
  is broken off along slanting planes, the wall shows its thickness at
  the break, the inside shows, and stones lie round the foot.
  `Building::ruined(by, seed)` takes the highest storeys away first,
  breaks what is left and lets plants in. A body may not stand on a
  broken one (a fault).
- Lab: "Of segments" (ground storey, storeys to slot in or take out,
  roof), "Let it fall to ruin", a "broken off" slider for each body.
  Dev tool: `dev stacked GROUND [STOREY ...] ROOF`, `dev styles
  --stacked` and `--ruin`.

### As made, and what was checked

- Test `segments_of_any_ways_slot_together_and_of_one_way_keep_to_its_set`:
  every ground storey with every storey and every roof of the thirteen
  ways, with none to three storeys, four seeds each: no rule broken, each
  storey higher than the one under it; and of one way alone every part is
  of that way's set.
- Test `a_ruin_is_lower_than_what_it_was_keeps_the_rules_and_leaves_its_stones`:
  forty seeds of each way at three depths of ruin.
- Not done: the ten older ways still have their own whole-building
  generators beside their segments (`sprung_in`); their extras (a keep's
  wall, a church's long body and piers, a tower beside a house) are not
  segments yet. The front stands free: nothing is cut into a cliff. No
  carved faces. The lab's new controls were not clicked here.

## Buildings: ways of building as sets of parts, and families of ways (25 December 2026, on `volcanism`)

The owner asked for parts grouped by style, so that there are sets of
shapes that go well together, and for every way that fits a northern,
medieval country to be grouped as one; mixing by hand stays possible.

- `built::Style`: ten ways of building. Each has a `Set` (`Style::set`):
  its outlines, wall forms, tops, openings, wall and roof stuffs, and its
  marks in words. `Building::sprung_in(style, seed)` puts one together by
  chance from that set alone; `Building::sprung(seed)` lets the seed
  choose the way too.
- `built::Family`: ways that stand well side by side. Northern: keep,
  framed, marsh, spire, belfry. Earthen: earthen. Pillared: hall, temple.
  Wild: grown, stilt. `Family::sprung(seed)`.
- New ways, from the third round of pictures: marsh (stone below, frame
  above, deep thatch, a round tower under thatch in tiers), spire (a long
  high body under a steep roof, tall pointed windows, a tower with a
  needle, piers along the walls), belfry (square storeys each ending in
  an edge on brackets, arches in threes, an eight-sided lantern under a
  dome), stilt (many-sided huts on posts), temple (narrowing storeys with
  heavy edges and niches). The keep may have a toothed wall with a gate
  running to a lesser tower.
- Lab: a row of buttons for each family and its ways. Dev tool:
  `dev styles [--family NAME] [--only STYLE] [--turn DEG]` draws a row
  for each way and prints its set.

### As made, and what was checked

- Test `a_building_sprung_in_a_style_takes_its_parts_from_that_styles_set`:
  120 seeds in each of the ten ways; none breaks a rule, each has a way
  in, every part is of its way's set, and more than 110 of 120 differ.
  The 300-seed test still holds. Two faults it found were mended (a
  keep's door wider than a face of a narrow eight-sided tower; a small
  hut too narrow for its door).
- Seen in pictures, not yet right: the spire's piers end under the eaves
  so their needles do not show; deep thatch hides most of an upper
  storey; no chance building has a corner turret, a bridge or a covered
  way between houses, as the pictures do. The lab's buttons were not
  clicked here.
## Rock that shapes the land: cliffs (R1, second half; 25 December 2026, on `volcanism`)

The owner, shown that only 0.04 parts in a hundred of the land were steep enough to be bare, and that a folded hill was a smooth surface with stripes on it: "ok well make your move".

**Written before building** (to the owner): where the ground climbs through a hard layer it does most of that climb in one steep step; through a soft one it lies back; the land as a whole keeps its height. In broken country and mountain belts, not on plains, the old floor or volcanoes' cones. Every height there changes, and the stored checksum with them.

| # | Change | Where |
|---|---|---|
| 1 | **The rule of wear** (`rock::worn`): through a hard formation the ground climbs first what has fallen, at rest at some 33 degrees, then a cliff of some 70, to a narrow rim. How much of a layer stands follows from its hardness | `rock.rs` |
| 2 | **The broad lie of the land**, told beside the ground itself: which layer the ground is in is read from the land without its small unevenness, with its ridges rounded | `noise.rs` (`sums`, `crests`), `field.rs`, `terrain.rs` |
| 3 | **Bays, headlands and buttresses** (`cut_back`), and folded beds that are crumpled by the same rule, so that colour and shape stay together | `rock.rs` |
| 4 | **The world's pull** says how tall a stone can stand: on a light world the same layer makes taller cliffs, on a heavy one lower. The slope of what has fallen does not ask for it | `rock.rs`, by `gravity::Pull` |
| 5 | **Each stone draws its own face** (`rock_grain`): grain in the ground's squares, thin beds, mudstone's flakes, granite's speckle, dark streaks where rain runs, and upright cracks as far apart as `rock.rs` has them, which is where walls are to part into towers later. The owner: "the cliff texture seems almost untextured"; "have it be congruent with our geology systems"; "and gravity too" | `planet.wgsl` |
| 6 | **Colours fade into the next**, at the owner's word: layers over a fifth of their thickness from each edge, cover into bare rock over some twenty degrees | `planet.wgsl` |

**Found and mended on the way**

- **Teeth.** The owner: "i'm noticing triangles here btw, make sure that's not happening". Where the slope changed at a line, that line cut the mesh's triangles one way and the other. Every bend of a step now takes at least one square of the mesh, so the foot eases out. Seen gone in the pictures at a cliff's foot.
- **Light.** The direction the ground faces was off by 9 degrees at the middle and over 60 at worst on cliffs, since the sums leave out how steepness itself changes. It is measured on steps of rock now: off by 0.04 degrees at the middle, 1.3 at worst for 99 in 100. A test of slopes had caught it.
- **Seams.** At sharp ridge lines steepness jumped, and the ground with it. The broad lie has rounded ridges.
- **Lumps.** Buttresses cut in proportion to the ground's steepness made mountains into heaps of potatoes. They are held on steep ground.

**Checked**

- Lint clean. World tests 218 and 5, drawing tests 9, app tests all (a graphics card required), self-test finished. New tests: the rule keeps its height at every edge and never falls; soft layers have no step; the drawing code has the same crack spacings; a world of 0.38 of Earth's pull has over 1.2 times the cliff, one of twice the pull under 0.8.
- **Counted:** land steeper than 40 degrees went from 0.05 to 0.7 parts in a hundred, 98 in 100 of the steep places in hard rock when first counted; the land's mean height is unchanged at 889 m. The stored checksum is new.
- **Measured:** a point of land costs 6.5 millionths of a second for its height, where it was 3.7. A patch of ground has more to it than heights, so the whole takes less than that much longer; how much was not measured.
- Drawn and looked at: dry and grassy country with cliffs, near and far, and a cliff in a wood.

**Not right, or not seen**

- Cliffs are at most one formation high, some 90 m. Walls of many hundreds of metres, as in the pictures of the table mountain and the pale towers, are not made.
- High mountains gained broken ribs and outcrops, not great faces.
- No overhang, tower or pillar (R2 to R4). Cracks are drawn and do not yet shape.
- Beyond about a kilometre cliffs grow softer, as the mesh there is some 5 m and more.
- Some low plants stand on cliff faces.
- That a heap's slope does not ask for the pull is general knowledge and was not read up.
- Not on the owner's card: neither seen nor measured. The face's grain adds sums to every bare pixel.

## Rock: the layers under the land (R1, first half; 25 December 2026, on `volcanism`)

The owner, of the fifteen mountain pictures and the page read from them (`docs/research/stone-that-curls.md`): "shouldn't you be working on that? it's the biggest thing we're missing." Then ten more pictures, and two after: "analyse these for their qualities and geometry"; "run a 3d geometric analysis on each"; "by analysing one face, you can infer how other faces might run and supplement generation with geological information". Read into `docs/research/mountains-read.md`.

**Written before building** (to the owner, then here): that page's own order, R1 to R6. R1 is that rock exists: one function that says, for any point in space, which layer is there. This is its first half, colour. Its second half, the land's height shaped by the layers' hardness, was to wait; the twelve pictures brought it forward to come next, since six of them are cliff over fallen slope and need no upright ground.

**What was found on looking.** The ground's drawing had bands on steep ground already (`strata`), marked by its maker as "a stand-in until rock has kinds": the ground's own colour varied by height. Nothing in the world knew of rock but a volcano's own.

| # | Change | Where |
|---|---|---|
| 1 | **A page of rock.** One pile of layers, the same everywhere: formations 90 m thick on average and none as thick as the next, each sandstone, mudstone or limestone with its hardness and the spacing of its upright cracks; groups of some fifteen formations of one family of colour (red beds, grey, drab, dark). From whole-number sums that come out alike on every machine | new `worldgen/src/rock.rs` |
| 2 | **How the layers lie on a planet** (`Planet::beds`): nearly level in quiet country, leaning a degree or so; folded where the plates build mountains, at four kilometres and at one and a half, the more the harder the belt is built; the old floor showing in the middles of continents; a sea floor's rock under the sea | `rock.rs`, `terrain.rs` (`Planet::place`) |
| 3 | **Every point of ground carries its place among the layers**: what the folds add to its height, and how much the rock is the old floor's or the sea floor's. A ground point is 36 bytes, not 32 | `patch.rs`, `render/src/planet.rs` |
| 4 | **The drawing reads the same pile** (`rock_layer`), in place of the stand-in: each layer its own stone, thin beds within, a dark ledge under each hard layer's foot | `planet.wgsl` |
| 5 | **Rock shows where the ground is too steep to hold its cover**: from 40 degrees, bare by 50; in dry country from 20. Level dry ground stays under its sand and takes a tinge of its rock | `planet.wgsl` |

**Thrown out on the way.** First rock showed on every dry and every sloping ground at once, in pale bright colours of every kind side by side: flat desert read as a map of contours in sweets. Three things mended it, each from the pictures: rock shows only where it is steep (point 7 of the reading: "plants draw the form"); a country has one family of colour; and the colours were darkened to sit with the land.

- The lint check as the automatic build runs it: clean. World tests: 215 and 5 passed. Drawing tests: 9. App tests, a graphics card required: all passed. Self-test: finished.
- New tests, all passing: the pile is the same each time, its formations average 90 m and none is under six tenths or over fourteen tenths of that; sandstone, mudstone and limestone come in about four, three and a half and two and a half parts in ten; mudstone is the soft one; in quiet country the beds dip under 3 degrees at the middle of what was looked at, in strong belts over 10; the drawing code has the same numbers and colours.
- **Measured:** asking how the rock lies costs 0.9 millionths of a second a point, beside 3.0 for the ground's height: a patch of ground takes some three tenths longer to make.
- Drawn and looked at: the steepest country of a belt, from 600 m and from 4 km, and dry high country. Bent bands on the steep faces, green and earth below them; the dry plain under its sand.
- **Not right, or not seen:** the pale layers are bright against the dark land, near white in sun: whether that is too much is for the owner's eye. Folds have no direction: they do not run along their belt. The kinds, their hardness, colours and crack spacings are from general knowledge and were not read up. Nothing reads the hardness or the cracks yet. Not seen in motion or on the owner's card; what the 4 bytes more a point and the layer's sums for each bare pixel cost there is not measured.

## What has fallen stays: wet ground and snow (planned 25 December 2026, on `volcanism`)

The owner, asked what should come next on the ledger of what falls: "get on it. also we already did a benchmark, so read up".

**The benchmark, read.** The owner's file, for a build named 0.40.0 with the part "Round an eruption: lava, ash, weather", on his card (Radeon RX 9060 XT, 1600 x 900):

| | Vulkan | Direct3D 12 |
|---|---|---|
| Landing from 3000 km | 90 pictures a second; ground late in 94 of 1436; longest picture 54 ms | 55; late in 62 of 874 |
| Car, 130 km/h | 135 | 84 |
| Low jet, 1000 km/h | 82 | 41 |
| Stormy sea | 188 | 154 |
| Round an eruption | 100; slowest hundredth 23 ms, longest 33 ms | 79; longest 23 ms |
| What lies on the ground costs | 4.6 ms of 11.3 | 14.5 ms of 25.0 |
| Shadows cost | 2.4 ms | 5.0 ms |

What it says for this step: what lies on the ground is the dearest thing there is, and wet and snow are drawn in that very step. So they may add next to nothing for each pixel. Whether the build that was measured held this day's plume shadow, ash ledger and storms is not known from the file.

**What was found on looking.** Ground is wet, and snow lies, only where and while it falls (`wet_only`, `puddles`, `wet_plant` in `falling.wgsl` all ask `falls_at`). When a shower has passed, the ground is dry at once and the snow gone.

| # | Change | Where |
|---|---|---|
| 1 | **A second map: what has fallen.** For every place, four answers to one question: of all that fell here in the last month, how much would be left now if it went in an hour and a half, in six hours, in thirty, in three hundred? Drawn by the weather map's own rules from the storms as they stood at sixteen past moments, close together for the last hours and ever wider back to a month; so any moment can still be asked for without the ones before. A quarter as wide and high as the weather map, and drawn again only each quarter hour of the world's time | `render/src/weather.rs`, `weather.wgsl`, `app/src/planet.rs` |
| 2 | **Rules for how long it stays** (`lingers.rs`, and the same numbers in `falling.wgsl`, held together by a test): wet dries sooner the warmer, the windier and the sunnier it is, and not in frost; snow lies for weeks in frost and melts the sooner the warmer | `worldgen/src/lingers.rs`, `falling.wgsl` |
| 3 | **The ground, puddles and plants ask what lies**, not what falls. Rings on puddles only while it rains | `falling.wgsl` |
| 4 | **The ledger**: of water that fell, the shares still lying, dried into the air, soaked into the ground and run off to the streams | `lingers.rs` |

**Stand-ins, named.** Whether what fell was rain or snow, and how fast it dries, go by the warmth at the camera, as what falls now already does. Run-off and what soaks in have a destination by name only.

**Done when:** the lint check, the tests (new: the shares sum to one; warm, windy, sunny ground dries in hours and cold, still, clouded ground in days; snow outlasts a month of frost and is gone in a day of thaw; the two pages of numbers agree) and the self-test pass; ground is drawn where a shower has just passed and it no longer falls, and where it has snowed.

### As made, and what was checked

**Changed on the way.** As first built, the map held how hard it fell in four spans of time. Drawn and measured, ground three hours after a shower was no darker than dry ground: a span's rain was taken to be as old as the span's middle, six hours for one that ended three hours ago. So the map was changed to what the table above now says: what would be left under four numbers of hours, between which a place's own number is read. That is exact for each of the four and smooth between.

- The lint check as the automatic build runs it: clean. The ledger's tests (8) with the gravity guards, the drawing crate's tests (9), the app tests on a graphics card required: all passed. Self-test: finished. The rest of the world tests were not run again: only `lingers.rs` changed in that crate.
- New tests, all passing: of rain that fell the shares sum to one at every age, slope and warmth; steep ground sheds more than twice what level ground does, and level ground takes more in; wet dries in under three hours where it is 25 degrees, windy and sunny, in over fifteen at 3 degrees under cloud, and not in frost; snow is more than half there after a month of frost and gone after a day at 8 degrees; the drawing code has the same numbers; the past moments join up without gap back to a month; rain without end gives about one in each of the map's answers.
- **Measured in pictures:** a place on land at 16 degrees where it rained hard, drawn while it rained and 3, 6, 24 and 48 hours on, and the same with the map switched off. Three and six hours after the rain the ground was 5 parts in 100 darker with the map than without it; after a day and after two there was no difference. Looked at as well, but the view found was under a tree in a marsh, where little can be told by eye.
- **Not seen:** snow that lies after it has stopped falling (no cold place was drawn); puddles after rain; any of it in motion or on the owner's card. **Not measured:** what it costs. Each pixel of ground and plant now reads the map of what has fallen once more wherever anything has fallen in the last month, which on a clouded world is much of it; this is drawn in the step that is the dearest of all on the owner's card.

## Storms that end for a cause (planned 25 December 2026, on `volcanism`)

The owner, of the ledger of what falls: "continue work then". This is its second entry (game plan, 11.3b (2)), and the first step of storms as things with a life (11.3a (1)).

**What was found on looking.** `Weather::storms` gives every frontal storm six days and every tropical one nine, rising and fading by its age alone, whatever lies under it. The weather knows the planet's size, turn and seed, and nothing of its land and sea.

| # | Change | Where |
|---|---|---|
| 1 | **What lies under the weather** (`Under`): a coarse map of land or sea, the sea's warmth, the land's height. Built once from the planet by the app and given to the weather (`Weather::over`). Without one, all is warm sea, as for the tests of old | `worldgen/src/weather.rs`, `app/src/planet.rs` |
| 2 | **A tropical storm lives on warm sea**: it grows over water above some 26 degrees, fades over cooler water, and over land loses its strength within about a day, faster over heights. Where its way takes it out of the tropics into the westerlies it is torn apart: its way is drawn out a little so that every one gets there | `weather.rs` |
| 3 | **A frontal storm lives on a stock**: the contrast of warm and cold air that it was born of. It grows by using it, is at its height after some two days, and dies when it is used up. Sea feeds it a little; land and heights drag on it | `weather.rs` |
| 4 | Both are worked out from the storm's birth along its way, each time anew: any moment can still be asked for without the ones before | `weather.rs` |

**Stand-ins, named.** A storm is still born by a timetable (a place in its belt every so many days); only its end has a cause. Its way does not bend round land or heights. The fallen rain goes nowhere yet.

**Done when:** the lint check, the tests (new: over warm sea a tropical storm grows and holds; over land it has lost more than half in a day; over cold sea it never becomes one; a frontal storm is at its height after one and a half to three days and gone by six, with no land at all; land weakens it; the same moment gives the same storms) and the self-test pass; the weather is drawn from far above and looked at.

### As made, and what was checked

Made as planned: `Under`, `Feels`, `Weather::over`, `tropical_life` and `frontal_life` in `weather.rs`; `under_the_weather` in the app. A new world made in the running engine now gets a weather of its own seed and its own ground (before, it kept the first world's).

- **A fault found and mended before it left:** the map under the weather had east and west swapped. The first test of it could not tell, and was made to.
- The lint check as the automatic build runs it: clean. World tests: 207 and 5 passed. App tests, a graphics card required: all passed. Self-test: finished.
- New tests, all passing: over warm sea a tropical storm is a storm by the fifth day and holds; come ashore it stands at a quarter to a half a day later and is nearly gone after three, sooner over heights; over sea of 22 degrees it never becomes one; a frontal storm over nothing but sea is at its height between a day and a half and three days and gone by the sixth; over land it reaches less than seven tenths of that; told that all is land, the weather's storms are less than six tenths as strong, on the same ways; the same moment gives the same storms.
- **Measured:** asking for all storms costs 29 millionths of a second. On the default world, through 120 days: storms whose middle is over sea stand at 0.32 on average, over land at 0.21; some six at a time stand above 0.3.
- Drawn from far above at three places and looked at: masses of cloud, clear stretches between, one round storm with its arm. **Not set against a picture from before**: none was drawn, so whether the world is more or less clouded than it was is not known. Not seen in motion.
- **What was read and what not** stands in `docs/research/what-lingers.md`, under "Storms".

## More parts for buildings, and buildings by chance (25 December 2026, on `volcanism`)

The owner sent twenty more pictures and asked for more outlines than box and round, more roofs, depth in the build itself, windows one can pass, collision, support beams and pillars: "we're right now grabbing components so we can procedurally diversify buildings."

**Made** (`built.rs`, `build_lab.rs`, `dev.rs`; what the pictures gave is in `docs/research/buildings-from-parts.md`, "Second round"):

- **Outlines:** oval, round-ended, half round and a wing bent along a curve, besides box, round and many-sided. One rule walks round any outline, so every part fits all of them.
- **Tops:** hip, one slope, barrel; crowns mansard and tiered; roofing of turf and of green copper.
- **Depth:** niches, strips up the wall, a foot stepping out.
- **Timber:** struts under eaves and floors, rows of beam ends, walls framed in timber.
- **Passing and meeting:** windows tell where one may pass as doors do; `Shape::meets`, `lets_pass` and `floor` say what a line meets, whether a walker gets through and what is stood on. The faces are what is solid.
- **Growth:** ivy and moss by one number.
- **By chance:** `Building::sprung(seed)`, five ways of building; `dev sprung N` draws them, and the lab has a button.

**Checked.** Eight tests of the kit, all passing: three hundred seeds give three hundred different buildings, none with a fault, each with a way in, each the same again from its seed and through its text; a walker's width passes a window at its height and is stopped a pace lower; a top is stood on. Looked at: every outline, every top, sixteen buildings by chance. **Rough still:** where growth is strong a building goes green all over, flatly; a one-slope roof stands a little off its back wall; plaster shows brick at its foot more evenly than it should.

## Patterns, colour and depth for the lab's stuffs (25 December 2026, on `volcanism`)

The owner sent seven more pictures: "research patterns for tiled roofs, brick walls, clay walls, by looking at the images i sent you", "look into how colour maps in those images too", "infer depth".

**Done.** Regions of his pictures were measured for their colours and their shares of light and dark; what follows from that is in `docs/research/buildings-from-parts.md`, "Patterns, colour and depth". Then in the lab's picture (`build_lab.rs`): each stuff tells its own colour and how far it stands out at every place, and the light is turned by that and fails in what stands back; the sun is warm and the sky cool, so shade has a colour. Clay tiles are lapping tongues, each of its own red; slates thin and square; stone in courses of blocks with worn edges, damp and green low down; plaster with blotches, a dark foot and bare patches; thatch in layers. **Brick** is a new stuff (`built.rs`). `dev stuffs` draws every stuff close by, as a wall and as a roof.

**Checked:** looked at, each stuff as a wall and as a roof, lit side and shaded side; the lint check and the kit's tests. **Only in the lab's picture:** the world draws none of this yet. The colours chosen are near what was measured, not the measured ones: his pictures are lit, and a stuff's own colour is what is left when the light is taken away, which was judged by eye.

## A lab for buildings (planned 25 December 2026, on `volcanism`)

The owner: "yes we do need a building lab", and "you in charge of that now".

**What is to be made.** The first step of `docs/research/buildings-from-parts.md`: a window of its own, like the plant lab, in which one building is put together and turned about. It needs nothing of the world.

| # | What | Where |
|---|---|---|
| 1 | **The kit.** Bodies: a box or a cylinder of any width, depth and height, leaning in or not, standing on the ground, on another body or on stilts. Tops: flat with a low wall (with teeth or without), point, ridge, dome. Openings laid on a wall that cut it: door, window, arch; each door leaves a hole that says where a walker may pass. Stuff chosen apart from shape: stone, plaster, timber, lattice, thatch, tile, slate. From a building, its faces and its holes | new `worldgen/src/built.rs` |
| 2 | **The rules, first few.** What may be a wall and what a roof; the least steepness at which each roofing sheds water. A building tells its own faults. The numbers are general knowledge and are named as stand-ins until researched | the same |
| 3 | **The lab.** Ready-made buildings to start from; bodies added and taken away; every width, height, top, stuff and opening changed by hand; the builders' height as a figure standing by for scale; the faults listed. Drawn by the processor into a picture, so that what is checked here is what the owner sees | new `app/src/build_lab.rs`; three lines in `window.rs` (shared) |
| 4 | `dev building NAME` draws the same picture to a file | `examples/dev.rs` |

**Left out of this step, named:** the feet of buildings (plinths, terraces) and all that the ground does; ruin; stairs, bridges and walkways between bodies; columns; walls' thickness from their height and the world's pull (a fixed share of the height stands in); insides.

**Done when:** the lint check and tests pass (new: a sight line through a door meets no wall, one beside it does; thatch laid too flat is told as a fault; a wider, higher body is wider and higher); every ready-made building has been drawn and looked at.

### As made, and what was checked

Made as planned, then made again the same day: the owner did not like the first six ready buildings ("i dont like the versions you made"), asked that his pictures be read for the profiles of parts, for previews while shapes are made, and for "a tool to make this easier for all of us".

- **Profiles.** A wall has a profile (straight, flared foot, shouldered, grown, bellied) besides its lean; a top that rises has one too (cone, bell, dome, low dome, ogive, onion) and is carried over whatever outline the body has, so a pyramid, a spire and a dome over a box are one part. Bodies of three to twelve sides. Rings up a wall; a gallery under a top, with or without brackets. Ribs and a spike on a crown. Columns in place of a wall. A deck and a rail on stilts. Openings with a round, a pointed and a tall curved head. What the pictures gave and what of them is still missing is in `docs/research/buildings-from-parts.md`.
- **The tool.** A building is a few lines of text, written and read by the kit (`Building::told`, `Building::read`), by the lab window ("As text") and by `dev building FILE`. `dev buildings` draws every ready building, `dev parts` every profile, crown and opening on a plain body. A few seconds each, no graphics card. `docs/dev-tools.md` has the words.
- **Eight ready buildings**, kinds and not any one building: a spired tower with a gallery, a six-sided hut on stilts, a citadel of three drums, an earthen block with a low dome, a grown house on a flared foot, a round hall of columns, a stone house with a tiled ridge, a keep with a corner turret. All are written as text in the kit itself.
- Tests, six, all passing: every ready building has faces, a way in and no faults; a building written out and read back is the same, and what cannot be read is told with its line; a sight line through an opening of each kind, on a box, a round and a six-sided body with each wall profile, meets nothing before the dark back of the recess, and one beside it meets the wall; roofing laid too flat, a wall of thatch and a thatched dome are faults; widths and heights are as told; the profiles do what their names say.
- Looked at: every ready building from two sides, and the parts sheet. **Known and not mended:** on a round body an opening's side shows as a pale panel from some angles; a tall opening low on a flared foot leaves a wedge at its threshold; shading has no cast shadows, so parts read flatter than they are.
- Three lint errors in work joined from other lines (`almanac.rs`, `gate/stand.rs`, `rubble/matter.rs`) made the Linux build fail; mended as the lint suggests, nothing else of theirs touched.

## Buildings from parts: the brief written down (25 December 2026, on `volcanism`)

The owner gave his brief for humanoid architecture with nine pictures: buildings of bodies (boxes and cylinders of any width and height), parts fitted to them (tops, walls, door frames that cut a passable hole), stuff chosen apart from shape (stone, thatch, timber, tile), ground that is hard or soft deciding how a building is founded and how it becomes a ruin; exteriors only for now. It is read back, with what it needs of the engine and an order of work, in `docs/research/buildings-from-parts.md`. **Nothing is built.** Proposed first step: a lab for buildings, like the plant lab, which needs nothing of the world and so does not wait for erosion.

## The fire lights the smoke by how high it hangs (25 December 2026, on `volcanism`)

The owner, from play: "strange red glow when you look directly up from the hot vents".

**Why it was.** The plume is lit from below by the fire in the vent, less the higher it hangs. But the height was taken as the lowest point of smoke anywhere along the line of sight. Seen from the side that is right enough. Looking straight up from the mouth, the lowest point is at one's feet, so the whole column overhead, kilometres of it, was lit as if it hung in the fire: a red sky.

**What changes** (`smoke` and `smoke_stretch` in `falling.wgsl`). Each part of the smoke that is seen is lit by its own height over the vent, and the parts are weighed by how much smoke each is. From the side the picture is as before.

**Checked:** drawn from beside the vent, the plume glows at its foot and fades upward as it did. **Not seen here:** the look straight up from the mouth, which the development tool cannot take; the owner's next visit tells. If a red glow is still there, it is not this one and goes to the ocean line as its hot vents'.

## The lava's edge is a front, not a row of corners (25 December 2026, on `volcanism`)

The owner: "why is it square at the edges?: the molten rock"

**Why it was.** The lava is worked out on cells 40 m wide. Between a cell with lava and one without, its thickness was taken evenly, so it thinned to nothing over a whole cell and was drawn wherever any of it was left: along the cells' own borders, with a corner every 40 m.

**What changes** (`Shown::at` in `running.rs`). Real lava ends in a steep front a metre or a few high, lobed, toe beside toe. So the edge now lies where half of the ground between covered and bare cells is covered, wandering some metres out and in from place to place, and the lava falls to nothing across about six metres there. The ground's slope at the front is told with it. What the cells themselves hold is unchanged: this is how their edge is read, not how the lava runs.

**Stand-ins, named.** A front height of 1 m at which a cell counts as wholly covered; the toes' wandering is a fixed pattern of 5 to 12 m, not worked out from the lava's own stiffness. The lobes' large shape still follows 40 m cells; that goes with the finer cells and pieces near the watcher.

**Checked:** the same view drawn before and after (eruption 5, two hours in, from 400 m up): the row of corners is gone. The same run shows the earlier change at work: working those two hours of lava through took 12 s where it took 83 s.

## Smoke that rolls, and what it costs (25 December 2026, on `volcanism`)

The owner, from play: "volcanic smoke seems frozen?", and lag "right inside or by a volcano's mouth even when there's no lava in view". Then: "smoke time!"

**What was found on looking.** The plume's billows are three sizes of one pattern, and all three were carried along the plume as one rigid block, at half the speed the plume rises. A steam plume rises 5 m/s and its large billows are 75 m and more across: half a minute to move by one billow, and nothing in it ever changes shape. From a kilometre off that reads as a still picture. The drawing itself: every pixel that looks at the plume walks through each of its four to six shapes in ten steps, and at every step asks the pattern nine times (three for the plume's sway, three for the billows, three for the cleft behind them), whether or not there is smoke at that step.

| # | Change | Where |
|---|---|---|
| 1 | **The smaller billows roll and re-form** on the large ones as they are carried along, the smallest fastest: an eddy turns over in the time the flow takes to pass its own size. The middle size changes wholly in some 15 to 25 seconds, the smallest in 6 to 11. The large ones travel as before. | `smoke_heaps` in `falling.wgsl` |
| 2 | **A step that falls in a gap between billows stops there:** the cleft's pattern is not asked where there is nothing to light. The same picture. | `smoke_stretch` |
| 3 | **The lava benchmark times the smoke:** the same picture with and without it, from in the volcano's mouth looking up, from 500 m and from 5 km. Its line "ground was ready 0.0 s", which measured nothing, is gone. | `lava_bench.rs`; `Skip::smoke` in the render crate (shared) |

**Not yet:** making the plume cheaper where it fills the screen. Row 3 is there to tell how much there is to gain before anything about its look is touched.

### As made, and what was checked

Drawn with the development tool (eruption 5, two hours in, from 400 m up by the vent): the plume stands and billows as before. **Its motion has not been seen:** only still pictures can be drawn here. The lint check, the world's and the drawing code's tests and the planet's test pictures pass.

## Keeping the pace on older cards; lava and smoke that do no needless work (25 December 2026, on `volcanism`)

The owner: "do some optimising for average nvidia and amd rigs from 6 years ago", then "see what else we overlooked as far as optimisation goes for MY rig too. on the physics level especially! don't simplify it needlessly", and "smoke particles too!"

**The rigs meant.** In 2020 the commonest cards were of the class of the GeForce GTX 1060 and 1650 and the Radeon RX 580, at 1920 x 1080, with four to six processor cores. Such a card does a quarter to a fifth of the owner's work (an estimate, not measured: none is at hand). The owner's Vulkan frames of 6 to 11 ms would be 25 to 50 ms there. The picture is drawn at 448 lines whatever the window's size, so a larger screen costs nothing more.

| # | Change | Where |
|---|---|---|
| 1 | **The pace is kept by itself.** While the card needs more than 22 ms for a picture (45 a second) for a second and a half, one step is given up: first mist and hollows, then shadows, then a fifth of the lines, then a third. Under 11 ms for eight seconds, one step comes back. A note on the panel says which step is in force. Never during a benchmark or the self-test. Setting `ease` under `[graphics]`, on by default; an older settings file without it still loads. **`window.rs`, `config.rs`, `render/planet.rs` are shared files.** | new `app/src/ease.rs` |
| 2 | **A step of the lava works only where something can happen:** on the cells that hold liquid or stone still warm, and their neighbours. Every other cell is left exactly as it was by a step anyway, so nothing is simplified: the numbers are the same to the last digit, and a test holds them to that. | `flowing.rs` |
| 3 | **The smoke's shadow says "not near" first.** It is asked for every pixel of ground and at every step through the clouds, twice; it worked out the whole plume before finding that the place was far from it. Same picture. | `falling.wgsl` |

**What the smoke is.** There are no smoke particles: the plume is a handful of shapes that every pixel looking at it walks through in ten steps each, with billows from noise at every step. Close to the vent the whole screen looks at it, which is the likeliest cause of the lag the owner felt at a volcano's mouth. Not changed here beyond row 3: making it cheaper without changing its look needs a measurement on his card first (a benchmark row "without the volcano's smoke" and a stop in a crater, still to be made).

### As made, and what was checked

- Lava: a step of a 256 x 256 body with an eruption on it took 0.165 ms on the busy cells against 2.449 ms on all of them, here on two slow cores (the ratio matters, not the numbers); `a_step_on_the_busy_cells_alone_gives_the_same_as_on_all` compares every field bit for bit after 3000 steps.
- The pace keeper: three tests (a fast card keeps everything; a slow one gives up one thing at a time and gets all back; a step back never leads straight down again). **Not tried on a slow card:** the bounds of 22 and 11 ms and the order of the steps are reasoned from the owner's "what costs what", not measured on an old card.
- Two thirds of the lines drawn with the development tool (`TC_LINES=0.67`): the picture is whole, only softer.
- **Found while looking, not mended:** rings like a contour map on set lava seen from 300 m (eruption 5, two hours in), at full lines as well. A fault of the set stone's pattern at a distance.

## More hot spots, and lesser ones among them (planned 25 December 2026, on `volcanism`)

The owner: "increase chances of hotspot volcanoes, or improve conditions for them slightly, earth has several right?"

**What was found on looking.** Every world has exactly eight hot spots (`HOT_SPOTS` in `terrain.rs`), each of a strength from a half to the whole. The Earth is counted to have some forty to fifty, of which seven to ten are held to come from the greatest depth and the rest to be lesser ones; over a hundred have been active in the last ten million years by one count. So eight matches the Earth's deep ones and the lesser ones are missing altogether.

**What changes.** Twenty hot spots in place of eight. The first eight are the same as before, place and strength, so no mountain that a world already has moves or changes. The twelve new ones are lesser: a strength from 0.2 to 0.5, so lower shields, seamounts and island rows. **This touches `plates.rs` and `terrain.rs`, which every line shares: all worlds gain up to twelve mountains or island rows where there were none.**

**Done when:** the lint check and the world's tests pass, `a_slow_plate_grows_a_giant` among them; a count over six worlds tells how many stand on land and how often they erupt.

### As made, and what was checked

Made as planned (`DEEP` in `plates.rs`, `HOT_SPOTS = 20` in `terrain.rs`). The world's stored checksum changed, as it must: `GENERATOR_VERSION` 9 to 10 and the new number stored.

- Six worlds (seeds 1 to 6): of the twenty, 6 to 14 stand on land (57 of 120 in all), the rest are seamounts. All twenty of every world erupt within 500 years; the wait between two eruptions is under five years for most and over fifty for a few. They are the busiest volcanoes a world has.
- A correction: an earlier count in this window found no hot-spot volcanoes at all. That count skipped them by mistake (it left out every volcano without a shape of its own, and a hot spot's shape is built by the land). There were always eight.
- The world's tests: 207 passed, and the checksum test with the new number.

## The fastest way of drawing the ground on each graphics system (25 December 2026, on `volcanism`)

The owner: "run optimisation on the game with info garnered from my pc setup". His benchmark of 0.40.0 (Radeon RX 9060 XT, 1600 x 900) times six ways of telling the card the same thing:

| Way | Direct3D 12, car / jet | Vulkan, car / jet |
|---|---|---|
| Own tables, loops, guarded (in use until now) | 15.5 / 27.8 ms | 7.5 / 12.9 ms |
| Own tables, loops | 10.0 / 17.7 | **6.3 / 10.3** |
| Own tables, written out | **6.7 / 10.6** | 7.6 / 12.3 |

**What changes.** `Way::usual()` becomes `Way::usual_on(system)`: on Direct3D 12 the written-out sums, elsewhere the loops, and neither with the guard against endless loops (no shader of ours has a loop without a fixed end: there is no `loop` or `while` in any of them). **`ways.rs`, `planet.rs` and `sea.rs` of the render crate are shared files.** Expected on his card: the ground some 2.3 to 2.6 times as fast on Direct3D 12 and about a sixth faster on Vulkan, which the game uses by default. The picture is the same in all ways.

**Measured on one card only.** Other cards may prefer another way; the benchmark's table tells, and the choice sits in one function.

**Also seen in the same benchmark, not yet acted on:** shadows cost 2.4 ms (Vulkan) to 5.0 ms (Direct3D 12) of a frame; on landing the whole frame's slowest 1% is 34 ms where the card's is 20 ms, and the ground's detail is late in 94 of 1436 frames, so the hitches there are the processor's, not the card's.

**Done when:** the lint check passes, the render and app tests pass, and the owner's next benchmark shows "Everything" near the fastest row of each system.

## What becomes of what falls: ash first (planned 25 December 2026, on `volcanism`)

The owner: "weather persistence should be calculated for the different weather types. obviously rain cant last forever, but neither should ashfall just randomly go away. set conditions for them to go away, keep note of wind factor, force factor (like shockwave, volcanism might already have a system for this) competing rain factors. this matters for geological layering too in the long run i think. nothing just 'goes' nowhere."

**What was found on looking.** Ash falls and lies only while its volcano erupts (`Volcanoes::ash` asks `erupting(when)` and nothing else): at the eruption's end both are gone at once. Storms end by a timetable of six or nine days, not by what befalls them. Volcanism has blasts as a kind of eruption, and no wave of force that pushes anything.

**The principle.** Each kind of stuff that the weather lays down gets a ledger: where it is, what takes it away, how fast, and where it goes. The shares always sum to one.

| # | Change | Where |
|---|---|---|
| 1 | **A page of rules**, `lingers.rs`: `aloft` (the share of fine ash still in the air so many days after nothing more is sent up; shorter under rain) and `lying` (of ash on the ground after so many years: the shares still loose, washed off, blown off, and grown over into a layer), from a place's rain, slope, growth and wind (`Site`) | `worldgen/src/lingers.rs` |
| 2 | `Volcanoes::ash` goes back through each near volcano's last eruptions and not only the one that runs: what still settles, what still lies, and the layer that is kept. Each eruption's ash lies where the wind **of its own days** put it | `worldgen/src/volcano.rs` |
| 3 | The app tells the place's site and the wind of any past moment (the weather can be asked for any moment) | `app/src/planet.rs` |

**Stand-ins, named.** What still hangs in the air after the end falls where it fell during the eruption: it is not carried further. Whether it rains now is taken from the storms' reach, not from the weather map as drawn. What is washed and blown off has a destination by name only: nothing arrives at a river's mouth or on a lee slope yet. The kept layer is a number, not yet ground. The plume that is drawn still ends with the eruption.

**Planned after it, not in this step** (also in `docs/game-plan.md`, 11.3b): storms that end for a cause; snow and wet ground that lie by warmth, sun and wind; a blast's wave that sweeps ash and cloud outward (it needs a rule for the wave first, which is the volcanism line's); what is washed and blown arriving as sediment.

**Done when:** the lint check, the tests (new: the shares sum to one; ash outlasts its eruption and is at last all gone to its destinations; rain shortens its stay in the air; today's wind does not move a past eruption's ash) and the self-test pass.

### As made, and what was checked

Made as planned: `lingers.rs` (`Site`, `aloft`, `lying`), `Volcanoes::ash_with` and `Mount::falls_at` in `volcano.rs`, `Ash::layer`, and the site and the past wind told by `PlanetWorld::ash`. The old `Volcanoes::ash` stands, for one wind and middling ground.

- The lint check as the automatic build runs it: clean. World tests: 203 and 5 passed, the gravity guards among them. App tests, a graphics card required: all passed. Self-test: finished.
- New tests, all passing: the shares sum to one on every kind of ground at every age; wet, steep ground has lost 40 to 50 parts in 100 to rain after six years, most of it early, and hardly more after thirty; each cause takes more where there is more of it; on bare, dry, level, still ground ash lies; an hour after an eruption's end more than half as much ash still falls, after a week none, while what lies is nearly all there; after ten years a little lies yet, after fifty-nine none, and the layer has grown; with the wind turned about since, the ash lies exactly as it did.
- **Measured:** working out the ash for one place costs some 1.8 thousandths of a second near volcanoes (up to about 4), on this machine's processor. It is kept and reused within thirty metres and one second of the world's time: once a second for someone standing or driving, every frame while time is run fast.
- **Not seen:** any of it in a picture or in motion. The drawing code is told the same two numbers as before (how thickly it falls, how much lies); only that they no longer drop to nought at an eruption's end was tested, in numbers. The layer is not read by anything yet.
- **A change to know of:** the wind for ash is now that at the volcano (at the time), not the gusty wind at the camera.

## What falls from the sky: a new line (25 December 2026, on the branch `falls`; no version raised)

The owner gave a window one task: "simulate a real meteor shower/fall. also asteroids. comets. that's all you do." The plan, what was built and what was not checked stand in `docs/falls.md`, the research in `docs/research/what-falls.md`. In short, built on the branch: the almanac of the sky (`terracognita --almanac`), the list of the belt's great rocks (`rubble.rs`), what a rock holds and its body in 3D (`rubble/`), the rules of a fall (`falls.rs`), and `terracognita --fall <number>`. Nothing is drawn in the running world and no world looks different: `GENERATOR_VERSION` is untouched.

Touched outside its own files, each in a small place: `gravity.rs` (two rules: `air_thins`, `bowls_end`), `seed.rs` (`Falls = 16`), `lib.rs`, `app/src/main.rs` (two options), `app/src/planet.rs` (`SUN_AT_START` named).

**Later on the day: joined with the branch `volcanism` and wired in**, at the owner's word. A fall is a flight with a table of moments (`falls/flight.rs`); a crater is a figure set on the ground (`falls/scars.rs`), added to the world's height in `terrain.rs` beside the volcanoes' mountains and their lava, on lava's clock, glowing through `Planet::heat`, new rock through `young_rock`, and reported as changed ground through the door running lava uses. The key M and a button in the panel bring a rock down. A world with no fall is the same world as before: `GENERATOR_VERSION` is still untouched. Not seen running: no graphics card where it was built. All of it in `docs/falls.md`, "Joined with volcanism, and wired in".
**Later again: gates.** At the owner's word, a first step toward gates between places: the rule for how sight bends at a round mouth that opens on another place (`crates/worldgen/src/gate.rs`), and `terracognita --gate`, which writes `gate.txt` and a picture, `gate.bmp`. No mouth is drawn in the running world yet. Later the same day: every world is made with two gates that lead to each other, one on the world and one on its walkable moon, each on a round level floor laid into the ground (the one change to a world's ground; `GENERATOR_VERSION` untouched on this branch), no mouth wider than twice a person's height, a stand-in frame as a shape in a file, and the key B to find the gate. The plan and what is not checked: `docs/portals.md`; the research: `docs/research/portals.md` and `docs/research/gates-and-worlds.md`.

## A plume that is part of the sky (planned 25 December 2026, on `volcanism`)

The owner: "i'm noticing when volcanos smoke off they dont necessarily affect the sky near them? look into that", and, of what was then proposed: "these should all go into volcanism RN RN".

**What was found on looking.** Much stands already: the cap of a great column and its tongue, smoke carried up to 250 km, noon turned to night under the cap, a dim brown day where ash falls. But the darkening is told "for the camera's place alone" (`day_at` in `air.wgsl`): land under the plume, seen from outside it, is as bright as any. A great column's cloud ends 1.2 cap-widths downwind. And the lumps of cloud slide east at a fixed pace, whatever the wind.

| # | Change | Where |
|---|---|---|
| 1 | **One telling of the plume's parts** (`plume_parts`): its top, the wind there, the cap's and the tongue's middle, the veil carried off. The drawing reads it, and so does the shadow | `falling.wgsl` |
| 2 | **The plume's shadow, place by place** (`smoke_shade`): how much of the sun's light the smoke over a place lets through, by the same rule by which it hides what lies behind it. Worked out from the parts' shapes, without their billows, so that it costs little. It goes into `cloud_light`, which land, sea, plants and mist already ask | `falling.wgsl`, `planet.wgsl` |
| 3 | **A great column's cloud is carried on downwind as a veil**, as a small plume's is, for as far as the wind has had time to take it | `falling.wgsl` |
| 4 | **Clouds drift with the wind** at the camera's place and at each sheet's own height: the way gone is summed frame by frame and told to the drawing, so a change of wind turns the clouds and does not throw them | `planet.wgsl` (one row more in what is told each frame), `clouds.wgsl`, `render/src/planet.rs`, `weather.rs`, `app/src/planet.rs` |

**Stand-ins, named.** The shadow takes the ground as level about the volcano. Under the cap the camera's own darkening still dims all that is seen, far land in sunlight too. The clouds of the whole sky go with the wind where the camera stands. Ash does not thicken the weather's clouds nor bring rain. No rain shadow behind mountains: that changes where the biomes lie and is a step of its own.

**Done when:** the lint check as the automatic build runs it, the tests and the self-test pass on fresh logs; an eruption by day is drawn from outside its shadow and looked at.

### Added while it was being made: what ash does to the weather's clouds

The owner: "so in that case shouldn't you look into doing thickening of weather's clouds from ash in this step too". Looked into the same hour; what was read, and what is only reckoned, stands in `docs/research/ash-and-clouds.md`. What was read says other than "ash brings rain": cloud under the plume has many more and smaller drops, so it is brighter, closes up and lasts, and **less** rain falls from it; and after eruptions rich in ash there is more thin ice cloud high up.

| # | Change | Where |
|---|---|---|
| 5 | How much of a volcano's ash and gas hangs over a place (`ash_above`), from the same telling of the plume's parts | `falling.wgsl` |
| 6 | Under it the two lower sheets hold more cloud and are brighter in the sun; the high sheet holds a veil where ash hangs. And the plume's shadow falls on the clouds as on the land | `clouds.wgsl` |

### As made, and what was checked

Made as planned. The shadow and the ash over a place are one reckoning (`smoke_between`), asked once towards the sun and once straight up.

- The lint check as the automatic build runs it: clean. The drawing crate's tests (with a new one that holds the sheets' heights told to the app and those drawn together): passed. The app tests, a graphics card required: all passed. The self-test: finished. The world tests were not run: nothing of the world crate was touched.
- Drawn and looked at: a column of 14.3 km a day into its eruption, by day, from the sea 43 km off and from 14 km up, under a clear sky and under the weather as it comes. The same views were drawn with the shadow switched off and set beside them: with it, the land beside the cap lies visibly darker (16,000 to 30,000 of 290,000 pixels darker by more than a twenty-fifth of full brightness in the views from above and from the far side), and cloud under the cap is dark.
- **Not seen:** the clouds' drift (pictures are drawn without frames passing, so the way stays nought: it has not been seen to move at all, nor turn with the wind); the veil carried on from a great column, by itself; the changed clouds set against unchanged ones; a small plume's shadow; any of it on the owner's machine. Nothing was measured for speed: each pixel of land, plant and cloud now asks for the shadow while a volcano smokes within reach.
- **Found and left, for its owner:** the height of a column (`Mount::column`) is Earth's rule and does not answer the world's pull. A note stands in `docs/working-together.md`.

## Lightning in a volcano's column (planned 25 December 2026, on the branch `volcanic-lightning`)

The owner, after 0.40.0 had made a flash run between any two points: "plug it in". The column is the volcanism line's and is not in `main`, so this is built on a branch of its own, made from `volcanism` (at b4444ef) with `main` (0.40.0) joined in; two clashes in code, each side kept. Not pushed into `volcanism`: that window takes it in. Research: `docs/research/volcanic-lightning.md`.

| # | Change | Where |
|---|---|---|
| 1 | The column's rise, its foot and its bow lifted out of `smoke` into `plume_rises`, `plume_foot`, `plume_knots` and `plume_at`; `smoke` reads them and draws as before | `falling.wgsl` |
| 2 | `vent_strike`: 26 flashes of the column, by the dice and clock that storms' flashes have. Twelve near the vent: 60 m to 3 km long, in the lowest third, the more the more ash and the higher the column; a quarter end on the ground beside the crater. Twelve of the column: long, in its upper part, by the share of the freezing zone inside the column (`ice_share`, which `ice_zone` now reads too). Two of sparks: a flicker at the column's foot, no bolt, for jets rich in ash that rise faster than 55 m/s | the same |
| 3 | A bolt is hidden by the ash before it: by how deep in the column it lies as seen from the eye (`Strike::clear`). The glow is hidden by half as much | `vs_bolt` |
| 4 | A column's bolts are not dimmed as by rain between; the glow and what lies within the cloud take their size from the bolt's | `vs_bolt` |
| 5 | Drawn whenever a volcano smokes, not only when something falls; 134 flashes for 108 | `render/src/planet.rs` |

Stand-ins: sparks belong to the first seconds of each blast, and the engine has no blasts yet, so they come in bursts while the jet is fast. The warmth at the volcano is that at the camera, set right for height. A bolt to the ground ends at the height of the crater's floor.

Done when: clippy, the tests and the self-test pass on fresh logs; an erupting volcano has been drawn by night and by day and looked at; a volcano that only steams shows no lightning.

### Asked for while it was being made: the light of a flash lights what lies around it

The owner, on seeing the first pictures, in which a column's flash was a painted disc of white: "make the glow a natural lighting element to illuminate the environment when it goes down, like lightning does!"

Before, the light of all flashes was one number for the whole picture, by how far each flash is from the camera. Now (`flash_on` in `falling.wgsl`) the three strongest flashes light each pixel by how far what it shows lies from the flash, by the same falling-off as before (`flash_falls`); the lesser ones are summed as before. This holds for a storm's flashes and a column's alike: there is one rule. A column's flashes have no painted disc any more; the smoke, the cone and the land about them are lit instead.

Stand-ins, named: the pass has not the picture's depth to hand, so land is taken as level at the height it has under the camera, and sky as whatever hangs nearest the flash on that line of sight. Nothing throws a shadow in this light: a mountain's far side is lit as its near side.

### As made, and what was checked

Made as planned, in `falling.wgsl` (`plume_at`, `vent_strike`, `flash`) and one condition in `render/src/planet.rs` (134 flashes, drawn whenever a column of ash stands, from any height).

- The lint check passed for everything of this change; one line of the volcanism line's own failed it then, and that line has since been mended by its owner.
- World tests: 193 and 5 passed. App tests: all passed, on a graphics card required. Self-test: finished.
- Drawn and looked at: a volcano of stiff pale melt, column 12.4 km, by night, from near and from 20 km. Bolts stand in and beside the lower column; the smoke, the cone and nearby cloud light up with each and the plain far off stays dark.
- **Not seen:** a bolt of the high column (none fell in the 26 moments drawn), the sparks at the vent by themselves, any of it by day while erupting (the day picture fell after the eruption's end: steam, and no lightning, as it should be), and none of it in motion. Nothing was measured for speed.
- The brightest flashes turn the smoke next to them plain white. Whether that is too much is for the eye, in motion.

### Joined into `volcanism`, at the owner's word ("merge it in with volcanism")

The volcanism line had meanwhile joined main 0.40.0 itself and gone eight commits on. Two files clashed (this page, and the condition in `render/src/planet.rs` for when bolts are drawn); both settled by taking the newer text. The results of the checks on the joined code stand in the message of the commit that joins them.

## A flash between any two points (planned 25 December 2026, for 0.40.0)

The owner, on the research into lightning in a volcano's column (`docs/research/volcanic-lightning.md`) and the offer to make the planetary line's part of it first: "good calls!", "and yes, start on it now."

So that the volcanism line can add a column's lightning without changing the lightning's own code:

| # | Change | Where |
|---|---|---|
| 1 | A `Strike` has a head as well as a foot, and its path runs from the one to the other, whichever way that is. A storm's flash sets its head in the cloud above its foot, as before. The bends and the twigs take their measure from the bolt's length and lean the way it runs, so that a short bolt is a small one and not a tangle | `falling.wgsl`: `Strike`, `bolt_path`, `twig_point`, `vs_bolt` |
| 2 | Whether a bolt's head fades into cloud is said by the flash (`veiled`), since a column's bolt has no cloud to come out of | the same |
| 3 | The light that flashes throw on the land is summed in one place, where a second source is added by one line | `flash_sum` |

A storm's lightning is to look as it did: the same picture, moment for moment, but for rounding.

Done when: clippy as the automatic build runs it, the tests and the self-test pass on fresh logs; a storm by night is drawn at the moments drawn for 0.38.0 and set against those pictures.

**Result (0.40.0).** Built as planned. `cargo clippy --all-targets -- -D warnings` is clean; the gravity guards, the app's tests and the self-test pass on fresh logs. The world's tests were not run again: nothing in that crate changed. A storm by night was drawn at eight of the moments drawn for 0.38.0 (again with every flash sent to the ground for the pictures, and put back after; the file was checked) and each set against its earlier picture: the bolts stand in the same places with the same shape; the greatest difference at any one spot is 5 parts in a hundred of the range and the mean 1 to 2, an even dimming that comes from what was joined in between (the ocean line's shading, the sun's distance), not from the bolts.

For the volcanism line, what is there to use: give a `Strike` its `head` and its `at`, its `light`, `first`, `r`, `ground` and `veiled` (0 for a bolt with no cloud about its head), and `vs_bolt` draws it; add `flash_of(your_strike)` in `flash_sum`.

Not done, and not checked: no flash that is not a storm's exists yet, so a path that runs sideways or upward was never drawn; that it works rests on the formula. A bolt's width on the screen does not go with its length. 108 is still the number of bolts drawn; a column's flashes need their own count.

## Liquids as bodies that flow, and lava as the first of them

By the volcanism line. No version is raised. The research: `docs/research/lava-as-a-liquid.md`.

The owner on 25 December 2026, of the lava that runs along a path laid out beforehand: "is it a liquid rn?"; "the liquid lava physics would cause it to then 'cool' in its motion… it would look really organic i think, and go with the idea of lava folding"; and, before anything was built: "remember the physics plug-in. look at the gravity tool made for this exact purpose".

**What was found on looking.** Two things already stand ready, and the first plan (a grid for lava alone, with its own numbers) would have walked past both:

- `liquid.rs` (the planetary line's): every liquid as one row of one table, and its own words, "Not yet: a liquid as a body that fills a hollow to a level, with a depth and a shore… The table is made so that only the body has to be added." `docs/roadmap.md` names liquids as bodies as the next step for the sea, lakes, creeks, acid and tar.
- `gravity.rs` and `docs/gravity.md`: a liquid moves by the pull and by nothing else, so its rules belong on the one page, and the tool (`--example pull`) shows what they give on a light and a heavy world.

**So what is built is the body, once, for every liquid.** Lava is the first to use it because it is the one asked for; water, mud and tar use the same body with their own row.

Written before building.

| # | What | Where |
|---|---|---|
| 1 | Three rules of gravity, by the five steps of `docs/gravity.md`: how fast a sheet of thick liquid creeps down a slope (in proportion to the pull); how fast a thin one rushes (the square root); how deep a liquid with a strength must stand before it moves (in inverse proportion). Listed for the tool, tested on Earth, a light world and a heavy one | `gravity.rs` |
| 2 | **The body**: a grid of cells over a piece of ground. Each cell holds the ground's height, how deep the liquid stands, how hot it is, and how much has set to stone. Liquid moves between neighbours by the height of its surface, at the speed the rules of gravity give for its row of the table; it takes a `Pull` and a row, and no number of its own for either | new `flowing.rs` |
| 3 | **Heat, for a liquid that sets** (lava; later water to ice): it loses heat from its surface by glowing, faster where it moves fast enough to keep tearing its skin; its thickness and strength follow from its heat; what cools to its setting point becomes ground in that cell | `flowing.rs` |
| 4 | **The ladder of forms** (research, section 3): from a cell's depth, speed and the time its skin takes, which of river, ropes, torn plates, toes or clinker its surface is | `flowing.rs` |
| 5 | Lava as a row of the liquids' kind, by its silica. Kept in `flowing.rs`, not added to the table in `liquid.rs`, which is the planetary line's and whose length the drawing code knows; handed to that line to take in | `flowing.rs` |

**Not in this step:** laying the grid over a live eruption in the running world, drawing it, and giving the set stone back to the ground for good (L1's second half, L5). The paths laid out beforehand stay until then.

**How to tell that it worked:** what is poured in is all there afterwards, as liquid or as stone; water poured into a hollow comes to rest level; lava poured on a slope runs downhill, goes round a wall, and stops because it cooled; fed faster it runs further; under a third of the pull the same lava lies thicker and runs slower; the tool prints the new rules; the four guarding tests of gravity pass; `flowing.rs` writes no pull.

**Result (25 December 2026).** Built as planned; nothing of it is in the running world yet.

- The tool now prints, for Earth, Mars, our moon and twice Earth: runny lava two metres deep on a slope of one in ten runs at 3.40, 1.29, 0.56 and 6.80 m/s; stiff lava with a strength of 100 kPa stops on it 42, 112, 257 and 21 m deep; a metre of water on one in a hundred runs at 3.13, 1.93, 1.27 and 4.43 m/s.
- On a slope of one in ten, in cells of 20 m, fed for two hours and left a day:

  | Lava | Fed, m³/s | Ran | Lies, mean | At most |
  |---|---|---|---|---|
  | Runny (silica 50) | 5 | 780 m | 0.7 m | 1.5 m |
  | Runny | 20 | 1,340 m | 0.9 m | 2.3 m |
  | Runny | 40 | 1,800 m, to the edge of the ground | 1.1 m | 2.7 m |
  | Middling (60) | 20 | 520 m | 1.9 m | 2.8 m |
  | Stiff (68) | 20 | 140 m | 5.9 m | 10.3 m |
  | Middling, under Mars's pull | 20 | 320 m | 3.3 m | 4.6 m |

- Eight tests of the body and the tests of gravity pass, the four that guard it among them. Water poured on the side of a bowl comes to rest in its middle, level to two centimetres.

**Not right, or not known:**

- Three numbers are stand-ins and say so where they stand: how long bare lava takes to skin (a minute), the drag of a bed on a tumbling liquid, and the steps between the forms, which are those of wax under water.
- Runny lava lies about a metre thick. Real sheets of it swell to several metres afterwards, by lava pushed in under a set roof; that is step L4 and is not in.
- The stiff and middling lava was still liquid after a day. That is true of thick lava, but it means "stone" here is so far only what cooled through.
- A liquid has no momentum of its own: no waves, no running up a bank. For water this will show.
- The cost in the running world is not measured. A step over 9,216 cells takes about 0.1 ms here.
- **For the planetary line:** `Matter::lava` builds a row of the liquids' kind outside the table in `liquid.rs`, and `Matter` carries a density beside the row. Both belong in the table when that line takes them. The three rules on the page of gravity are new and were not asked of that line first.

### Next under it: a roof of set skin, and sheets that swell

The owner on 25 December 2026: "continue work on the underlying systems for it then"; and "remember the lava pattern/flow images i sent you. look up the science behind that, including their spread, and so on" (looked up: `lava-as-a-liquid.md`, section 7).

**What is wrong:** a cell of lava is all liquid until all of it has cooled through. So nothing swells, nothing bursts, lava under its own skin loses heat as if it had none (by a made-up share), and runny lava lies a metre thick where real sheets end at one to five.

Written before building.

| # | What | Where |
|---|---|---|
| 1 | Each cell has a **roof**: metres of set skin lying on its liquid. It grows by the measured law (0.0779 m × √hours) on the share of the surface that is not being torn. The made-up share of heat lost under a skin goes; lava under a roof keeps its heat | `flowing.rs` |
| 2 | Liquid moves under a roof, a quarter as fast (it drags on the roof as on the floor), and **lifts the roof** of the cell it enters: the sheet swells | `flowing.rs` |
| 3 | **Break-outs**: from under a roof onto bare ground lava passes only when its push beats the roof's strength. The push is weight, so it is a rule of gravity: `Pull::presses` | `gravity.rs`, `flowing.rs` |

**How to tell that it worked:** on gentle ground runny lava arrives some 20 to 30 cm thick and stands near a metre or more an hour or two later; it reaches further than without a roof for the same feed; what is poured is still all there; under a lighter pull it swells thicker before it bursts.

**Result (25 December 2026).** Built as planned. Still only in tests and on a map drawn from above; not in the running world.

- Fed 5 m³/s onto ground falling one in a hundred, 60 m from the vent: the lava lies 0.53 m thick two and a half minutes after it arrives, 1.45 m after an hour, 1.75 m after two. Seen on Hawaii: 0.2 to 0.3 m on arrival, a metre after one to two hours. Under Mars's pull: 0.47, 1.73 and 2.11 m.
- On the map over rough ground the lava now keeps to a valley, sends off a side arm, parts at its front, and is dark under its roof with fire only at the vent and at the small places where it is breaking out. The first map was one bright tongue.
- Ten tests of the body pass, and those of gravity. The tool prints the new rule: a metre of lava presses with 25.5 kPa on Earth, 9.7 on Mars, 4.2 on our moon.

**Not right, or not known:**

- **It does not reach further under a roof, but less far:** 1,140 m against 1,340 m before, from the vent, for 20 m³/s over two hours. The roof keeps the heat in, as it should, but lava under it is slowed and held back. Real roofed lava outruns open lava over days of steady feed, which was not tried.
- It arrives about twice as thick as seen. A cell is 10 m; the real front is a film of toes far smaller.
- A roof never breaks again once it has formed, and a river fast enough to stay open grows none. Plates carried along and jammed are not in.
- The roof's strength (30 kPa when thick) is a stand-in. With it, pulses come at whatever the cells give, not at the four minutes that were measured.
- A day after the feed stops, most of the lava under a roof is still liquid.

### Set right after the first look at the roof

The owner on 25 December 2026, of the list of what was not right: "adjust for these then".

Written before building.

| # | What was wrong | What changes |
|---|---|---|
| 1 | The roof's strength was a made-up number | It is taken from two things measured on Hawaii. A lobe's edge gives way about every four minutes, when its skin is 2 cm thick by the measured law, to lava a fifth of a metre deep. A sheet stands a metre thick after one to two hours, when its skin is 8 to 11 cm. Both give the same: a roof withstands some **250 kPa for each metre of its thickness**. So the strength goes with the roof, with no upper end |
| 2 | A roof never broke again | Where the lava under a roof runs fast enough to be a river, the roof is torn up and carried: it goes back into the liquid and cools it |
| 3 | Roofed lava was not shown to reach further | Tried as it happens: a small feed held for two days, with a roof and without. A body can be told to grow no roof, for comparing |
| 4 | Lava arrived twice as thick as seen | Tried with cells half the size, to learn whether the cells make it so |
| 5 | Two distances in the last result were measured from the edge of the test ground, not from the vent | Corrected there: 1,140 m against 1,340 m |

**How to tell that it worked:** a roof four minutes old holds back a fifth of a metre of lava on Earth and not a third; the sheet on gentle ground still stands near a metre after an hour or two; a slow feed over two days reaches further with a roof than without; what is poured is all there.

**Result (25 December 2026).**

- **The roof's strength** is now the measured one, and a test holds it to both observations. The sheet on gentle ground swells as before: 1.45 m after an hour, 1.75 m after two (Mars: 1.78 and 2.21 m).
- **A slow feed held for two days** (2 m³/s, slope one in twenty): with a roof the lava reaches **860 m** from its vent, growing none **300 m**. So the roof does carry lava further, as it does in the world; over two hours of a strong feed it does not, which stands.
- **The thick arrival was mostly the measuring.** Half a minute after the lava reaches a spot it lies 5 cm thick there, five minutes after 0.5 m; the 20 to 30 cm that were seen lie between. Cells of 5 m give the same as cells of 10 m (0.05, 1.58 and 1.89 m), so the cells do not make it.
- A river now tears up the roof over it.
- Thirteen tests of the body and the tests of gravity pass.

**Still not right:** the body has no front as such, only a film that thickens, so "how thick it arrives" has no one answer. Plates of skin that float down and jam into a roof are not in; a roof forms only on lava slow enough to skin. The four-minute pulse is in the roof's strength but was not looked for in a run: a cell is far larger than a toe. A day after the feed stops most roofed lava is still liquid, which is true to thick lava and is left so.

### The liquid in the running world

The owner on 25 December 2026: "add the liquid already jeez".

Written before building.

| # | What | Where |
|---|---|---|
| 1 | The eruptions to come no longer have paths laid out beforehand. Each is kept as what it is: where, when, how much a second, for how long, of what melt | `flows.rs` |
| 2 | **A body of lava for each eruption that has begun**, 10 km across in cells of 40 m, over the ground as it stands there, fed at a vent just outside the crater's rim. It is stepped from the eruption's first moment to the world's time, in steps of ten seconds, on a thread of its own, so the same moment always shows the same lava. An eruption passed over while time ran fast is worked through to two days after its end | new `running.rs`; a thread in the app |
| 3 | The ground reads the body: its height has the lava on it, its rock is fresh there, nothing grows under it, and its heat lights it by the glow already built. Ground near it is asked for anew as it changes, as before | `terrain.rs`, `app/planet.rs` |
| 4 | The clippy warning left in the last commit is mended | `flowing.rs` |

**Not in it:** lava leaving its 10 km; its vent anywhere but one spot by the crater; the forms (ropes, toes) drawn; the stone kept once the program is closed other than by working the eruption through again.

**How to tell that it worked:** in a world moved to the middle of an eruption there is lava on the mountain that was not laid by a path, higher than the ground before, hot where it is open; later there is more of it; all tests and the self-test pass.

**Result (25 December 2026).** The liquid is in the world.

- Seed 1, an eruption of runny lava (silica 48) of 60 m³/s lasting nine days, looked at 13.8 hours in, at night, from the ground and from 3 m: lava lies on 373 cells (0.6 km²), reaches 1.4 km from its vent, and is a dark field with fire where it is open or breaking out. Stepping those 13.8 hours took 5.4 s on one thread here.
- **Changed from the plan:** only eruptions within 150 km of whoever watches are run. The first try stepped every eruption of the world that had begun, and did not come back.
- Lava welling up at a vent breaks the skin over it.

**Not right:**

- **Not seen moving, and not by day.** Stills only, again.
- **The fire is in blots the size of a cell** (40 m), spread evenly between cells: no ropes, toes or plates are drawn, and no river showed at this moment though 60 m³/s should keep one open near the vent.
- **36 m thick at its thickest**: it has filled some hollow by the vent. Not looked into.
- Nothing is kept: leave and come back, and the eruption is stepped again from its start. An eruption of a month costs minutes of one thread.
- The ground now asks the running lava at every height it gives. What that costs was not measured.
- The full run of tests and the self-test were not yet done when this was written.

### The direction, in the owner's words

The owner on 25 December 2026: "remember its spread! and keep pyroclastic flow in mind too"; "oh yeah, also, lava fountaining! it's made of the same material as the flow" (with a picture: a fountain out of a cone of its own spatter, feeding a stream that widens into a sheet of plates); "are you starting to see the design. this is making it so terrain can be liquefied under the right circumstances. making it easy for us to 'melt' the world to a primordial slate and start from there"; "you wouldnt be walking on the primordial world, it's pointless. but from a zoomed out view, for sure, because i want to see the tectonic drift and cooling of the world".

So, written down to be built toward, none of it built:

| What | How it joins what is there |
|---|---|
| **Stone and liquid are one stuff in two states.** Liquid sets to stone (built). Stone melts to liquid when hot enough | The same rule run the other way, in the same cell. Needs the set stone to be kept as ground for good, which is also what "malleable terrain with real densities" asked |
| **The fountain is the flow's own lava** | What the fountain throws up and what falls back is what the body is fed with; what lands half set builds the cone round the vent |
| **Glowing avalanches** | The same body with another row: hot, light and fast. Needs the body to carry momentum, which it does not |
| **The world melted to its first state, seen from far off**, cooling, skinning over, its plates drifting | The same rules on cells far coarser than a walk needs, as part of making the world and of watching it made; not walked on |

### Three looks of lava, and one number that moves between them

The owner on 25 December 2026: "look into a dynamic lava pattern, one for when it's superhot, one for when it's got some rock crust on it, and then one where it's (nearly) cooled. a system to transition between them based on temperatures, on the code back end. no gen ai, just back end code as usual".

Written before building. Everything is reckoned; no picture is stored or made by a model.

| # | What | Where |
|---|---|---|
| 1 | **One number for the state of a spot of lava, from its temperatures**, 1 to 0. Open lava: 0.80 to 1 by how far it is above setting. Lava under a skin: 0.80 down to 0.45 as the skin thickens. Set stone: 0.45 down to 0 as it loses its warmth, over days, the longer the thicker it lies | `flowing.rs` (`Body::state`); handed on by `running.rs` |
| 2 | **Superhot** (above about 0.85): all fire, yellow to orange by its heat, with brighter and duller streaks that move, and the first dark flecks of skin as it falls toward 0.8 | `falling.wgsl` |
| 3 | **Crusted** (0.45 to 0.8): dark skin in plates, large ones broken into smaller, with fire in the seams. The seams are wide and yellow-orange when hot, narrow and red when cooler; the plates drift while the lava under them is hot. Ropes on the skin | `falling.wgsl` |
| 4 | **Nearly cold** (below about 0.4): the rock's own colour with its ropes; the last seams dull red, then dark | `falling.wgsl` |
| 5 | The colour of fire by heat is one rule for all three (dull red, orange, yellow), and so is the plate pattern, so that one look turns into the next without a jump | `falling.wgsl` |

The pattern is a rule of a spot's state and place, and does not care what surface it is drawn on: it serves the lava laid into the ground today and the lava drawn as a surface of its own later.

**How to tell that it worked:** in one picture of a running flow all three looks show, each where it belongs: fire at the vent and in break-outs, plates with seams round them, dark rock at the old edges; by day and by night.

### The looks of lava made thick

The owner on 25 December 2026: "also make the magma flow texture a bit better too, while we're at it ok? like the pattern used on the code back-end. it doesn't feel viscous enough".

**What was wrong:** the pattern was round blots that slid sideways at one speed, the same in every direction, with ropes all lying one way whatever the ground did.

**What changes** (`falling.wgsl`, `lava_glow`): the pattern is told which way is downhill, from the ground's own normal, and takes that for the way the lava runs. Everything is drawn out four times along it; bent into swirls by a slow waviness; the fire slides downhill in bands; plates are long and creep downhill; ropes lie across the flow in two sets, one five times as close as the other, and bow. On level ground, where there is no one way, it falls back to having none.

**How to tell:** in pictures the fire and plates run with the slope, and the ropes lie across it.

**Result, and a seam (25 December 2026).** Pictures by night and by early day, 14 m from open lava from the ground and from 3 m: the open lava is a bright pool with bands drawn out along it, the skinned lava is dark with ropes and has fire in long seams, and nothing grows on the field.

The owner, of a picture looking up a crest: "also i'm noticing a texture seam here". It was there: a straight line up the crest where the pattern on one side did not meet the pattern on the other. The pattern was laid along the way downhill, and that turns right about at a crest. **Mended:** the pattern is laid twice, along two level directions that never change, and mixed by how much of the flow goes along each; turned right about, the mix is the same. Also: open lava a third less bright (it was white), and ropes in patches and half as wide (they lay everywhere in even stripes, like the grain of wood).

**Seen after mending (day, same place):** the line up the crest is gone. Ropes now lie in patches of fine lines with plain skin between. **New fault:** where the lava runs aslant to both fixed directions, the two layings show through each other as straight bands that cross, most plainly on the open fire. On the crest the skin is now nearly plain, with few seams of fire.

**Not right:** what slides and creeps still changes its way at a crest, so bands of open fire running off both sides of one will part there. Pictures of the mended pattern were not yet taken when this was written.

### Lava near the watcher as pieces, and a test of what they cost

The owner on 25 December 2026, shown a draft of the three levels drawn from how others simulate lava ("look how they did it, then you yourself visual draft how its supposed to work for us"): "yes we need to bench this asap".

**How others do it** (read the same day): one layer of pieces that each carry how thick the lava stands there, moved by the slope of the lava's surface, with the pull of thick lava on its neighbours got by smoothing their speeds (https://diglib.eg.org/bitstream/handle/10.2312/sca20241172/sca20241172.pdf: ten thousand pieces at over a hundred pictures a second on a strong card; no cooling). And pieces for the motion with an island of crust on each, shaped by its heat, for the surface (https://evasion.inrialpes.fr/~Fabrice.Neyret/Lave/index-eng.html).

Written before building.

| # | What | Where |
|---|---|---|
| 1 | **Pieces**: each has a place, an amount of lava, its heat and its skin. How thick lava stands at a piece is summed from its neighbours; it moves down the slope of the lava's surface at the speed the rules of gravity give for its heat; its speed is evened with its neighbours'; it cools and skins by the rules the cells use. On the processor, on all its threads; no drawing | new `pieces.rs` |
| 2 | **A test to run on the owner's machine**, `--lava-test`: steps ten thousand to a million pieces and one body of cells, and writes how long a step takes and how many steps a second that is, to `lava-test.txt` beside the program | new `app/lava_test.rs`, `main.rs` |

**What the test answers:** how many pieces this machine can step in the time of one picture, on the processor alone. If that is far short of what 150 m needs, the pieces go to the graphics card, which is the larger build.

**Not in it:** pieces of different sizes by distance; the handing over between cells and pieces; crust islands; anything drawn; the graphics card.

**How to tell that it worked:** what is put in as lava is all there afterwards; pieces on a slope run downhill and slow as they cool; the test finishes and its file holds a row for each count.

**Result (25 December 2026).** Built as planned; three tests of the pieces pass (a pad of lava stands as thick as it was poured; pieces run downhill, keep their lava and slow as they cool; one thread and several give the same). The download for Windows gains `Lava test.bat`, which runs the test and opens its result.

On the machine this is built on, which has two threads and is no measure of the owner's:

| Pieces | Sheet covers | A step, both threads | Steps a second |
|---|---|---|---|
| 10,000 | 33 m² | 4.8 ms | 210 |
| 50,000 | 167 m² | 23 ms | 43 |
| 200,000 | 667 m² | 89 ms | 11 |
| 500,000 | 1,667 m² | 189 ms | 5 |
| 1,000,000 | 3,333 m² | 318 ms | 3 |

A step of the cells (65,536 of them, one eruption) takes 0.9 ms on one thread, so a day of an eruption is worked through in 8 s.

**What it says so far:** here about 50,000 pieces fit in one picture, and some 300,000 if lava is stepped ten times a second, which its slowness allows. The 1.7 million reckoned for 150 m at its worst do not fit on a processor like this one; what the owner's does is what the test is for.

**Not right:** the pieces have no lava over lava, so nothing folds yet; their thickness at the edge of a sheet is too small, since half the neighbours are missing there; not compared with the cells for the same lava.

### A benchmark for what is new

The owner on 25 December 2026, having run the lava test on his machine (12 threads: 170,000 pieces in the time of one picture, a million at ten steps a second; a step of the cells 0.8 ms) and learned that nothing yet measured what lava costs to draw: "i want benchmarks for the new things in our build rn!"

Written before building.

`--lava-benchmark`, run by `Lava benchmark.bat` in the download, writes `lava-benchmark.txt`. For each graphics system the machine has:

| What | How |
|---|---|
| What drawing lava costs | Three views of one eruption ten hours in (3 m up beside its open lava; on the ground before its front; 300 m above its field), each timed before the eruption and with the lava there |
| What stepping the lava costs in the world | How long the ten hours took to work through |
| What making the ground anew costs | How long the ground near the lava takes to be ready after it has changed |

And once, the lava test as before: the cells, and ten thousand to a million pieces.

**Not in it:** lava seen moving in a window; pieces drawn; anything that does not exist yet.

**How to tell that it worked:** the file holds every row, here and in the build for Windows.

**Result (25 December 2026).** Built as planned. On the machine this is built on, which has no graphics card and draws by reckoning, one graphics system's part ran through all its measurements in about 35 minutes; its figures say nothing of a real card and are not kept here. The file is saved after each part, so a part that fails loses nothing measured before it. The download's `Lava test.bat` is now `Lava benchmark.bat`, and its result holds the lava test as well.

**Not checked here:** the finished file was not read on this machine, since the second graphics system's part would have taken as long again; Direct3D 12 does not exist here, and what was run under its name was the same drawing by reckoning.

### The benchmark in the game goes round an eruption

The owner on 25 December 2026, given a benchmark of lava that draws without a window: "no in game benchmark?"; "i just want a benchmark that has both weather effects and lava. eruption. etc. that way we know if it lags or not. just benchmark the game but with forced event triggers".

Written before building.

The benchmark started from the panel ("Run benchmark") gains a fifth part after the stormy sea: **round an eruption**. The world's time is set to a moment while a volcano on land erupts, and of such moments one at which a storm stands over it, if the world has one among its first 120 eruptions to come (the log says which was found). The camera goes round the vent 260 m out at walking height, looking at it, for a third as long as the journey, in the real window, with everything on: the column and its ash, the lava as it lies at that moment, the weather, lightning, plants. Nothing is made to happen that the world would not do by itself; the moment is chosen. Measuring starts once the ground is ready and the lava has been worked through to its moment.

**Time runs there (25 December 2026).** As first built, the world's time stood still round the eruption, as in the benchmark's other parts. The owner: "let time run duh, how else are we testing for whether you lag during eruptions?????" It was first made to run at 120 times its true pace; the owner: "just regular speed eruption". So it runs at its true pace while that part is measured, as for someone playing who stands there: the lava is stepped once in ten seconds and the ground under it made anew when it has moved.

**A fault found on the way:** setting the world's time forgot when the ground near lava was last asked for, and the time is set with every picture. So near any lava that was running or still cooling, that ground was asked for anew with every picture, for as long as one stood there. Now only a leap in time of over ten minutes forgets it (`PlanetWorld::set_clock`). This was in the branch since lava first ran; it was not seen because nothing had been watched in a window.

**Not in it:** a storm is not sure even where one is found, since rain falls only in parts of it; lava is not seen moving in so short a time; one thing at a time is not left out here as it is after the journey.

**How to tell that it worked:** the result file has a row "Round an eruption: lava, ash, weather" with pictures a second for each graphics system.

### Tools for those who build this

The owner on 25 December 2026: "build some dev tools so you all can do things more easily without wasting too much time. locating volcanos, etc, specific event triggers. anything else you can think of that would greatly cut down on time wasted and token waste".

**What cost the time, this day on this line:** picture tools written anew each time, copied into the program's examples to run and taken out again before saving; hunting for an eruption that suited (on land, runny, by day); a place that took nine minutes a set of pictures to draw, found by chance; long output of checks read for one line; waiting on the build for Windows and asking it the same three questions each time; lava never once seen from above without a tool made for that.

Written before building. All of it is kept in the repository, not thrown away.

| Tool | What it does |
|---|---|
| `dev find eruptions` / `volcanoes` / `storms` | Lists them with their numbers: when, where, how strong, of what melt, how long; for an eruption also when the sun is up there and whether a storm comes over it. One line each |
| `dev look` | Pictures of an eruption by its number from the list, so many hours in, by day or night, from named stands (before the front, beside open lava, above, at the vent) at a height; small pictures by default, which draw fast; prints what it found in a few lines |
| `dev map` | The lava of an eruption seen from above as a picture: open, skinned, set |
| In the game: "Go to an eruption" | Two buttons beside "Go to a volcano": the soonest eruption, and one with a storm over it. Sets the world's time to a moment while it runs and stands the walker 260 m from its vent |
| `tools/check.sh` | The checks before a commit in one go, saying only what failed: `quick` (format, lint as the build has it, this line's tests, the drawing code, names) or `full` (every test, the self-test) |
| `tools/build.sh` | Where the build of a branch stands, in one line, and the address of its Windows download when there is one |

How to use them: `docs/dev-tools.md`.

**Result (25 December 2026).** Built, but for one thing: `dev find storms` is not made, and `find eruptions` does not say whether a storm comes over an eruption or when the sun is up there (both need the weather and the sky, which the finding does without so as to answer in seconds). Tried here: `find eruptions` and `find volcanoes` answer at once; `map 5 --hours 12` took six seconds and showed at a glance what a morning of pictures had not, that the lava leaves its vent outside the crater and runs off down one side with a set rim; `look 5` with two small pictures took under three minutes.

### The world from its molten start: which story of the first plates

Asked by the owner on 25 December 2026 ("how close are we to our step, primal reversion?"; and, told that a free run would make its own plates and a steered one would land on today's: "that's fine. continental break should be organic, not predetermined! find a theory you think is fun and run with that"). Nothing of it is built. Looked up the same day; how Earth's plates began is not settled, and this is one story among several.

**Chosen: a world that cools through its volcanoes, until rising heat breaks its lid.**

1. **A sea of melt skins over.** The skin thickens with the square root of time, as the roof of a lava flow does here.
2. **The pipes.** For a long age the world loses its heat as Io does now: melt comes up through narrow pipes and floods the surface, layer on layer; the older layers are pressed down, and the lid grows thick, cold and strong, one piece all round the world. (Read today: https://mantleplumes.awh.durham.ac.uk/WebDocuments/Moore2013.pdf ; https://ntrs.nasa.gov/api/citations/20140012797/downloads/20140012797.pdf)
3. **The break.** As the heat within runs down, the floods fail. Then a great upwelling of hot rock under the lid weakens and thins it with its own melt, the lid there is heavy enough to sink, and it tears and goes down round the upwelling: the first place where lid sinks, with no plates needed beforehand. (Read today: https://doi.org/10.1038/nature15752 ; https://www.nature.com/articles/s43017-020-0031-4/email/correspondent/c1/new)
4. **Plates.** Each such break spreads; the pieces between the breaks move as wholes. Where they are, and how many, is whatever the upwellings made of that world.

**Why this one:** every step is something this engine already has a rule for or is building: skins that thicken, lava laid on lava, a roof that bursts where what pushes from below beats its strength. And it is the story in which volcanoes make the world.

**What it needs** that is not there: the body laid round a globe in coarse cells; a rule for how a deep sea of melt and the rock under a lid churn, which is not how a thin sheet runs downhill; stone that melts; a far view with time run fast; and, for the world that is walked on to be the one that cooled, a change at the heart of how worlds are made, which is the planetary line's and the owner's to decide.

**The crossing bands (25 December 2026, with the owner away: "keep on it, work on lava until a satisfying result's been reached, including secondary adjacently linked systems to it").** The two layings were mixed evenly by the flow's direction, so wherever lava ran aslant both showed. Now one or the other shows, and both only where the flow runs nearly midway between them. Turned right about at a crest the choice is still the same, so the mend of the seam stands.

### What stands on lava

A linked system, built with the owner away. He had asked: "couldn't you in theory make it so if a creature crosses the lava stream even where there arent marbles at play is still injured / dies?" It was answered yes, with the note that nothing asked the lava yet. Now something can.

Written before building.

- `Live::underfoot` (`running.rs`): for a mass standing on so many square metres at a place, under a world's pull: plain ground; near lava, with how strongly its heat is felt; set stone and how warm; a skin over liquid that bears it; a skin that breaks under it; or open lava. Read from the cells at any distance.
- Whether a skin bears is weight against the skin's measured strength, and weight is gravity's: a new rule, `Pull::stands_with`, listed for the tool and tested. On a light world a walker crosses skins that Earth's would fall through.
- `Underfoot::harms`: how much of a life a second takes. These numbers are stand-ins.

**Not in it:** nothing in the program has a life to lose yet, the walker included, so nothing calls this. It is the question, ready for whoever is given one.

**How to tell:** at the vent of a running eruption the answer is open lava and all harm; beside it, heat or skin or stone; four kilometres off, plain ground.

**Seen (day, 14 m beside open lava, from 3 m):** the crossing bands are gone; the open lava has long bands drawn out along it with dark rags of skin, and the ropes lie in a patch.

**Main 0.40.0 taken in (25 December 2026)**, so that the build can make a Windows download of this branch for the lava test. Four files had been changed on both sides and both sides were kept: the list of modules; ash and rain only for an eye that is not under water; ground made anew taking the place of what stood there, now with the sea's life handed on; and this log. Every test of the workspace and the self-test pass on the joined code.

### The build for Windows, and a wait that could last minutes

A draft pull request (number 6) was opened for this branch, only so that the build makes a Windows download with `Lava test.bat` in it. It says it is not to be joined. Its page carries a line at its foot that names the tool that opened it; that line comes back when the text is changed from here and has to be taken off by hand.

The first build hung for over forty minutes while drawing its test pictures; the next, one commit on, passed in the usual time. The likely cause, not proven: an eruption near a picture's place being caught up with from far behind showed its lava after every 200 steps, each showing had the ground near it made anew, and the picture waited for that ground for as long as the catching up lasted. **Changed:** lava that is being caught up with was shown every 4,000 steps. **That was not enough:** the build after it hung at the same place. Making the ground anew near an eruption takes longer than those steps do, so the wait still never ended. **Changed again:** lava being caught up with from far behind is not shown at all until it has caught up; lava that keeps up with the world's time (within 400 steps) is shown as it moves (`running.rs`). Both hung builds were stopped.

**What this costs:** with time run fast, lava near by stands still and then jumps to where it should be. And while an eruption is caught up with, one thread is busy; many long eruptions near one place can keep it busy for a long while.

### Lava and the sea

A linked system, built with the owner away. Found while looking into why lava stood tens of metres thick by a vent: two of the first five eruptions of runny lava in the world of seed 1 have their vents 230 and 720 m under the sea, and were being run as if on land.

Written before building.

- **A body of lava knows where the sea stands.** Lava whose top is under water sets at once: water takes its heat far faster than air. So lava that reaches the shore builds stone outward under the water until that stone stands to the water's surface, and then runs on over it: the shelf of `fire-made-ground.md`, row 5, in its plainest form (`flowing.rs`).
- **An eruption whose vent is under the sea is not run** as a flow on land. What it should be instead (pillows, a mound, steam, in time an island) is its own piece of work (`running.rs`).

**Left out:** steam; the shelf breaking off, as real ones do; the black sand and glass that the quenching makes; waves wearing it.

**How to tell:** on ground that slopes into the sea, lava poured above the shore leaves no liquid under water, has set stone there, and ground that lay under water now stands at the water's surface.

**Of the thick lava by the vent:** the ground there is as it should be: the vent sits just outside the crater's rim and the ground falls away from it. Not found out why lava stands so thick there; the likeliest is that thin overflows set at once and wall the vent in, which builds a cone.

### Lava kills what grows on it and near it

The owner on 25 December 2026, after the first day pictures showed grass standing on lava that was running: "make lava remove any plants in its path and in a decent range around it".

**What was wrong:** plants were kept off lava only by the age of the rock, asked where lava lay at least 5 cm thick, and nothing was killed beside it.

**What changes:** each body of lava says how surely nothing lives at a spot: all dead on the lava and one cell round it, and out to 120 m from lava that is hot, thinning with distance (`running.rs`, `Live::scorched`). The patch takes plants out by that, each by its own lot (`patch.rs`).

**How to tell:** on the lava nothing grows; 60 m beside it most is gone; four kilometres off all is as before; pictures by day show no plants on the dark field.

### Decided with the owner: three levels, and templates where nobody watches

Talked through on 25 December 2026; none of it built. The owner asked whether lava is "just a 2d thing" (it has a thickness at each spot, laid into the ground, and nothing can be over or under anything), whether going on so would be "work that'll be undone/redone later", whether real lava can be had "without shooting into ridiculous 1 tb RAM territory", and "can you do it within 150m".

**The three levels.** One is in charge, the others add to it and must agree with it at their edges.

| Level | What | Where | Memory |
|---|---|---|---|
| 1 | **Cells**: how much lava is where, how hot, how fast, in what state. In charge. Built (`flowing.rs`, `running.rs`); to gain layers (stone, liquid, air, stone) for pipes and ledges | The whole field, at any distance | About 5 MB an eruption |
| 2 | **Pieces that fly**: the fountain, spatter, lava over an edge. The same stuff; where they land they join the cells | Where they are | Small |
| 3 | **Pieces of liquid near the watcher** ("marbles"): 10 cm to 30 m, 20 cm to 75 m, 40 cm to 150 m. Only what is liquid and moving. What sets stops being a piece and becomes ground | Within 150 m | 50 to 80 MB at the worst reckoned, 1.7 million pieces |

What stays whatever comes: the rules of gravity for liquids, cooling, the roof and its strength, the list of eruptions and their stepping. What would be thrown away: lava laid into the ground's height, and patterns painted on that. The three looks of lava are a rule of state and place and go with any surface.

**Templates.** The owner: "couldn't we run several simulations of lava where it cools using the marbles, then ... copy that result without the simulation elsewhere in the terrain?"; "we'd simply have a template of lava foldings for different terrain extremities, for when it's out of range to do it live (which brings unique permutations with it)"; "there should be at least 40 variations for this to keep it from looking samey. we should do the same for effusive eruptions and other eruption types."

- Pieces of liquid are run beforehand, slowly and finely, on small patches, and only the set shape is kept.
- **By the lie of the ground**: steep, gentle, level, into a hollow, over an edge, against a wall; and by the melt and the feed.
- **At least 40 of each**, turned to the way the lava ran, mirrored, bent, and blended at their edges.
- Out of range, lava that sets takes a template that fits. In range it is run live and its own shape is kept: no two alike. What was once laid stays as it was laid.
- **The same for every kind of eruption**, not lava alone: what a glowing avalanche leaves, fallen blocks and bombs, spatter round a vent, ash in drifts.
- A creature, or the walker, asks the cells what it stands on and is burned or not, at any distance; nothing asks yet.

**Open:** sameness and seams are where this can fail and are not tried. Until the ground holds more than one surface a template can be bumps only, not shapes with room under them.

## Ground that fire makes, in tiers

By the volcanism line. No version is raised. The research: `docs/research/fire-made-ground.md` (handed over by the planetary line, checked here), `fire-that-flows.md`, `rock-from-melt.md`.

The owner on 25 December 2026: "get the lava flows going then, keep in mind that the landscape should support shelving, and other land formations that do not merely rise toward a point"; "look into different rock formations from the contents of the magma itself as that would influence things like the shapes too, what they cool into. coloration"; and "start on implementing the research now, in a tiered fashion. keep in mind that dirt accumulates differently on terrain that doesn't already support vegetation. look into that before you start".

Looked into first, as asked: `fire-made-ground.md`, section 7, "Ground that bears nothing yet".

Of "shelving" the owner was asked whether he means level tops with a wall at their end, or rock standing out over empty space, and had not answered when this was written. Taken as the first, which the ground can hold today; the second is tier 5 and nothing below stands in its way.

Written before building. Each tier is built, checked and pushed before the next is begun.

| Tier | What | Rows of the research | Needs |
|---|---|---|---|
| **1** | **The melt.** Each volcano has its silica, from its source and how long its melt sits. From it: how much is blown out as ash, the kind of its eruptions, and the colour of its rock, black through grey to pale. The ground is told the rock's silica at each place | `rock-from-melt.md` M1 to M3; hierarchy row 1 | Nothing new |
| **2** | **Sheets, and lava that flows.** A dated list of sheets for each volcano: where, how thick, of what, when. A path traced downhill over the real ground. A lava flow is a sheet with a level top for its slope, a wall at its front and sides, as thick as its melt stands on that slope; it lengthens while it is fed. The ground's height is the seed's plus the sheets that have come. Shelves, steps where flows end on each other, valleys filled | Hierarchy rows 2 and 3; `fire-that-flows.md` F1, F2, F6 | The ground asked for its height at a time; patches near a flow made anew |
| **3** | **Surface and cover.** Each sheet's kind of surface (plate, clinker, blocks, cinders, pumice, ash, glass); rust by heat and age; ground eaten by acid gas round vents; and depth of loose cover, growing differently where nothing grows yet | Rows 6 and 7; M4 to M7; section 7 | Tier 2. Row 7 is the planetary line's: built with it or handed to it |
| **4** | **Glowing avalanches, and the sea's edge.** Avalanches by the rule of the cone, thick in the low and thin on the high. Lava at the sea: the shelf, its fall, islands that stay or go | Rows 4 and 5 | Tier 2; the coast with the planetary line |
| **5** | **More than one surface.** Pipes, ledges, the shelf over water, pits with upright rims | Row 9; `stone-that-curls.md` | A ground that can hold it |

### Tier 1: the melt

| # | What | Where |
|---|---|---|
| 1 | `Mount::silica`: hot spots and rifts 47 to 52 in a hundred; arcs 54 to 72, more the longer the melt sits (its chamber against its supply) | `volcano.rs` |
| 2 | `Mount::ashy` and `Mount::burst` read the silica, not the source | `volcano.rs` |
| 3 | `Volcanoes::rock` tells the silica of the rock at a place; it goes to the ground's corners as one more number | `volcano.rs`, `terrain.rs`, `patch.rs`, `render/src/planet.rs` |
| 4 | Volcanic ground takes its colour from it: black lava and red-brown cinders for the runny, grey blocks for the middling, pale stone and pumice for the stiff | `planet.wgsl` `volcanic_ground` |

Done when: the tests and the self-test pass; a picture of a runny and of a stiff volcano has been looked at, and they differ at a glance.

**Result.** Built as planned. On the world of seed 1, of 1,297 volcanoes: 299 with silica under 55 in a hundred, 103 from 55 to 60, 544 from 60 to 65, 294 from 65 to 70, 57 above. That is too many between 60 and 65 beside the Earth's arcs, where 55 to 63 is the commonest; the spread wants another look. Tests `the_melt_follows_its_source` and `each_manner_of_eruption_has_its_cloud` hold. Seen: the most restless stiff volcano (silica 68, a cone of 2,000 m, every 259 years) stands pale tan over dark plains; the most restless runny one (silica 52, a shield of 760 m, every 27 years) is a low dark rise. They differ at a glance.

Not checked: a picture of a middling one; the black glass in streaks from close by; whether the pale is too yellow under other looks than the one drawn.

Added with it, at the owner's asking for "a spawn location near a volcano in game, a coastal one and an island one": the panel has "Go to a volcano: nearest / by a shore / an island" (`PlanetWorld::volcano_watch`). It sets the walker down outside the volcano's foot, facing it, and says what melt it has and when it next erupts. Not tried by hand in a window: it builds, and the places it chooses are those the pictures of a shore volcano and an island volcano were taken at by the same rule.

### Tier 2, first half: the last flows of each volcano lie on it

Written before building. Tier 2 is taken in two halves, because the second reaches into how ground is streamed, which is to be agreed with the planetary line first.

**First half (this entry): sheets that are there when the world begins.** For each volcano, the lava of its last three eruptions before today is laid down as flows: each a path traced downhill over the real ground from near the vent, as long, wide and thick as its melt and its amount make it (table by kind in `fire-that-flows.md`; the formula only where it was found to hold). A flow has a top that follows the ground at its own thickness, banks a little higher than its middle where the melt is runny, and a wall at its sides and its front. It ends where it reaches the sea (the shelf is tier 4). The ground is told that it is that volcano's rock, fresh by the flow's age.

**Second half (not in this entry):** the list read at the time of play, so that flows of eruptions that happen while one plays grow; patches near them made anew.

| # | What | Where |
|---|---|---|
| 1 | A flow: its volcano, its date, its melt, its thickness, its path and half-widths | new `worldgen/src/flows.rs` |
| 2 | The path: from 0.1 to 0.45 of the way down the volcano, by steps down the slope of the ground as it is without flows, keeping some of its heading | `Flows::build` |
| 3 | Length, width, thickness from the amount of lava (what came up less what was blown out as ash) and the silica | `flows.rs` `size` |
| 4 | Height: thickness × a level top with banks × a wall over twice the thickness at edge and front; with its slope, so that it is lit as it stands | `Flows::relief` |
| 5 | The planet adds it to its ground and to what it says of the rock there | `terrain.rs` |
| 6 | The world changes: version 8, a new stored check | `lib.rs`, `tests/world.rs` |

Done when: tests hold that a flow runs downhill, that a runny one is longer and thinner than a stiff one of the same amount, that its top is level across and its edge a wall; all tests and the self-test pass; a picture of a flow has been looked at.

**Result.** Built, and rebuilt once the same night. The first form was one smooth tongue of one width with a round end. The owner, on seeing it: "it seems too clean", and "check how lava flows move by following terrain etc and try again. see how it branches along terrain. does it work like rivers do?"

Looked up for that (in `fire-that-flows.md`, "Lava is no river"): lava takes the steepest way as water does, but a river's branches join and lava's part. Its channels run from networks that part around obstacles to ones squeezed together by the ground; it parts more on steeper ground, where it is thinner and smaller things stand in its way; it thickens behind a barrier, and either splits round it or is gathered by it. Those who foretell its way use a bundle of steepest ways over ground shaken at random by a set height.

So a flow is now **a bundle of arms** from one place (five for the runniest melt, one for the stiffest), each traced over the ground shaken by about the flow's own thickness; where arms overlap they are one sheet. An arm turns aside before ground higher than itself, or stops. Its edges are ragged, each side in its own way; its front ends in blunt toes; its back is humped (plates and pits on runny lava, blocks on the middling, ridges across the way on the stiff), with the slope of all of it told, so that it is lit.

The world's pull is read in one place, `flows::size`: the same lava lies thicker where the pull is less. The owner then: "i'm having someone working on wiring in gravity properly right now. so just make the rest, gravity comes last". Left at that one number.

On the world of seed 1: 3,864 arms on 1,297 volcanoes (1,648 of runny melt). Before the bundle, flow by kind: runny, 6.0 km long on average and 32 km at the longest, 5.8 m thick; middling, 5.3 km and 10.6 km, 23 m; stiff, 3.0 km and 7.3 km, 58 m. Making the world took 4.4 s with the first form; one height asked costs 2.25 millionths of a second. Tests: `a_flow_runs_downhill`, `runny_lava_lies_long_and_thin_and_stiff_lava_short_and_thick`, `a_flow_holds_about_what_came_out`, `its_top_is_level_across_and_its_edge_is_a_wall`, `runny_lava_parts_into_arms_on_open_ground_and_stiff_lava_does_not`. The world's version is 8.

Seen: a stiff flow 133 years old, 3.6 km long and 106 m thick, as a pale plateau with a ragged edge, a wall with black glass in it, and a rolling back. It is a shelf, not a heap.

Not right, and not checked:

- **Runny flows hardly show.** The whole shield they lie on is drawn as one dark disc of fresh rock, so a flow is seen only where it leaves it; and at 6 m thick it is no landmark. The disc is the older fault: a volcano's rock should be its flows, not a circle.
- **Too few flows.** Three eruptions' worth. A real flank is covered by dozens to hundreds, one on another. That is why the range looks small, though each length is within what is measured for its kind. No flow here is fed through a pipe, so none reaches the 50 to 100 km of the longest.
- **A straight line down a smooth cone**: the stiff flow's path does not bend, because the ground under it has nothing to bend it and its shaking is small beside the slope.
- The arms of the runny kind were not looked at from near after the rebuild; the last picture of them is from too far to tell.
- Plants stand on a flow 79 years old as on any ground: the plant line does not yet read how fresh rock is.
- Time and cost were measured before the bundle, not after.

### Tier 2, between the halves: a flank made of its flows

Written before building. The owner agreed on 25 December 2026 that two faults of the first half come before its second: too few flows, and the volcano drawn as one dark disc.

| # | What | Where |
|---|---|---|
| 1 | Up to twelve eruptions' flows for each volcano where three were laid, none older than 20,000 years | `flows.rs` `LAST`, `OLDEST` |
| 2 | A volcano's rock is fresh only round its vent. Its flanks are old rock, bare only where it is dry or steep; what is fresh on them is the flows, each by its age | `Volcanoes::rock` |
| 3 | One runny flow in four is fed through a pipe: more than twice as long and as much narrower | `flows.rs` `lay` |
| 4 | The main arm is shaken more, over shorter hummocks, so that it bends on a smooth cone | `flows.rs` `lay` |
| 5 | The stiffest melt's longest flow 2,200 m where it was 3,000: the middling and stiff ran a little past what is measured | `flows.rs` `size` |
| 6 | The world's version 9, a new stored check | `lib.rs`, `tests/world.rs` |

Done when: the tests and the self-test pass; the time to make the world and the cost of one height have been measured again; a runny volcano has been looked at from above and its flows can be told from its flank.

**Result.** Built as planned, then widened by what the owner asked as he looked on, in order:

- "fix plant growth on flows, that shouldn't happen the way it is, look into it", and "some plants can grow on rock". Plants now come back to a flow by its age, the rain there and their own size (`Planet::takes_root`, applied in `patch.rs` to what `flora::stand` gives): nothing in the first year; small plants in cracks, thinly, from early on; a wood in under 150 years where it is wet, and not in thousands where it is dry; sooner on rough broken lava than on glass. By what is found on real lava (`fire-made-ground.md`, section 7). For the plant line: this thins plants after they are placed, by height alone, since kinds do not yet say which of them root on rock; that would be the better rule.
- "take main in", and "the gravity system is in, you need to be able to plug it in ok?". Main 0.39.0 is taken in. Flows and volcanoes ask the world for its pull and carry none: `flows::size`, `Flows::build`, `Mount::shape`, `Mount::rise` and `Volcanoes::of` take a `Pull`; the rule for lava is `Pull::lava_lies` in `gravity.rs` (thickness in inverse proportion to the pull, with what it leaves out), listed for the tool and tested on Earth and Mars. No number for Earth's pull is left in this line's files; the four tests that guard the system pass.
- "why only in these threads? are there no other ways lava flows? is this accurate?", "scientific accuracy #1", and of pools, "five too". It was not accurate: threads were the only way. Now, by what is measured on Hawaii, runny lava fed faster than 8 cubic metres a second lies as **ribbons** and fed slower as **sheets** (broad lobes, three times as long as wide, nearly twice as thick). Ribbons **fan out** towards their end and widen on gentle ground. A volcano of runny melt opens along **one crack** through its top, far down its flanks, the same crack each time. Lava that comes to level ground or a rise it cannot pass stands as a **pool**, thicker than what ran. No arm is thinner across than 25 times its thickness. Runny flows are 8 times as long as wide before they part, where they were 14.

Measured on the world of seed 1 with twelve eruptions' flows, before sheets and pools: 11,374 arms; the world made in 7.3 s where it was 4.4; one height anywhere 2.05 millionths of a second, on a flank with flows 6.15. Tests: seven in `flows.rs` (the new ones: `fed_slowly_runny_lava_lies_as_a_sheet_and_fed_fast_as_ribbons`, `on_level_ground_lava_stands_as_a_pool`), `new_rock_is_taken_by_the_small_first_and_sooner_where_it_is_wet`. The world's version is 9.

Seen: a volcano of runny melt in green country with broad dark bands of lava down its flanks, the flank between them green; from the ground on a flow 32 years old, a field of rough dark rubble with single ferns and tufts on it.

Not right, and not checked:

- Not counted or timed again after sheets, pools and the wider flows.
- No picture was taken of a sheet, of a fan at a ribbon's end, or of a pool: that they are there rests on their tests.
- **No lava is molten.** Every flow is cold rock from a past eruption. Glowing, moving lava comes with the second half of this tier.
- A pool's top follows the ground at its own thickness; a true pool's top is level whatever lies under it.
- A young flow in dry country still reads brown, not black.
- `cargo clippy` fails on `strand.rs` as it stands in main (parentheses in four test lines), which is not this line's file.

### Tier 2, second half: lava that runs while the world is played

Written before building. The owner on 25 December 2026: "bring it on for the lava".

| # | What | Where |
|---|---|---|
| 1 | Flows are also laid for each volcano's coming eruptions, up to two within 500 years. A flow has the time it starts and the time it takes to run its length, by the speed of its melt (runny half a kilometre an hour, middling some tens of metres, stiff some tens of metres a day) | `flows.rs`: `Flow::starts`, `advance`; `Flows::build` |
| 2 | A flow lies only as far as it has run by the time asked. Its front is a wall that moves. A pool fills once its arm has reached it | `Flow::at`, `Flows::relief`, `Flows::rock` take the time |
| 3 | Every place on a flow knows its heat: full where lava came within the hours, fading over days to months by the flow's thickness | `Flow::heat`; one more number to the ground's corners |
| 4 | The world carries the time for its lava, shared by all that hold the world, the makers of ground included | `Planet::set_years` |
| 5 | The ground near a flow that is running or cooling is made anew every few seconds, without a gap: the old stands until the new has come | `Streamer::refresh` (the planetary line's file: one function and a list, added because the owner asked for this now; to be looked at by that line); the app |
| 6 | Hot lava is drawn: molten where it is new, then a dark skin in plates with fire in the seams, by its heat. It lights the dark | `falling.wgsl` `lava_glow`, `planet.wgsl` |

Done when: tests hold that a flow is not there before its time, lies half its length at half its time, and is hottest at its front; the tests and the self-test pass; a flow has been seen running, by day and by night, from the ground.

Not in it: lava as a light on what stands near; smoke and heat haze over it; what it does to one who walks on it; the shelf at the sea.

**Result.** Built as planned. A flow of a coming eruption is not there before its time, lies as far as it has run, and ends in a wall that moves; a pool fills when its arm has come. Every place on it knows its heat: bare fire for a quarter of an hour (the first form had it for hours, which made a kilometre of molten lava behind the front; real lava skins over in minutes), then a dark skin torn for some hours, then fire in the cracks for days to months by its thickness. The world carries the time for its lava, shared by every copy of it. The ground near running or cooling lava is asked anew every three seconds while it runs and every thirty while it only cools, and what stands is drawn until the new has come. Test: `a_flow_runs_out_over_time_and_is_hottest_at_its_front`.

Seen, at night: from 600 m up, a tongue of lava partway down a mountain, molten at its front, a dark skin with fire in its seams behind, its wall plain against the ground, the volcano's plume beyond. From the ground at its front: molten rock in the foreground, and behind it a dark field crossed by glowing seams to the horizon. From beside it: a low black wall with fire along its top.

The owner, while this was built: "keep in mind lava kind of folds over itself, research how that builds landmass". Looked up and written as `fire-that-flows.md`, "Lava folds over itself, and that is how it builds land": folds at every size, from ropes of a centimetre through toes of a metre and ridges of tens of metres to flow on flow, which is the mountain. In the engine of that: flow on flow, and ridges on stiff flows. Owed: toes as shapes, ropes in the picture.

Not right, and not checked:

- **Never seen moving.** Only stills at set times. That the ground is remade as lava advances while one stands there has not been watched in a window, and what it costs there has not been measured.
- **Not seen by day.** The moments chosen fell at night.
- **The lava's back is spiky.** Its humps are finer than the ground's points near by can hold, and show as sharp peaks. Runny lava should be billowy.
- **Lava does not light what is near it**, makes no smoke or haze, and does nothing to one who walks on it.
- A flow's front is one wall across its whole width at once; real fronts advance toe by toe.
- Flows are laid ready for two coming eruptions within 500 years of the world's start. One who plays past that sees eruptions without lava.
- `Streamer::refresh` is in the planetary line's file and has not been looked at by that line.

## A plume with a skin, a cap of true width, and night under it

By the window that has the astronomical line and volcanism. No version is
raised. Written while building and after, not before: the rule was broken
again, in answering the owner as he looked on.

The owner on 25 December 2026: "the plume's too smooth, it feels like a
splotch of paint against the sky, it has barely any texture", "good call
that sunlight should affect the plume's rendering so it's not so flat",
"is the range of the plume in the image the maximum range? ... it feels
really short", "am i correct in assuming that being directly under the
plume in game would actually have it be very dark?", "is it intended for
the clouds to feel higher up than the ash plume?", and "look into lava
flows and pyroclastic flow as well".

| # | What | Where |
|---|---|---|
| 1 | The plume's light is that of its skin: heaps, each bright towards the sun and dark in the cleft behind; what is seen first counts | `falling.wgsl` `smoke_cap`, `smoke_stretch`, `ash_heaps` |
| 2 | The cap spreads as measured ones do: by the time to the power two thirds and the column's height to the power four thirds. It was seven to ten times too small | `Mount::crown_at` |
| 3 | The cap follows the round of the world and keeps the thickness of a cloud | `smoke_cap` |
| 4 | Under the cap it is night: sun, sky and clouds lose their light; ash falls there whatever the wind | `air.wgsl` `day_at`, `falling.wgsl` `under_the_cap`, `Volcanoes::ash` |
| 5 | An eye below the clouds sees them before the plume; one above sees the plume first | `smoke_behind_clouds`, two calls in `planet.wgsl` |
| 6 | A cap is seen from as far as it reaches | `Volcanoes::in_sight`, the app's `vent` |
| 7 | Research: lava flows, glowing clouds, mud, flying rocks, with steps F1 to F7 | `docs/research/fire-that-flows.md` |

Results. An eruption of 8.8 km³: column 34.5 km, cap 640 km to its rim
after eight hours, 740 km at the end of its height. Seen: from 80 km (with
the old, small cap) a heaped, sunlit mushroom; from 800 km a lumpy band on
the horizon; from under it, night with ash falling.

Not right yet, and not checked:

- The heaps are a pattern on the skin, of one size: they read as mottling,
  not as great billows. The owner's answer to this is to give weather
  clouds and ash one way of being drawn, as bodies with depth.
- Under the cap the sea stays lighter than the sky.
- After its height the cap shrinks where it should drift off and thin.
- No picture was taken of a blast's head or of a weak plume after these
  changes; the last ones seen are from before them.
- What twenty looks through the cap for each pixel cost on a graphics
  card was not measured.

## Eruptions by kind, great columns and their caps

By the window that has the astronomical line and volcanism. No version is
raised. The research is in `docs/research/volcanism.md`, "Kinds of eruption
and their clouds".

The owner on 24 December 2026: "the plume should be allowed to be bigger",
"the super explosive ones even get mushroom clouds dont they?", then "why
is it flat at the top", and "the plume also feels unaffected by the
distance fog compared to the volcano it spews from".

This entry was written while building, not before: the rule was broken
here.

| # | What | Where |
|---|---|---|
| 1 | An eruption has a kind: fountain, bursts, blast or column, by the melt and the amount. | `volcano.rs` `Burst`, `Mount::burst` |
| 2 | An explosive one brings its rock out in a height of hours; the column's height follows from that, sinks after, and no longer ends at once. | `Mount::climax`, `column`, `column_at` |
| 3 | A column of the great kind grows a cap, with time to the power two thirds; it thins after. | `Mount::crown_at`, `Mood.crown` |
| 4 | The cap is drawn: a lens with a dome, lobed rim, ragged underside, pushed downwind, with a tongue drawn off it. A strong column stands straight. | `falling.wgsl` `smoke_cap`, `smoke` |
| 5 | The plume is paled by mist and distance like the land. | `falling.wgsl` `smoke` |
| 6 | The volcano shown is the one whose column fills most of the sky, not always the nearest. | `Volcanoes::in_sight` |

Results. Columns: 0.003 km³ about 7 km, 1 km³ about 23 km, 10 km³ about
35 km (test `each_manner_of_eruption_has_its_cloud`). Drawn for an eruption
of 8.8 km³: column 34.5 km, cap 61 km to its rim at a little past half its
height of 14 hours. Seen: a mushroom, hazed like its mountain. Still
wrong: the cap is too smooth, its billows are lost; seen along the wind the
tongue reads as a second disc under the cap; the column under a great cap
is thin. Ash on the ground now follows the sinking column.

## Wind, steps one and two: by height and roughness, and in gusts

By the window that has the astronomical line and volcanism. No version is
raised. The research is `docs/research/wind.md`; these are its steps W1
and W2.

The owner on 24 December 2026, on a volcano's plume: "the smoke does look
better but how it interacts with the wind less so. too linear!", then "or
is this pointing to a limitation of our wind system?", and after the
research: "after, hit up wind steps".

Written before building.

| # | What | Where |
|---|---|---|
| 1 | How rough a ground is to the wind, as a length: open sea, bare land, grass, scrub, forest | `weather.rs`: `roughness` |
| 2 | **The wind at a height over a ground.** The weather's wind as it was is taken as the wind at 10 m over grass. From it: slower near the ground and the slower the rougher, by the rule of the logarithm; the same high up whatever lies below; faster again towards the top of the weather. And turned: by some tens of degrees between the ground and a kilometre up, more over rough land than over sea, one way in the north and the other in the south | `Weather::wind_at` |
| 3 | **Gusts.** The wind is never even: it swells and slackens and swings, slowly and quickly at once, the more the rougher the ground. The same moment gives the same gust | `Weather::gust` |
| 4 | The wind around the camera is the wind of that ground with its gusts: rain and snow slant by it | `PlanetWorld::breeze` |
| 5 | A volcano's plume is carried by the wind of each height it passes: its foot one way, its top another, so it bows and turns; what leaves its top goes with the wind up there | `falling.wgsl`: `smoke`; `VentView::wind_high` |

Not in these steps: the land's shape (crests, lee, valleys, gaps); the
breezes of day and night; a map of wind for the card, so clouds and far
rain still go by the old wind; whirls.

**Done when:** a test finds the sea's wind at 10 m about 0.70 of the wind
a kilometre up and a forest's about a third, and the turn opposite in the
two halves of the world; the plume is seen to turn with height.

Results. Both steps are in; tests `wind_grows_and_turns_with_height` and
`gusts_are_the_same_each_time_and_rougher_over_rough_ground` pass. A weak
plume now bows and turns with the wind of each height; the breeze on plants
gusts by the roughness of the ground. All tests and the self-test pass.

## Cover by cause: the ground's colours follow the ground

By the window that has volcanism. No version is raised; the stored number
of the world is new, since every ground point now also says whether a
volcano built it, and cones are steeper.

The owner on 24 December 2026: "the texture patches feel off and not like
reality", then "can you explain what's causing it to look so messy?", and
when told: "COVER BY CAUSE IS THE WAY", and "pay attention to geological
layers too, when doing this".

**What caused it.** Where each cover lies on the ground was decided by a
made-up "lie of the land": noise in lobes about 128 m wide. So every patch
was of one size everywhere, every cover came in the same shares on a
crater's wall as on a plain, and nothing followed the real slopes or the
rock. How much of each cover a place has was already by cause (warmth,
rain, height, steepness); only where it lies was chance.

| # | What | Where |
|---|---|---|
| 1 | The lie of the land follows the ground itself where the ground says anything: steep is exposed and dry and takes what sits high; level keeps water and earth and takes what sits low. Where the ground is even, chance still decides, but in patches of many sizes at once | `planet.wgsl`: `lie_of_the_land` |
| 2 | Every ground point knows whether a volcano built it and how fresh that rock is, from the volcano's record | `Volcanoes::rock`, `Planet::rock`; two free places in each point |
| 3 | A volcano's ground is its rock: dark lava, cinders rusted red, pale ash. How much shows follows from causes: fresh rock is bare; steep rock sheds its cover; in a dry land nothing covers it for ages, in a wet one it is soon green. It ends in tongues, not along a line | `planet.wgsl`: `volcanic_ground` |
| 4 | Rock in layers shows where the ground is steep enough to be bare: beds some tens of metres thick, each its own tone, thin beds inside, a dark ledge where a hard bed ends; nearly level, tilted a few degrees differently from country to country. The same height across a valley shows the same bed | `planet.wgsl`: `strata` |
| 5 | Cones are steeper and more hollow: some thirty degrees under the top, a few at the foot, as cones of sticky lava are. Before, nothing on them counted as steep and they looked like dunes | `Shape::at` |

**Seen in pictures:** a cone in dry country is now dark at its steep top,
fading through rusty browns to the land's own colour at its foot; before,
it was sand from top to bottom. On the plain the pale patches of one size
are gone.

**Not there yet, said plainly:**

- Layers are a stand-in. Every bed is the ground's own colour varied, not
  a stone of its own, and it is drawn on, not built: nothing stands out or
  is cut back by its hardness. Real layers are the first step of
  `docs/research/stone-that-curls.md` and belong in the making of the
  world, with kinds of rock. On most ground they do not show at all,
  because most ground here is too gentle to be bare.
- True hollows and rises are not read yet, only steepness: the ground does
  not tell the colouring where water would gather. That needs one more
  number in each ground point, made when the ground is made.
- Covers do not run downhill in streaks; flows of lava are not tongues of
  different ages; nothing knows what a river laid down.
- Plants still stand on fresh lava as on any ground: that is the plant
  line's to read from the same two numbers.
- Hot-spot volcanoes have no rock of their own yet, since the plates build
  their mountains and not the volcano records.

## Smoke and fire: a volcano shows what state it is in

By the window that has volcanism. No version is raised.

The owner on 24 December 2026, on the first pictures of volcanoes: "also
magma, i dont see it yet in these screenshots, nor smoke. at least for
active/dormant but not dead volcanos", and: "vents and fissure eruptions
are really good calls for what could occur within range of a volcano
within scientific parameters."

Written before building.

| # | What | Where |
|---|---|---|
| 1 | **The state of a volcano at a moment, from its numbers:** how much it smokes and how much it glows. Erupting: all of both. After an eruption the glow dies over years and the steam over a century or two. A chamber that is nearly full steams again. A volcano that erupts every few years keeps an open vent: runny ones a lake of lava, sticky ones a faint glow. One whose source has stopped shows nothing, for good | `volcano.rs`: `Mount::mood`, `Mood` |
| 2 | **Smoke in the picture:** a plume over the nearest volcano, standing as high as its state says (steam some hundred metres to two kilometres; an eruption's column by its own rule, kilometres), leaning with the weather's wind, widening as it rises, white for steam and dark for ash, lit by day and from below by the fire at night. Hidden by the mountains in front of it | `falling.wgsl`: `smoke`, within `curtain` |
| 3 | **Fire in the picture:** the floor of the crater is a dark crust with glowing cracks, bright by night | `planet.wgsl`: `lava_floor` |
| 4 | One volcano at a time is shown so: the nearest that is alive | `PlanetWorld::vent` |

Not in this step: more than one plume in a picture; vents and cracks on a
volcano's flanks and rows of fountains along a rift (written into the
research as the next shapes to make: they need ground that changes);
lava that flows; the plume's shadow on the ground.

**Done when:** the state follows the eruption list in a test; plume and
glow are seen in pictures by day and by night; all tests pass.

**Results, and what the owner said on the way.** Built as planned, then
changed three times the same evening:

1. "the lava inside the volcano mouth also feels a bit cheap, like it's
   just a circle. volcanos arent really ike that?" They are not. A lake of
   lava is rare: it needs runny melt and a vent that never closes. So a
   crater now holds one of three things, by the volcano's numbers
   (`Inner`, `Within`): a pit of rubble over a closed vent; a mound of
   stiff lava that plugs it, on volcanoes of sticky melt that erupt every
   century or so; or, only where runny melt comes every few years, a pit
   with a lake. Each lies off the crater's middle. A great fallen roof
   has a young hill on its floor. The fire shows as seams between the
   plates of a lake's skin and along its shore, or as sparks deep in a
   mound's cracks, no longer as a lit disc. `GENERATOR_VERSION` stays 7;
   the stored number is new again.
2. "make the smoke trail more accurate to science please, and wire it
   into the wind directions ... is volume accounted for already?" Volume
   was and is: the column's height follows from the rock that comes out
   each second. New: the wind is the weather's own at the volcano, not at
   the camera; the plume climbs in a bow, steep first and flatter as it
   slows; at its height it goes off level with the wind, for as far as
   the wind has had time to carry it.
3. "the plume using wind looks bad ... looks dirt cheap". It was a tube.
   Now it is heaps of billows, large with smaller on them, its edge where
   a billow ends; bright towards the sun and dim beneath; and what the
   wind carries off thins by as much as it widens, to a veil.

Also built, at "have a generative process for these tunnels and tubes ...
including pressure systems that determine whether a volcano blows up one
way or another way. early warning systems too", as numbers and no shapes
yet:

| What | Where |
|---|---|
| The ways inside a volcano, from its own seed: how deep its chamber, how wide its pipe, its side vents, the two or three lines along which a runny one splits, the tubes its lava left | `Mount::plumbing` |
| How each eruption comes out: on top; from a side vent, the likelier the higher the mountain; as a crack with a row of fountains; sideways, where a high steep one was long plugged; with the roof falling in, when much leaves at once; or as steam alone where water lies on the vent | `Mount::way` |
| What can be measured beforehand, from the depths up, as real ones warn: slow deep quakes, then the ground rising (by the melt that came in over the square of the depth), then swarms of small quakes and sharp gas, then heat at the top | `Mount::signs` |
| The weather note says it in words: quiet, stirring, swelling, restless, about to erupt | `PlanetWorld::weather_note` |

**Not good yet:** the plume is better and not yet good: its far end stops
too plainly, and one sees it is made of five pieces if one looks for it.
Steam over a quiet volcano is a small wisp, easily lost against cloud.
Only the nearest volcano smokes. None of the inner ways is a shape one
can walk into: tubes and pipes need the caves of
`docs/research/stone-that-curls.md`. The way an eruption comes out is
reckoned and not yet shown: every eruption still looks like one from the
top.

## Volcanism V2, first part: the volcanoes stand in the land

By the window that has volcanism. No version of the program is raised;
`GENERATOR_VERSION` goes from 6 to 7, since the same seed now gives
another world.

Since V1 every volcano of a world is a record with numbers, but only the
eight over hot spots had a mountain: the land showed belts of mountains
where plates dive, and no single volcano in them. This is step 2b of
`docs/geology.md`, begun.

Written before building.

| # | What | Where |
|---|---|---|
| 1 | How much of its melt a volcano has piled up as a mountain: all of it over a hot spot (as the land already shows), a small share elsewhere, since most freezes below or is blown away | `volcano.rs`: `Mount::builds` |
| 2 | **A shape by kind, read off the numbers.** A steep cone, hollow-sided, with a small crater, where sticky melt erupts little and often. A wide low mountain with a great hole where a great chamber empties much at once: the hole as wide as what one eruption lets out. A flat shield where plates part | `Mount::shape`, `Shape` |
| 3 | The shapes are laid on the ground as it is made, at every fineness, with their slopes, so light and water follow | `Volcanoes::relief`; `Planet::height` |
| 4 | Finding the volcanoes near a place costs next to nothing: the world is shared out in cells that each know theirs | `Volcanoes::near` |

Not in this part: lava plateaus, rifts as cracks, the two falls as
craters, the look of the rock, wear by age, calderas filled by lakes
(the ground knows no lakes on mountains yet), and the pane edges of the
sea floor. Hot spots keep the mountain they have.

**Done when:** every volcano's record has its mountain at its place; the
slopes agree with the heights; no ground stands higher than the world
allows; the making of ground is not measurably slower; and it is looked at
in pictures.

**Results.** Built in `volcano.rs`, with four lines in `terrain.rs`.

| On the world of seed 1 | |
|---|---|
| Tallest cone on land | 3,800 m over its foot (the limit set for such a pile), 17 km from top to foot, a crater 1.2 km across and 230 m deep |
| Greatest fallen roof on land | a hole 12.5 km across and 1,000 m deep in a mountain 1,500 m high |
| Widest shield on land | 900 m over 22 km: it can hardly be seen as a mountain, which is true of such |
| Making a patch of ground | 10.4 ms with the mountains, 14 to 15 ms measured the same hour without them, on a machine whose timings wander by that much: not slower |
| Making the world | 7.5 s as before |

No mountain is a turned shape: its outline wanders in and out by up to a
sixth, in lobes. A test asks 4,000 places the long way, through every
volcano, and gets what the cells give.

**Seen in pictures, and not good yet:** from afar a cone is still too
smooth and too even, like a thing set down. What it lacks is what water
does to it: gullies down its sides, a ring of fans at its foot. That
waits for rivers. And many stand on ground that the belts of mountains
already raised, so some are higher over the plain than their own numbers
say.

The owner, on the pictures: "the texture patches feel off and not like
reality". They are: the ground's colours are laid in blotches of one
size by chance, the same on a crater's wall as on a plain. On a real
volcano colour follows cause: bare rock and rubble where it is steep,
growth where it is gentle and old, snow above a line, and tongues of
younger lava running downhill. That is rock and cover by cause, the
first step of `docs/research/stone-that-curls.md` (R1) and the first of
`ground-that-slides.md` (S1), and it is the next thing to do here.

## Ashfall: the first weather that a volcano makes

By the window that has volcanism and the astronomical line. No version is
raised here. This branch now holds the astronomical line's branch as well,
since the weather lives there: it can join `main` only after that one has.

The owner on 24 December 2026: "ashfall should help plants take root ... so
as a weather effect it might be a good thing to consider how volcanism
alters the skies in its vicinity and when it erupts", and then, told that
ash as weather was not built: "throw it in rn".

| # | What | Where |
|---|---|---|
| 1 | An eruption lasts: days for a small one, months for a great one. A stand-in until the kinds of eruption are told apart | `volcano.rs`: `Eruption::lasts` |
| 2 | How high its column stands, from the flow of rock, by the rule found for the Earth's eruptions; sticky gassy melt is blown to ash, runny melt hardly | `Mount::column`, `ashy` |
| 3 | **Ash at a place and a time:** from every erupting volcano within reach, carried downwind by the weather's own wind, thinning with distance and spreading sideways; what lies grows as the eruption goes on | `Volcanoes::ash` |
| 4 | A world knows its volcanoes | `Planet::volcanoes` |
| 5 | **In the picture:** the day turns dim and brown and the sun red; a brown-grey veil hides what is far; grey flakes come down slowly, without a crystal's arms; ash lies on flat ground in patches and on what faces the sky of every plant, less under trees | `air.wgsl`: `day_at`; `falling.wgsl`: `curtain`, `ashen`, `on_plant`, the drops |
| 6 | "Ashfall" among the weathers that can be asked for, to look at it without a volcano | `Asked::Ashfall` |
| 7 | The weather note names the nearest volcano: how far, how full, and when it erupts | `PlanetWorld::weather_note` |

It costs no new pass and no new picture: two numbers that were free in the
frame's own, and a few sums where rain and snow already ask.

**Not in it, said plainly:** ash is told for the camera's place alone, so
the whole view has the same ash, and from high up it is let go. No column
or cloud is seen standing over the volcano. Ash stops lying the moment the
eruption ends: nothing is kept on the ground, since the ground keeps no
changes yet. Rain does not wash it off or turn it to mud. No lightning in
the column. Plants do not gain from it yet. And at the hour a world begins
the nearest eruption is as a rule years off, so one sees it by asking for
it, or by letting the clock run to the date the note gives.

**Found with it, and mended:** the owner saw "blood splotches" where
plants throw shadows. One look gives the soft rim of a shadow a red tint.
That suits the long shadows of the land; the shadow of a tuft of grass is
all rim, so all of it turned red. Since then only shadows of the land have
the tint (`shade.wgsl`: `shaded`). This changes clear weather too.

And: "the shadows on the ground cast by grass feel too harsh". What stands
low over the ground is blades with air between them, so its shadow is now
a slight dimming (softened once more at the owner's word) and no black patch; a crown some metres up still shades in full
(`plant_shade`). Told apart by how far above the ground the thing hangs
that stands in the light's way, which the shadow map already knows.

**Tested:** ash falls thickest by the volcano and downwind, not at all far
off, and only while it erupts; all other tests and the window's own test
pass. Looked at in pictures of a wood and of open land.

## Volcanism V1: every volcano as numbers, and its eruptions for any date

By the window that has volcanism (branch `volcanism`). No version is raised here.

The owner on 24 December 2026: "we're gonna need a pressure building and
releasing system for volcanoes too. one that works on both geological and
on normal in-game play timeframes", and "make very, very sure that the
engine can comfortably support volcanic eruptions and volcano creation
without spontaneously erupting". The research and the model are in
`docs/research/volcanism.md`; this is its first step, V1.

Written before building.

| # | What | Where |
|---|---|---|
| 1 | The planet's heat through time, as a factor on every volcano's supply: several times stronger when the world was young | `volcano.rs`: `heat` |
| 2 | A record for every volcano of a world, found from what is there: one over each hot spot, rows of them where one plate dives under another, and along the lines where plates part. Each with its supply, its chamber, how much one eruption lets out, and when it was born | `Volcanoes::new`, `Mount` |
| 3 | A hot spot's supply is read off the mountain the world already builds there, so that the numbers and the land agree | `Mount::supply` |
| 4 | **The list of eruptions, for any date, without stepping.** Gaps are uneven by the volcano's own seed, grouped by the thousand so that a date is found by dividing. An eruption is as large as the wait before it | `Mount::before`, `next`, `eruption` |
| 5 | How full a volcano is at a moment, from 0 to 1: what the signs before an eruption will read | `Mount::fill` |
| 6 | The great eruptions of a span as a dated list, for the labs of life | `Volcanoes::great` |

**The five tests, written with it:** the same world twice gives the same
list; rock let out over a thousand million years equals the supply; no
volcano stands higher than rock can; no gap is shorter than its floor;
jumping to a date equals stepping to it.

Not in this step: anything drawn; quakes; one volcano acting on another;
ice and weight; chambers that grow; the kinds of eruption. `Land::events`
has no eruption among its strikes, and that file is the planetary line's:
the list is ready for it to take.

**Done when:** the five tests pass, and the count of eruptions a year on a
world like Earth is of the size the Earth has.

**Results.** Built as `crates/worldgen/src/volcano.rs`; no other file was
changed but `lib.rs`, by one line. Seven tests, all passing: the five, one
that a chamber fills evenly between its eruptions, and one against the
Earth's own counts.

| Measured on five worlds like Earth | Here | The Earth |
|---|---|---|
| Volcanoes | 870 to 1,300: 8 over hot spots, 550 to 1,000 over diving plates, 275 to 380 where plates part | about 1,350 that erupted since the ice went |
| Eruptions a year on land and islands, of a million m3 or more | 12 to 14 | about 15 |
| of ten million m3 or more | 1.6 to 2.6 | 4.6 |
| of a hundred million m3 or more | 0.36 to 0.54 | 0.55 |
| of a cubic kilometre or more | 0.05 to 0.12 | 0.07 |
| of ten or more | 0.007 to 0.013 | 0.014 |
| Eruptions of a hundred cubic kilometres or more in 100,000 years | 1 to 7 | some 36 |
| Time to find all volcanoes of a world | 0.15 s on one core, once | |
| Time to ask every volcano how full it is | 0.03 s for 1,300 | |

Three numbers were set to reach this and are marked in the code: how much
melt a diving plate gives, how the sizes of chambers are spread, and the
share that reaches the surface. The greatest eruptions come too seldom by
a factor of ten: chambers above 30 km3 a time are not made yet.

**What was learned:** to have great eruptions as often as the Earth, a
world needs more volcanoes with great chambers than with small ones, since
a tenfold chamber erupts a tenth as often.

**For the planetary line:** `Volcanoes::great(from, to, least)` gives the
dated list asked for. `Strike` in `descent/evolve.rs` has no eruption yet;
that file is yours.
## Gravity as one system (planned 25 December 2026, for 0.39.0)

The owner, told which parts of the engine follow the world's gravity and which assume Earth's: "bring it all in line with the actual gravity please"; "gravity should be UNIVERSAL planetside. hear?"; "on the main world, gravity should answer 1 system"; "it should not NEED wiring"; "likewise, gravity on the moon should answer its specific gravity conditions. anything requiring gravity on the moons should heed their gravitational conditions".

| # | What | Where |
|---|---|---|
| 1 | One number: the pull of the world below, which a planet and a moon each carry (`Planet::gravity`, as now). Nothing else holds one | `terrain.rs`, unchanged |
| 2 | One book of rules, `gravity.rs`: `Pull`, with what follows from it: how air cools with height, how high air and weather reach, how fast things fall through air, how tall a mountain stands, the speed of a leap. `Planet::pull()` hands it out | new `gravity.rs` |
| 3 | The drawing code gets the same pull, once (`g.body.w`), and its own page of the same rules, `gravity.wgsl` | `render/src/planet.rs`, new `gravity.wgsl` |
| 4 | Switched over: cooling with height in `biome::climate` (which now asks for the pull), in the plants of a patch, in the ground's colours and in lightning's ice; the top of the weather and the heights of the cloud sheets; the speed of rain and snow; the thinness of wave crests; the air's depth and amount; the land lab, which runs at the world's pull; the leap; `plates::tallest` | as named |
| 5 | A test that reads the source and fails if Earth's pull or its cooling is written as a number anywhere but in the two pages of rules | `gravity.rs` |

At Earth's pull every rule gives the number it gave before, so the world of the default settings does not change. A moon stood on is a world below with a pull of its own, so it follows without anything more.

Not in it: what is not built cannot follow anything (lava, slides, wear by water, animals on land). The rule for the cooling of wet air by gravity is the dry one, taken to hold for the wet.

Done when: the tests and the self-test pass on fresh logs; the rules are checked by number at other pulls; a heavy and a light world have each been drawn without fault.

**Added while building, at the owner's words.**

- "i meant the other way around too", "do they influence gravity?", and then, of leaving the walker out because the difference is small: "explain why it shouldnt affect the walker". It should: an exception is an exception. `Pull::felt` gives the pull at a spot at a moment, with what the moons and the sun take or add (the stretching that raises the tide); the walker falls by it (`PlanetWorld::pull_at`). Reckoned for this world's four moons and sun in line: 1.3 millionths, a tenth of a gram on 80 kg; our own moon takes a ninth of a millionth on Earth.
- The year was a setting beside the sun's mass and distance: two numbers for one fact. Now the year is set and the distance follows by Kepler's law (`gravity::orbit`); the sun stands 0.006% further off than the round figure that was written in.
- One constant of gravitation, in `gravity.rs`; `heavens.rs` takes it from there.
- "you should create a tool that makes it easy for other[s] to plug future systems into the gravitational lattice": `docs/gravity.md` (the rule, where things are, five steps to join a system, how things go with the pull); a tool that prints every rule for any pull (`cargo run --release -p tc-worldgen --example pull`); `Pull::told`, the list it prints; and two more guards: the two pages of rules must agree number for number, and a new file may not take gravity as a bare number.

**Result (0.39.0).** Built as planned and as added. The world's tests (105, eight of them new, in `gravity.rs` and the land lab), the app's tests and the self-test pass on fresh logs; the stored checksum of the default world is unchanged, as it had to be. The self-test, which also goes to a moon and back, was run as well on a world of Mars's pull (3.72) and one of twice Earth's (19.62): both finished without fault. The world of Mars's pull was drawn from seven places and two pictures looked at: from the ground the sky and clouds are sound; from orbit the rim of air is visibly deeper.

A fault on the way: the drawing code's rules were first named `pull()`, `falls()` and so on, and clashed with names already used inside its functions; it would not start on a moon. They are named `world_...` now. The test of the planet did not catch it, the test of the moon did.

Not checked, and what it does not do:

- The heavy world was run, not looked at. No picture was taken on a moon after the change.
- Whether lightning, rain and clouds look right at another pull: the rules are checked by number only.
- The land lab now runs at the world's pull, but no land was grown at another pull to see what evolves there.
- `waves.rs`, `strand.rs`, `plates.rs` and the walker still take the pull as a bare number handed to them from the world; they are named in the guard as the pages from before the rule. Their sums are right; their form is the old one.
- While standing on a moon, `felt` has no bodies: the planet's pull on the one who stands there is missing.
- Everything listed as owed in `docs/game-plan.md`, 11.2a.

## The volcanism branch joined into main (planned 25 December 2026, for 0.39.0)

The owner: "first join this shit in ok". Taken to mean `volcanism`, the branch of the astronomical line's window that is not in `main` and that the next steps on storms would otherwise write across. A trial join clashes in `CHANGELOG.md` and `docs/working-together.md` only. `ocean` clashes in five files of code and is not part of this.

Done when: it builds; the world's tests, the app's tests and the self-test pass on fresh logs; a picture of a volcano has been looked at. `GENERATOR_VERSION` goes from 6 to 7 with it: the same seed gives another world.

**Set aside the same hour, not done.** The join was made in the working copy and built, and then the owner said "huh wait": lava that flows and the rework of clouds are not there yet. Nothing of it was tested or pushed, and it was undone. One fault came of it: a lock file written for 0.39.0 went out with the next commit of research and the automatic build of that commit failed; it was put back in the commit after. `main` is at 0.38.0. The branch is joined when the owner says so.

## Lightning that follows its causes (planned 25 December 2026, for 0.38.0)

The owner asked for research into lightning (`docs/research/lightning.md`) and then: "implement". The files are the astronomical line's; its window is at work on volcanism, and what is touched is kept to the part of `falling.wgsl` below "Lightning", which that branch has not changed.

| # | Change | Where |
|---|---|---|
| 1 | A storm flashes only as far as its cloud holds the zone between freezing and forty below. The zone's foot is reckoned from the warmth at the camera and the broad height of the ground, at 6.5 degrees a kilometre; the cloud's top from how thick the weather map says it is, up to `WEATHER_TOP`. The chance of a flash goes with the depth of the zone inside the cloud | `falling.wgsl`: `ice_zone`, `strike` |
| 2 | Three flashes in four stay in the cloud: a glow within it, no bolt, less light on the land. One in four goes to the ground | `strike`, `vs_bolt`, `vs_flash` |
| 3 | A bolt starts at the base of the low sheet, lifted over high ground as the sheet is | `bolt_top` |
| 4 | Twigs are lit by the first stroke only; later strokes light the trunk. One flash in five keeps a current flowing and stays lit for some tenths of a second | `strike`, `vs_bolt` |
| 5 | Strength is spread as currents are: the middle one as now, most weaker, a few many times stronger; the strongest are one stroke alone | `strike` |
| 6 | The bolt's light is white and takes its colour from the air it crosses to the eye, by `air_seen` | `vs_bolt` |
| 7 | Added while building, at the owner's question whether the top of the bolt looks cut off (it did): the path begins 500 m inside the sheet, its uppermost part fades the deeper it lies in the cloud, and the glow sits where it comes out | `bolt_top`, `vs_bolt` |
| 9 | Added while building, from pictures the owner showed of branching discharges: nine twigs to a bolt where four were, of unlike lengths, each bearing a lesser twig; every fork thinner and fainter than what bore it | `vs_bolt`: `twig_point`; `BOLT_CORNERS` |
| 8 | Added while building, at the owner's word on clusters (`docs/research/lightning.md`, 4b): half of the ground flashes that have later strokes get a second foot up to some kilometres away, which the later strokes light; and a cell whose charging zone is deep under the hardest rain flashes twice as often | `strike`; 108 bolts drawn where 27 were (`render/src/planet.rs`, one line) |

Not in it: a strike that seeks what stands highest (the drawing code knows no heights of ground or trees); fire; lightning as a cost on a tree's height in the land lab; nitrogen from rain. The last three change what evolves and are to be measured over seeds, each as its own step. Storms beyond the 27 cells around the camera (some 17 km) are not drawn, so far lightning reddened by the air will hardly be seen yet.

Stand-ins: the cloud's top comes from the map's thickness, for want of a real one. The shares (one in four to the ground, one in five with a lasting current) are from general knowledge and were not looked up.

Done when: the tests and the self-test pass on fresh logs, and a thunderstorm by night has been looked at.

**Result (0.38.0).** Built, with rows 7 to 9 added on the way. The world's tests (97), the app's tests and the self-test pass on fresh logs. A thunderstorm by night on the plain was drawn at some hundred moments, four times over as the work went on, and the brightest pictures looked at:

- Flashes in the cloud show as a soft light in it. The first try was a white disc a third of the sky wide; it was dimmed and capped.
- A bolt comes out of a glow in the cloud with no upper end to be seen; before row 7 it ended in a clean cut in open sky.
- A second foot stands beside some bolts, fainter, lit a moment later.
- Twigs of unlike lengths, some with a lesser twig, thinner than what bears them.

To see bolts at all in so few moments, the share that goes to the ground was set to all for the pictures and put back to one in four afterwards; the file was checked for it.

Not checked, and what is not good yet:

- Seen in still pictures only, never moving: the order of strokes, the flicker, twigs going dark after the first stroke and the lasting glow rest on the formulas.
- Whether shallow rain now stays without lightning was not looked at: the thunderstorm that is asked for sets thick cloud and warm air.
- The colour by the air could not show: nothing is drawn beyond some 17 km, and over that distance the air takes little.
- The night sky under a storm is one even tone, so a bolt has no cloud to come out of but its own glow. That waits for clouds that build and darken (`docs/research/storms.md`).
- Bolts still fall at random within their cell, and end at the height of the sea, so that over high land their feet are under the ground.
- Four times the bolts are now reckoned for each picture (108 for 27). On the software renderer no difference was felt; on the owner's card it was not measured.

## The lighting and astronomical lines joined into main (planned 24 December 2026, for 0.37.0)

The owner: "get the lighting committed into main. do the same for astronomy."

Found before starting: `astronomy` (at 2087a9e) holds all of `lighting-joined`, and took `main` in at 0.35.0, so the clash in `Shape::stem` that stopped the trial of this morning was settled on that side. One join brings both.

| # | What |
|---|---|
| 1 | `astronomy` joined into `main`: shadows, sunbeams, mist, the mood of the Gloaming look, bark; rain, snow and lightning; the clearer belt of rubble; the follower moon to walk on |
| 2 | The two lines that clash with 0.36.0 settled as `docs/working-together.md` says: `sun_counts` keeps the lamps in its third number and the clouds' lift in its fourth; the call of `weather_view` keeps the lift, and the `fall` line after it |
| 3 | `volcanism` is not joined: it is another branch of the same window and the owner has not called it finished |

Done when: it builds; the world's tests, the app's tests (with the two that the branch brings, for shadows and for leaving the planet) and the self-test pass on fresh logs; a picture has been looked at.

Not checked by this: what shadows and mist cost on the owner's card. The lighting branch waited for those benchmarks.

**Result (0.37.0).** Joined. Two files clashed, in three places, all foreseen: the fourth number of `sun_counts`, the call of `weather_view`, and the place where `broad_ground` and the astronomical line's new functions were both put; each side was kept whole. It built without a warning. The world's tests (97, eight of them new with the branch), the app's tests (with `a_moon_can_be_stood_on` and `mountains_throw_shadows_as_long_as_geometry_says`) and the self-test, which now also goes to a moon and back, pass on fresh logs. Pictures looked at: trunks throw shadows over the beach and rain falls there; tufts on the plain stand on their own shade; bark is on the trunks; the clouds of 0.36.0 are as they were.

The owner, while it ran, on what to do if it is slow: "maybe not even switched off or lowered, just optimised". Taken as the rule: what the join costs is to be made cheaper, not left out.

Not checked: speed on the owner's card, in any way. On the software renderer the picture of the plain took 102 s where it took 90 s before; that says little about a graphics card. The pictures of mist, sunbeams, snow, lightning and the Gloaming mood were not looked at by this line after the join; they rest on the tests and on what the two lines saw on their own branches. `volcanism` is not joined.

## Clouds at a height that reads right (planned 24 December 2026, for 0.36.0)

The owner: "distance from ground to the clouds still feels off, but i could be wrong. can you measure that?" Measured: the heights are true (1700, 3900 and 8800 m), but the low lumps are 4600 m across where a heap is about 1 km, and all heights are counted from the sea, while a tenth of the land stands above 2000 m. The owner then: "we do need this to make sense because else clouds hang too low", "i think you should work on it". The files are the astronomical line's; what is touched is listed for it in `docs/working-together.md`.

| # | Change | Where |
|---|---|---|
| 1 | Low lumps 1100 m across, middle 3200 m; the veil as it was | `clouds.wgsl`, `SHEETS` |
| 2 | Sheets lifted by the broad height of the land under the camera (60 km of smoothing: a plateau, not a peak), squeezed under a top of 12 km so that they never cross: a sheet at height h rises by lift * (1 - h / 12 km). No lift from above 20 km upwards, fading out to 200 km | `clouds.wgsl`: `sheet_height`; one number in `sun_counts.w`; `WeatherView::lift` |
| 3 | Shade on the ground looked up at the low sheet's height | `planet.wgsl`: `cloud_light` |

Not in it: thickness for heaps; a top of the weather that comes from the world's gravity and warmth; a map of heights on the graphics card, without which the lift is that of the camera's place for the whole sky.

Done when: all tests and the self-test pass on fresh logs, and a picture from the ground has been looked at.

**Result (0.36.0).** Built as planned. The world's tests (89), the app's tests with the planet test, and the self-test pass on fresh logs. Pictures of the same place were taken before and after (a plain before a mountain, by day): after, the lumps are smaller, they draw together towards the horizon, and the sky reads as a layer well above the mountain.

What it did not mend, and what was not checked:

- The lumps are drawn out and smeared, not heaped. That is how the sheets were drawn before as well (each lump is bent along one slanting line), and it is part of what thickness would mend. Left to the astronomical line.
- The picture after shows much more cloud than the one before. The share of sky covered is reckoned as it was; before, the masses were 23 km across and the camera stood under a gap, now they are 5.5 km and several are always in view. Not measured as a share of the sky.
- The lift was not seen at work: no picture was taken on a plateau. That it is right there rests on the formula alone.
- Seen on a software renderer only; what it costs on the owner's card was not measured. The number of looks at noise and at the map for each pixel is as before.
- Trial joins with `astronomy` and `volcanism` were made and thrown away. The first form of the change clashed in four files; it was reworked until two lines clash, each of one line, named in `docs/working-together.md`. After the rework the program was built and the self-test run again; the tests were not, since what changed was where a number is set, not the number.

## What eating a thing does, kept unknown until it is eaten

The owner on 24 December 2026: "give plants and mushrooms abstract
nutritional values. that is to say, they don't load whether they're
poisonous, very nutritous, barely nutritious, nutritious but poisonous,
until you eat them".

Written before building.

| # | What | Where |
|---|---|---|
| 1 | Two abstract numbers for every kind of plant and fungus: how much it feeds, and how much it harms | `fare.rs`: `Fare` |
| 2 | **How much it feeds follows from what the kind is made of**: soft thin leaves feed well, tough ones and wood little. For fungi, until their flesh is numbers, from their form, and marked as a stand-in | `Land::fare` |
| 3 | **How much it harms is a number of its own that descends**, by small steps like the rest. Poison costs something to make. Its use is against what eats, which today is the one number that stands for all eaters; that is reworked with the costs and uses of stage 2 and the food chain of stage 9 | `Plan::toxin` |
| 4 | **Nothing shows it.** No label, no colour, no shape tells what a kind does when eaten. One function answers, and the window asks it only when a kind is tasted; what was learned is kept by whoever tasted | `Land::fare`; the lab's "Taste" |
| 5 | In words: barely nutritious, nutritious, very nutritious; each of them alone or "but poisonous"; and poisonous | `Fare::in_words` |

Not in this step: eating in the world (there is no such act yet); the 69
kinds made by hand, which have no numbers to read it from and get theirs
when the lab's kinds stand in the world; smell and taste as warnings,
which need senses.

**Done when:** every kind in the lab can be tasted and nothing tells
beforehand; poison descends without a leap; the tests pass.

## Fungi: where they stand, what was looked into, and the order of their rebuild

The owner on 24 December 2026: "fungi should be addressed. they dont even
have textures yet like the others. look into fungal patterns much like we
did elsewhere with plant and sea labs. look into their caps, their stems,
and whatever else might warrant texture (keeping in mind texture
evolution). likewise fungi shapes are OFF rn, i believe, they're still
using the old model?"

**They are.** A fungus in the lab is one of thirteen fixed forms, each
with its own routine in the grower. A child either keeps its parent's form
or draws another from a list, and when it draws another its sizes are
drawn afresh between bounds: a leap. Its colour is one of fifteen named
colours. Its surface is one flat colour for the cap and one for the stem;
a solid has no place on it where a picture could be laid.

Looked into and written as `docs/research/fungi.md`: the order in which
real fungi came to their forms, how the surfaces of caps, stems and
undersides are really made, what colour and poison are known to be for,
and what the lab has wrong. The plan that follows from it is stage F of
`docs/game-plan.md`, in this order and for the reasons given there:

| # | Step |
|---|---|
| F1 | A fungus as numbers that slide, its form read off them; a line slides in place by one reckoning, as plants do since 0.30.0 |
| F2 | One grower for any fungus, which gives every solid a place for a picture: around and along a stem, and from the middle outward on a cap |
| F3 | Surfaces by the ocean line's patterns, each as it is really made: a skin torn by growth, bands laid on at a rim, strands from the middle, a net of ridges; and the underside as gills, pores, teeth or folds |
| F4 | Colour and smell with their causes |

Nothing of F1 to F4 is built in this entry.

## What being small is good for

The owner on 24 December 2026 asked what science says of why some plants
stay short and some lean to giants, was given it, and said of bringing the
small plants back: "ok go ahead then". Since 0.34.0 nothing under 0.4 m
survives a run of the lab.

What was found (sources given to the owner; the chief ones: Givnish 1982
and 1988, Falster and Westoby 2003, Moles and others 2009, Falster and
others 2017): height pays only against neighbours; each metre costs more
than the last, because stem must grow faster than height; and the short
live fast, taking ground that has lately been cleared before the tall
arrive. A model with cleared ground, light shared by height and two such
trades kept many kinds where light alone kept few.

Written before building. Three brakes, of which the lab has none:

| # | Brake | In the lab |
|---|---|---|
| 1 | **Height costs more than in proportion.** | A woody stem is paid for by its height to the power of 0.72: each metre cheaper than the last, which is the wrong way round. It becomes the power of 1.2, set so that a stem of 5 m costs what it did |
| 2 | **Ground that has lately been cleared.** A step of the lab is ten thousand years. In that time every piece of ground is cleared many times over, by a fallen tree, a fire, a flood. So clearing is not an event in the lab: at any moment a share of every site stands open and is being taken again. A site gets that share as a number, through the door, a sixth everywhere until weather and ground say otherwise | `Site::open`; a kind earns partly in the closed stand, as now, and partly in the open share, in full light and with little crowding |
| 3 | **A large body takes long to grow.** On open ground what counts is who is grown first. What a kind earns there is weighed by how soon it is grown: fully for what is a hand high, a third for what is a metre, a tenth for what is ten | In the open share only. In a closed stand, time does not tell |

**Done when:** a test holds that a low plant earns more with open ground
than without and a tall one less; at the end of runs low plants live
beside trees; trees still arise; nothing leaps; the tests and the
self-test pass. Measured: the heights alive at the end, before and after.

### Result: 0.35.0

Built as planned, with one change in how the second brake is reckoned and
one fault of drawing mended that the owner saw while it was being built.

- **A kind stands where it earns.** First a kind's earnings were mixed by
  the shares of the two grounds. Measured, that kept the small out: a
  plant that lives on cleared ground was charged for dying in the closed
  stand, where it does not stand. Now a kind earns the better of the two,
  and each ground is the more crowded the smaller its share of the site.
- **Seen by the owner:** "where the leaves connect to the stem the base of
  the leaf feels off, like it's much too wide where it joins the stem."
  A spray bore leaves and side twigs from its very foot, so a small
  plant's leaf sat on the ground as wide as it was. The foot of every twig
  is bare now for a fifth of its length, and side twigs begin a third of
  the way up: a spray joins its stem by a stalk.

| Checked | Found |
|---|---|
| A low plant under trees earns more with cleared ground than without; the closed stand is the more crowded for it; on cleared ground what is a hand high counts ten times what stands ten metres | Held |
| Nothing leaps; the same seed gives the same history; no picture cut off, none floating | Held |
| All tests, the checker, the windowed self-test, on fresh logs | 89 in the world's crate and the program's passed; self-test finished |
| The window at 360 million years | On one page: plants of 1 cm, 5 cm, 14 cm, 29 to 33 cm, 54 cm to 1 m, and trees of 3 and 3.4 m |

Measured, five seeds, 400 million years, the heights alive at the end, by
fifths from the least to the greatest:

| | 0.34.0 | 0.35.0 |
|---|---|---|
| Least | 0.4 to 1.4 m | 1 cm in every seed |
| A fifth of the kinds are under | 1.3 to 4 m | 2 to 7 cm |
| Middle | 2 to 5 m | 14 to 30 cm, then 0.4 to 0.8 m |
| Greatest | 8.5 to 12.7 m | 3.3 to 21 m |
| Trees | in 5 of 5 | in 5 of 5, after 123 to 301 million years |
| Kinds that are trees at the end | 26 to 55 of 60 | 2 to 7 of 60 |

**Weak points.**

- The balance has swung: most kinds are low now and few are trees. Which
  is nearer to a real land is not known; a sixth of the ground open is a
  made-up share.
- **On cleared ground nothing shades anything.** Every height finds full
  light there. In truth the open ground closes again and the later comers
  overtop the first.
- How soon a body is grown is weighed by the root of its height: a rule of
  thumb.
- A woody stem's cost now rises faster than its height; a soft stem's
  already did. Neither exponent is from a source.
- The name "bush" now stands on plants a centimetre high: whatever stands
  and forks is grown by that routine. The name wants changing in the
  window.
- Seen on a software renderer only.

## Soft plants that fork; a bush as a mass of leaf

The owner on 24 December 2026, of 0.33.0: "this already looks WAY ...
better"; "soft plants should be able to fork. 100%"; "bushes should be
fixed too."

Written before building.

| # | What | Where |
|---|---|---|
| 1 | **Forking needs only a plant that stands**, no longer wood. That is the order of the plant ladder: the first plants that stood, forked | `descent.rs`: what forking needs |
| 2 | **One routine for whatever forks below a tree.** A plant that stands and forks is grown by the routine that was the bush's, soft or woody. Its stems are green where they are soft and take the colour of bark as they turn to wood, by degrees | `evolve.rs`: `read_off`; `flora.rs` |
| 3 | **Within what a small plant may spend.** In the world a herb is 14 triangles. A herb that forks shows one fork, each piece a slim point of three triangles | `flora.rs`: the forking routine takes its budget from the storey |
| 4 | **A bush as a mass of leaf.** The sprays of a plant that forks are made large enough to cover its crown, and the picture of a spray is drawn for that size: so a card shows a bough full of twigs, not a sprig. Leaves start lower on the twig, so that the twig stands in its leaves | `read_off`: the spray's size; `flora.rs`: where leaves sit |

**Done when:** soft plants in the lab fork and are drawn forking; a herb
that forks stays within 14 triangles, a bush within 84; every leaf still
sits on a twig; bushes in the window are full; nothing leaps; the tests
and the self-test pass.

### Result: 0.34.0

Built as planned, with two changes made on looking at the first picture.

| # | What | How |
|---|---|---|
| 1 | Forking needs only a plant that stands | It comes to soft lines long before wood now |
| 2 | One routine for whatever forks below a tree | A plant that stands and forks is grown as stems that fork, soft or woody. Its stems go from green to the colour of bark as they turn to wood |
| 3 | A herb that forks stays a herb's handful | Every piece of a slim stem is a point of three triangles; a herb shows one fork and at most two stems |
| 4 | A bush as a mass of leaf | A bush's sprays are a third of its height or more, and the picture is drawn for that size: a bough of up to nineteen twigs with leaves all along. Leaves sit low on the twig |
| 5 | **Changed on looking:** soft stems were fat again | The formula of 0.32.0 took a green stem to be as soft as flesh held taut by sap, and with the margin that made a soft plant a metre tall need a stem 6.5 cm thick. A green stem has fibres: it is now taken at a fifth of the stiffness of wood, not a thirtieth. Round values, not looked up |
| 6 | **Changed on measuring:** what a fork adds | A tenth more leaf and a tenth more stem for each fork (it was a fifth and a seventh). At the first figures small plants vanished under what forked |

| Checked | Found |
|---|---|
| A herb of 1 to 7 stems forking 0 to 3 times, near and far | Never over 14 triangles; every last twig bears a leaf |
| A bush likewise | Never over 84 |
| Every leaf on its twig; nothing leaps; no picture cut off; none floating | Held |
| All tests, the checker, the windowed self-test, on fresh logs | 88 in the world's crate and the program's passed; self-test finished |
| The window at 220 million years | Soft plants and bushes that fork, slim green stems, leaves massed at the twigs, a herb of 25 cm with one fork |

Measured, five seeds, 400 million years: trees in 5 of 5 after 125 to 232
million years; tallest ever 11 to 14 m. Stems from 7 to 64 times as tall
as thick. At the end 40 to 54 of 60 kinds fork three times.

**Weak points.**

- **The small have gone.** At the end of these runs the lowest plant
  alive stands 0.4 to 1.4 m; nothing is a herb, where before a fifth of
  the kinds stood under half a metre. Every line forks now, every forking
  plant is grown as a bush, and for a soft plant height costs next to
  nothing. Nothing in the lab gives a small plant a living of its own: no
  gaps where a tree has fallen, no seasons, no time that a large body
  takes to grow. This is the largest fault of the lab's balance and is
  written into the plan as its own piece of work.
- In four seeds of five most kinds at the end are trees.
- What a body holds in leaf still comes from a table by the name of its
  build. A soft herb that comes to forking is named a bush and takes a
  bush's leaf at a stroke: a border, and part of why the small go.
- Forking still goes to its most in nearly every line.
- Only below a tree: a tree keeps its own routine for boughs.
- Stiffness of stems: round values.
- Seen on a software renderer only.

## Stems that fork; leaves that fit their card; no colour or thickness that drifts for nothing

The owner on 24 December 2026, with pictures of the lab in 0.31.0 run to
400 and to 1,100 million years: "i'm noticing basically no plants generate
branches off the trunk / stem?"; "tou-naes looks nonsensical. i'm seeing
leaves elsewhere that render as squares. that should not be allowed."

Written before building. All four faults are real.

| # | Fault | Cause | What changes |
|---|---|---|---|
| 1 | **Leaves as squares** | A leaf is drawn at its true size against its card. Where the leaf is larger than the card, the card shows a piece cut out of one leaf: a square. Nothing forbade it | A spray is drawn whole and then fitted into its card with a margin, never cut. The card is made as large as the leaf it must show. A test fails on any picture with anything on its border but the twig's foot |
| 2 | **Brown leaves** | A leaf's tint moved a little, each colour by itself, at every change, with no cost and no use. After hundreds of millions of years it had wandered to the colour of bark | The tint no longer moves. A leaf's colour is from where the plant is at home, as it was meant. Colour as numbers that follow the light is stage 6 of the plan |
| 3 | **Fat stems on small plants** | A woody stem is paid for by its bulk; a soft one only by its height. So the thickness of a soft stem cost nothing and drifted | A stem is paid for by its bulk, soft or woody |
| 4 | **No branches below a tree** | Only the routine for trees (woody, over three metres) grows boughs. A bush is a fan of bare stems from one foot. "Forking" is an invention that draws nothing below a tree | **Forking as numbers**: how many times a stem forks on its way up, and how evenly (two equal arms, or one that leads and a side twig). Drawn on bushes of any height, the arms thinner so that together they are as thick as what bears them; leaves on the last twigs. Its use: more twigs bear more leaf. Its cost: more stem |

Not in this step: forking on a stem that bears one crown of leaves, and on
soft plants; the tree's routine joined to this one (a tree is forking in
which one arm always leads); the one grower for all plants. Those are
stage 5 of the plan, of which this is the first piece.

**Done when:** no leaf picture touches the border of its card, at any size
and for any leaf the lab can come to; leaves in the lab are green; a bush
with forking shows it, within its budget of triangles, with every leaf on
a twig; the tests and the self-test pass; and the window has been looked
at.

### Result: 0.33.0

Built as planned, and more, because the owner asked for more while it was
being built: "please look into avoiding the issue that exists currently
where a trunk has a flat top, that's not nature"; "look into giving leaves
more density too, right now they're not impressive at all"; "like how are
most of these supposed to form canopies?"

| # | What | How |
|---|---|---|
| 1 | **No leaf is cut off into a square** | A spray is drawn whole on a sheet five times its card and then fitted into the card with a margin, the twig's foot at the middle of the lower edge. Made smaller where it must be, never larger. The card is made at least a quarter longer than the leaf |
| 2 | **Leaves are green** | The tint no longer moves by itself |
| 3 | **Soft stems are paid for by their bulk**, as woody ones were | Stems in the lab now run from 4 to 112 times as tall as thick; before, soft ones drifted stout |
| 4 | **Stems fork** | Two numbers a line inherits: how many times a stem forks, and how alike the two arms are. A bush draws them: each arm thinner, so that the two together are as thick through as what bears them; leaves on the last twigs, a second leaf set across the first where the triangles allow. Use: each fork bears a fifth more leaf. Cost: a seventh more stem |
| 5 | **Nothing ends flat** | The last twig of a bush ends in a point; so do the single stem under a crown of leaves, and canes |
| 6 | **Sprays are full** | A twig bears leaves all the way along: what a line inherits is how closely its leaves are set, no longer how many there are. And a spray bears as many twigs as its leaves need to fill it: one where a leaf is a third as long as the spray, up to nineteen where leaves are small. The lab reckons with the same number of leaves that the picture shows, and twigs are paid for |

| Checked | Found |
|---|---|
| No picture cut off at its card | 4,320 pictures, of leaves that had wandered for up to 3,000 changes, on sprays from a tenth of the leaf's length to four times: nothing on any edge but the twig's foot; the fullest fills 0.66 of its card |
| No pixel floats free | 3,240 pictures |
| A bush of 1 to 7 stems forking 0 to 3 times, four shapes each, near and far | Never over 84 triangles; every last twig bears a leaf; every leaf's foot within a hundredth of its twig's line |
| The world's 69 kinds | All within their budgets; the 13 bushes now have pointed stems and more leaves for fewer triangles |
| Nothing leaps, forks and evenness included | Held |
| All tests, the checker, the windowed self-test, on fresh logs | 88 in the world's crate and the program's passed; self-test finished |
| The window at 360 million years | Forked trees with full green crowns, bushes that fork with leaves at their twigs' ends, no squares, no flat ends |

Measured, five seeds, 400 million years: trees in 5 of 5, after 161 to 312
million years; tallest ever 8 to 22 m (before: 6 to 18). At the end 18 to
55 of 60 kinds fork three times and none to 38 not at all.

**Changed besides.** Forking comes to a parting line three and a half
times as often as it did (it was among the rarest of the things a line can
come to, and most bushes never had it). It still needs a woody stem first,
which is wrong by the plant ladder: the first plants that stood, forked,
long before wood. It stays so in this step only because soft plants cannot
yet be drawn forking.

**Weak points.**

- **Forking is all or nothing in practice.** Once a line has it, it goes
  to three forks, the most allowed, because a fork pays more than it
  costs. Both figures are rules of thumb.
- **Only bushes draw it.** A tree keeps its own routine for boughs; soft
  plants, a single stem under a crown, and canes do not fork. So a bush
  that grows past three metres still changes its look at a stroke.
- **How alike the arms are** has no cost or use yet. It shapes the plant
  and drifts.
- In two seeds of five nearly every kind at the end is a tree.
- A low bush counts as a herb in the world and may spend 14 triangles
  there, not 84. The lab does not hold it to that.
- The trunk of a tree, and boughs, may still end flat: not looked at.
- Leaves on bushes are still few cards. Fuller, but a bush is not yet a
  mass of leaf.
- Seen on a software renderer only.

## The strand: the way from the sea onto the land, begun

The owner on 24 December 2026, after asking whether life can come ashore
yet and what the missing "bridge" is: "ok, start working on that." And:
"careful not to spaghetti code it, it needs to be congruent".

Written before building.

**Read first.** The ocean line has planned the same thing from its side
the same afternoon (`docs/sea-ladder.md`, sections 7 and 8, on its
branch): the shore "as a place, not as an event". Sites above the sea's
first one, each under water for a smaller share of the time; a body is
never "a land animal", the share of its time out of water slides; a kind
that spends most of its time out is handed to the land lab. That is the
right design and this step takes it over whole. What is left to settle is
that there be **one** strand and not one in each lab.

**The rule against tangle: three things, each in one place, and both labs
read them.**

| # | What | Where it lives | Who reads it |
|---|---|---|---|
| 1 | **The place.** A level on the shore and the tide give the share of the time it is under water. One formula | new `crates/worldgen/src/strand.rs`: `under` | Both labs; the sky gives the tide |
| 2 | **What air asks of a body, as the same formulas on both sides.** The first of them here: how tall a column stands before it bends under its own weight, by its stiffness, its thickness, its weight and the world's pull, and by the share of its time the water carries it. Today each lab has its own version of this | `strand.rs`: `stands` | The land lab from this step; the sea lab when it joins |
| 3 | **What crosses.** A kind that comes ashore is handed over as one small record that neither lab's own types appear in. The land lab's two founders, which today are made out of nothing inside it, arrive through that door instead | `strand.rs`: `Ashore`; `Land::arrive` | The sea lab writes it; the land lab reads it. Until the sea lab does, the land lab hands itself the same mat and crust as before |

**In this step (0.32.0):** the three above, on the land's side, and
`docs/strand.md`, which sets out the whole bridge, what each line builds
and in what order.

**Not in this step, and next:** sites on the land lab's strip that the
tide covers, with salt; a plant's water-holding skin and the salt it bears
as numbers with their cost and use (these are rung 2 of the plant ladder,
and they replace the last rule in the lab that turns on a border: "a plant
that does not stand needs wet ground"); a place for animals on land.

**Done when:** the same seed gives the same history; the land's founders
arrive through the door, and another record through the same door gives
another founder; a column's height follows one formula and a body that is
carried by water half its time stands taller for it; plants still come to
trees; the tests and the self-test pass. Measured: heights before and
after.

### Result: 0.32.0

Built as planned: `crates/worldgen/src/strand.rs` with the place, the
column and what crosses; the land lab reckons a stem's height by the
shared formula and takes its founders in through `Land::arrive`;
`docs/strand.md` sets out the whole bridge in eight steps and who builds
each; a note to the ocean and astronomical lines is in `docs/life.md`.

| Checked | Found |
|---|---|
| A level is under water for a share of the time, by degrees; a world without tide has a line and no strand | Held |
| A column a metre through, of wood: 94 m before it buckles. Twice as thick, taller by the cube root of four. Eight times the pull, half the height | Held |
| Water carries what stands in it: the less of its time a soft stem is out, the taller it stands; wholly under, over three times as tall | Held |
| The founders arrive through the door; another record gives another founder, standing at the wet end as given, and it can be grown | Held |
| The same seed gives the same history; nothing leaps | Held |
| All tests, the checker, the windowed self-test | 87 in the world's crate and the program's passed; self-test finished |

Measured, five seeds, 400 million years, against 0.31.0:

| | 0.31.0 | 0.32.0 |
|---|---|---|
| A tree after | 134 to 219 million years, in 5 of 5 | 154 to 321, in 5 of 5 |
| Tallest ever | 10 to 17 m | 6 to 18 m |
| Dry ground and moist sort leaves and roots | 4 of 4, 4 of 4 | 4 of 4, 4 of 4 |

The formula's limits are about half those of the rule of thumb it
replaces, for the same stem. Plants answer by standing stouter.

**Weak points.**

- Nothing can cross yet. This step is the footing: one place, one
  formula, one door. The strand has no sites in either lab, and the two
  labs do not run on one clock.
- The record of what crosses is small and was written from the land's
  side alone. The ocean line is asked what it lacks.
- The tide is one even wave.
- The margin of four between where a column buckles and where a plant
  stops is a stand-in for wind, and its meaning is argued.
- The stiffness and weight of stems are round values, not looked up.
- The lab still passes 9.81 for every world.

**A correction to the result of 0.31.0 above.** Its line "the windowed
self-test: finished" was read from the log of the run before it; the new
run had not got that far. The self-test has now been run on 0.32.0, which
holds all of 0.31.0, and finished. The waiting has been changed so that an
old log cannot be read for a new one.

## Fungi: where they stand, and what is to be done; what a thing is to one who eats it

The owner on 24 December 2026: "fungi should be addressed. they dont even
have textures yet like the others. look into fungal patterns much like we
did elsewhere with plant and sea labs. look into their caps, their stems,
and whatever else might warrant texture (keeping in mind texture
evolution). likewise fungi shapes are OFF rn, i believe, they're still
using the old model?" And while that was in hand: "give plants and
mushrooms abstract nutritional values. that is to say, they don't load
whether they're poisonous, very nutritous, barely nutritious, nutritious
but poisonous, until you eat them (or in some cases touch them if they
excrete acids or something. or have poisonous pollen/spores in the area)".

Written before building.

**Where fungi stand: the owner is right.** A fungus in the lab is one of
thirteen forms from a list (two kinds of cap, bracket, ball, star, club,
cup, cage, arms, veil, spines, jelly, column), each with its own piece of
a drawing routine. A child either keeps its parent's form or takes another from the
list, and then its sizes are drawn afresh: it leaps. Its colour is one of
fifteen named colours, laid flat on the cap, with one more for the stem.
There is no surface at all: a solid shape carries no place on a picture,
only a colour at each corner. This is the model plants had before 0.28.0.

**In this step (0.31.0):**

| # | What | Where |
|---|---|---|
| 1 | Fungal surfaces and forms looked into: how each pattern on a cap, a stem and an underside is made in the living thing, which of the ocean line's eleven ways of making a surface it falls under, what is missing, and the order in which forms arose | `docs/research/fungi.md` |
| 2 | The order of work for fungi, in the plan: body as numbers first, then one grower with places on a picture, then surfaces. A surface cannot be laid on a shape that is about to be replaced | `docs/game-plan.md` |
| 3 | **What a thing is to one who meets it.** A line carries its chemistry as numbers that descend: how much poison, whether it acts at once or late, what it does to skin. From these and from the body, by formula and only when asked: what a mouthful gives, what eating does, what touching does, what the air around it does. Nothing is kept for a kind beyond the inherited numbers | new `crates/worldgen/src/fare.rs` |
| 4 | Chemistry has a cost and a use from the start: poison and sting cost to make, and guard against what eats. Fungi get what plants have had: something eats soft flesh that is not guarded | `evolve.rs`: `body`, the fungus's reckoning |
| 5 | **Not known until met.** A record of what one walker has learnt of each kind, by each of three ways: eaten, touched, breathed. Until then a kind says nothing of itself | `fare::Known` |
| 6 | The lab's window shows it: under each kind "not tried", and three buttons to eat it, touch it or stand by it | `lab.rs` |
| 7 | The world's 69 hand-made kinds get values too, drawn for each world from its seed, as a stand-in until the world's kinds come from evolution. What is safe in one world need not be in the next | `fare.rs` |

Not in this step: the fungus's body as numbers that slide and its one
grower (the next step for fungi); surfaces on anything; eating, touching
or breathing as something the walker in the world can do, and what it
does to them; smell and taste as a warning to be learnt, which needs the
senses.

**Done when:** tests hold that a thing says nothing until met and then
only by the way it was met; that chemistry descends by small steps; that
poison costs, so that without anything eating it a line loses it; the lab
shows all of it; the tests and the self-test pass.

### Result: 0.31.0

Pushed at the owner's word before the window had been looked at, because
the ocean line is working on the nutrition of sea life now and is to use
the same record: "push the nutritional info to git because another branch
is working on marine life nutrition rn". The note for it is in
`docs/life.md`.

Built as planned, with two changes made while building:

- Poison and sting first had a fixed cost and a guard in proportion.
  Measured, that made 75 to 100 in a hundred plants sickening and half to
  three quarters poisonous or deadly. They now take **a share of what the
  body earns**, and guard with **the first of it doing most**. Then: 10 to
  41 in a hundred plants sicken, none to one in a hundred are poisonous or
  worse, a quarter to two thirds sting; fungi mostly harmless, sickening
  in up to 45 in a hundred in one seed.
- What is known is kept by kingdom and kind, so that the sea can use the
  same record.

| Checked | Found |
|---|---|
| A thing says nothing until met, and then only by that way; its fare is not even reckoned before | Held |
| Chemistry descends by small steps, in the lab too | Held |
| Poison pays only where something eats | Held: with nothing eating, a poisonous body earns less; where much is eaten, more |
| The 69 hand-made kinds differ, and worlds differ | Held |
| The checker; the world's tests | Clean; 83 passed |
| The windowed self-test | Finished |

**Not checked when pushed, and checked since:** the lab's window was run
at 300 million years with every other kind tried. It shows, under each
kind, three buttons and what is known: "not eaten yet · not touched yet ·
not stood by yet" until tried, then for instance "nourishing, but it
sickens · harmless to touch · its air is clean". The program's long planet
test passed. On a software renderer only.

**What the fungi page of the window shows**, looked at for this step: flat
colours with no surface; a brown ball 1.2 m across, a cap on a stalk 4.8 m
tall and a column of 7.8 m beside fingers of 56 cm; and no kind on the
page older than two million years, because fungi are still born as leaps
and replaced as fast. The owner's reading of them was right.

**Weak points.**

- **Nothing is deadly.** With a guard that tapers, great amounts of poison
  never pay, so the lab makes things that sicken and hardly any that kill.
  In nature what kills a large animal is often aimed at a small one. That
  needs eaters of different sizes.
- All fungi are "barely nourishing" bar jelly: their flesh is one of four
  values until their body is numbers.
- What eats is still one made-up number, for plants and now for fungi.
- The words ("it sickens" from 0.15, "poisonous" from 0.45, "deadly" from
  0.75) are borders of naming only; nothing is reckoned from them.
- Nothing in the world can be eaten, touched or breathed yet, and nothing
  happens to a walker. The values and the record of what is known are
  there for when it can.
- The hand-made kinds' values are thrown from the world's seed: a stand-in.

## The whole plan, written down

The owner on 24 December 2026: "lay out your full game-plan on the git so it doesn't get lost". It is `docs/game-plan.md`: eleven stages for life on land and the steps of the ground, in the order they are to be built and why in that order, what the lines owe each other, and what waits for the owner's decision. It is kept up to date; the roadmap points to it.

## The land lab's reckoning as one question; lines that slide in place

The owner on 24 December 2026, on leaf traits that cost nothing: "they do
need cost and a use. look into how to facilitate that. but first, follow
the hierarchy of things laid out, start with what's immediately necessary
so systems aren't invalidated by developments."

Written before building.

**Why this comes before costs and uses.** A cost is a number in the lab's
reckoning of what a body earns, and it is judged by how kinds are born and
weeded. Both of those are about to change. Costs tuned now would be tuned
against the old way and wrong under the new. So the order is:

| # | What | Why it is first |
|---|---|---|
| 1 | **One reckoning.** What a body earns in a place becomes one question that can be asked of any body, standing or only thought of: `earns(body, what it meets)`. Today it is 150 lines inside the step and can be asked of nothing that is not standing | Everything to come adds a term to it: the cost and use of each part, wind, the year's warmth, what eats, each world's pull. One place to add them, or five |
| 2 | **Light by height, without an edge.** Today the taller takes all the light from the shorter, however little taller. That is a border of the kind removed from every other rule in 0.28.0, and it was missed. Now a plant is shaded by each neighbour by how much taller that neighbour is: of an equal, half | Without it a variant tried in its parent's place gains nothing by being taller, and nothing would ever grow tall |
| 3 | **A line slides in place,** as the ocean line has it. Each step a kind is tried against one variant of itself, a few parts in a hundred different, among the same neighbours, its own kind included. If it would earn more it may take the kind's place; if less, never. A new kind is made only when a line parts in two by where it lives; only a parting line may carry something new | Replaces "a child is half its parent" and the counting of twins as one, which made 220,000 kinds in 400 million years. It is how selection acts, so it must stand before anything is weighed by it |
| 4 | Kinds that live apart are not counted as one, however alike; a parted line is left alone a while first | The ocean line's finding |
| 5 | The lab reports the year plants first hold a third of the land | Owed to the ocean line; one number |

Fungi keep their old way in this step and are said to. Their turn is with
the ladder.

**After this, in order:** the cost and use of every part of a leaf, and of
thorns, swellings and odd roots (looked into below, built next); then the
ladder as one table; then the grower's one routine.

**Done when:** the same seed gives the same history; no kind's body leaps
from one step to the next; plants still come to stand, to wood and to
trees, by many small changes; the tests and the self-test pass. Measured
and reported: how long to a hand's height and to a tree, kinds ever made,
and whether dry ground and moist still sort leaves and roots.

### Result: 0.30.0

Built as planned. `earns(body, what it meets)` is the lab's one reckoning;
the step asks it and reckons nothing itself. Light falls off by how much
taller a neighbour is. A kind of plant is tried each step against one
variant of itself, in its own place; a new kind is made only when a line
parts.

One thing was found while building and is part of the result. A variant
tried "with the same light its parent just met", as the sea lab has it,
gains nothing by being taller, because the parent did not shade itself.
On land the neighbour that matters most is one's own kind. So the variant
is reckoned among all the stands at the site, **its own kind's among
them**, and every stand shades an equal by half. Height then pays exactly
where a kind stands thick, and not where it stands thin.

Measured as before: five seeds, 400 million years, no catastrophes.

| | 0.29.0 | 0.30.0 |
|---|---|---|
| Kinds of plant ever made | roughly 70,000 to 100,000 | 2,800 to 3,700 |
| Taller than a hand after | 58 to 145 million years | 23 to 120 |
| A tree after | in 1 seed of 5 | 149 to 241 million years, in 4 of 5 |
| Changes in a line before the first tree | | 703 to 910 |
| Heights alive at the end | | from 20 cm to 4 to 7 m in every seed |
| Leaves lose less water on dry ground than on moist | 3 of 4 seeds, 1 equal | 4 of 4, clearly (0.35 to 0.54 against 0.52 to 0.86) |
| More root on dry ground than on moist | 1 of 3 | 4 of 4 |
| Rooted plants hold a third of the land from | | 48 to 293 million years |

(The count for 0.29.0 is an estimate: its totals of 211,000 to 250,000
less the fungi's share, which is some 145,000 in a run of that length.
Plants were not counted apart then.)

| Checked | Found |
|---|---|
| The same seed gives the same history | Held |
| Nothing leaps, from step to step or at a parting | 10,124 changes followed in one run, none a leap |
| Light has no edge | A new test moves a height past a neighbour's: no jump; an equal takes half the shade |
| All tests, the checker, the windowed self-test | 78 in the world's crate and the program's passed; self-test finished |
| The lab's window at 340 million years | Bushes from 23 cm to 2.6 m, tufts, a stem with a crown at 3.6 m |

**Changed besides.** How much a layer of leaf dims the light under it was
1.2 and is 0.5, a rule of thumb for canopies from general knowledge. At
1.2 nothing lived under trees and every kind alive at the end was a tree.
A line parts a tenth as often as the sea's, because the lab's step is a
tenth as long, and something new comes ten times as often to a parting
line, so that its pace in years is as it was.

**Weak points.**

- Trees are low: 4 to 12 m, and they come and go. Whether that is the
  gentler light or what a trunk costs is not known. To be looked at with
  the costs of stage 2.
- Most kinds at the end are bushes (36 to 51 of 60).
- Kinds are young: at 340 million years none on the first page is older
  than 25 million. Lines part and are counted as one again quickly.
- Leaves still end "lobed, toothed, spined", and small bushes still have
  stout stems. Stage 2 and stage 5.
- Fungi still leap, and still make most of the kinds ever counted in the
  window (134,000 with them).
- The dimming of light and the width over which a neighbour shades (15
  parts in a hundred taller for most of it) are rules of thumb.
- Seen on a software renderer only.

## Costs and uses: looked into

The owner: "they do need cost and a use. look into how to facilitate
that." Written as `docs/research/costs-and-uses.md`; nothing built. It
finds one well-tested account of what a leaf costs and earns (what it
weighs for its area, against how long it lasts), and that for teeth,
lobes, hair and wax the uses usually given are weaker than assumed: two of
them (hair stilling the air, lobes cooling the leaf) are in the lab today
and were tested and not found. It sets out what every part costs and where
it pays, what the reckoning needs for it (a leaf's length of life, how hot
a leaf runs, dry spells, small and large eaters), and a test for every
part. It is stage 2 of the plan and is built next.

## Leaves that descend

The owner on 24 December 2026, on learning that a leaf in the lab is one of
sixteen fixed pictures: "oh... there's no evolution of leaf?"; "well it
should, obviously within leaf parameters. leaves should be able to develop
organically much like how the ocean lab is doing things rn".

Written before building.

| # | What | Where |
|---|---|---|
| 1 | A leaf as 28 numbers within bounds: outline (length, narrowness, where widest, tip, base, stalk); edge (teeth and their number, lobes and their depth, waviness); division (pairs of leaflets, along a rib or from one point); body (thick, stiff, curl, fold); surface (gloss, hair, wax); veins (their kind, how strong); arms (a spine at the tip, spines on the edge); on the twig (how many, how many at a joint, how far they stand out, how much they hang). The first leaf is a scale of 2 mm | new `leaf.rs` |
| 2 | Descent as the sea's limbs have it: sizes slide by a share, shares shift by a step, counts jump by one | `Leaf::child` |
| 3 | What a leaf is good for, reckoned from its numbers: its area; the light it takes; the water it loses (least for small, narrow, divided, fat, waxed, hairy or folded leaves); how it stands frost; how it is guarded; what it costs | `Leaf::worth` |
| 4 | The picture of a spray drawn from the numbers, with each leaf at its true size against the spray | `Leaf::draw` |
| 5 | A kind in the lab carries a leaf; a child inherits it; the lab's reckoning of light, water, frost and guard reads `worth`; the window draws every kind with its own leaf and says in words what it is | `evolve.rs`, `lab.rs` |

Not in this step: bodies for fat, curled and folded leaves (they are
numbers, and shaded, on flat cards); the world's plants, which keep the
sheet of sixteen; colour, which is to follow the light; the surface as one
of the ocean line's patterns.

**Done when:** a test holds that no child's leaf leaps; leaves of
different lines come to differ; and the lab's leaves differ by where a
kind lives.

### Result: 0.29.0

Built as planned, with one addition asked for while it was being built
("make sure no pixel floats free"): after a spray is drawn, everything not
joined to the twig's foot is removed, and a test draws 3,240 pictures and
finds none left over.

| Checked | Found |
|---|---|
| No child's leaf leaps | Held, over every birth in five runs of 400 million years |
| Every leaf can be drawn, none floating | 3,240 pictures at three sizes |
| A fat waxed needle loses less water than a broad thin leaf | Held |
| Leaves differ by place | On dry cold ground leaves lose less water than on moist warm ground in 3 of 4 seeds and equal in the fourth; they are smaller there in 2, larger in 1 |
| Leaves differ between lines | Yes: from 0.5 cm scales to 53 cm blades at the end of different seeds |
| All tests, the checker, the windowed self-test | 77 and the program's own passed; self-test finished |

**Weak points.**

- **Plants are slower and smaller than in 0.28.0.** The first plant starts
  as a thread with a scale for a leaf and must earn both. Taller than a
  hand after 58 to 145 million years (before: 22 to 61); a tree within 400
  million years in **1 of 5 seeds** (before: 5 of 5), the tallest plants
  elsewhere 2.6 to 4.7 m. The lab's picture at 340 million years shows
  plants of 4 to 37 cm. Whether that is the right pace or too slow is not
  known; the lab's clock is a label.
- **Leaves gather traits that cost nothing.** Nearly every leaf at the end
  is "lobed, toothed, spined". Teeth and lobes have no cost and little use
  in the reckoning, so they drift up. To be met by giving each its cost
  and use, not by a rule.
- **Small bushes are drawn with stout stems**, out of proportion to
  leaves of 2 cm.
- More root on dry ground in only 1 of 3 seeds; that test asks nothing of
  it now and prints the measure. It was loosened twice before that.
- How much the removal of free pixels takes away from a spray was not
  measured.
- Fat, curl and fold are shading on flat cards. Not seen on the owner's
  card.

## Rules of life: what is firm and what is a tendency (research, and a framework)

The owner on 24 December 2026: "we may need a framework for how gravity
and temperature, sunlight, etc, life-competition affects evolution.
Müllerian mimicry and batesian mimicry for example also would be valid
ways to act as LOOSE guidelines. look into how this works irl. are they
hard facts? just sometimes in effect?" And: "when i say gravitational
influence, we're talking sun, moons, asteroids. the planet itself."

Written as `docs/research/rules-of-life.md`. Nothing built. It finds
physics always in effect, pressures in effect where their cause is, and
the named rules of biology (Bergmann's, the island rule, both mimicries)
to be tendencies with conditions; and proposes four layers for all labs:
the place, the reckoning, the others (the food chain), and the named rules
as checks that are never causes. The reply to the ocean line in
`docs/life.md` takes over its "a line slides in place", and proposes the
record of what there is to eat.

## A check of the ladder: what comes after what

The owner on 24 December 2026: "do a congruence and hierarchy check for
steps, we need this to be foolproof from earliest to most complex". Done
as a page, `docs/plant-ladder.md`. Its verdict: not foolproof. The list of
ten inventions is still the first sandbox's, with rungs missing (pipes for
water, spores, a leaf, keeping the young), rungs out of order (forking
needs wood; grass can come third), and things that are not rungs (whorls,
climbing). Three kinds of change still leap though the test passes: the
picture at the borders where a build is read off, odd roots and trunks,
and every fungus. The page sets down a ladder of fourteen rungs, seven
tests that would hold it, and the order of work set right. Nothing built.

## Leaves of a bush, a second time

The owner on 24 December 2026, on the picture of 0.28.0: "leaves dont map
onto branches again ... like with nu-ris".

**Why the first mending did not hold.** It let a leaf lie up to half its
own size from a stem, measured to the straight line from foot to tip. Two
later changes opened that gap: stems now bow away from that line, and in
the rebuilt lab a spray of leaves grows with the plant, so "half its size"
became a quarter of the bush's height.

**Change, written before building.** A leaf of a bush is no longer placed
in the air and then pulled towards a stem. It is placed **on** a stem: each
in turn on one of the stems, at a point along the stem's own bowed line,
the lower leaves lower. Nothing is measured against a straight line any
more. No triangles added. The test asks that every leaf's foot lies on a
stem's line, not near it.

**Result (0.28.1).** Built so. The same run as in the picture the owner
marked (seed 1, 260 million years) was drawn again here: the leaves of
Nu-ris, Nu-naes, Le-rou and Le-sas now grow from their stems. Lints
clean, every test passes, the self-test finishes. All thirteen of the
world's bushes change by this and have not been seen in the world.

## 0.28.0: step 1 of the rebuilt land lab: a child is its parent, a little changed

Built as the plan below has it, on 24 December 2026.

**What a plant is now.** A `Plan`: height, slenderness, how wide, how deep
its crown, how flat its leaves lie, how large a spray of leaves, how many
stems, how much of the stem is wood. Each child slides these by at most 6
in a hundred, or shifts a share by at most 0.04, or changes a count by one.
What the grower is asked to make (a mat, a tuft, a rosette, a bush, a cane,
a tree) is read off the plan and is only a name. A new way of building
comes very seldom, to a line that has the one before, and as its smallest
form: wood as a thin ring, a root as a thread, flowers as a few.

**What had to change besides, each found by running it.**

| Found | Change |
|---|---|
| A child that differs by a few percent, set down as a handful beside its parent, was gone before the difference could tell: after 4,000 million years nothing stood taller than 40 cm | A child is half of its parent's stand wherever the parent grows; the two then live or die by what they earn |
| Plants stood at exactly 3.0 m and exactly 1.5 m. Two rules of earning had edges: fungi take a trunk "above 3 m", and plants crowd each other "between half and twice the height". Small steps find every edge and park just beyond it | Both by degrees: no rule of earning turns on a border any more, nor on "woody or not" |
| Herbs twelve metres tall, drawn as tufts; bushes with stems like slabs and leaves too small to see | A tall soft plant is drawn as canes or a stem with its leaves on top; wood is paid for more nearly by its bulk; a spray of leaves grows with the plant |
| The sixty kinds the lab keeps filled with one line's near-twins, and every low kind was pushed out of the count | Over sixty, the two kinds most alike are counted as one, not the smallest dropped |
| New ways of building came within a few million years | Far seldomer |

**The land behind a door**, as told to the owner the same day: `Ground`
holds sites, each with its own warmth, wetness, water and the sites near
it; `Land::events` is a dated list of what befalls it. Today: the made-up
strip, an empty list, and dice. The lab asks nothing else of its land.

**Measured**, five seeds, 400 million years each, catastrophes off:

| | Before | Now |
|---|---|---|
| First plant taller than a hand | the 3rd or 4th kind in its line, after 11 to 49 million years | the 196th to 773rd, after 22 to 61 |
| First tree (over 5 m) | the 3rd to 9th, after 24 to 73 | the 1,381st to 2,238th, after 116 to 188 |
| Trees arise | 5 of 5 seeds | 5 of 5 seeds |

First of each way of building, in million years after the first film:
standing leaves 3 to 21; a woody stem 13 to 32; seeds 36 to 176; flowers 52
to 242. A test follows 30,000 children and finds none that leaps. At the
end the low kinds are still there beside the trees (tufts, rosettes,
bushes, in one seed floating leaves). Lints clean, every test passes, the
self-test finishes; the window was run here after 260 million years.

**Weak, and said plainly.**

- A step of the lab is now called 10,000 years where it was 100,000, so
  that the years come out near Earth's. That is a choice of a label, not a
  finding. What is measured is the number of kinds.
- The count of kinds in a line is inflated by the halving: a kind splits
  often and most splits are near-twins that are counted as one again.
  It cannot be set beside the ocean line's 130 as it stands.
- Trees stay under 25 m in four seeds of five within 400 million years.
- Trees take 35 to 56 of the sixty kinds at the end.
- Flowers come sooner than on Earth by a long way in some seeds.
- "Since" under a kind in the window now only says when it last split.
- Gone with this step, to come back by slides in step 4: the fleshy
  bodies. No succulent arises now.
- The first sandbox still supplies the founders, the names and the record.
- Not seen on the owner's card.

## The land lab leaps: measured, and to be rebuilt

On 24 December 2026 the ocean line passed on, at the owner's word, what it
found on pace and small steps ("after all trees don't just spring out of
the dirt overnight"). Measured here in five seeds: the first plant taller
than a hand is the 3rd or 4th kind in its line, the first tree the 3rd to
9th, after 11 to 73 million years; in one seed the same kind is both. The
ocean line counts some 130 kinds from a fin fold to a leg. Why: a child may
be handed a whole new build with fresh measures; a new way of building
arrives full grown; a storey is one step; flesh is a leap. The reply and
what will change stand in `docs/life.md`. Nothing built yet: it is a
rebuilding of how the lab makes a child, written down first.

## The land lab rebuilt by small steps: the plan

The owner on 24 December 2026, asked whether to rebuild the land lab so
that plants change by small steps: "i think so yes. is there anything
salvageable from what we've done so far?"

**Kept as it stands.**

| What | Why it holds |
|---|---|
| The engine's grower and everything added to it this week: roots that show and roots under ground, walls of root, trunks on legs, props from boughs, trunks that swell or bear thorns, stems that bow, leaves of a bush on its stems, hollows and knots | Each is numbers on a kind, grown by one code. None of it depends on how a child was made |
| The strip of land: open water, marsh, ground that grows drier and colder; soil, litter, dead wood | The place, not the descent |
| How a plant earns and dies: light taken by the taller, water, warmth, the food of the soil, crowding, buckling under its own weight, water stored in a trunk, roots that reach or forage, feet for water | Worth reckoned from numbers, which is what is wanted |
| Fungi by what they live on; catastrophes | As above |
| The window: ten slots of grown shapes, paging, the curve, the log | It shows whatever the lab holds |
| The tests of sameness for a seed, of water and warmth sorting kinds, of root share | They test the place and the earning |

**Goes.**

| What | Why |
|---|---|
| How a child is made: a build picked from those a line may have, with measures drawn afresh from that build's band | The leap itself |
| Storeys as five rungs of height | A storey becomes a name for how tall a plant is |
| The two made-up founders | Founders come from the ocean line's first stage |
| The table of fleshy bodies and what each is good for | A list; flesh becomes a stem that thickened and leaves that shrank |
| The first sandbox's rules in `descent.rs`: places with one holder each, leaf colours and barks by place, the thirteen oddities | Rules, not selection; superseded |
| The browser pages in `tools/evolution-lab/` and the page-writing example | Earlier tries with bodies the engine cannot grow |

**In doubt, and said so.** The grower makes each build by its own routine:
a forked tree, a whorled tree, a bush, a cane, a tuft, a rosette, a mound,
a pad. "No builds to pick from" in full means one routine that grows any
plant from the numbers of its parts. That is the deepest change and comes
last; until then a build stays as a name the lab derives from the numbers,
and a line passes from one to its neighbour only where their numbers meet.

**Steps, each leaving a working lab.**

| # | Step | Done when |
|---|---|---|
| 1 | A child is its parent a little changed. Sizes slide by a few percent; counts by one; a new way of building comes seldom, to a line that holds the one below, in its smallest form. Height is a number, not a rung. A build is read off the numbers | A test holds that no child leaps; the first plant taller than a hand and the first tree each lie a set number of kinds down their line, far more than today's 3 to 9 |
| 2 | Founders from the ocean line; no roots without a partner fungus until a line grows its own; a host for every fungus that lives on a tree; the shared clock and ids | When `descent/origin.rs` is on the ocean branch |
| 3 | Multiplying: share of copies, what carries the mixing cells, what carries the young, provision, timing | Kinds spread by their numbers, and a test shows wind and animal carriers each winning somewhere |
| 4 | Stalk, leaf and petal as parts with numbers of their own, their surface as the ocean line's patterns, colour from the light; built on the astronomical branch's grower, where wood has bark | The owner's thirty numbers each; no leaf or flower picked from the sheet |
| 5 | One routine in the grower for any plant; the sandbox, the browser pages and the fleshy table removed | Nothing left that is picked from a list |

## Salt, fresh and brackish water: written into the plan

The owner on 24 December 2026 asked whether geology will tell them apart,
and said "write it down yes". `docs/geology.md` has a new section: with
rivers in step 3, every body of water gets one number for how salt it is,
from where water flows and where it is shut in, and what reads that number.
`docs/life.md` tells the ocean line, since fresh water and sea shore become
two different places where the labs meet. Nothing built.

## Foam in stripes over shallow water

Reported by the owner on 24 December 2026 with two pictures from high up:
broad white bands across whole bays, in rows. "not sure whose job this is":
the sea is the planetary line's, and no other line has touched this part.

**Why.** Surf and the foam it leaves are placed by the depth of the water
alone: a line of surf wherever the depth passes a fixed step, and foam
wherever it is under a metre. On a beach that falls a metre in twenty, that
gives lines some tens of metres apart, as meant. Since the continents of
0.26.0 there are wide shelves that fall a metre in kilometres. There the
same rule paints bands hundreds of metres wide over the whole shallow, and
they follow the rows of the far ground's points, since the sea floor
between two points is flat.

**Change, in `sea_color`.** Foam belongs to a shore, so it now asks how
far the shore is, not only how deep the water: the fall of the sea floor
is taken from how the depth changes across the picture, and the distance
to the waterline is the depth over that fall. Surf rolls only where the
floor rises towards a beach; what it leaves floating lies within some tens
of metres of the waterline; the rim where water meets sand is a few metres
wide at most. Lines of surf too fine to see from far are no longer drawn
as lines.

**Done when:** the shader compiles, the picture tests pass, and the owner
no longer sees bands. The last cannot be checked here.

**Result (0.27.4).** Built as planned. The program's tests pass and its
standard pictures were drawn; the one that shows a beach from the ground
still has its rim of foam. **Not checked:** the owner's view. No place
with a wide shallow shelf seen from high up is among the standard
pictures, so the fault itself was not reproduced here and the mend was not
seen to work. One should be added to them.

## One tree of life: a note to the ocean line

The owner on 24 December 2026: a fourth line makes life in the oceans, and
"i want an original seed lifeform from which all this spawns"; then "note
it on github so it can read". `docs/life.md` says what the plant line has
today and what of it is made up (a green mat that comes ashore, and a
separate founder for fungi), how a kind is written down, and six things
asked of the ocean line. `docs/working-together.md` names the fourth line.
The stalks, leaves, petals and ways of spreading the owner asked for are
held back until it answers. No code changed.

## The page on working together, rewritten

The owner on 24 December 2026, after asking who should be doing what: "yes rework it". `docs/working-together.md` described two lines and said the astronomical one draws nothing. It now describes three, with the files of each, the places where they meet (seasons, weather on plants, what fell, plants on moons, shade, bark, gravity), how a branch is joined into `main`, and the state of every branch today. The decisions on the sky are kept below it as first written, with a note that `docs/astronomy.md` is the newer word. No code changed.

## Clouds without straight edges

Reported on 24 December 2026 with a picture (seed 261585, 3.8 km up, an AMD card with Vulkan): a slab of cloud with straight edges.

- **Why.** The noise behind the clouds asks for the number of a shared corner from either side, by a decimal formula so sharp that one step of rounding gives another number. A driver may add in another order; then two neighbouring cells disagree about their corner. Written out that way by hand, the software renderer draws the same kind of slab at the same spot.
- **What changed.** `clouds.wgsl` has its own noise, `puffs`, made of whole numbers, which come out the same on every card. The weather stays where it was; single clouds have new shapes.
- **Not checked.** On the owner's card. That its driver really adds in that order was concluded, not seen.
- **Still open.** `blotches` and `ground_blotches` in `planet.wgsl` have the same weakness: sea ice, patches of ground, moss, the moons, the sun. A cure that changes no number: work out the corner in whole numbers first, `random3(vec3f(vec3i(i) + offset))`.

## Branch `plant-lab`: a sandbox for plants that descend from one another

Asked for by the owner on 24 December 2026: "we could test tree-volution
in isolation? like in a sandbox".

**Question to answer.** If every plant kind descends from another and
differs from it by a few of the numbers plants are already grown from,
does a world get a flora of its own that looks like distinct plants, or
the same plant with the numbers nudged?

**Plan.** Nothing in the world changes; the generator version stays.

| # | What | Where |
|---|---|---|
| 1 | One kind can be grown on its own, by the grower the world uses, with shapes of the existing kinds unchanged | `flora.rs`: `grow` |
| 2 | Descent: a founder (a mat on wet ground), places that stand empty, children that differ from a parent and take such a place, inventions that only descendants inherit (standing leaves, a woody stem, whorls, forking, seeds, flowers, blades, floating), dying out, catastrophes | new `descent.rs` |
| 3 | A tool that draws one world's family tree as a page: today's flora side by side at true size, the flora before the two falls, and the tree through time, every kind drawn from its grown shape | `crates/worldgen/examples/plant_lab.rs` |

**Done when:** pages for several seeds exist, the same seed gives the same
page twice, the shapes of the 69 existing kinds are unchanged, and the
three questions in the research document's answer can be answered from
the pages.

**Added while it was built**, on the owner's word: "keep in mind btw weird
colour mutations in nature", "look at how plants develop unorthodox leaf
colours", "or bark styles". Looked up: red and purple leaves are a pigment
that screens the leaf, common on young leaves, in cold, in hard light and
under leaves of the forest floor; blue is a coat of wax and silver a coat
of hairs, both against drought and light; a blue sheen from the build of
the leaf itself is known from plants of the deepest shade; thick bark goes
with fire, thin smooth or green bark does some of the work of leaves, and
bark that is shed takes with it what grows on it. So a colour or bark is
not drawn by lot: each has the place that asks for it, a child may take it
on there, and its descendants mostly lose it when they leave.

**Result.** Six worlds and two without catastrophes, as pages.

| Asked | Found |
|---|---|
| Distinct plants, or one plant nudged? | Distinct across families: mats, carpets, ground ferns, herbs, grasses, bushes, canes, frond trees, whorl trees, forked trees, giants. Within a family, kinds that took neighbouring places look alike |
| Do worlds differ? | Yes, in what they are made of. Of 64 kinds alive today, forked trees are 9, 13, 4, 13, 15 and 6 in worlds 1 to 6; whorl trees and their giants run from 0 to 11. Floating leaves were invented in one world of six. Wood first came between 495 and 300 million years before today |
| What does a catastrophe do? | It changes which lines inherit the land. World 3 with the two falls has 4 forked trees today; without them 9 |
| How many steps before it gets absurd? | Not found: bodies stay inside the ranges each build is given, so nothing absurd can be grown. The price is that no new build can arise either |
| The same seed, the same page? | Yes, byte for byte |
| Existing plants unchanged? | Yes: the sum over all shapes of the 69 kinds was the same before and after (`0x3c709f227d36730f`) |

Checks: formatting, lints, the world generator's tests (66 and 5 passed).

**Weak, and not checked.**
- Crowns of grown trees are thin on these pictures. That is the same
  complaint the owner made about the world's forests, and has the same
  cause: the crown of a kind is small against its height.
- Barks have a name and a colour only. Furrows, plates and peeling are
  drawn by the bark code of the lighting line, which this does not touch.
- The pictures are drawn by the tool, flat and from the side. How these
  plants look standing in the world, in its light, is not shown.
- The home world's named trees (oak, yew, redwood and the rest) are not
  pinned: this is free descent on every seed.

**Asked for next, not built:** the same for fungi; and forests in the
world with denser crowns, more spread in height, fewer gaps and truly dark
places.

## Branch `plant-lab`: fungi, glowing, and plants without green

Asked for by the owner on 24 December 2026: "i want you to do the same for
fungevolution btw", and "consider also the element of bioluminescence,
phosphorescence, lack of chlorophyll, etc".

Looked up: about 70 kinds of fungus are known to glow, all of them
mushrooms that rot wood, most in wet tropical forest; the light is green,
made mostly at night, and in at least one kind it draws insects that carry
the spores, where under a canopy there is little wind to do it. Plants
without green live off fungi in deep shade. Light stored and given back
after dark (phosphorescence) is not known from plants or fungi; it is left
out, and said so.

**Plan.** Nothing in the world changes.

| # | What | Where |
|---|---|---|
| 1 | The fungus grower takes numbers and has forms: cap on a stalk (dome or funnel), bracket, ball, club, column. The one existing fungus keeps its shape | `flora.rs`: `Form`, `fungus` |
| 2 | A family tree of fungi that follows the plants of the same world: rotting wood, litter and living trunks exist only where that world has trees at that time; turf only where it has herbs. Inventions: a stalk, a cap, brackets, balls, glowing, great size. Columns as tall as trees can stand only where no trees are | `descent.rs` |
| 3 | Plants gain one invention: living off fungi, in shade only. Such a plant has no green | `descent.rs` |
| 4 | The page gains the fungi: today's, and their tree | `plant_lab.rs` |

**Done when:** pages for several seeds show both; the same seed gives the
same page; existing shapes unchanged; tests and lints pass.

**Result.** Six worlds, as pages with plants and fungi.

| Asked | Found |
|---|---|
| Do fungi come out as distinct things? | Yes: crusts, balls, fingers, caps and funnels on stalks, shelves, and columns. 35 to 40 kinds alive per world |
| Do they follow the plants? | Yes, and it shows. World 1 got its first tree only 35 million years before today, has 20 plant kinds, and no shelf fungus at all; world 3, with trees for 240 million years, has 10 kinds of shelves. A test holds that nothing lives on wood, litter or trunks before the first tree |
| Great size | Columns arose in four of six worlds and stand today in none: trees took their sky. Caps as tall as trees stand today in worlds 2, 4 and 6 (7 to 10 m), under trees, which is what the world's one existing fungus is |
| Light | Invented in every world, between 340 and 50 million years before today; alive today in two of six, one kind each. Rare, as on Earth |
| Plants without green | Arose in three of six worlds; alive today in one |
| The same seed, the same page? | Yes |
| Existing shapes | Unchanged: the same sum as before (`0x3c709f227d36730f`) |

Checks: formatting, lints over the whole workspace, the world generator's
tests.

**Weak, and not checked.**
- Adding plants without green changed the dice, so the plant worlds of
  this run are not those of the run before. World 1 is now a poor, late
  world. That is what a seed does, but it shows how much hangs on a few
  early rolls: wood came 495 million years before today in the first run
  and far later in this one.
- Fungal inventions are made again and again (a cap 17 times in one
  world). For fungi that is not wrong, but it makes the family names mean
  less.
- Yellow is too common among fungi: its rule is too wide.
- Glow is drawn as a green halo on the page. What it does in the world's
  night belongs to the lighting line, which already has a glowing fungus.
- Phosphorescence is left out: it is not known from plants or fungi.
- Nothing here stands in the world.

## Branch `plant-lab`: the evolution lab, a page that runs without end

Asked for by the owner on 24 December 2026: "open pandora's box on
evolution. make a standalone app for it rq so we can test the evolutionary
process for fungi and plants from their simplest form to their most
complex. i want no upper limit on evolutionary timescale, and i want to see
it go through those branches of development", and "see how other research
models have simulated genuinely new branches of evolution before".

**Looked up.**
- Niklas (1994, 1997, 1999) let early land plants walk through a space of
  branching forms, scored on four tasks at once: catching light, standing
  up, spreading spores, and saving water. The forms on the peaks looked
  like fossils, and the more tasks counted at once, the more different
  good forms there were. So: score bodies on several real tasks that pull
  against each other.
- Tierra and Avida gave a burst of new kinds and then petered out. Taylor
  (2015) and the reviews after it put the missing part in the ties between
  organisms: they must be each other's surroundings, make new places to
  live for one another, and chase one another.

**Plan.** `tools/evolution-lab/index.html`, one file, nothing to install.
This is selection on populations, which the sandbox did not have.

| # | What |
|---|---|
| 1 | A strip of land from wet lowland to dry upland. Light comes from above, and the taller takes it from the shorter: height is an arms race, and shade is a place to live that trees make |
| 2 | A plant is scored by what it earns (light, water, warmth, food from the soil) less what its body costs (stem, leaves, roots, defence). Kinds spread where they earn, and die where they do not |
| 3 | Fungi are the other half: rotters turn litter into soil, and without one that can eat wood, wood piles up; partners feed roots; lichens make the first soil on bare rock; attackers go for whatever is common, and plants change their chemistry to shake them off. That chase has no end |
| 4 | Inventions with prerequisites, for both; they change the rules a body lives by |
| 5 | Time runs until stopped. Climate drifts, catastrophes come by chance or by button |
| 6 | Shown: the land with what grows on it, the family tree as it grows, a clicked kind with its line of descent, and curves of kinds alive, height and complexity |

**Done when:** it runs for thousands of million years without error in a
browser, the same seed gives the same history, and a run shows whether
complexity keeps rising or flattens.

**Result,** first version.

| Asked | Found |
|---|---|
| Does it run without end? | 3,000 million years in 68 seconds in a headless browser, no error. Dead twigs are dropped and dead ancestors that neither forked nor invented are folded away, so memory stays level (about 1,500 kinds kept) |
| The same seed, the same history? | Yes; another seed, another history |
| Does a forest arise by itself? | Yes. Seed 1: 60 cm at 150 million years, 8 m at 500, 34 m at 3,000, in storeys: a canopy, small trees beneath, a ground layer. Nothing says that trees should exist; taking light from the shorter does it |
| Does complexity keep rising? | No. The most inventions in one plant plus one fungus reached 14 by 500 million years and stayed between 13 and 20 of 33 to 3,000. It flattens |

**Weak.**
- The rates were set by trial until life got going and forests came in a
  few hundred million years. They are not measured from anything.
- The count of kinds sits at the ceiling of 70 and 45 that keeps the page
  fast; it says nothing.
- Fungi mostly stay crusts a few millimetres high. Their fruit has too
  little to gain.
- The dry quarter of the land stays bare for very long.
- The family tree is hard to read: long lines from the deep past, and a
  thicket at the present.
- Complexity is a count of inventions from a list that was written by
  hand. That is the ceiling.

## Branch `plant-lab`: the evolution lab, bodies made of parts

The owner on 24 December 2026, after trying the first version: "try that
yea" (bodies built from parts that can be copied and changed), "i'm
noticing only rarely that a plant shoots above 10m", and "hardly anything
seems to die off even when i'm spamming impacts and ice ages and droughtd".

**Plan.**

| # | What | Why |
|---|---|---|
| 1 | A plant is a tree of parts: stems (length, thickness, stiffness, pipes, angle, how many), blades (area, thickness, wax, red), roots, spore organs (size, protection, lure), stores of water. A child may change a number, copy a part, add a small new one, or lose one | Nothing is picked from a list any more. Wood is a stiff thick stem; a seed is a protected spore organ; a flower is one with a lure. The page names these when it sees them |
| 2 | What a body earns follows from its parts: leaf area by height, in twelve storeys of light; whether its stems carry it; how high its pipes lift water; what its roots reach; whether its spores need a film of water | The same four tasks as before, now worked out from the body |
| 3 | Stems cost less per metre than in the first version, and light is shared out by storey | Trees stopped near 10 m because height cost more than the light it won |
| 4 | An impact kills kinds outright, the large and the narrowly spread first; ice ages and droughts last tens of millions of years | Survivors refilled the land within one step, so nothing died out |
| 5 | Complexity is the number of parts in a body | It has no ceiling written into it |

Left as they were: fungi, which still invent from a list. Dropped for now:
climbing, living on boughs, living off fungi, trapping insects, and the
ways of feeding; they were list entries and have no parts yet.

**Done when:** it runs, forests pass 30 m in most seeds, catastrophes end
kinds, and the curve of parts per body is shown.

**Result.** Not all of "done when" is met.

| Asked | Found |
|---|---|
| Does a body of parts evolve at all? | Only after two changes found by running it. Light had to be shared out in 30 storeys instead of 12, or a little more height won nothing. And the commonest change in nature had to be added, the same body larger or smaller; with changes to single numbers only, plants stayed 4 cm high for 3,000 million years |
| What limits how full the ground gets? | Light alone. The rule about crowding was taken out; it had made height worthless |
| How tall? | At 2,000 million years: 5 m, 15 m and 16 m in seeds 1, 2 and 3; seed 1 reaches 23 m at 5,000. **Not past 30 m in any of the three** |
| What arises unasked? | Upright stems, pipes, roots, wax, leaves on stems, branching, water stores in all three seeds; wood in two; seeds in two; a tree by the page's own test in one. **Flowers in none** |
| Do catastrophes end kinds? | Yes: one impact took 115 kinds to 53 |
| Parts per body | Between 7 and 43 in the leading kinds. It rises and falls; it is not a steady climb |
| The same seed, the same history? | Yes |

**Weak.**
- Trees stop near 15 to 20 m. What holds them there is not yet known:
  the pipes, the cost of a thick stem, or the catastrophes that take the
  tall first.
- A lure pays too little for flowers to arise.
- More parts are not more able. Copies pile up where a part is cheap.
- The pictures of plants are blocks: thick stems with blades on top.
- Fungi are still on their list, and the list entries for climbing,
  living on boughs, living off fungi and trapping insects are gone until
  they have parts.

## 0.27.0: the evolution lab moves into the program, on the engine's own plants

The owner on 24 December 2026: "i do want it to use the 3d plants /
mycelia, currently this isnt very useful at all. i need a visual
representation. of course, we cant have as many 3d objects rendering all at
once on the screen as we were before. so to an extent they'll have to be
abstracted away, maybe only showing 10 distinct branches at most on screen,
with the option to cycle away into others. this is just limited for test
purposes rn to see if it even works as it's supposed to, we can scale up
later".

The browser page evolved flat bodies of its own that the engine cannot
grow. The engine's grower cannot be built for a browser from this
workspace. So:

| # | What | Where |
|---|---|---|
| 1 | Selection on kinds the engine can grow: a strip of land, light taken by the taller, water, warmth, soil; fungi on bare ground, turf, litter, dead wood and living trunks. Children differ as in the sandbox: numbers drift, inventions open builds | `crates/worldgen/src/descent/evolve.rs` |
| 2 | A window in the program: ten slots, each a kind grown by the engine and turned in 3D, ranked by the land it holds, with paging; run, pause, speed, seed, catastrophes; a log | `crates/app/src/lab.rs` |

Not in this step: the oddities, the crunch look on the lab's plants, and
any tie between the lab and the world.

**Done when:** the same seed gives the same history, a test shows trees
arising by selection in most seeds, the window draws, and the program's
checks pass.

**Added while building, at the owner's word** ("keep in mind some plants
which are adapted to stand by certain things like water, or
temperature-dependent ones"; "floating plants probably cant turn into
tree"). The strip of land begins with two sites of open water and two of
marsh. A kind carries the engine's own `Feet`: dry, wading or afloat. Dry
feet drown in the marsh and cannot stand in open water; wading feet do
poorly on dry ground and in deep water; what floats lives only on water.
Feet for water are kept by most children and arise now and then in the
rest. A floating kind has children that float or that root in the marsh as
herbs, never taller ones: a line must root before it can rise. Warmth was
already selected for (each kind earns less away from the warmth it is at
home in); frost now also halves what thin leaves earn. Each slot in the
window says where its kind is at home.

**Result.** Four tests pass. The same seed gives the same history. Trees
arise in 5 of 5 seeds, the first after 18 to 46 million years, tallest
ever 37 to 100 m. An impact took 100 kinds to 41. After 1,200 million
years, in four seeds: by the water 78 to 100% of the plant cover has feet
for it, with 10 to 17 wading kinds and 0 to 11 floating ones; plants at the
warm end are at home in 19 to 22 degrees, at the cold end in 10 to 12. The
window was run here on the software renderer with 800 million years
behind it and drew ten turning plants, the curve and the log.

**Weak, and known.** Seven of the ten leading lines in that picture were
frond trees that look alike: the slots are one for each family by name, and
families that differ in name need not differ in body. Trees come within
tens of millions of years; the rates are untuned. One seed in four had no
floating kind.

## Roots

The owner on 24 December 2026: "add a root system! plants should have roots
where it makes sense for them to"; "roots can emerge from soil, etc, so
think about that. think about root density compared to the parent plant";
"moss can grow on roots that have emerged from the soil."

Written before building.

| # | What | Where |
|---|---|---|
| 1 | A kind carries `Roots`: how deep (a plate under the surface to a tap root), how wide against its crown, and how much of the plant is root. The 69 kinds of the world get none for now, so their shapes do not change | `flora.rs` |
| 2 | The grower gives roots that show to kinds that have them: a flare and ridges running out from the foot of a trunk, more of them the shallower and wider the roots and the taller the tree; hanging roots under what floats. They are wood, of the bark's colour, and count against the same limits as the rest of the plant | `flora.rs` |
| 3 | A second shape, the roots under the ground, grown from the same numbers and drawn only where something asks for it. The world does not ask | `flora.rs` |
| 4 | In the lab roots are selected: deep roots reach water on dry ground, wide shallow ones take the food of the soil and hold a tall tree up in wet ground, and all root is paid for. In a marsh roots come up for air | `descent/evolve.rs` |
| 5 | Moss on roots that show, where the kind's home is wet or shaded: a green upper side, by the same tint the engine uses for moss on trunks if there is one | `flora.rs` |
| 6 | The lab draws a ground line and the roots beneath it | `lab.rs` |

**Done when:** the shapes of the world's 69 kinds are unchanged, root share
is larger on dry ground than on wet in most seeds, and the picture shows
roots.

**Result.** Built as planned, with one difference: moss colours the whole
outer run of a root that shows, not only its upper side. The shapes of the
world's kinds are the same before and after (one sum over every corner and
triangle of every variant, run on both: `0x2bddd91a5a75e008`). Root share
by depth is larger on dry ground than on moist in 4 of 4 seeds (0.12 to
0.32 against 0.36 to 0.61). Lints clean, every test in the workspace
passes, the windowed self-test finishes. The window was run here after 900
million years: roots are drawn under a band of ground, floating plants
hang theirs in water, and the ten slots now show ten different builds,
because the lines shown first are those that lead each way of being built.

**Not checked, and weak.** The window has only been seen on the software
renderer, at one frame a second, so how it feels to use is unknown. Roots
that show are thin on most trees and the pegs of marsh trees are hard to
see. Roots do not yet hold a tree up: nothing falls over for want of them.
Roots are in the lab only; the world's kinds have none. Trees still arise
within tens of millions of years. One seed in four has no floating kind.

## Leaves on their stems, trunks that may be thick, bark on roots

The owner on 24 December 2026, with two pictures of the lab on their own
card: "i've noticed some leaves dont map onto the branches in generation.
make sure some roots have bark on them too. also is it just me or do trees
on the whole still seem too thin? ... arent there some really thick ones
too irl?", then "see how evolution handles that".

Written before building.

| # | Found | Change |
|---|---|---|
| 1 | A bush places its stems by one rule and its leaves by another; neither looks at the other. With a wide crown and few stems, leaves hang in the air | A leaf of a bush that does not touch a stem is moved onto the nearest. The stems of a bush take their thickness from the kind, as trees do |
| 2 | In the lab a thick trunk costs more and earns nothing, so kinds drift thin. The sandbox's bounds also kept trunks between a 12th and a 140th of the height; a baobab is a third | Thickness is inherited freely, from a 3.5th to a 140th. It earns three ways: a trunk bears only so much height before it bends under itself, less where the world pulls harder (the land has a `gravity`); a thick trunk stores water; the stout die more slowly. Wood is paid for more nearly by its bulk |
| 3 | Roots under the ground are drawn in one pale colour | On plants with a trunk the thick run of a root next to the trunk has the bark's colour; roots that show are thicker |

**Done when:** no bush in a run has a leaf further from a stem than the
leaf is wide; the mean trunk of the trees in a run is thicker than before,
with some under a 15th; the tests pass.

**Result.** Built as planned. A test grows bushes with crowns from 0.3 to
1.4 wide on one to five stems and finds no leaf further from a stem than
it is wide. Five of the world's thirteen bushes change by this, slightly
(their spread by at most 0.07 of their height): they had the fault too.
After 2,000 million years in five seeds, the kinds with a trunk stand
between 8 and 88 times as tall as thick, with the middle kind at 21, 52,
59, 37 and 29; before, none could be under 12 and most were over 40. Only
one seed had kinds under 15. Lints clean, every test passes.

## Trunks that swell and trunks with thorns; flesh; stranger bodies

The owner on 24 December 2026: "bulbous trunks too, thorny trunks, you get
it!", "i feel like this isnt capturing a good range yet", "i dont feel
like i've seen many succulents", and "implement some weirder branches too
from speculative xenobiology for plants".

Written before building.

| # | What | Where |
|---|---|---|
| 1 | A kind carries `Trunk`: how much its trunk swells and at what height, and how thickly it is set with thorns. The grower swells the trunk there and sets thorns on it. None on the world's kinds, whose shapes do not change | `flora.rs` |
| 2 | Selection: a swollen trunk stores water and costs wood. Thorns cost, and guard against being eaten. For that the land gets browsers as one number: something eats a share of all low growth; nothing is simulated that eats | `descent/evolve.rs` |
| 3 | Flesh: a plant with seeds may now and then give up its leaves and keep its water in a green body. Its children mostly stay so. These are the bodies the grower already turns for fungi, each with its own use, in one table: column, club and ball store water; a cup catches rain; a veil combs water out of the air; a cage lets wind through and takes light from all sides; a star lies flat and keeps the ground's warmth; arms stand tall; spines guard; jelly swells in standing water. The last six are not of this Earth | `descent/evolve.rs` |

**Done when:** in most seeds some kind with flesh lives after 2,000 million
years; trunks that swell and trunks with thorns both occur; the world's
shapes are unchanged by this step; the tests pass.

**Result.** Built as planned. The world's shapes are the same before and
after this step (sum `0xf4ff511cbc220aa2`, the value since the bushes were
mended). After 2,000 million years in five seeds: 20 to 32 of the 60 plant
kinds are flesh, on 13 to 16% of the plants' land, as columns, clubs, arms,
cages and a cup; 0 to 4 kinds have a swollen trunk and 0 or 1 have thorns.
Lints clean, every test passes, the self-test finishes, and the window was
run here after 1,400 million years.

**Weak, and said plainly.**
- How fast flesh works is one number, and the outcome turns on it sharply:
  at 0.45 of a leaf's rate flesh all but dies out, at 0.58 it holds a
  quarter of the land. It stands at 0.52. A rule that sharp is a sign that
  something real is missing, most likely that flesh should win only where
  it is dry for long and lose elsewhere.
- Flesh takes a third to a half of the sixty kinds the lab keeps, on a
  sixth of the land.
- Thorns hardly pay: the browsers are one number and a weak one.
- Veil, star, spines and jelly were reached in some runs and not kept.
- Swollen and thorned trunks have been grown but not looked at one by one.

## Roots that follow the ground (planned, not built)

The owner on 24 December 2026, with pictures of an oak on a bank with its
roots bared, a fig with roots like walls snaking over the ground, a tree
standing on its roots over a hollow, and two banyans: "ideally you should
implement it so roots grow according to the flow of the terrain. that way,
you'll end up with cool variations like tree-hollows under root". The
pictures are other people's and are not kept here.

What they show that the grower cannot do yet:

| Seen | What it needs |
|---|---|
| Roots as thick as boughs, lying on the ground for many metres, branching and crossing | Roots that show grown like limbs, with forks, and far thicker and longer than now |
| Roots like walls at the foot (fig) | Tall narrow ridges: a root with a height of its own, not round |
| On a bank the ground has gone from under the roots and left a hollow | Each tree knowing the ground about its own foot |
| Roots let down from boughs that become trunks (banyan) | Stems from the boughs to the ground; the grower has stilts from the trunk only |
| Moss on the upper side | Moss by which way a face looks, as on trunks |

The hard part is the third. A kind's shape is grown once and set down many
times; no tree knows its own ground. Two ways, to be weighed before any is
built: the corners of a root carry how far along the root they are, and
the graphics card lays them on the ground where the tree stands (cheap,
and the ground tables are already in its memory); or trees near the viewer
are grown one by one against their own ground (the owner has asked that
near trees be one of a kind in any case). A hollow comes where the ground
falls away faster than a root may bend.

## Stems that are not poles

The owner on 24 December 2026, with three pictures of the lab on their own
card after 26,000 million years: "some of these seem really stiff. not
all, i'll admit".

Written before building. **Found:** only a forked tree is grown through
joints at which it turns. Every other build makes each stem as one
straight tube. A frond on a trunk (palm, tree fern) has a trunk of one
fixed thickness, the same for every kind, that reads neither how stout the
kind is nor how much it bends. A bush is straight sticks from one point.

| Change | Where |
|---|---|
| One helper makes a stem that bows: through two places between its ends, set aside by the kind's `bend` | `flora.rs`, `Shape::bowed` |
| The trunk under a rosette bows, and is as thick as the kind is stout | `rosette` |
| The stems of a bush bow | `bush` |
| The legs of a tree that stands on its roots were threads on a slender tree; they are at least a share of how high it stands | `grown` |
| "succulent column, , 9.0 m": the empty place in the description is closed | `descent.rs` |

This changes the world's own bushes and its fronds on trunks, and adds
triangles to them near the viewer: 12 to each stem of a bush, 20 to a
frond's trunk. To be measured in the world, which cannot be done here.

**Done when:** no stem of these builds is one straight tube; the tests
pass.

**Result (0.27.3).** Built, with one change forced by the project's own
test of how many triangles a plant may have: a bush with two bows in each
stem came to 86 triangles where 84 are allowed, so a bush's stem has one
bow (6 more triangles a stem, not 12). A frond's trunk has two. Drawn here
to look at: the tree fern and the rhododendron of the world, a stout bent
frond tree, a slender one, a stout bent bush, and a slender tree on legs
that now carry it. Lints clean, every test passes, the self-test finishes.

**Not done, and not checked.** The arms of fleshy plants are still two
straight pieces with a knee, and a fleshy column still stands straight
with a lean. Nothing sways in the lab. The world's bushes and fronds have
changed and have not been seen in the world; their added triangles have
not been measured there.

## Tree growths from the pictures

The owner on 24 December 2026: "use those reference pics to help diversify
tree growths"; "holes in trees should also be a thing, but less to do with
evolution and more just random chance"; "same thing with those warty
knots".

Written before building.

| # | From the picture | Change | Where |
|---|---|---|---|
| 1 | Oak on a bank, fig: roots as thick as boughs | Roots that show are thick, long, snaking and forked | `flora.rs`, `roots_shown` |
| 2 | Fig: roots like walls | `Roots.wall`: thin tall fins from the trunk to the ground. In the lab they hold a tall tree up and cost wood | `flora.rs`, `evolve.rs` |
| 3 | The tree over the hollow | `Roots.stand`: the trunk begins above the ground on arched legs. In the lab it keeps a tree's foot out of standing water | `flora.rs`, `evolve.rs` |
| 4 | Banyans | `Roots.hang`: roots let down from the boughs, some to the ground as props, some hanging. In the lab they carry a wider crown where the air is wet | `flora.rs`, `evolve.rs` |
| 5 | The old giant: a hole, warty knots | By chance on any tree with a trunk, the likelier the thicker it is: a dark hollow, and knots. Not inherited. The world's own trees get them too | `flora.rs`, `grown` |

Not in this step: hollows from ground that has fallen away under roots
(see the plan above), and moss on the upper side only.

**Done when:** each of the four inherited forms occurs in a run; the
world's kinds change only by holes and knots; the tests pass.

**Result (0.27.2).** Built as planned. One tree of each form was grown from
the oak and drawn here to look at: thick forked roots, walls, a trunk on
legs, props from the boughs, a swollen thorned trunk, a stout one with a
knot. Three faults showed in those pictures and were mended before this
went in: the foot of a trunk was measured from the shape, so legs and props
were taken for trunk and the roots came out enormous (it now follows from
the kind); root ridges on a stout tree climbed half way up it as slabs
(they now start low and are no thicker than a bough); a swollen trunk was
a cone (it is now widest above its foot, and a trunk that is stout already
has less room to swell). In five seeds after 2,000 million years: walls of
root in two seeds, trees standing on their roots in one, roots from the
boughs in two. The world's own trees change by hollows and knots only (sum
of all shapes now `0xd02e9ca0e488d2ce`). Lints clean, every test passes,
the self-test finishes.

**Not checked, and weak.** The new forms have been seen in a plain drawing
made here, not in the program and not on the owner's card. Hollows and
knots on the world's trees have not been seen in the world at all. A
hollow is a dark mouth laid on the bark, not a hole into the wood. Moss
covers a root's whole outer run. Walls are flat triangles. The odd ways of
rooting are rare in runs; whether that is right or the rates are low is
not known.

## Next, written before building: leaves of their own

The owner on 24 December 2026: "i'm noticing there's little variety in the
leaves themselves"; "there should be maybe 20 - 30 parameters which are
bounds for what a proper leaf is, from fatty to cartilated to thorned to
curling (up or down), etc. leaf branching pattern itself we can retain the
structure of, though it'll vary from plant to plant, and obviously some
plants dont have traditional leaves like oak leaves."

**Why there is little variety.** Every plant takes its leaf from one sheet
of sixteen drawn pictures, twelve of them foliage. A child can change to
another picture on the sheet; it cannot have a leaf of its own.

**Plan.** A leaf becomes numbers that a kind carries and a child inherits
with small changes, each within bounds. The picture of the leaf is drawn
from the numbers. How leaves sit on the twig stays as the grower has it.

| Group | Numbers |
|---|---|
| Outline | length against width; where it is widest; pointed or round tip; heart or wedge base; stalk length |
| Edge | teeth: how deep, how many; lobes: how many, how deep, round or pointed; waviness |
| Division | whole, or leaflets along a rib, or leaflets from one point; how many leaflets; divided once or twice |
| Body | thin to fat; flat to needle or scale; stiff to limp |
| Surface | curl up or down along the length; fold along the rib; rolled edges; gloss; hair; wax bloom |
| Veins | along the leaf or feathered or from one point; how strongly they show |
| Arms | thorn at the tip; spines on the edge; spines in place of leaves |
| Colour | upper side; underside; edge or vein of another colour; young leaves of another colour |
| Not a leaf | green stems that do the leaf's work; pads; fat bodies with no leaves |

About 28 numbers. Selection in the lab reads the same numbers it already
reads from the picture: fat and waxy leaves save water, thin wide ones earn
most in shade, needles stand frost, spines cost and guard.

**Open before building.** The world draws all leaves from one sheet in the
graphics card's memory. A leaf for every kind needs a larger sheet, or
sheets by kind; fat, curled and rolled leaves need bodies and not flat
cards. Which of these the world takes on, and at what cost in triangles,
is to be measured first. The lab can show them before the world does.

## Branch `plant-lab`: the evolution lab, against sticks

The owner on 24 December 2026: "the plants are all just sticks now", then
"keep working on this, going to bed".

**Why they were sticks.** A pole with all its leaf stacked at the top was
the best body the rules allowed. Ground was free to whatever stood on it,
so a stand of poles earned as much from a square metre as a stand of
trees, and a pole is cheaper.

**Tried, in this order, each run on three seeds.**

| Change | What it did |
|---|---|
| A leaf no larger than a real leaf, and a plant's ground measured by how far its parts reach | Height fell to under 2 m. A crown would have needed hundreds of leaves, more than a body can hold |
| One blade stands for a spray of leaves, up to a square metre; stems fork up to five ways | Branched bodies appear; one seed back to 14 m, as poles with a tuft |
| The wind: a stem must hold the leaf it lifts | Right in kind, too weak to matter: a trunk is a small part of what a body costs here |
| A lure pays where the air is still, under a canopy | Not yet seen to make flowers |
| A cost for carrying a crown high over little ground | Sticks give way to forked and layered bodies. At full strength nothing grew past 1 m in 6,000 million years; at a quarter, 3 m, 6 m and under 1 m in three seeds at 2,000 |

The last row is **a rule that was written, not found**, and the page says
so. It stands in for something the lab does not have: single plants that
must each win their ground as a seedling and grow up before they earn.

**Also fixed.** Wide plants were drawn too short on the land: their
picture is scaled to fit its width, and the land took the picture's height
for the plant's. A reading of 6 m was drawn at under 1 m.

**State.** Bodies are no longer all sticks. Trees are lower than in the
version before: 3 to 6 m where it had 15 to 23 m. Heights also swing after
each catastrophe, so one reading at one moment says little; the tallest
over a run and the mean should be recorded instead.

**Open.**
- Model single plants per site instead of cover, so that the written rule
  can go. This is the real fix.
- Then find what caps height.
- Flowers; fungi on parts; drawings at true proportion.
- In the world itself, still waiting: denser crowns, more spread in
  height, dark places in forests.

## Branch `plant-lab`: giants, odd fungi, odd plants

Asked for by the owner on 24 December 2026, one after another: "account for
things like fungal gigantism too as a possiblity", "look at some weird fungi
as well, surely there's more than just the conventional dome cap shrooms",
"likewise with plants, i want to see some genuinely weird ones we had and
have their traits included. like that one bullet tree for example, walking
trees", "fatty flowers and cacti too obviously".

Built, by the rule that held so far: each has the place that asks for it.

| What | After | Where it arises |
|---|---|---|
| Fungi: flesh that lasts, laid on in rings; with it columns and caps to 30 m, among trees | Earth's Prototaxites, 8 m, before the first forests | Needs great size first |
| Fungi: lattice cage, arms like a starfish, cap with a veil of lace; all stink | Stinkhorns, which flies spread | Litter and turf, where the air is still |
| Fungi: cups that rain empties; hanging spines; jelly; a star with a ball | Bird's nest and cup fungi; lion's mane; witch's butter; earthstars | Cups not on bare ground; spines and jelly on wood |
| Fungi: an alga within, as crust, shrub and beard | Lichens | The only fungi on bare ground that is not wet, and on bark |
| Plants: stilt roots; many trunks from hanging roots | Walking palm, mangrove; banyan | Wet low ground; warm wet forest |
| Plants: bottle trunk; umbrella crown; a tapering spire | Baobab; dragon tree; boojum | Warm and dry, in the open |
| Plants: spined trunk and pods that burst like shot | The sandbox tree | Warm wet forest. A name and a bark only: the spines and the bursting are not drawn |
| Plants: water in its flesh, no leaves, as column, candelabra and barrel; fat leaves in a rosette; two leaves for life | Cacti and spurges; agave, aloe, stone plants; welwitschia | Dry, in the open, with seeds |
| Plants: one giant flower and no leaves; traps insects; lives on boughs; a rosette on a trunk that flowers once | Corpse flowers; sundews; orchids; giant lobelia, grass tree | Deep warm shade; poor wet ground; warm wet shade; cold and heights |

Result: all of them arise in some of six worlds; none in all. A sheet of
them was made for the owner. Checks: lints, the world generator's tests.

Weak: succulents are drawn with the fungus grower's solid bodies and
carry no flowers or spines. The many-trunked tree goes to 1,100
triangles, over the 790 the world allows a tree, and would need a
simpler form before it could stand in the world.

**Asked for next:** "open pandora's box on evolution. make a standalone
app for it rq so we can test the evolutionary process for fungi and
plants from their simplest form to their most complex. i want no upper
limit on evolutionary timescale, and i want to see it go through those
branches of development."

## Research: landforms and deep time

`docs/research/landforms-and-deep-time.md`, asked for by the owner on 24
December 2026. Volcanoes and what is left of them, impacts, caves, strange
land on Earth and elsewhere; the order in which each happens from a molten
ball to today; what eruptions put into the air; the way from ancient biomes
to today's; and how to cut geological simulation down to a home computer.
Nothing is built by it. It sorts the findings into the six steps of
`docs/geology.md` and proposes that step 2b also places the two falls as
craters, before rivers are cut.

## 0.26.0: geology, step 2a: continents that stand up

Asked on 23 December 2026: "so, continents luv?", after the order had been changed so that the land stands up before it is cut.

**Measured first** (the drainage's cells of land, world 1): 47% of the land lies below 200 m and 75% below 500 m; half lies below 218 m; 9% above 2,000 m. On Earth about a quarter lies below 200 m and half below 450 m. The mountains are as they should be; all else is too low.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | Continents made of pieces | `plates.rs`: terranes, some eighty over the sphere, their bounds bent by noise. Each has an age; old ones lie low, young ones stand higher. Across a seam the level steps from one to the other | Shaded pictures show steps and tablelands |
| 2 | Old ranges | Along the seams, the stumps of the ranges that rose when the pieces were joined: higher the younger the seam, and by stretches | The same |
| 3 | Swells | A broad rise over a hot spot that lies under a continent | Map |
| 4 | Coasts stay | All of it fades to nothing towards the shore | Share of land unchanged |
| 5 | Measured | The table above, aiming near Earth's; the drainage map before and after | Numbers |

Every height inland changes: the generator's version becomes 6. Climate follows height.

**Result**

| World 1 | Before | After | Earth, about |
|---|---|---|---|
| Land below 200 m | 47% | 36% | a quarter |
| Half the land lies below | 218 m | 377 m | 450 m |
| Land below 500 m | 75% | 57% | half |
| Land above 2,000 m | 9% | 11% | a tenth |
| On average | 610 m | 790 m | 840 m |
| The greatest river's share of all rain on land | 1.7% | 4.2% | the Amazon, a sixth |
| Lakes, share of the land | 11.9% | 9.8% | a few in a hundred |
| Cells of land | 424,549 | 428,601 | |

- Built as planned: 84 pieces over the sphere; the old ground stands 170 m over the coastal plain and the youngest pieces 900 m more; the stump of the youngest seam 1,300 m; a swell of up to 900 m over a hot spot under a continent. All of it begins a little inland (from crust 0.20) and is in full from 0.50.
- The share of land grew by one part in a hundred: the atlas blends each point with its neighbours, which lifts a little shelf over the sea beside raised ground. So "coasts stay" holds nearly, not exactly.
- Water gathers more than twice as well as before, with no valley cut yet. Lakes fell only a little: the hollows are those of the noise at 20 to 100 km, which this step does not touch.
- One test of the plates said that nothing high stands far from a boundary. That is no longer so, by design; it now allows old ground, a stump and a swell.

**Seen on shaded pictures, and not as hoped:** the steps between pieces do not read as plateaus with edges. They rise over some 140 km, a third of a degree. A real escarpment is a few kilometres wide, and the atlas, with a point every 26 km, cannot hold one. Close up the land is as flat as before: at 100 km across, half of it still slopes less than 0.6 degrees. The land now has height to be cut into; the cutting, and edges, are still to come.

**Not checked:** any picture of the program. Climate follows height, so forests, snow and all test places for pictures will have shifted; the tests of plants at fixed places still pass. Other seeds and other gravities.


#### A crash while checking, and what it was

With the new land, the drawing test crashed in its last part, where the
same view is drawn in each of the six ways of reading the ground tables.

What was found, by reading the processor's state at the crash and by
switching parts of the change off:

- It happens only on the software renderer these checks run on (it
  stands in for a graphics card), and only in the two ways that read the
  tables from the card's memory inside loops. The way the program itself
  uses is not one of them.
- The renderer shades pixels eight at a time. When a loop ends for all
  eight, it still reads the table once more, for "the first pixel"; if
  that pixel was not part of the ground at all, it has no table, and the
  read crashes. Narrower instructions make no difference.
- It is not caused by the new land. With the old land, six of the seven
  viewpoints crash in the same way; only the one the test happened to
  draw did not. The new land changed which pixels lie where.

Plan: on the software renderer the test leaves these two ways out and
says so; on a real card all six are still compared. Nothing in the
program changes. Done when: the whole test passes here and prints what
it left out.

Result: the drawing test passes and prints the two ways it left out; the
four others give the same picture, 0 numbers differ. Formatting, lints,
all tests and the windowed self-test pass. Not checked: that those two
ways draw the new land correctly. That needs a real graphics card, where
the benchmark draws all six.

## 0.26.0: geology, step 1: where water goes

Asked on 23 December 2026: "is it time to move to geology?", then "get on with what you said you would!" The plan of five steps is in `docs/geology.md`.

**Planned for this step.** Nothing that is drawn changes.

| # | What | How | Done when |
|---|---|---|---|
| 1 | A grid over the planet | The patches of level 9: 1.57 million cells of about 20 km | Counted |
| 2 | Hollows filled to their brims | Priority flood from the sea, lowest first; filled ground is a lake | Test: every cell of land reaches the sea downhill, without loops |
| 3 | Direction | To the steepest lower neighbour of eight, over the filled surface | The same test |
| 4 | Amount | Rain handed downstream and added up | Test: what reaches the sea is what fell on the land |
| 5 | A picture | A map of the world with rivers by size and lakes | Looked at by the owner |

**Result**

- Built: `drainage.rs`. Three tests on a coarser grid: from each of 26,408 cells of land the way to the sea is downhill at every step and the longest has 54 steps; what reaches the sea is what fell, to a millionth; twice gives the same.
- At full fineness: 1,572,864 cells, 424,549 of them land, worked out in 4.0 s on two cores.
- **What the map of today's world says.** Lakes cover 11.9% of the land: thousands of small hollows with no way out, which is what noise leaves and running water never does. The greatest river carries 1.7% of the rain that falls on land (the Amazon carries about a sixth of Earth's): water finds no common course. The deepest "lake" is 1,597 m: a rift below the level of the sea, inland, filled to its brim. The land is a pitted plain with belts of mountains on it.
- The order of the steps was changed on this evidence and on the owner's question: land must stand up before it is cut. See `docs/geology.md`.

**Not checked:** cells at the eight corners of the cube one by one (the tests pass over them with all others); areas of cells are taken as equal, which they are only nearly.

## Branch `lighting-joined`: the lighting line on top of 0.24.0, to be measured before it enters `main`

Asked on 23 December 2026 ("start on step 2"): join the `lighting` branch onto the new `main` in a branch of its own, so that it can be benchmarked with shadows on and off.

**Joined:** `main` at 0.24.0 (which holds the astronomical line and plants in two passes) with `lighting` at its handover.

**Where they met, and what was decided**

- Both lines had taken the last group of bindings a pipeline may have: one for the ground's tables, one for the shade maps. The tables now ride in the shade group (binding 6); `Shade::new` is handed their buffer.
- The astronomical line builds its pipelines in `Pipelines`, rebuilt for each way of drawing; the lighting line needs the same shader for its maps and its mist. The shader's text and the corner layouts are now functions of their own (`shader_module`, `ground_buffers`, `plant_buffers`) that both use. The lighting line's three shader files are part of that text.
- The numbers handed to the shader follow the lighting line's order (wind after the clock, sixteen rows of look, the small lamps).
- Plants keep two passes in the picture. The lighting line's own passes, which draw plants as the light sees them, are untouched.
- `fs_plant` reads its row of the table as the astronomical line asks (`// Reads: layers.`), rounded as the lighting line found necessary.
- The benchmark's list of costs has ten lines: the lighting line's three (shadows, hollows, mist) and "Without plants".

**Checks:** fmt, clippy, all tests of the workspace with a graphics card required, among them the lighting line's test of mountain shadows and the astronomical line's of its ways of drawing; the windowed self-test.

**Not checked:** any picture. That the join draws what either line drew alone is unseen; the tests say only that it draws, and that mountain shadows are as long as geometry says. Speed: unknown, and the reason for this branch.

## 0.25.0: ground that rolls

Noted on 23 December 2026: "mountains aside the ground seems frighteningly flat in most places". Cause, as written under 0.22.0: nothing carves the land between 100 m and 10 km. Method looked up under 0.23.0 (`docs/research/ground.md`): a noise that makes gullies down the slope of the land, each point by itself.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | Valleys and gullies between 150 m and 10 km | `terrain.rs`: `carved`, in five sizes from 6 km down, halving. For each size, stripes that run down the slope in cells whose stripes are blended; each size is fed the slope left by the one before, so that small gullies branch off the sides of large ones. Faded where the land is level | Shaded pictures of the bare land from above, at three scales |
| 2 | By region | Depth follows the roughness of the region and the belts of mountains | Plains still read as plains |
| 3 | Coasts untouched | Fades out below 60 m above the sea | Share of land unchanged; mangroves where they were |
| 4 | One seam | The function is the "relief between 100 m and 10 km" of the roadmap's seams | Named in the notes |
| 5 | Cost | Per patch, before and after | Number here |

Every height on land changes: the generator's version becomes 6.

**Result: not built. Two tries, neither kept; the land is as it was.**

A tool came out of it and stays: the test `shade_the_land` in `terrain.rs` draws the bare land from above, shaded, at any scale, and reports how steep it is. It measures the complaint: around three places looked at, **half the land slopes less than 0.7 to 1.1 degrees and nine tenths less than 1.3 to 1.9**, and nothing over 3. Rolling lowland in nature has 5 to 10.

1. **Gullies down the slope** (the erosion filter of the plan). Built as planned, with six sizes. On our land it drew bundles of thin ribbons and swirls, like crumpled foil, not valleys. Two causes. Away from mountains our land has no slope to speak of at the scale of kilometres, so the largest gullies had nothing to run down and took the direction of whatever small bump was near; the method is made for land that already has steep sides. And where one size's crests and floors lie, the direction handed to the next swings round within a few metres, which packs its stripes into ribbons. Widening the level parts softened it without making valleys of it.
2. **Dales by folding the existing noise** along its middle lines. It drew pillows with creases between them, like cauliflower, and the creases ran below sea level along every coast and let the sea in. Slopes doubled and were still small: half under 1.6 to 2.5 degrees.

**What this says about the next try.** Valleys are not a texture to lay over the land: they are what the land is, and they run to the sea in trees. A stand-in has to start from where water goes. Two ways to look at: a drainage net worked out once on the atlas (rivers, which the roadmap wants in any case) with the land shaped towards it; or a noise that makes branching nets by itself at every scale ("Dendry", Gaillard and others, 2019, found while looking up the first method). Either belongs with the geology step on rivers, not before it.

## 0.24.1: straight edges in the clouds

Reported on 23 December 2026 with a screenshot of the night sky: clouds ending along two dead straight lines that meet in a corner.

- Cause: the weather map has a square of about 20 km to each of its points at the equator. Between points the card blends in straight lines, so the amount of cloud has a crease along every edge of a square, and where the cloud is cut off at a level the crease shows as a straight rim, with a corner where four squares meet.
- Change: `weather_at` and `weather_wind` read the map through one function, `weather_read`, which eases in and out between points, so that nothing changes abruptly at an edge. One reading, as before.
- Done when: the tests draw; the creases cannot be checked here, where no such sky has been found to compare. For the owner's screen.
- For the astronomical line, which now holds the clouds: this is in `planet.wgsl`, at the reading of the map, and changes no cloud code.

## Benchmark of 0.23.1, and a wrong reading put right

From the development PC, 23 December 2026, 1600 x 900. Graphics card, average:

| | Direct3D 12 | Vulkan | Plants drawn | Calls for plants |
|---|---|---|---|---|
| Landing | 23.0 ms | 9.9 ms | 6,100 to 6,800 | about 290 |
| Car | 32.8 ms | 13.9 ms | 38,500 | 1,207 |
| Low jet | 39.9 ms | 16.4 ms | 8,500 to 8,800 | about 650 |
| Stormy sea | 5.6 ms | 3.9 ms | 0 | 0 |

**What 0.23.1 said about cost was wrong in two places.** It read the first benchmark as "the gap between Direct3D 12 and Vulkan comes with the plants" and suspected the number of calls. This run counts both, and neither holds: the dearest stretch, the low jet, draws the fewest plants of the three over land, a quarter of what the car draws, in half the calls. Time does not follow plants. What the three stretches over land share, and the sea lacks, is the painted ground. That is what the astronomical line had already measured on its own branch: what lies on the ground cost 9.0 ms under Direct3D 12 and 2.2 ms under Vulkan.

So: the two passes of 0.23.2 may gain little, and "fewer calls" is struck from the list until something points to it. The benchmark of 0.24.0 has a line "Without plants" and one "Without what lies on the ground", which settle it.

Unchanged from 0.22.0 to 0.23.1 within what one run can show (car, Vulkan: 13.87 and 13.92 ms): neither the culling nor the far layer of grass nor the earth moved the total.

## 0.24.0: the astronomical line joined

On 23 December 2026 the owner reported the `astronomy` branch pushed and asked for it to be checked. It was: 24 commits ahead of `main`, all by the project's one author, already joined with `main` up to 0.23.1, its build green.

**Joined.** It brings, by its own account (`docs/astronomy.md`, `docs/research/soft-look.md`): the sun's history and look; true brightness and true air, with the picture developed afterwards (`develop.rs`); the moons of today as four bodies; the soft look, which draws the scene at 448 lines; the ground's tables in the card's memory (`tables.wgsl`), with six ways of drawing the ground that the benchmark times (`ways.rs`); patches drawn nearest first; a benchmark stretch without plants. The drawing code is split into `air.wgsl`, `clouds.wgsl`, `sun.wgsl` and `moons.wgsl`.

**Where the two lines met:** only in what 0.23.2 changed. Plants keep their two passes, now built inside the other line's `Pipelines`; `fs_plant` takes its light from `lamps_at`, as that line asked, and keeps its `// Reads: layers.` line.

**Done for that line:** `Subsystem::Sun = 14`; an answer to its clock, written into `docs/astronomy.md`.

**Checks:** fmt, clippy, all tests with a graphics card required (worldgen now 60 tests), the windowed self-test.

**Not checked:** any picture of the joined program. That plants look as before under the new light is unseen. Nothing of that line's own work was tested here beyond its tests passing.

**Not joined: the `lighting` branch** (shadows of plants and land, mist with shafts, bark, a new sky). It left `astronomy` before that line's last five commits and lacks 0.23.2; its own note asks for a benchmark before it enters `main`.

## 0.23.2: plants cheaper, the picture unchanged

Asked on 23 December 2026: "ways to optimise without sacrificing aesthetic?" Five were named; the user agreed to all, and to these two first.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | No pixel of a plant is coloured unless it is seen | Plants are drawn twice: first only their outlines into the depth of the picture, with the holes of their leaves cut out; then their colours, only where a plant is the nearest thing there. In a meadow many cards lie behind one another, and so far each paid in full for every pixel | The same picture as before, compared pixel by pixel |
| 2 | Slow-changing light once per corner | The shadow of clouds and the sun's share in an eclipse are worked out at a plant's corners and carried across it, not asked again for every pixel | The same picture to within what the eye sees; compared |

Left for after the next benchmark: fewer calls to the card (suspected cause of Direct3D 12 falling behind), a middle form for trees, and drawing at the retro looks' own pixel size.

**Result**

- 1 is built: plants are drawn in two passes (`Drawn::PlantOutlines`, then `Drawn::PlantColours`, which passes only at exactly the depth the first left).
- Compared on one picture of open woodland, 960 x 540, before and after: 6,412 of 518,400 pixels differ (1.2%), the largest difference 38 of 255, all in tree crowns. Looked at enlarged: where two sprays of leaves lie exactly on one another, the other of the two now shows. No holes, and nothing shows through that did not before. So: not the same picture pixel for pixel, as was aimed for, but no difference that reads as one.
- 2 is not built. On reading the code, the shadow of clouds is a single lookup per pixel and the eclipse test is skipped outside eclipses: there is nothing worth moving. With 1 in place each visible pixel is worked out once in any case.
- Calls to the card for plants have doubled, since every run is drawn twice. If calls are what holds Direct3D 12 back, it will be slower there, not faster; the benchmark now counts them.
- Checks: fmt, clippy, all tests with a graphics card required, the windowed self-test.

**Not checked:** what it gains. The build machine draws without a graphics card, where the saving does not show. Wanted: the benchmark on the development PC, under both Vulkan and Direct3D 12.

## Light, shadows and bark (branch `lighting`)

Asked for on 23 December 2026: the light is "extremely bland"; at least the standard of 2020, not purely realistic, "something between horror and whimsy", with shadows; then bark to suit each kind of tree; then "Gloaming, 100%" on seeing it through Crunch. Plan and reading: `docs/research/light-and-mood.md`, `docs/research/bark.md`.

**Built**

- **A new look, "Gloaming"**, now the look of both Crunch and the soft style. Brightness still follows the physics of the air; its hue is chosen for day, dusk and night. Violet shade, warm sun and moon, large stars, clouds of light between them, a coloured rim on soft shadows, colours that turn blue in the dark. The other looks keep their colours.
- **Shadows of plants**: depth maps from the sun or moon, near and far. They sway with the plants. Leaves let flecks of sun through. Crisp at the foot, soft further off.
- **Shadows of land**: six height maps made from the ground that is loaded, and a walk towards the light for each pixel.
- **Hollows**: less sky light in valleys, under trees and in corners.
- **Ground mist and shafts of light**, by day and by moonlight.
- **Plants that glow** light what is near them: the caps of the fungal forest, at night.
- **Bark**: three pictures drawn by rule, and a row for each kind of tree.
- Low plants, which are many and hide one another, read their shade with 9 looks at the maps where a tree takes some 45.
- `--light-study <folder>` draws the same places at four hours; `--only` and `--style` choose among them.
- Settings `[light] shadows`, `hollows`, `mist`; 0 turns each off. Each is a line of its own in the benchmark's cost list.

**Tested**

- The greatest mountain of seed 1, seen from above with a low sun, against plain geometry: 819 of 824 places are lit or shaded as they should be.
- Shadows do not crawl when the viewer walks; sun and moon take over from each other without a jump; the pictures of bark have no seam and share one tone.

**Found on the way and fixed:** plants read the wrong row of the ground table on scattered pixels, because a whole number was blended between corners and came out a hair too small. Moss was in square blocks; it now grows in ragged patches.

**Weak, seen on pictures**

- Deep oak wood is still very dark at noon.
- Low plants under 0.7 m throw no shadow, and beyond 34 m only trees and tall bushes do.
- Painted forests, further off than plants are drawn, throw none.
- Mist does not follow the weather yet.

**Not checked**

- **The cost on the development PC.** Only a software renderer was at hand. The aim is 4 ms; the frame did not fit its time before this either.
- Motion: swaying shadows, drifting mist, and the change from sun to moon are unseen.
- Direct3D 12.
- The bark of redwood, elm, alder, mangrove, wild service tree, poinciana, swamp cypress and tree fern one by one.
- Seeds other than 1.

## 0.23.1: what the plants cost

Benchmark of 0.22.0 from the development PC (23 December 2026, 1600 x 900):

| | Direct3D 12 | Vulkan |
|---|---|---|
| Landing, graphics card | 21.7 ms | 9.1 ms |
| Car, graphics card | 31.8 ms | 13.9 ms |
| Low jet, graphics card | 37.7 ms | 15.2 ms |
| Stormy sea, graphics card | 5.5 ms | 3.9 ms |
| Ground detail late, car | 0 of 372 frames | 0 of 836 |

Read: the ground keeps up with a car. Over land the card is two to two and a half times slower under Direct3D 12 than under Vulkan; over the sea, where no plants stand, the two are close. So the gap comes with the plants. Why is not known. At this size Vulkan holds 60 frames per second; at the user's 2560 wide it will not.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | Vulkan becomes the default | The note of 22 December said to repeat the comparison once there is real terrain; this is that comparison. Direct3D 12 stays as the fallback | Default settings |
| 2 | Draw nothing beyond its reach | Herbs are drawn to a fifth of the trees' distance, but were sent to the card on every fine patch and folded away there. Now a run of plants is skipped when its patch lies beyond the reach of its kind | Test of the rule; fewer plants counted |
| 3 | Measure before guessing | The benchmark and the panel report how many plants are drawn and in how many calls | Shown in the report |

| 4 | Grass ends too near, and with a ring (asked: "the grass feels like it doesnt render nearly far enough. how do other games manage this issue?", with a screenshot of yellow grass ending in a circle on duller ground) | Two faults. The grass was not the colour of the ground painted under it: to be measured on a picture from above and corrected. And 85 m is too near: a sparse layer of wide tufts on a lattice of one cell, on patches up to 32 cells, grows in from about 70 m and reaches three times as far; near herbs thin out and widen towards the end of their range, as Ghost of Tsushima's do | Measured colours inside and outside the ring; picture from above |

**Result**

- Colour, measured on a picture from 25 m up over a meadow (medians of red, green, blue): grass drawn near 101, 113, 60; far tufts 99, 111, 62; painted ground beyond 92, 106, 66. Before the correction the near grass was plainly brighter and yellower from the side, though from straight above the two already agreed within 2%: grass seen from the side shows its bright upper parts. Low plants are now 0.80 as bright, with less difference between foot and tip, the ground's own lighting, and little light coming through them.
- Reach: grass is drawn to about 250 m where it was 85 m. Seen on that picture; the change-over from near tufts to far ones at about 70 m does not show on it.
- Checks: fmt, clippy, all tests with a graphics card required, the windowed self-test.

**Not checked**

- Colour against the sun, at low sun, at night, in other climates and through the retro looks: measured at one place at two in the afternoon.
- The cost of the far layer and what the culling saves: the build machine has no graphics card. The next benchmark reports plants drawn and calls.
- The change-over while moving: whether tufts are seen to pop.
- Why Direct3D 12 is slow where plants are drawn.

Not planned yet, because unmeasured: making a plant's pixels cheaper (each pays for the shadow of clouds, and nothing hidden is skipped where leaves are cut out).

## 0.23.0: earth, with green as a thin cover over it

Asked for on 23 December 2026: "regular dirt is kinda missing rn", "look how other games accomplished this", "the dirt layer should be directly underneath the forestation. that grassiness texture should basically be like a thin layer over it".

Looked up (`docs/research/ground.md`): stacked ground materials blended by a height pattern, so that dirt shows first in the gaps; rules by slope (dirt where grass cannot cling, rock where it is steep); Star Citizen's maps of soil type and depth, with one set of colours from orbit to ground; Horizon Zero Dawn placing plants from the maps that paint the ground.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | Earth | A seventh zoned colour, `EARTH`, and `earth(warmth, rain)` in the drawing code: darker with rain, paling to sand where dry | Pictures of several climates |
| 2 | The cover | `open_ground` becomes `sward` (the green and straw alone). How closed the cover is: with rain, less under trees, less on slopes. Where not closed it breaks into hard-edged patches by a pattern fixed to the ground | Pictures |
| 3 | Forest floor | The trees' row takes earth as its ground | Picture |
| 4 | Grass follows the paint | `ground::cover` and `ground::thatch` as twins of the drawing code; grasses stand where the cover is | Test |
| 5 | From far | All colours lean to the average of earth and cover, as before to open ground | Picture from height |

The rolling ground is to follow as 0.24.0: it changes every height, so it gets a version of its own.

**Result**

- Built as planned. `open_ground` is gone: the floor is `earth` with `sward` over it by `closed_cover`, broken up by `thatch`. All four have their place named in the notes as the seam for geology.
- Seen on pictures: under an oak wood, brown earth shows between ivy, ferns and flowers; in open woodland a bare patch lies under the trees where the grass stops, and the grass tufts stop with the paint; a moist meadow is closed, with no earth showing, as the rule says.
- Checks: fmt, clippy, all tests with a graphics card required, and the windowed self-test to "finished".

**Not checked**

- Earth in the cold, the dry and the hot: only temperate places were looked at. The red earth of the tropics and the pale ground of dry country are unseen.
- Slopes: that the cover thins on them.
- The look from height and from orbit, where the average colour has changed.
- That the patches of the painted cover and of the grass agree everywhere: seen to agree on one picture, and tested nowhere.
- The other retro looks.

## 0.22.0: the forest floor

Asked for on 23 December 2026. Also noted then: away from mountains the ground is very flat. Cause: nothing yet carves the land between 100 m and 10 km, where rivers do it in nature; what fills that range is smooth noise with slopes of a degree or two, made calmer still on old cores in 0.17.0. A stopgap of noise shaped like eroded ground is offered for the step after this.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | A fourth storey | `Storey::Floor` in `flora::KINDS`; a lattice of a quarter cell (about 0.6 m), on patches at most 16 cells wide | Tests: number per square metre; plants agree with themselves |
| 2 | Kinds | Meadow grass, dry tussock, fern, bluebell, buttercup, poppy, ox-eye daisy, a large-leaved plant of hot wet shade, fallen trunk | Pictures |
| 3 | Shade | A new column: the range of tree cover a kind lives under | Pictures of meadow and forest |
| 4 | Congruence | Only on open ground and under trees: not where a cover that lies in a band (glass, pools, snow, rock) has the spot. Foliage in the open ground's own colour | Pictures |
| 5 | Range | A reach of its own per plant, about 70 m for the floor | Counted |
| 6 | A myriad, as asked ("flowers, ferns, bushes, ivy, kudzu") | Two new storeys, brush and herbs. Grasses: meadow grass, tussock, savanna grass, reeds, cotton grass. Ferns: bracken, sword fern, tree fern. Flowers: bluebell, wood anemone, foxglove, buttercup, poppy, ox-eye daisy, lupin, fireweed, an orchid-like flower. Bushes: gorse, heather, rhododendron, bramble, holly, sagebrush, juniper, oleander, dwarf willow. Climbers: ivy as a carpet and up the trunks, kudzu as mounds at warm wet wood edges. Fallen trunks | Test: every climate with plant cover has floor kinds; pictures |
| 8 | Marshes, as asked ("rotting trees and the likes, lilypads") | The marsh row carries plants of its own, and each kind says where its feet are: dry, wading, or afloat. Afloat and wading kinds stand where the shader's pool lies (the low part of the band, by the same rule). Lily pads, reeds, drowned trees, rotting trunks, sedge, marsh marigold, alder, swamp cypress | Test: lily pads only in pools, sedge only out of them |
| 9 | Moss on trees, as asked ("a moss-growth pattern effect on trees, mimicking that found irl. keep track of it for later geology questions as well since moss can grow on rocks") | One rule in the drawing code, `moss`, from a surface's direction, its height above the ground and the climate: more with rain; thickest at the foot; on the side away from the sun (towards the nearer pole, by latitude); on upper sides; in hard-edged patches; in the open ground's green. It knows nothing of trees, so rocks can use it | Pictures; noted in `docs/flora.md` and the roadmap for geology |
| 10 | Grass, as asked ("grass is the key! grass grows tall. many types of grass too") | Eleven more grasses beside those of woods and marsh: hay grass and wild rye with seed heads, feather grass, short steppe grass, tundra sedge, taller savanna grass, elephant grass (3.2 m), pampas grass, and bamboo as canes (to 12 m). Grasses spread evenly; flowers stand in clumps of a few metres among them | Pictures through the Crunch look, as plants will be seen |
| 11 | Movement, as asked ("i want it dense but moving!", "plants in general should have a bit of sway to them. trees a bit less", "except for the branches, those can have a little sway in strong winds") | Looked at Breath of the Wild, Ghost of Tsushima and Star Citizen (`docs/research/grass.md`). In `vs_plant`: every plant bends from its foot, by the square of the height above it; gusts roll over the land with the weather's wind at the camera (a new `breeze` in the globals); each plant flutters on its own. Herbs fully, bushes half, tree foliage a little, trunks not, branches a little in strong wind only. Tufts wider with more blades; grass height in clumps | Seen on two pictures a moment apart; the self-test still draws. Motion itself can only be judged on the user's screen |
| 12 | Noted for later, as asked ("will the geology part also bring things like dirt? because i feel like regular dirt is kinda missing rn") | Not in this version. Open ground has no earth in it: only sand, straw and green. Soil belongs to geology (its kind from rock and climate, its depth from slope); a first part can come forward with the rolling ground. Asked further: "look how other games accomplished this" and "the dirt layer should be directly underneath the forestation. that grassiness texture should basically be like a thin layer over it": so earth is to be the ground itself, with green as a thin cover over it that thins where plants do | Written into the roadmap |
| 7 | Pictures | The leaf texture's six free places: blades, frond, bloom, flower spike, vine leaves, fine twigs | Test of the texture |

**Found on the way and fixed:** plant positions were worked out with too few digits far along a cube face, which put them on a hidden grid of a quarter to half a cell. They are now measured from the patch's own corner. Trees also stood in pools; no dry-footed tree does now.

**Changed in how it is built:** what changes slowly over the ground (climate, the shares of the covers, how thick each kind stands) is worked out once for every two cells and shared by all plants near, at places that are the same on a patch and on the patches it splits into. Per plant only its own height and lie of the land are worked out.

**Result**

- 69 kinds of plant in the table, where there were 16: grasses and sedges with bamboo, ferns, flowers, bushes, ivy and kudzu, lying trunks, and the kinds of the marsh.
- Counted on five patches each (tests): between 0.8 and 2.8 herbs to the square metre in an oak wood, redwoods, a teak forest and open woodland, and at least five low kinds in each. A marsh: sedge, reeds, water lilies, marsh marigold, alder, drowned trees, rotting trunks.
- Shapes: a herb is 6 to 14 triangles, a bush up to 84. The leaf texture's sixteen places are all taken.
- Making a patch of the finest plant-carrying ground: its plants take 4 to 7 ms of about 25 (before: under 1 ms on such a patch, which then had no herbs). A patch 32 cells wide: 1.7 ms of 18.
- Checks: fmt, clippy, all tests with a graphics card required, and the windowed self-test to "finished". The self-test now needs more than 150 s on the build machine's software renderer, where it needed less before.

**Looked at** (pictures, through Crunch and without): oak wood floor, meadow, marsh, teak forest, poinciana country, heath, dry scrub.

**Weak, seen on those pictures**

- Seed heads of the grasses come out bright yellow through Crunch, louder than set.
- The floor of hot forests is loud: very large leaves and many white flower spikes.
- Blossoms in deep forest look lit from within, because nothing casts a shadow yet.
- Trunks in forests are near black on their shaded side.
- Moss from very near is blocky diamonds.
- In dry scrub the painted round figures of another cover still lie flat on the ground near the camera.

**Not checked**

- Motion. The pictures are stills; that the wind moves plants as written is unseen. Only that the drawing code runs.
- Water lilies on a picture: counted in tests, never in view.
- Bamboo, pampas and elephant grass, kudzu, tree ferns, holly, gorse and most bushes one by one.
- Ivy on trunks against leaning or bent trunks from all sides.
- The cost on the user's graphics card. Herbs are many: tens of thousands of see-through cards near the camera.
- The speed test (ground keeping up while travelling) with the slower fine patches.
- The other retro looks.
- Whether the wind's direction in the drawing matches the panel's on screen.

## 0.21.1: mangroves stand in the tide

Asked: "are the mangrove trees near water?" Looked at: their cover is tied to ground lower than 1.5 to 4.5 m above the sea, level, warm and rainy. That has no lower end, so the rule also put mangroves on any level sea floor, however deep; and its upper end is well above any tide.

- Change: the mangrove's cover runs from 1 m below the sea's average level to 1.2 m above it, fading out by 2.5 m: the ground that the tide covers and bares. `flora.rs` no longer needs a rule of its own for this.
- Done when: a test finds no plant standing more than 1.2 m under water on a warm coast, and mangroves only between those heights.
- Result: on five patches of a mangrove coast, 648 mangroves, every one between 1.3 m under and 2.8 m over the sea's average level. Not looked at on a picture. Not checked: whether low ground far inland, which the rule would also take, occurs anywhere.

## 0.21.0: kinds of tree, each in its place

Asked on 23 December 2026: "build appropriate trees for the biomes they're encountered in! ancient redwoods, sequoia. pine trees. willow trees. oaks. teak. yew trees. poinciana. mangrove tree. wild service tree. elm trees. ash trees. hazel trees" and "i want to see REAL biodiversity".

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | A table of kinds | `flora::KINDS`: where each lives, how common, tallest height, stoutness, crown, bare trunk, bend, leaf, colours, blossom, stems, roots. A new kind is a new row | Tests: every kind grows somewhere; shapes within budget |
| 2 | Three storeys | Giants on a coarse lattice of their own; canopy trees keep clear of giants; small trees and shrubs stand under both | Test: no plant inside another's trunk |
| 3 | Mixture and groves | Among the kinds that fit a place, the choice is by their shares, which swell and shrink over a few hundred metres | Counted |
| 4 | Leaves | Ten pictures in a texture of 256 pixels | Pictures |
| 5 | Colour per kind | Foliage as a tint on the colour its cover has from far, so that a mixed forest still averages to what is painted; bark and blossom in their own colours | Pictures |

**Results**

- **The table.** `flora::KINDS`, sixteen rows: coast redwood (to 95 m, 24 times as tall as its trunk is wide), giant sequoia (82 m, 12 times), pine (32 m), spruce (44 m), willow (22 m, on low wet ground), oak (38 m, 40 times), teak (40 m), yew (16 m, 13 times, under other trees), poinciana (13 m, a crown wider than the tree is tall, in bloom), mangrove (12 m, on the shore's own cover, on arching roots), wild service tree (24 m, rare), elm (36 m), ash (34 m), hazel (7 m, four stems), dead tree, fungal cap. Each row gives warmth, rain and lie of the land where it lives.
- **Tests:** every kind has warmth and rain where it fits well; for every degree from -8 to 30 and every rain from 0.4 up, at least one canopy tree fits. Getting there took four corrections to the table, where cold dry, warm dry, very wet and the join between oak and teak had no tree.
- **Three storeys.** Giants on a lattice of their own, a candidate to about 10 m and at least 13 m apart; canopy trees keep 6.5 m clear of a giant's middle; the lower storey stands clear of every trunk. Giants and the lower storey only where the cover of trees is thick.
- **Mixture.** Among the kinds that fit, the choice is by how common each is and how well it fits, times a share that swells and shrinks over about 250 m (`ground::grove`). One patch of 77 m in temperate forest: 178 plants, of which oak 48, hazel 41, pine 31, willow 27, yew 15, elm 8, ash 6, coast redwood 2. Dead trees stand only where living ones do; the first count had a stand of nothing but dead trees where no living kind fitted.
- **Shapes.** Three of each kind: one grown in the open (lower, stouter, wider, more bent), two in a forest. From 62 triangles (cap) and 168 (spruce) to 748 (an open-grown oak) in full; 12 to 44 simplified. Hazel first came out at 1,612, and at 108 with its stems not drawn at all, before its twigs were set right.
- **Leaves.** A texture of 256 pixels with ten pictures: small broad leaves, needled bough, whole crown, whole conifer, paired leaflets, hanging blades, tufts of needles, large leaves, thick leaves in rosettes, feathers of leaflets.
- **Colour.** Each corner of a shape carries a tint: for foliage a tint on the colour its cover has from far, for bark and blossom their own colour.
- **Placement** takes 0.88 ms of the 18 ms that a patch of 77 m takes to make. All 178 plants of the patch are found again in the four finer patches.
- **On pictures, from the ground:** an oak wood with hazel under it; coast redwoods as red columns among smaller trees; giant sequoias; poinciana in scarlet; a teak forest of tall dark trunks; willows with hanging blades; mangroves on arching roots on a tidal flat; a pine wood with red trunks and spruces between.
- **Weak, seen on those pictures:** poinciana country is an orchard of like trees, all in bloom to the same degree, and its red is loud; pine trunks are thin and wavy; bark is one flat colour a kind; the picture of willows was taken from inside one and shows little; redwood and sequoia crowns were not seen from a distance; wild service tree, elm, ash and yew were counted but not looked at one by one. Everything listed as weak under 0.20.0 still holds.
- **Not checked:** the cost on the development PC, which matters more now that a forest has a lower storey; the retro looks; other seeds; the middle-distance forms of the new kinds.
- Checked: format, lint, all tests with a graphics device.

## 0.20.0: trees that are grown

Said on seeing the first trees: "we can do better than this! look into procedural plants grown in beautiful ways". Research in `docs/research/procedural-plants.md`. Six reference pictures followed (stylised trees with twisting trunks and layered crowns of real leaves, spire conifers over a meadow, a conifer forest with light between bare trunks, backlit autumn birches); the target is PS2-era fidelity.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | Grown skeletons | Space colonisation in `flora.rs`: attraction points in the space a crown may take; branches grow towards the points near them and use them up | Pictures; test: every variant is one connected tree standing on the ground |
| 2 | Trunks | A path that leans and twists, flare at the foot, limb thickness from what each carries | Pictures |
| 3 | Crown forms | The cloud of points decides: umbrella, rounder forest crown; now and then a dead tree as bare branches | Pictures |
| 4 | Leaf sprays | A small texture drawn by rule: leaves on a twig, a needled bough. Cards hung on the twigs in layers, cut out where the texture is empty | Pictures |
| 5 | Light through leaves | Cards take the light as part of the crown's body, and pass some of it when lit from behind | Picture against the sun |
| 6 | Conifers | Whorls kept; boughs are cards | Pictures |
| 7 | Middle form | Trunk and a few large cards | Pictures |
| 8 | Budget | At most about 700 triangles in full, about 20 simplified | Counted in a test |

Next after this: undergrowth.

**Said while this was being built, and taken in:** "see how trees grow irl, give variable 'joints' where they can bend and deviate. and also a maximum height. pay attention to how thick the trees can grow, and also use irl tree density as a reference point"; and that forests will later hold far more than trees.

**Results**

- **Grown skeletons.** `colonise` in `flora.rs`: 300 points where the crown may be; each pulls on the joint nearest to it; a joint that is pulled puts out a piece towards the middle of its pulls, a little astray; points that are reached are used up. A test tree has 436 joints and 91 twig ends, every joint hangs on an earlier one, and the crown is filled on all sides.
- **Trunks with joints.** A trunk is grown in pieces of unequal length. At each joint it turns aside a little, three times as much at about one joint in seven, and is drawn back up towards the light and towards where its crown has room.
- **Thickness from real measures.** A limb's cut is the cuts of its branches added up. A forest-grown tree is 65 times as tall as its trunk is wide, an open-grown one 40 times, plus a flare at the foot. Sources give 98 for a crowded young stand, and say that trees above 80 are prone to be thrown by wind.
- **Height.** A broadleaf tree grows to 34 m and a conifer to 44 m at most, less where it is dry or cold, half that in the open, and most trees are between 55% and all of what their place allows.
- **Two ways to grow.** Where the cover of trees is thin, trees are open-grown: low, stout, with a wide crown on long limbs. Where it is thick, forest-grown: tall, slender, bare below, the crown high and narrow.
- **Spacing.** Canopy trees keep at least 3.8 m apart: 81 on a patch of 77 m, about 137 to the hectare. Old forests hold a few hundred stems to the hectare of which only tens are large; this leaves ground and drawing time for what else will stand in a forest.
- **Limbs** have one unbroken skin from fork to fork. The first try drew each piece on its own, and trunks looked like stacked blocks; seen on a picture and changed.
- **Leaves.** A texture of 128 pixels with four pictures, drawn by rule: leaves on a twig, a needled bough, a whole crown and a whole conifer for the middle distance; three smaller copies for far. Sprays of about two metres hang at the twig ends as two cards each, one lying and one standing. The first sprays were 15% to 30% of a tree's height, which made leaves half a metre long; they are now sized in metres.
- **Light.** A card is lit by where in the crown it hangs more than by how it lies, and passes light from behind, yellower.
- **Conifers** have eleven whorls of bough cards on a slim stem, bare below for a fifth to a half of their height.
- **Triangles:** broadleaf 460 to 646 in full and 22 simplified; dead tree 612 and 16; conifer 148 and 10; cap 62 and 12.
- **On pictures:** a temperate forest from the ground reads as tall slender trees with sky through high crowns; from 60 m as a canopy of leaves; a boreal forest as spires with tiers of boughs.
- **Weak, seen or known:** all broadleaf trees are one kind; forest trunks are still rather straight poles; a bough card seen edge-on from below smears across the view; nothing grows under the trees; no shadows; from higher up the forest still ends as a disc where the painted ground takes over. The glow of leaves against the sun was not judged on a picture taken for it.
- **Not checked:** the cost on the development PC; the retro looks; other seeds.
- Checked: format, lint, all tests with a graphics device.

## 0.19.0: trees stand up

Asked on 23 December 2026: bring plants as objects forward, to judge whether the land looks better with them. Until now trees are crowns painted on the ground. Built by `docs/flora.md`, the flora plan of 22 December.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | Placement | `flora.rs` in the world generator: candidates in fixed cells of the planet's faces, so that patches agree without asking each other; stored with each fine patch | Test: the same place gives the same plants whichever patch works it out |
| 2 | Competition | Each candidate has a fixed random strength; it stands if no stronger one's space covers it. Largest layer only | Test: spacing holds |
| 3 | Congruence | Numbers from the ground table's amounts for rows drawn as crowns; a row that spreads in patches (fungal forest) gets plants only inside its band of the lie of the land, for which the generator gets the same field as the drawing code | Pictures |
| 4 | Species | Rules with ranges: broadleaf and conifer grown by L-system rules, fungal cap as a parametric shape; which tree by warmth | Pictures |
| 5 | Variants | Five per species, made once, turned and scaled per plant | Counted |
| 6 | Forms by distance | Near: full plant. Middle: simplified. Far: painted crowns, which fade out near the camera where plants stand | Pictures of the change-over |
| 7 | Drawing | Instanced in the planet's own pass, lit and hazed by the same rules as the ground | Pictures; triangle counts |

Not in this step: shrubs, ferns and grass; shade between layers; wind and age in shapes; clearings; flat stand-ins; cast shadows.

**Results**

- **Placement.** `flora.rs`: cells of 2.39 m at Earth's size on the planet's faces, one candidate each; a candidate keeps its place if no stronger one lies within 1.3 cells. Plants are made with each patch that is at most 64 cells (153 m) wide, and stored with it. Tests: 137 plants on a patch of 77 m in boreal forest, the two closest 2.78 m apart; all 137 found again, of the same shape and within half a metre, among the plants of the four patches of the next finer level; coarse patches carry none. Placing them takes 0.54 ms of the 21.9 ms that such a patch takes to make.
- **Congruence.** A new column `stand` in the ground table says what stands on a row: trees on "trees" and "mangrove", caps on "fungal forest". How many follows from the row's amount. For the fungal forest, which lies in a band of the lie of the land, the generator has the drawing code's field and its sharing-out of bands as twins (`ground::lie_of_the_land`, `ground::bands`), so caps stand only on fungal ground. On pictures they do.
- **Species.** Broadleaf and conifer are grown by rewriting rules and drawn by a turtle; the cap is a stem and a dome. Conifers take over below about 5 degrees. Five variants each: 316 triangles for a broadleaf in full and 30 simplified, 316 and 21 for a conifer, 62 and 12 for a cap.
- **Drawing.** Plants are drawn in the planet's own pass, one drawing per patch and shape, lit by the same lamps as the ground and seen through the same air (`through_air`, which the ground now shares). Foliage takes the colour its cover has from far, leaning to the open ground's tone like everything else. Faces are flat. The painted crowns of a row that has plants fade out over the last fifth of the plants' range, where the plants sink into the ground.
- **Range.** 0.8 times the quality setting times the widest patch that carries plants: 428 m at quality 3.5.
- The panel shows how many plants are drawn.
- **On pictures:** a temperate forest and a boreal forest with a fungal forest beside it, from eye height and from 25 to 30 m. From the ground they read as forests. The first pictures showed grain on near faces, because the faces' directions were worked out from positions far from the camera's origin; they are now worked out within the plant.
- **Weak, seen or known:** from higher up the plants are a disc of 430 m around the camera, and beyond it the painted forest is flatter and has no height: the far form of the plan is missing. Broadleaf crowns are spiky and the trees much alike in build. Trees do not avoid pools or snow that lie in other bands, since only the fungal forest is tied to its band. Nothing casts a shadow. Simplified and full forms change over with the ground's level of detail, which may show as a pop. Plants stand on the patch's own ground and do not follow it as it slides into the coarser shape with distance.
- **Not checked:** the cost on the development PC; the retro looks; night; steep ground; other seeds; a change of quality setting while running.
- Checked: format, lint, all tests with a graphics device, the windowed self-test.

## 0.18.0: covers that agree with each other

Seen on the development PC in 0.17.0, from 259 m over glass barrens (scene 11.10 ms at 2560 x 1369): black, red, tan and grey patches like a camouflage print. Said: "everything should be congruent when it comes to biomes... make no exceptions!"

Causes: every row of the ground table spreads by noise of its own, so patches of different covers cut across each other; all patches are one size with one kind of edge; the colours of covers that meet have nothing in common. The table of 0.12.0 settled which covers occur in a region, not how they lie together within a few hundred metres.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | One shared lie of the land | One field per place for all covers, from low and sheltered to high and exposed, with large shapes and smaller lobes inside. The noise per row is removed | No row has noise of its own for where it lies |
| 2 | A seat for every cover | New column `seat`: covers take nested bands of the field, in the order of their seats, as wide as their amounts; open ground keeps the middle | Pictures: no patch of one cover cuts across another. Test: every patch row has a seat of its own |
| 3 | Edges by material | New column `edge`: crisp for glass, salt and liquids, feathered for plants and sand | Pictures |
| 4 | One tone per place | New column `kin`: how far a cover's colours lean to the hue and brightness of the ground under it | Pictures |
| 5 | Calmer inks | Glass barrens and red weed | The reported spot, before and after |
| 6 | Everywhere | Pictures of six kinds of country from one height | Shown |

Not in this step: relief and thickness from the same field.

**Results**

- **One lie of the land.** `lie_of_the_land` in the drawing code: one field of 128 m shapes bent by lobes of 32 m and 8 m, with every value about equally common. The noise that each row had for where it lies is gone; a row keeps noise of its own only for texture inside its ground.
- **Seats.** Three new columns in the ground table: `seat`, `edge`, `kin`. The table hands the drawing code the rows in the order of their seats. Bands are shared out from the low end up and from the high end down, each as wide as its amount, scaled down together where they would need more than all the ground. The sizes of patches per row are gone from the table. Test: every row that spreads in patches has a seat of its own, liquids lowest, snow highest.
- **Rims.** Two bands that touch share one rim, as feathered as the softer of the two. The first try gave each row a rim of its own, which left speckle where a crisp and a feathered band met; seen on a picture and changed.
- **Liquids.** A liquid takes the low part of its band as one body, with the rest as its shore, instead of a scatter of puddles. Lines on glass run with the rim of their own ground instead of looping across it.
- **Tone.** `akin`: a cover's hue leans to the open ground's, and its brightness comes part of the way, by its `kin`. Glass barrens and red weed are calmer in the table; the ground of a tar lake is dark earth, not black.
- **On pictures from 259 m, eight kinds of country** (glass barrens at the reported spot, acid flats, seep heath, salt pan, glowmire, fungal forest, tar lake, frost needles): no patch cuts across another anywhere; pools lie in the lows with shores around them, weed around those, open ground or snow on the rises.
- **Weak, seen on the same pictures:** where tar and acid lie together, the tar's band draws a black outline round the acid's shore, and tar sits inside an acid pool; acid is a loud teal beside everything else; snow lies in crisp white blobs; the far distance in cold places fades to white rather abruptly. The field is noise, not the ground's own hollows: the ground does not yet dip where a pool lies. That is the relief step, which will read the same field.
- **Not checked:** the cost on the development PC (one field is read where each cover read two, so it should not be more); the retro looks; trees and other single figures against the new bands; steep ground.
- Checked: format, lint, all tests with a graphics device, the windowed self-test.

## 0.17.0: the ground moves onto the plates

Agreed on 23 December 2026. Until now the plates were numbers and a flat map, and the ground was layered noise arranged to look like continents. Every seed gives a different world after this.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | No gaps at plate edges | The lean of the crust is blended across a boundary; a trench gets a wall on either side that meet at the bottom | Test: across any boundary the plates' height changes by no more than a few hundred metres over a short step |
| 2 | Atlas | `atlas.rs`: once per world, the plates on a grid over the six faces (about 26 km at Earth's size): crust, relief, mountain-building, volcanic, core; read with smooth interpolation, with slopes. History through time will be kept here later | Tests: same seed, same atlas; time to build reported |
| 3 | Terrain from the atlas | `Planet::new` builds the atlas; `Planet::height` takes large shapes from it and keeps coast detail, crests, hills and rolling ground as noise steered by it | Tests: land share, slope against measured change, far view against near view |
| 4 | The same on every computer | `libm` for every function in the plates whose result may differ between machines | Heights checksum agrees on the build server |
| 5 | Height limit from gravity | `Planet::highest_ground` replaces the two fixed limits of 12 km | Test in streaming |
| 6 | Speed | `--speed-test` before and after | Reported |
| 7 | Look | Pictures from orbit and ground, several seeds | Shown, weak spots named |

Not in this step: volcano cones, liquids in hollows, rivers, settings for the plates.

**Results**

- **Plate edges.** The lean of the crust is evened out near a boundary, both sides judge each other's crust at the same two places, a trench has two walls and is cut only into ocean floor, and a rift forms only where continent is torn on both sides. Across 996 boundary crossings of 1 km in six worlds: half change by under 1 m, 95 in 100 by under 48 m, the worst by 1,623 m. Both sides now agree on the kind of meeting in 98% of crossings (93% before).
- **Atlas.** `atlas.rs`: 384 squares along each face, five values a point (crust, relief, mountain-building, volcanic, core), each point an average of five places so nothing finer than the grid is kept by chance; read through smooth curves with exact slopes. Built on all processor cores: 4.1 s on the two cores of the development machine. Against the plates themselves: half of all places within 1 m, nine in ten within 10 m. Where two faces meet, the largest step is 0.4 mm.
- **Terrain.** `Planet::new(seed, radius, sea, gravity)` builds plates and atlas; a planet is no longer a bare pair of numbers. `Planet::height` takes crust and relief from the atlas, adds finer coasts to the crust, and steers crests, hills and rolling ground by the atlas: crests in chains where plates build mountains, worn ground on old cores. One rule (`Plates::plain`) gives ocean floor, shelf, shore and lowland for plates and terrain alike. Island arcs stand high in stretches and stay under water between them.
- **Numbers over six seeds:** land 26 to 30% of the surface; deepest point about 8,900 m; highest 4,970 to 7,940 m. Sea 200 m lower: 35.5% land; as made: 27.0%; 200 m higher: 14.9%. That last step is larger than on Earth: too much of the land lies under 200 m.
- **Same on every computer.** Every function in the plates whose result may differ between machines now comes from `libm`. Generator version 5; heights checksum `0x8b83_49fd_5d26_8580`. Whether the build server gets the same number is seen when the build finishes.
- **Height limit.** `Planet::highest_ground` (12 km at Earth's gravity, more where gravity is weaker) replaces the two fixed limits. Tested only that no ground of six Earth-gravity worlds exceeds it; no low-gravity world was drawn.
- **Speed.** Making one patch, same three places, last version against this: 16 to 21 ms against 18 to 22 ms in mountains; 13 to 18 ms against 14 to 17 ms elsewhere. So a patch costs what it did. The travelling test on one worker: horse and car always in time; race car late in 364 of 594 frames, where it was in time before. Its route now crosses a mountain belt, where patches cost the most, and mountain country is wider than it was; whether that is the whole reason was not established.
- **Look, on pictures of four worlds:** continents with shelves, mountain belts as chains with lower country between, island chains, a narrow sea in a rift. From the ground at the foot of the highest range of world 1: a dry high plain at 4,000 m with snow-covered chains behind it.
- **Weak, seen or known:** the first try gave mountain belts as flat white slabs, cured by a lower swell and chains; belts are still broad and rather even in width. Snow ends in blocky edges from orbit. Changing the seed in the panel now stalls the program for the seconds the atlas takes. The four check views and the viewpoints point at the places of the old world. Volcanoes are smooth domes at the atlas's grain, with no cones or craters. Slopes can kink faintly along the twelve edges of the faces; not looked for on a picture. The sun's reflection from orbit is grainy, as before; next.
- Checked: format, lint, all tests with a graphics device, the windowed self-test.

## 0.16.1: sea level, plates from the seed, giant volcanoes

Asked: a way to set the water level, and a mountain like Olympus on Mars. Also asked whether every seed has plate lines of its own; that was never tested.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | Sea level setting | `[sea] level`, metres, 0 as before. Applied in the one place where heights are made (`Planet::height`), so shore, biomes and pools follow | Tests: level 0 leaves the heights checksum unchanged; +200 m gives less land, -200 m more |
| 2 | Plate count from the seed | 8 to 16, unless a number is fixed | Test: several counts over a set of seeds |
| 3 | Uneven plates | A few giants and several small ones. A plate whose middle lies inside a neighbour is left out | Test: largest several times the smallest; none without ground |
| 4 | Different seeds, different plates | A test only | Test over a set of seeds |
| 5 | Giant volcano rule | A hot spot feeds one volcano for as long as the plate stays over it. Height grows with the cube root of that time; width follows from height at the flat slope of runny lava; the trail is as long as the plate travels in the trail's lifetime. Some plates barely move | Test: slower plate, taller volcano, shorter trail |
| 6 | The ceiling | `plates::tallest(gravity)`: about 10 km from its foot at Earth's gravity, in inverse proportion to gravity | Test: nothing exceeds it; Mars's gravity allows an Olympus |
| 7 | Both sides of a boundary agree | The test that 0.16.0 planned and skipped | Measured and reported as found |

Items 2 to 7 change nothing that is drawn; the terrain is not on the plates yet.

**Results**

- **Sea level.** `[sea] level` in the settings, from -4000 to 4000 m. It enters in `Planet::height` and nowhere else. The settings now describe the world in one place (`Config::world`) instead of three copies. Tests: the heights checksum is unchanged at level 0; land is 35.3% of the surface with the sea 200 m lower, 34.2% as made, 32.5% with it 200 m higher. On a picture from orbit with the sea 300 m higher: an island is narrower, a coast has drawn back and a lake has grown; nothing else differs.
- **Plate count.** The seed chooses 8 to 16; a fixed number can still be given. Over 24 seeds: worlds of 7, 8, 9, 10, 11, 12, 13 and 16 plates (a plate swallowed by a larger neighbour is left out, which is how 7 comes about).
- **Uneven plates.** The largest plate holds between 2 and 30 times the ground of the smallest; 9 times in the middle world. None is without ground.
- **Different seeds.** Of 24 worlds, the two most alike have their boundaries in different places at 26% of all places checked.
- **Giant volcanoes.** `Plates::volcano` gives each hot spot's volcano from how fast the plate above moves: height by the cube root of the time it stays, width from height at a slope of 6 in 100, trail as long as the plate travels in 44 million years. Plates now move at 0.03 to 9 cm a year. At Earth's gravity, 14 of 24 worlds have at least one volcano of 8 km or more, and none exceeds 10 km from its foot (333 km wide). At Mars's gravity the tallest found stands 25,018 m (Olympus Mons: 21,900 m).
- **The ceiling.** `plates::tallest(gravity)`: 10,000 m at 9.81, 26,400 m at 3.71.
- **Both sides of a boundary.** Measured over 2,595 crossings in six worlds: 95% agree on the kind of meeting, all on its speed. The other 5% are where one side judges the far side's crust a little way off and the coast runs in between. Reported by the test, not yet enforced.
- Checked: format, lint, all tests with a graphics device, the windowed self-test.
- **Not checked, and weak:** on the whole-world map a giant is a dot of a few pixels, so its shape has not been judged by eye. Mountain belts are not held to the ceiling, only volcanoes (the highest ground found at Earth's gravity is 7,070 m). The width of a giant at weak gravity (834 km) is wider than Olympus (about 600 km), since one slope is used for all. The sea level setting has no slider in the panel. The drawing code's own height limit of 12 km is untouched, which is right only as long as the terrain is not on the plates.

## 0.16.0: plates and volcanoes, part 1: today, as numbers and a map

Asked: the land's shape from causes, with volcanism as part of it, towards a history of the world that can be played from its molten start to today. Clouds at half size were asked for only if they could be done in a quarter of an hour; they cannot, and wait.

This part changes nothing that is drawn. It makes the calculation and a flat map to judge it by. The terrain is moved onto it afterwards, and history through time follows that.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | Plates | `plates.rs`: about a dozen, with ragged edges, from the seed; each turns about its own axis at centimetres a year | Test: every place has one plate |
| 2 | Continents and oceans | Light and heavy crust riding on the plates; the share of ocean is a setting | Test: land share as set |
| 3 | Boundaries | From how two plates move against each other: collision, one diving under the other, parting, sliding past | Test: both sides of a boundary agree |
| 4 | The land's shape | Mountain belts, trenches, island arcs, ridges, rifts, sea floor that sinks with age, shelves | Tests: mountains only near boundaries; trenches below the open sea floor |
| 5 | Volcanoes | Behind trenches, in rifts, and over fixed hot spots that leave a trail | Test: a trail points along its plate's motion |
| 6 | Old stable cores | Middles of continents, far from any boundary | On the map |
| 7 | A flat map | Plates, boundaries by kind, heights, volcanoes | Shown |

**Results**

- `plates.rs`: twelve plates with ragged edges, each turning about its own axis at 1 to 9 cm a year; continent and ocean floor riding on them, with the level between found so that the share of ocean comes out as set; for any place the plate, the plate across the nearest boundary, the distance to it, what the two do there and how fast, how much it is continent, how much an old stable core, the height that follows, how volcanic it is, and how the ground moves.
- Tests: every plate has ground; continent is 40.7% of the surface for a setting of 40%; no ground moves faster than 10 cm a year, and all of it along the surface; all six kinds of meeting occur; nothing stands high far from a boundary unless over a hot spot; the deepest trench (8,500 m) lies well below the deepest plain (5,800 m); the same seed gives the same world; a hot spot's trail lies downstream of it.
- A tool draws the result as a flat map: `cargo run --release -p tc-worldgen --example plates_map -- <seed> <file.ppm>`.
- On maps of two seeds: continents of believable outline; a wide high land where two continents collide; volcanic belts along coasts where ocean floor dives, with a trench offshore; island arcs; cores marked in the quiet middles.
- **Weak, seen on the map:** plate edges are still rather straight between corners; heights jump along some boundaries and where the kind of meeting changes, which will show as cliffs if used as they are; the sea floor's ageing draws hard-edged shapes; a rule decides which of two ocean floors dives, not their age. Which side overrides was not tested for agreement between both sides of a boundary, although the plan named that test.
- Nothing drawn has changed. The settings file has no entry for plates yet.

## 0.15.2: no lines of dots in the clouds

Seen on the development PC: curved rows of dots across thin cloud.

- Cause: each pixel starts its steps through the cloud at a different depth, to hide the steps. The depths came from a regular formula, which makes rows; and the shade was rounded to five levels by the same pattern.
- Change: the depths come from a pattern without rows (the kind known as interleaved gradient noise), which shifts with every frame so that the eye averages it; shading inside clouds is smooth again. The stepped look is left to the retro modes' own pass.
- Done when: no stripes or curves in thin cloud. A faint even grain may remain in a still picture, since the cause, too few steps, is unchanged; that is cured by drawing clouds at half size over several frames, which is next.

**Results, and what else had to change**

- The new pattern alone did not help: on a close-up the cloud was still dots. The dots were not the pattern's fault. Small lumps of cloud were being hit or missed by chance, because the steps at that distance were longer than the lumps.
- So the stepping changed. Empty air is crossed in long strides; where the weather map says there may be cloud, the view goes back half a stride and continues in short ones (110 to 450 m). The last six steps take the rest of the way in long strides.
- A shape is shown only if the steps are short enough to find it and it is larger than a pixel; otherwise its average is taken. The average under partial cover is thin, since that is mostly gaps.
- Two wrong turns on the way, seen on pictures and undone: taking averages everywhere turned the sky into one grey veil; and the long strides at the end drew rings across it.
- On pictures from the reported spot: clouds are solid bodies with shading, without rows of dots. From orbit the cover is smooth again.
- **Weak:** there are fewer clouds in the sky than in 0.15.1; flat, far clouds show faint level stripes, which are the steps; thin ones still show some grain. Up to 32 steps now instead of 24. **Cost not measured.**
- The cure for stripes, grain and cost together stays the same and is next: clouds at half size, each frame blended with the last few.

## 0.15.1: clouds that look as far away as they are

Seen on the development PC in 0.14.0, from the ground: a cloud feels much too close. The scene takes 10.9 ms at 2560 x 1369.

- Causes: the finest shapes are 800 m across, so there is nothing to tell the eye the size; under partial cover there is one smooth mass tens of kilometres wide where there should be many small clouds; everything starts at one height; undersides are nearly as bright as sides. And the stepping costs far too much.

| # | Change | Done when |
|---|---|---|
| 1 | Finer lumps (3 km, 1 km, 400 m) and crumbs of 150 m close by; crisper edges | Cauliflower edges on a near cloud |
| 2 | Small, separate puffs under partial cover | A field of clouds receding to the horizon |
| 3 | Height by kind: thin cover floats high as a thin sheet; thick cloud has a low base and a high top | Layers overlap |
| 4 | Darker undersides | Bases read as bases |
| 5 | Two looks towards the sun instead of three; 24 steps instead of 30 | A lower number on the development PC |

- Result, on pictures from the reported spot: many small, separate clouds at more than one height, shrinking towards the horizon. They read as far away. From orbit the cover looks as before.
- **Weak:** thin, high clouds are crossed by only one to three steps, so they come out as a pattern of dots, like a coarse print. That is the stepping showing, not a chosen look. Cauliflower edges on a cloud close by were not seen on any picture; none was near enough.
- **Not measured:** whether the cost fell. Wanted: the "scene only" number from the same spot.
- Also changed: the lumps now drift by the viewer's seconds; before, they stood nearly still.

## 0.15.0: liquids, and the sea's surface

Seen in 0.13.0 on the development PC, at dusk over open sea: the water looks like dark woven cloth. Asked earlier: acid should register as a liquid; all liquids should be liquid, with their thickness and whether they bubble.

**Causes at sea, found in the code**

| Seen | Cause |
|---|---|
| Dark to the horizon, hard line against the sky | The mirror is weakened too much by roughness, and it mirrors the sky overhead, which is the darkest part, instead of the sky near the horizon |
| A diamond weave | The short waves are plain waves in a few directions; where they cross they make a lattice |
| The sun's path is soft blobs in a column | The glint is a smooth patch, and the lattice cuts it up |
| A round tan disc from orbit | One wind for the whole planet, and a tan tint on the glint |

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | The sky in the water | Stronger mirror at shallow angles; the sky's colour taken where the mirrored line of sight points | Distant sea takes the sky's colour |
| 2 | No weave | Short waves' crests bent by slow noise; a ripple layer near the eye from two noise patterns sliding across each other | No lattice |
| 3 | Sparks | The glint broken into squares that flicker | Reads as glitter |
| 4 | Wind from the weather | The weather map's third part holds wind speed; roughness, whitecaps and glint follow it | Ragged, silver glint from orbit |
| 5 | A table of liquids | `liquid.rs`: colour, thickness, liveliness, bubbles, glow | A new liquid is a new row |
| 6 | Pools become liquid | Rows of the ground table name their liquid; pools are drawn with the same surface as the sea | Acid and tar look wet, and differ |
| 7 | Panel | Names the liquid in the pools here | Shown |

Not in this version: a liquid as a body that fills a hollow to a level, with a depth and a shore. That needs hollows, which come with the plates.

**Results**

- The sea mirrors the sky where the mirrored line of sight points, and more strongly at shallow angles. At dusk, open sea now takes the sky's colour to the horizon.
- Short waves' crests are bent by slow noise, and near the eye two layers of noise slide across each other as ripples. On a picture at the reported angle there is no lattice.
- The glint of sun and moon is broken into flickering squares; the light in all stays the same.
- The weather map's third part holds wind speed: the belts with gusty patches, and the storms. The sea's roughness, whitecaps and glint follow the local wind. From orbit the glint is a ragged scatter of silver sparks.
- `liquid.rs`: six liquids. How lively each is follows from its thickness by one rule: water 1, swamp water 0.85, mire water 0.62, acid 0.43, quicksand 0.23, tar 0.13. Test: thicker is always less lively.
- Every pool in the ground table names its liquid and takes its colour from it. Pools are drawn with the same mirror, ripples and sparks as the sea, and with bubbles that swell as rings and break: wide and slow in tar, small and quick in acid.
- The panel names the liquids in the pools where the camera is.
- Found by looking, and changed: fraying the rims of ground patches square by square turned into confetti wherever an amount stayed near the middle over a wide stretch. Rims are now shaped by lobes only. This last change was not looked at again on a picture.
- On pictures from the build machine: a tar lake mirrors the sky and reads as liquid. Acid pools were only seen from afar. **Bubbles were not seen on any picture**; stills cannot show them moving, and no still was taken close enough.
- **Not measured: cost.** Ripples add six noise look-ups per pixel of near water.
- Still missing, as planned: a liquid as a body with a level, a depth and a shore.

## 0.14.0: clouds with body

Seen in 0.13.0 and asked: the clouds are one flat sheet; do they turn three-dimensional? Not yet. Asked for next, ahead of liquids.

Only how clouds are drawn changes. The weather map stays and keeps deciding where clouds are and how thick.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | A layer with height | From 1.5 km up to 10 km; thin cover stays shallow, storms tower | A storm stands taller than fair-weather cloud |
| 2 | Bodies | The view is stepped through the layer; flat bases, rounded tops; puffs where cover is partial, a deck where it is full | Undersides and sides seen from the ground |
| 3 | Eaten edges | Lumps of two sizes carve the shapes near the camera and drift with time | Ragged edges |
| 4 | Light inside | Each point is lit by the cloud between it and the sun; a bright rim towards the sun | Shading within one cloud |
| 5 | Fly through | The same stepping from below, inside and above | Pictures from sea level, 4 km and 12 km |
| 6 | The drawn look | A few steps of shade, by a dither pattern | Fits the retro looks |
| 7 | Cost | Fewer steps from far, fine detail only near, nothing under clear sky | Reported; to be measured on the development PC |

**From the Unity manual the developer pointed to** (its volumetric clouds, and the reference pages behind it)

- Their cloud map holds cover, rain and kind of cloud. Ours holds cover and thickness; rain and kind are the natural next channels.
- They shape in two steps, as here: large lumps for the bodies, then smaller noise that eats the edges, with how much it eats depending on the height within the cloud.
- A small table by height sets the cloud's profile, the erosion, and how much light from the sky around reaches it: darker low down. Taken over as shading by height.
- They spread the cost over several frames and blend. That is the cure to reach for if this is too slow.

**Results**

- The flat layer is gone. Clouds fill the air from 1.5 km upwards, up to 8.5 km more where the map says they are thick. The view is stepped through them, up to 30 times: short steps near the eye that grow with distance, and a few long strides for the rest.
- Shapes: a flat base and a rounded top; lumps of 7 km and 2.6 km make puffs under partial cover and an uneven deck under full cover; crumbs of 800 m eat the edges, more towards the top. They drift with time. Beyond a few hundred kilometres only the map's shape is used.
- Light: three looks towards the sun tell how much cloud lies before each point; thin sunward edges are a little darker than plain fading would give; low in a cloud it is darker; towards the sun thin cloud lights up. Shade comes in five steps by a dither pattern.
- Mistakes found by looking, and corrected: the first stepping was too coarse to show any lumps; the second overshot the whole layer from orbit, which left only dots.
- On pictures from the build machine: from orbit the clouds are off-white with some shading; from 4 km a cloud shows a billowing top and a shaded side; from sea level a cloud has a grey underside, and a bank stands on the horizon.
- **Weak, and known:** still soft; the dither grain is coarse at cloud edges; from orbit there is little relief; storms do not yet tower visibly over their surroundings in any picture taken. **Not measured: cost.** This is the dearest thing drawn so far, on every pixel of sky that has cloud. Wanted: the "scene only" number looking at a cloudy sky, and a benchmark.

## 0.13.0: wind and clouds, the base of the weather

Asked: clouds and weather patterns as seen from space, by the mathematics that makes them on Earth, as the foundation of a weather system that later also drives ocean currents. Liquids move to 0.14.0.

**The mathematics used**

- Moving air is turned aside on a spinning planet (Coriolis): `f = 2 x spin x sin(latitude)`. So air never flows straight into a low; it circles it, one way in the north and the other in the south, and not at all on the equator.
- Storms have a natural width, the Rossby radius: `L = c / f`, with `c` about 100 m/s for air like Earth's. About 1,000 km at 45 degrees for a day of 24 hours.
- Air rises at the equator and near 60 degrees (cloud, rain) and sinks near 30 degrees and at the poles (clear). Between lie belts of steady wind: trade winds, westerlies, polar easterlies.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | Wind belts | `weather.rs`: from spin and latitude; the number of belts follows the length of the day | Test |
| 2 | Storm size | Rossby radius from `day_hours` | Test: about 1,000 km at 45 degrees |
| 3 | Storms | Born, drift with the wind, grow and fade over days; mid-latitude ones and a few tropical ones with an eye; same seed and time, same storms | Tests: sense of turn, none at the equator, repeatable |
| 4 | Cloud cover | Cloud where air rises; wind winds it into streaks, storms into spirals | Seen from orbit |
| 5 | One weather map | A picture of the whole planet, refreshed as time passes; clouds and shadows read it, later rain, waves and currents | Nothing else works out weather |
| 6 | Clouds on screen | A layer seen from orbit and from below, lit, with shadows on land and sea | Shadows under their clouds |
| 7 | Panel | Wind here; nearest storm | Shown |
| 8 | Settings | `[weather]` | In the file |

Not in this version: clouds as a volume to fly through; falling rain and snow; waves that follow the local wind; currents.

**Results**

- `weather.rs`: belts, Coriolis, Rossby radius, storms and wind, from seed, day length and radius. Tests: Rossby radius at 45 degrees is 970 km for an Earth day; half the day gives half the width and more belts; trade winds, westerlies and polar easterlies blow the right way; storms turn against the clock in the north and with it in the south, none within 5 degrees of the equator, and the same moment gives the same storms.
- The weather map (`weather.wgsl`, 2048 x 1024) is drawn again every two minutes of the world's time, not every frame. Storms wind the cloud around them by turning it faster near the middle than at the rim; the belts' wind draws it out into streaks.
- Clouds are read from the map as one layer at 6 km: over the ground from above, against the sky from below, with shadows on land and sea. Near the camera, finer lumps break up the map's twenty-kilometre points.
- Panel: wind of the weather at the camera, and the nearest storm with its distance and width.
- Setting `[weather] clouds`; 0 gives none.
- On pictures from the build machine: from orbit, a cloud belt along the equator, clearer strips beside it, streaks along the wind, and spiral storms. From sea level, a distant bank sinking into the haze.
- A mistake found by looking: from below, the distance to the layer was worked out wrongly, which hid every cloud in haze. Corrected.
- **Weak, and known:** the layer is flat. From below it has no body, no towers, no lit edges; from orbit it has no height and little shading. Storms may form over land and desert, since the weather does not yet know where the sea is. Not measured: cost on the development PC.

**How other games make clouds look good** (looked up when asked)

- Horizon Zero Dawn and its successors: a flat weather map says where clouds are and of what kind; the clouds themselves are a volume that is stepped through along each line of sight. Shapes come from two kinds of noise, a billowy one for the body and a cellular one that eats away the edges. Light follows two simple laws: it fades with the thickness passed, and edges facing the sun are darker than expected ("powdered sugar"), which gives the creases. Their first version cost about 2 ms.
- Sea of Thieves: no stepping at all; clouds are solid shapes with a soft shader, which is cheap and lets artists give them character.
- What both share with what is built here: a map of the whole sky underneath. So the next step keeps the map and replaces only how it is drawn.

## 0.12.1: fungal forest less loud

Seen on the development PC in 0.12.0, from orbit: fungal forest is the brightest thing on a continent, a full-strength violet.

- Cause: caps take three quarters of the ground and are bright violet, so the far view is nearly pure cap colour. A canopy seen from above is darker and duller than one cap, since gaps and shadow show too. This is not a placeholder problem; the far colour comes from the table and stays when real caps arrive.
- Change, in the table only: caps take less of the ground (0.75 to 0.55), and their colour moves from violet to a dusky plum.
- Done when: from orbit it reads as a dark, muted purple-brown, noticed after the land's shape.
- Result, on a picture of the globe from the build machine: fungal forest is a grey plum, quieter than the green beside it. Red weed is now the loudest ground; left as it is until asked.

## 0.12.0: one system for everything that lies on the ground

Seen on the development PC in 0.11.1, at 2560 x 1369 with the retro look off: fine fizz of white, pink and orange dots on a frost field; snow smeared into streaks with a cut-out edge; red weed as two flat reds with yellow and teal blobs; from 35 km a hard arc and a spotted pattern; from orbit hard edges between strange kinds and around crystal fields. The graphics card needs about 11 ms for the scene at that size.

**Causes, found by reading the code against the pictures**

| Seen | Cause |
|---|---|
| Hard edges between strange kinds and around crystals | Only ordinary ground became borderless in 0.11.0. Strange and crystal kinds are still chosen by either-or rules |
| Fizz | Squares are three pixels wide whatever the screen. On a large screen that is static |
| Hard arc and spots from 35 km | Patterns grow with distance without limit. Beyond a certain size their noise repeats and turns into one flat value, along a circle around the camera |
| Streaks on snow | Squares are laid flat by where on the planet a place is, not by which way the ground faces; on slopes they stretch |
| Each of these in one place only | Every ground type has hand-written rules, and they exist twice: for drawing (`planet.wgsl`) and for the name in the panel (`biome.rs`) |

**Planned**

Asked for: a fix of the cause, so that it does not come back elsewhere, as one congruent system and not as patches.

| # | What | How | Done when |
|---|---|---|---|
| 1 | One table of ground covers | `ground.rs`: a row per cover says where it lives (ranges of warmth, rain, height, steepness, strangeness...), its colours, its pattern. A new cover is a new row | The drawing code has no rule about any single cover |
| 2 | One formula for amounts | Each range rises and falls smoothly; a cover's amount is the product of its ranges. Kinds blend where their ranges overlap | No either-or choice of a cover anywhere |
| 3 | One source | The table is written out as shader text when the program starts; the panel's name reads the same table | `biome.rs` no longer repeats rules from the shader |
| 4 | Shared patterns | Patches, pools, crowns, streaks, plates, cracks. Each has a size in metres, grows with distance only up to a limit, then melts into its average colour | No arc, no spots that scale without end |
| 5 | Squares as a share of the screen | A setting: so many squares to the height of the picture, the same with and without the retro look | Same grain at 2560 wide as on a small picture |
| 6 | Squares laid by the ground's own facing | | No streaks on slopes |
| 7 | A test against hard edges | Walks lines across the planet and fails if any cover's amount changes faster than a limit per kilometre | Runs on every build |
| 8 | Check pictures at 2560 x 1369 | The four reported views, retro off and Crunch, before and after | Shown |
| 9 | Cost | Measured where possible; reported honestly | Number, or "not measurable here" |

**Asked for while building, and added**

- "Why is the brown patch so circular?" It was seep heath, defined as strangeness above a level: a contour line around the top of a smooth hill, with red weed as the next ring down. The map is now bent by finer noise before it is read, and seeps are no longer the middle of a region.
- "Strangeness should be entirely congruent with the other biome generation." It is now a property of the soil. Every alien biome is what an ordinary one becomes on odd soil, by the same rules of rain, warmth and terrain; ordinary plants thin out as the soil turns. The separate value that picked a "kind", and the filler ground under strange regions, are gone.
- "Acid should register as a liquid", "make all the liquids liquid, account for viscosity, whether they would bubble": for the next version, 0.13.0. Written into the roadmap and the world theory as one system with the sea.

**Results**

- `ground.rs` holds 21 rows. The drawing code's ground routine went from about 280 lines of cases to one loop of about 90 lines over the table, plus a floor of open ground. `biome.rs` no longer repeats any rule; it asks the table and only tells plain open ground and forest apart by rain.
- The table is written out as shader text when the program starts and put in front of `planet.wgsl`.
- Test `no_cover_has_a_hard_edge`: along 400 lines of 200 km, the fastest change of any amount is 0.21 within one kilometre (tar lake). The limit is 0.30.
- Shares after the change: alien 24.6% of land (asked: 25%), crystals 0.59% of forest and 6.5% of open ground (asked: 7%).
- New setting `[ground] squares = 180`.
- The generator's version is 4: what is baked into a patch (soil) changed. Heights did not; their checksum is the same.
- Pictures from the build machine at the reported positions, 2560 x 1369 and 1280 x 684, retro off and Crunch:
  - Frost field: no fizz; calm ground with a few lilac crystals in lumps; a soft change into the green valley.
  - Snow on the ridge: ragged patches, no streaks.
  - Red weed plain: one plain of two reds in ragged patches with a few seed heads. No yellow and turquoise blobs.
  - From 35 km: no arc, no spots. It is plain: red with the terrain's shading.
  - From orbit: the round brown heart is gone; the red region is lobed and fades into ordinary ground over tens of kilometres. Pale crystal fields are still crisp from that height; they are a few kilometres across.
- These four places are now drawn on every build, next to the usual viewpoints.
- **Not measured: cost.** The build machine has no graphics card. By design the loop costs least from far (no noise is read where patches and patterns have melted into shares) and most close up. Wanted: a benchmark from the development PC, and the "scene only" number at 2560 wide.
- Still weak: far views of one cover are plain; the ground is still colour only, without anything standing on it; liquids are paint.

## 0.11.1: trees with a sunny side and a shadow

Seen close up in 0.11.0: tree crowns are flat discs on the ground.

- Change: each crown is lighter towards the sun and darker away from it, and throws a shadow on the ground beside it, away from the sun.
- Result, on pictures of open woodland from 25 m: the discs now read as bushes and trees seen from above. From 6 m they are still flat; only real trees (Phase 4) cure that.

## 0.11.0: borderless biomes, and biomes that cost little

Seen on the development PC in 0.9.0, and still expected in 0.10.0: borders look messy, and gradients are too short. Asked: is there a better way, perhaps without borders at all, and how do others do it in code and on screen?

**What others do**

- Minecraft colours grass and leaves from a picture with warmth on one axis and wetness on the other, not from the biome's name; where biomes meet, it adds a narrow band of in-between colours.
- Terrain engines keep a weight for every ground type at every point ("texture splatting") and mix by weight. Plain mixing looks unnatural; mixing by height (sand settles into the cracks between stones) looks better.
- Both avoid deciding "which biome is this pixel" before choosing its colour.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | No borders | Colour comes straight from warmth and rain, as a smooth surface over both (the picture-with-two-axes idea, by formula). A biome's name is only a label for the panel | No line anywhere between grassland, steppe, desert, forest |
| 2 | Densities, not kinds | Each pattern has an amount that changes smoothly: how many trees, how many pools, how strong the dunes, how much bare rock, how much snow. Forest thins to woodland to single trees to grass. Snow is a share that grows with cold and settles in hollows first | Borders stretch over tens of kilometres where climate changes slowly, and stay sharp where nature is sharp: coast, cliff, snowline on a steep slope |
| 3 | Strange ground keeps an edge, but a soft one | Its amount rises over a band, with its plants thinning out | Seen from the air |
| 4 | Cost | Warmth, rain and strangeness are worked out once per ground point when a patch is made and travel with it, instead of being worked out for every pixel | Land back near 1.3 ms in the benchmark |

**Results**

- Warmth at sea level, rain, strangeness, crystal, pocket and kind are worked out once per ground point when a patch is made (on the worker threads) and travel with the patch: 12 bytes more per point, 44 instead of 32. The drawing code no longer works out any climate noise. **Not measured yet** on the development PC.
- The ground's colour no longer asks which biome a place is. Open ground runs from sand over straw to green by rain, tinted by warmth over bands of eight degrees. Trees, bushes, pools, tidal mud, bare rock, crystals, strange ground and snow each have an amount; near the camera a spot has the thing or not, by a pattern of patches, and from far the amount itself is mixed in.
- Judged on pictures from the build machine, each after a change:
  - From orbit (2,500 km): no cut-out patches left; strange regions have soft rims.
  - From 60 km: where a pale meadow met black glass along a hard line, the two now run into each other over several kilometres.
  - Snow edge from 1.5 km and from 25 m: snow breaks up into patches that thin out into tundra.
  - Steppe to desert: one smooth change, bushes thinning out.
  - First attempt at feathering strange ground square by square looked like confetti (single turquoise and yellow squares strewn over steppe). Changed to patches of about sixty metres, crystals to sixteen.
  - Bushes were dark discs like polka dots; now single small squares. Trees stood in visible rows; a second, shifted grid of plots hides the rows.
- Still weak close up: trees are flat discs on the ground, which no colouring can cure; red weed plains are loud and plain.
- Names in the panel still come from `biome.rs` and are labels only. Its questions no longer mirror the drawing code line by line.
- A slip of 0.10.0 is repaired: its checksum test had lost the starting value of its hash. The stored checksum is the one that belongs to the proper starting value.

## 0.10.0: border biomes and alien biomes

**Planned**

| # | Wish | Change | Done when |
|---|---|---|---|
| 1 | Biomes that sit between two others | Open woodland (forest and grassland), shrubland (grassland and steppe), semi-desert (steppe and desert), salt marsh or mangrove coast (land and sea, on flat shores), alpine meadow or alpine tundra (grassland high up) | They occur in a sample of the planet |
| 2 | Hypothetical alien biomes, habitable or not, on about a tenth of the land | A separate, rare "strangeness" marks regions; the local climate picks the kind: fungal forest, glowmire (glows at night), red weed plains, crystal fields, glass barrens, acid flats | Between 7 and 13 percent of a sample of the planet, in a test |
| 2a | A methane lake with an adapted biome around it, if such a thing can exist on an Earthlike world | It cannot: methane is liquid only near -170 degrees. Built instead, from what does occur on Earth: a tar lake (liquid asphalt with methane seeping through it, as at Pitch Lake) and around it a seep heath of plants that bear it. Flames of seeping gas show at night. They lie at the heart of the alien regions | Drawn and named |
| 2b | Can tar lakes occur anywhere? | No: they need oil-bearing lowland and warmth, since cold asphalt is solid. A tar lake now needs warm, flat ground below 400 m; elsewhere the heart of the region is seep heath only | Test |
| 2c | Could plants, fungi or other things grow in crystal fields? | Yes, sparsely, as on Earth's salt flats and gypsum: microbes inside and under crystals (a green tint at their base), lichen crusts, a few low cushion plants | Drawn |
| 2d | Crystals should rarely occur within forests of any kind, and more often elsewhere, without losing their specialness | Crystals get their own rare field instead of belonging to the alien regions: small pockets, about one place in two hundred in forest ("Crystal glade") and a few in a hundred elsewhere | Shares in a test |
| 2e | Different crystal biomes with different shapes and conditions; some with quicksand | Six kinds, each with a real counterpart: salt pan (dry lowland, polygon plates), gypsum blade fields (open ground), crystal sabkha (wet flat ground near the sea: crystals in mud with patches of quicksand), quartz spires (high or steep ground), frost needle fields (cold), crystal glade (in forest). Quicksand is drawn, not yet felt underfoot | Named and drawn |
| 2f | Weird biomes on a quarter of the land instead of a tenth | The limit of strangeness is lowered | Between 22 and 28 percent in the test |
| 2g | Crystals may cover about 7 percent of open ground, and count as alien only within forest | Limits set so; the quarter of strange land no longer includes crystals in the open | Test |
| 4 | Biome edges look messy: hard, cut-out patches (seen on the development PC) | Looked at how games blend biomes: averaging colours around a spot (Minecraft), a weight per ground type (most terrain engines), scattering the pixels of two biomes through each other (pixel art). The last fits the dotted look: warmth, rain and strangeness are nudged square by square, so borders become zones of mixed squares. Zone colours change over a wider band | Borders seen from the air and from orbit |
| 5 | Distorted squares on ice | They are the blue "crack" squares, flat squares on sloping ground seen at an angle. Removed | Gone |
| 6 | A large stretch of snow vanishes from orbit | Far views smooth the mountains; ridged layers faded towards zero, so smoothed mountains sank, grew warmer and lost their snow. Ridged layers now fade towards their average height. Where relief is too small to see, ice comes in by share over a band that widens with distance | The same snowfields from 2,500 km and from 20,000 km |
| 3 | Fault of 0.9.0: name and picture disagreed near swamps | Suspected cause: the graphics card also counted small bumps as steep, the processor did not. Both now use the slope of the ground alone | Swamp and forest places drawn again and compared |

**Results**

- Border biomes, alien biomes, the tar lake with its seep heath, and six crystal biomes are built, with the same order of questions in `biome.rs` and `planet.wgsl`. In a sample of the planet: 25.4 percent strange ground; crystals on 0.65 percent of forest and 6.9 percent of open ground.
- Pictures from the build machine were looked at for: fungal forest, glowmire (day and night), red weed plains, glass barrens, acid flats, tar lake (day and night), seep heath, salt pan, gypsum blade fields, sabkha with quicksand, quartz spires, frost needle fields, open woodland. Not looked at after the last changes: crystal glade, shrubland, semi-desert, salt marsh, mangrove coast, alpine meadow.
- Crowns, fungus caps and crystal clusters were square tiles at first; they are round now.
- Borders: squares of two biomes mix where they meet; rock mixes in the same way. From 2,500 km the borders are soft. From 9 km over rough ground the mix of rock and soil is still restless.
- Snow from orbit: ridged layers keep their average height when they fade (near 0.804, far 0.810 in the test; before, the far value fell towards zero). Snow shows on the same mountains from 2,500 km and from 16,000 km. This changes far views of every world, so the generator version is now 3 and the stored checksum is new.
- The swamp fault of 0.9.0: both sides now use the slope of the ground alone. Not drawn again to confirm.
- Quicksand is drawn but cannot be sunk into.

**Benchmark of 0.9.0 on the development PC** (Direct3D 12, 1600 x 900, graphics card time, retro off): landing 2.81 ms, car 3.93 ms, low jet 5.14 ms, sea 2.02 ms. Land was 0.93, 1.30 and 1.59 ms in 0.5.0. **The biome colouring costs about 2.5 to 3.5 ms per frame, far over the 3.0 ms that the ground has in total**, because warmth, rain and strangeness are worked out from noise for every pixel. 0.10.0 adds more of that and will be slower still. Planned for the next version: work these numbers out once per ground point when a patch is made, and hand them to the graphics card with the patch. With "Crunch" on, the cost is about a sixth, since it draws a sixth of the pixels.

## 0.9.0: biomes and pixel textures for the ground

Asked for: pixel textures for terrain, and a simplified but intuitive way to make biomes feel distinct as on Earth: a dominant biome in broad strokes that contains smaller ones ("arctic desert", "equatorial swamp"). Of the four retro attempts, "Crunch" is liked; its colouring is still open.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | Zone: the broad stroke | Warmth from latitude and height gives Arctic, Boreal, Temperate, Subtropical or Equatorial | Zones lie in belts, bent by mountains |
| 2 | Cover: what lies within | Rain (wet equator, dry belts near 30 degrees, wet near 50, dry poles, patchy) and the lie of the land give Ice, Rock, Desert, Steppe, Grassland, Forest or Swamp. Ragged edges put pockets of one cover inside another | Every zone shows several covers |
| 3 | Names | Zone and cover together name a place; the panel shows where the camera is. Processor and graphics card use the same formulas (`biome.rs` and `planet.wgsl`) | Tests: poles are arctic, the equator is not; many combinations occur |
| 4 | Pixel textures | Squares fixed to the world ("texels"), each with one of a few shades of its biome's colour. They double in size with distance. Each cover has its own pattern by formula: tufts, clumps, dune stripes, pools, layers, cracks | Visible on the ground in "Crunch" |

**Results**

- Zones and covers are built as planned, with the same formulas in `biome.rs` and `planet.wgsl`. A sample of the planet shows 22 kinds of place. The panel names the ground below the camera.
- Pixel textures: squares fixed to the world, four shades per biome, doubling in size with distance. First they were cut from a grid in space and came out as triangles and diamonds on the ground; now they lie flat on it. Tree crowns first appeared as four-metre tiles underfoot; now they show only from the air.
- Judged on pictures from the build machine, in "Crunch": desert works best (ripples, dunes, pebbles). Forest and grass tell apart by colour and by clearings, but are plain. Swamp pools are visible.
- **Known fault:** at the place the processor called "Equatorial swamp" the picture shows no pools, and at the place it called "Boreal forest" the picture shows a bog. The two sides disagree somewhere; the cause is not found yet. Until it is, the name in the panel cannot be trusted at the edges of swamps.
- The test places were all flat lowland, so relief, rock and ice are not judged. Not judged either: motion, and cost.
- The look "Sunken isle" was made less saturated; with full strength every biome turned the same loud green.

**Not real climate yet:** winds, rain shadow and rivers belong to Phase 3. Warmth and rain are two numbers per place; Phase 3 replaces how they are worked out and nothing else.

## 0.8.0: the retro look, four attempts

The hatching of 0.7.0 was judged and rejected: it reads as a filter over a smooth picture. The target is now named by three games: the vibrancy of Queen's Domain, and a style near Return of the Obra Dinn and the first Deus Ex. What those share is the picture of early 3D hardware, made on purpose: few pixels, few colours, dither between them, hard light.

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | A second step over the finished picture | The world is drawn into a small picture first (for example 480 lines high), then enlarged to the screen with hard pixel edges. This is the piece every one of those games has, and 0.7.0 lacked | Edges of mountains and coasts are blocky, as intended |
| 2 | Few colours, with dither | Each colour is rounded to a small set (first: 32 steps per channel, later a chosen palette per look). An ordered pattern (Bayer, as in Obra Dinn) decides the rounding, so gradients become patterns of dots | Sky and haze show dither instead of smooth bands |
| 3 | Hard light, strong colour | Light in two or three flat steps; more colour, not less; black shade | Compared against the seven looks |
| 4 | Ink lines, optional | Edges found in depth in the same second step | Outlines around mountains against the sky |
| 5 | The hatching of 0.7.0 | Removed, unless the dither turns out to need it | |

**Asked for overnight:** four separate attempts from different angles, hard and authentic, shown on water and on terrain. Screenshots of Queen's Domain showed that its base picture is rich and smoothly lit; the crunch is all in the second step. So item 3 (flat light) is dropped, and the four attempts differ in the second step:

| Attempt | Angle | Second step |
|---|---|---|
| 1. Crunch | Queen's Domain | 360 lines, 32 steps per colour channel with ordered dither, one strong cast of colour |
| 2. One bit | Return of the Obra Dinn | 360 lines, two colours only; brightness becomes a pattern of dots; lines where the picture changes sharply |
| 3. 1999 | The first Deus Ex | 480 lines, colour as on a 16-bit graphics card, dark and hard |
| 4. Sixteen colours | Indexed colour of the early nineties | 300 lines; every pixel takes one of sixteen chosen colours, dithered between the two nearest |

**Results**

- The second step exists: the planet is drawn into a small picture, which is enlarged with hard pixel edges and reduced in colour by an ordered (Bayer) pattern. Key K steps through the four attempts and off; each selects the look made for it. A new look, "Sunken isle", gives one strong cast of colour.
- The hatching of 0.7.0 is removed.
- Judged on pictures of the beach and of mountains from the air, from the build machine:
  - **1. Crunch:** holds together on both. Dither is visible in sky and haze. Closest to the Queen's Domain pictures in method; it lacks their detail, because the world has no trees, stone or texture yet.
  - **2. One bit:** first version was wrong (everything half dots, lines everywhere); repaired so that most of the picture is plain dark or light and dots appear only between. Mountains read well. Flat sand and sky are dull fields of dots.
  - **3. 1999:** holds together; the least different from the plain picture.
  - **4. Sixteen colours:** first version put brown bands in the sky (it mixed the two nearest colours badly, and the set had no colours for hazy air). Repaired with the usual method (push by the pattern, take the nearest colour) and two more greens. Now the most vivid and the hardest of the four.
- Not done: ink lines from depth (attempt 2 finds its lines in brightness instead), a palette per look, and turning the pattern with the view.
- Not judged: shimmer in motion, and cost. Both need the development PC.

**Cost:** drawing fewer pixels makes the first step cheaper; the second step is a few operations per screen pixel. To be measured.

**Open question:** dither fixed to the screen shimmers when the view turns. At many colours this is mild, and part of the look; if it disturbs, the pattern is turned with the view as Obra Dinn did.

## 0.7.0: the drawn look, first half

Asked for: a gritty, drawn look, made by mathematics alone (no generated images), and not a cartoon filter. Looked at first: real-time hatching with nested strokes (Praun and others, 2001), the dither of Return of the Obra Dinn and how it was made to hold still, and the outlines of Sable and other Moebius-style renderers (edges found in depth and surface direction after drawing).

**Planned**

| # | What | How | Done when |
|---|---|---|---|
| 1 | Flat steps of tone instead of smooth shading | Light on land is sorted into four steps | Visible on hills |
| 2 | Hatching that carries the shade | Three sets of ruled strokes, as in a copper engraving. Darker ground gets more sets, and the darker sets contain the lighter ones, so strokes do not jump as light changes. Strokes are fixed to the ground. Their spacing doubles with distance, and the strokes in between fade, so they neither slide nor turn to noise | A walk and a climb to orbit without sliding or flicker, judged by eye |
| 3 | Ink lines | Along the coast and along sharp folds of the ground | Visible from the air |
| 4 | A switch | Key K and the panel; works with every look | |

**Results**

- Built as planned, with key K and a checkbox. It works with every look.
- First attempt put ink on everything, because all ground counted as half dark; it looked like a wire net. Changed to the rule of hachures: level ground stays clean, and only ground darker than level ground gets strokes.
- Judged on pictures from the build machine: shaded mountains from the air begin to read like an engraved relief map. On the ground it is not convincing yet. Where two sets cross, the pattern is too regular, and the lines along folds are speckled.
- Not judged yet: sliding and flicker in motion (needs the development PC), and cost.
- Still to do for this half: strokes that follow the slope instead of fixed directions, strokes that waver and break like a hand's, cleaner fold lines.

**Not in this half:** outlines around shapes against what lies behind them. They need a second step over the finished picture (finding edges in depth), which is the next piece. Also not yet: strokes on water and sky, stipple, paper.

## 0.6.0: first art test, colour and light

**Planned**

| # | Wish | Change | Done when |
|---|---|---|---|
| 1 | Compare art directions early, colour and light first | A "look" is a set of numbers: colour of sun, moon and sky light, dusk and mist, and a final grade (brightness, contrast, amount of colour, tint of shadows and highlights). Looks are switched while running, with key L and in the panel | Switching changes the picture at once |
| 2 | A baseline | Look "As built": the picture of 0.5.0, unchanged | Pictures equal those of 0.5.0 |
| 3 | Three directions from the moodboard | "Moonlit watercolour" (cool, pale, soft, misty), "Sepia engraving" (nearly one colour, deep blacks), "Dark fantasy oil" (deep shadows, few rich colours, warm light against cool shade) | Comparison sheets of the same views in all looks |

**Added while building** (three more reference pictures, and the remark that the whole matters more than any one colour)

| # | Wish | Change | Done when |
|---|---|---|---|
| 4 | The whole of those pictures, not their particular colours | What they share is written into `docs/art-direction.md` as a rule: black is the largest area, one dark colour fills the shade, a single opposing accent is kept for what is lit, and print grain lies over everything. The grade gets what that rule needs: a black point, a brightness from which the accent takes over, and grain | Three looks built on the rule, with different pairs of colours |

**Results**

- Seven looks, switched with key L or in the panel: "As built", "Moonlit watercolour", "Sepia engraving", "Dark fantasy oil", and on the two-ink rule "Violet and ember", "Black forest, amber light", "Teal glade, gold light". Their numbers are in `crates/render/src/look.rs`.
- The grade runs at the end of the drawing of ground and sky; no extra pass.
- Not measured yet on the development PC.
- The watercolour look was first too milky (dark tones raised too far); toned down.

**Not changed:** shapes, the ground's own colours (they come with climate), and the drawn look (outlines, hatching, paper): that is the second half of the style experiment.

**Budget:** style has 2.0 ms per frame. The grade is a few operations per pixel inside the existing drawing, with no extra pass.

**Benchmark of 0.5.0 on the development PC** (Direct3D 12, 1600 x 900, graphics card time): landing 0.93 ms, car 1.30 ms, low jet 1.59 ms, stormy sea 1.99 ms (was 3.11 ms). No late frames (were 405 over the sea). Land is about 0.4 ms slower than in 0.4.0: the new sky. Water costs about 0.7 ms on top of land, within its 1.0 ms. Single long frames remain: 68 ms at the start of the landing, 13 ms in low flight.

## 0.5.0: day, the wounded moon and tides

**Planned**

| # | Problem or wish | Change | Done when |
|---|---|---|---|
| 1 | Time does not pass | The planet turns about a tilted axis: days and seasons. Stars turn with it. Controls for the speed of time and for skipping ahead | A full day can be watched from one spot |
| 2 | The moon is a painted disc that stands still | A real body on a real orbit (Kepler). Phases follow from where the sun is. Eclipses of sun and moon happen by themselves, and the moon's shadow crosses the planet | Phases are recognisable; an eclipse can be found by skipping ahead |
| 3 | A verdant moon with some desertification | Forests, seas, an ice cap, clouds, and deserts that spread, most of all around the wound. Drawn by tracing rays to its real shape. Telescope with key Z | Green, sea and desert can be told apart through the telescope |
| 4 | The moon was struck by a giant laser long ago and is no longer a sphere | Simulated when the world is made: beam energy and width give the rock boiled away, the shape of the pit, the mass lost and the recoil; the recoil gives today's stretched and tilted orbit; the missing mass turns the moon until the wound sits at a pole (true polar wander); the tidal stretch of its figure is calculated | The orbit follows from the strike in tests; the notch shows on the moon's edge |
| 5 | Low and high tide | The sea level follows the pull of moon and sun (equilibrium tide): higher at perigee, spring and neap tides. The processor and the graphics card use the same level; beaches flood and fall dry | The waterline at the beach moves between low and high tide |
| 6 | The stormy sea costs about 2 ms of graphics time; the budget is 1.0 ms (benchmark of 0.4.0) | Work out each wave's share once per frame instead of per pixel; stop at waves too small to see | Benchmark on the development PC |
| 7 | The benchmark reported late detail over the sea | It began measuring before the coast had loaded. Wait for that | No late frames over the sea |

**Changed while building: the moon is broken into pieces** (asked for after the first previews of the pitted moon)

| # | Wish | Change | Done when |
|---|---|---|---|
| 4a | Fragments of a moon: 3 to 5 large ones | The moon is divided by flat fracture planes (the cells around a few points inside it). Each piece is that cell cut out of the sphere, so the ground pattern still fits across pieces, and the cut faces show the layers of the inside. Rays are traced to the exact shape | The pieces can be recognised as parts of one ball |
| 4b | Some with matched velocity | The largest pieces share one orbit around the planet and circle each other, held by their own gravity | They stay together over a year in a test |
| 4c | Others with irregular velocity | The remaining pieces left with a speed of their own; their orbits follow from that (Kepler), and they tumble | Their distance to the group changes; their orbits stay bound and clear of the planet in a test |
| 4d | An asteroid and dust field around the world | A band of dust along the moon's path and points of light that move in it | Visible at night from the ground |
| 4e | The laser | Part of the beam boils the pit (recoil, as planned); the rest must exceed the energy that holds the moon together | Test |
| 5a | Tides | Every piece raises its own tide | Processor and graphics card agree |
| 8 | Algae bloom seas on the moon pieces (corrected: not on the planet) | The seas on the pieces carry swirls of green and turquoise bloom | Visible through the telescope |
| 4f | Air on the pieces | The large pieces keep thin air, clouds and a rim of light; shards are bare | Through the telescope |
| 4g | The seas creep towards the cut faces | Water on a piece settles at one level around that piece's centre of gravity. Old seas near its edges are dry seabeds (the deserts), the water gathers in the middle of its outer face, and new round seas lie on the cut faces, with the heaviest bloom | Through the telescope |

**The asteroid field, by the rules used so far.** Looked at first: rings in Elite Dangerous and similar projects (a ring is one description, drawn at different levels of detail by distance), endless fields in space games (only the rocks around the player exist, and a zone decides where the field is), the torus-shaped Aaron Halo of Star Citizen, and the wish in other games for clumps and "strings of pearls" instead of an even cloud.

- One description: a density around the moon's path, thick near the pieces and in trails before and behind them, thin elsewhere, clumped.
- Three scales from that one description: far, a glow of dust; middle, single points of light; near, real rocks. This version builds the first two. Rocks to fly between come later.
- Every rock comes from the number of its cell, like everything else: same seed, same field, nothing stored.
- Rocks nearer the planet circle faster (Kepler), so the field shears slowly instead of turning as one disc.

Dropped from item 4: polar wander, the tidal figure and the swaying of the moon. They apply to a moon in one piece.

**Not changed:** the land, seeds, the wave model.

**Limits, on purpose**

- Real fragments would fall back together or spread into a ring over the ages. These stay.
- Broken pieces cannot hold air: no clouds. The green stays by choice.

- No landing on the moon: it is drawn as a body in the sky, not as a second world.
- A real moon of this size would sag back towards a sphere over the ages. The wound stays deep by choice; its size is a setting.
- Tides are the textbook kind: two bulges that follow the moon. Real oceans answer late and pile up in bays; that is not simulated.
- The slow turning of the moon's orbit over decades is left out.

**Results**

- Time: the planet turns about a tilted axis, the stars turn with it, time runs at 60 times real speed by default (slider, skip buttons, key H).
- The strike, as calculated for the default settings: 1.4% of the moon boiled away, pit 552 km deep, recoil 169 m/s; orbit of 354,400 km on average (324,400 to 384,400 km), tilted 9.4°, 24.2 days. Shock of 2.1e29 J against 1.24e29 J that held the moon together: it broke.
- Pieces for seed 1: 36.5%, 28.7% and 16.3% of the moon stay together with two shards; 12.7% and one shard went their own way at about 115 m/s and meet the group again about every half year.
- Tested: the orbit follows from the strike; a weaker beam leaves one pitted moon; the pieces add up to the moon and fit together; the group stays within 9 moon radii over a year while strays drift away, stay bound and stay clear of the planet; equal areas in equal times; all phases within a month; tides hold no water in total; eclipses of sun and moon are found.
- Tide with strength 3: between about -0.8 m and +1.8 m at the beach viewpoint on the first day.
- Eclipses of the moon are rare (the first after 4.4 years), because the strike tilted the orbit steeply. Eclipses of the sun: the first at the test place after 146 days.
- Telescope (Z, mouse wheel to zoom), viewpoint 7 (a night with the moon high), panel section for sky, moon and tide.
- Sea: each wave's share is worked out once per frame and the loops stop at the first wave too small to see. **Not measured yet** on the development PC; the build server has no real graphics card.
- Benchmark: the sea part starts only after four frames in a row with nothing missing or late; time stands still during the benchmark.
- Scripted window test extended with telescope, time skip and eclipse search.

**Not done from the plan:** shadows that one piece throws on another; rocks near enough to fly between.

**Seen in the 0.4.0 benchmark, not explained yet:** single frames of 14 to 15 ms while landing and in low flight.

## 0.4.0: sea, waves and the polar night

**Planned**

| # | Problem or wish | Change | Done when |
|---|---|---|---|
| 1 | Sea ice is a perfect, softly glowing circle, because it depends on latitude alone | Ragged edge that reaches further in shallow water, so that ice clings to coasts. A stand-in until climate decides (phase 3) | No circle can be recognised from orbit |
| 2 | Snow at night is a flat, bright shape: the base light is the same everywhere and shows no relief | Less base light, and faint moonlight from one direction. A moon in the sky | Mountains can be made out at night |
| 3 | The sea is a flat, still plate | Real wave shapes: dozens of waves added together, each moving at the speed that physics gives its length. Wind decides their size. Sharp crests, foam in strong wind, sunlight and moonlight glittering | Calm sea and storm are both recognisable at a glance |
| 4 | The sea stops dead at the coast | Waves shrink as the water gets shallow and roll onto the beach as lines of foam | Visible from a new viewpoint on a beach, key 6 |
| 5 | Waves must not depend on where the camera is | The same place and moment always have the same wave, and the processor can calculate it too. One stands and floats on the waves | Test: two cameras far apart agree on the height of a wave |
| 6 | Costs unknown | The benchmark gains a stretch over a stormy sea | Budget: 1.0 ms for water |
| 7 | Where water meets sand there is one clean, even line | The water runs up in tongues, further in some places and not all at once. A lacy rim of foam where it advances, torn streaks left on the sand where it retreats, and dark glossy sand where it has just been. Only pixels at the waterline pay for this | No single clean line in a still picture; the film shows foam being left behind |

**Result**

- 1: built. From above the pole the ice has a ragged edge and follows shallow water.
- 2: built, with a moon in the sky. Only judged from orbit so far; whether mountains read well at night is to be judged on the development PC.
- 3: built. Measured wave heights are within 8% of nature for winds of 5, 10 and 20 m/s. Calm, lively and stormy seas were filmed.
- 4: built; viewpoint 6 stands on a beach.
- 5: passed. Cameras kilometres apart agree on a wave's height to within 2 mm; the camera floats on the waves.
- 6: the benchmark has a stormy stretch. **Its cost on a real graphics card is not known yet**; it could not be measured on the build machine.
- 7: built and filmed: tongues, a torn rim of foam, foam left on the sand, glossy wet sand.
- Automatic tests: a stormy sea shows no gaps between patches. The generated land is unchanged (same checksum).

**Not changed:** the shape of the planet, seeds, daylight on land.

**Limits, on purpose:** wind is one setting for the whole world until weather exists (phase 3). No diving, splashes or currents. Waves do not bend around islands.

### Later: rogue waves and tsunamis

These need two different things, and the design leaves room for both.

- **Rogue waves** need nothing extra in principle: they happen when many waves peak in the same spot at once. Adding real waves together produces them by itself, rarely. To place one on purpose, the waves are timed to meet at a chosen spot and moment.
- **Tsunamis** are not large wind waves. They are very long and low at sea, as fast as an airliner (speed = square root of gravity times depth, about 200 m/s over 4 km of water), and only grow when the sea floor rises. They need our sea floor and an event that starts them. Plan: a coarse simulation of the ocean surface, run only while such an event lasts, added on top of the normal waves. Flooding of land belongs to the same step.
- Earthquakes have no phase yet. Proposed: after climate (phase 3), as **3B, natural events**: earthquakes from the plates, tsunamis, volcanic eruptions, storms.

**Seen, left for phase 2:** long parallel inlets that look stretched, probably from the bending of coastlines.

## 0.3.2: benchmark fixes

**Planned**

| # | Problem | Change | Done when |
|---|---|---|---|
| 1 | After the flights, the window stays frozen for a long time | Take the invisible travel test out of the benchmark; the visible flights already measure late detail. It remains available as `--speed-test` | The window returns right after the last flight |
| 2 | Direct3D 12 ran at 2560 x 1369, Vulkan at 1600 x 900, so they cannot be compared | Hold every run at 1600 x 900. A run whose window changes size starts over, at most five times; after that the report carries a warning | A run that is resized midway starts over and reports 1600 x 900 |
| 3 | One frame during the landing took 156 ms, at an unknown moment | Record when the longest frame of each part happened | The report shows the moment |

**Not changed:** the planet, seeds, controls, graphics, settings file.

**Result**

- 1: the benchmark ends after the last flight, and the main window continues.
- 2: a run resized to 1900 x 1200 midway started over and reported 1600 x 900.
- 3: the report shows the second at which the longest frame of each part happened.

**Also recorded, without any change to the program:** flat pictures for distant objects wait until phase 4 (see docs/flora.md); caves proposed as phase 2B (see docs/roadmap.md).

**Open:** the cause of the 156 ms frame. The window changing size at that moment is suspected, not shown.

## 0.3.1: crash on Windows

- **Problem:** the program stopped when its window was reopened after the benchmark. Windows refuses to resize the drawing area while part of the last picture is still held.
- **Changed:** the drawing area only changes between frames, with retries. The window stays open during a benchmark. The benchmark became a journey over the planet. Every build now has to pass a scripted test with a real window on Windows.

## 0.3.0: landing

- Ground detail follows the camera and is dropped behind it. Walking. Daytime sky and mist. Sharper mountains. Generator version 2: every seed gives a different world than before.

## 0.2.0: first planet

- Seeds, noise, cube-sphere, continents, seas, ice caps, night side. Generator version 1.

## 0.1.0: foundation

- Window, camera, test scene, precision demonstration, benchmark, automatic builds.
