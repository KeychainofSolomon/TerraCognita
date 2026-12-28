# The ladder of the sea, the shore and the way back

A plan, written by the ocean line on 24 December 2026 before building. The owner: "design systems for allat once you're ready. keep in mind hierarchy of things. they dont happen in isolation." and "no LEAPS".

What is built is said to be built. Everything else on this page is a plan. The science behind it is in `docs/research/body-plans.md`, `movement-and-shore.md`, `aquatic-life.md`, `senses.md` and `temperature.md`.

## 1. The order of things

Nothing here stands alone. Each layer reads only the layers above it, and each rule is one physics for everything it applies to.

| Layer | What it is | Reads | State |
|---|---|---|---|
| **1. The world** | Its pull, its sun and the sun's age, its tilt, its ages of warmth and cold | Nothing | Built: `World` in the sea lab, `sea::heat::Ages`, `heavens::sun` |
| **2. The place** | Light at a depth, warmth and its swing through the year, waves, the weight of the water, how much drifts and falls, how much air the water holds, ice | The world | Built in the lab's strip. In the world itself only the year's mean warmth is read |
| **3. The body** | Three things together: its **frame** (what is seen), its **inside** (the four elements, not seen), its **doors** (the six senses) | Nothing: these are what is inherited | Frame built. Inside built. Doors on the lab's creatures since 24 December: eye, ear, nose and body earn, tongue and mind do not yet; eyes are drawn; a mouth is not yet a place (`docs/research/eyes-and-mouths.md`) |
| **4. What the body can do** | Stand, breathe, feed, move, strike, withstand, sense. Each is reckoned from layer 3 and layer 2 by physics | Body, place | Standing, breathing, feeding, withstanding waves: built. Moving, striking, sensing: plans, sections 4 to 6 |
| **5. How it lives** | Its way of feeding; who eats whom | What bodies can do | Built, coarsely: seven ways and a sum of who hunts and who is hunted. Section 6 makes it one chain |
| **6. Descent** | The three paces: a line slides, a line parts, something new begins slight | How it lives | Built |
| **7. Between the waters** | The strand, the land, fresh water, and back | All of the above, twice: once for each medium | A plan, sections 7 and 8 |

**One rule for all of it.** A body is never told what it is. It has measures; the place has numbers; what it earns follows. A "fish" is not a kind of thing in the engine: it is what a two-sided body with a stiff rod, muscle in blocks and a flat tail is called once it swims.

## 2. No leaps: what that means on every layer

| Where | The rule | Held by |
|---|---|---|
| Measures of a body | At most 6 in a hundred a step | A test, built |
| Counts | One at a time | A test, built |
| A new part | Begins as a stub, or as a small copy of a part that is there | A test, built |
| A new ability | Lets measures leave where they were held; it draws nothing | Built for the frame. To be kept for the inside and for moving |
| The inside | Each element is a number that slides like any measure | Planned |
| A new way of feeding | Only if the body can already do what it takes | Built |
| From water to land | No step: a site that is under water a little less of the time than the last. A body is never "a land animal": it is out of the water for a share of its time, and that share slides | Planned |
| What is lost | Is gone. A line that comes back to the sea keeps its lungs | Planned |

## 3. The inside of a body: the four elements

The owner: "abstract away organs in creatures; they exist, and they're developed as part of the evolutionary process, however, excepting things like external glands or skin/hide/eyes, not seen", "an abstract internal framework which itself also grows across evolutionary timescales", "see how buddhism treats it ... the framework is paramount and should not be disputed."

The framework is taken as it stands: a body is earth, water, fire and wind, within as without. The engine keeps no list of organs. It keeps **four numbers for the inside of a body, one for each element**, each from 0 to 1, each inherited, each sliding by small steps, each costing upkeep by its size. An organ is what a high number *means*; it is never drawn.

| Element | What it does in the body, by the texts | In the engine | Begins at | What modern science adds |
|---|---|---|---|---|
| **Earth** bears | Skin, flesh, sinew, bone, teeth, nails | How much of the body is hard, and how tough its hide: what it can carry, how tall it stands, what a blow does to it, what it strikes with | A film of skin | Skeletons outside or inside; bone that answers to load |
| **Water** holds together and flows | Blood and all the body's fluids | How far the inside may lie from the outside and still be fed: the size and thickness a body can have | Soaking through, cell to cell | A gut, then vessels, then a heart: each lets a body be thicker |
| **Fire** warms and ripens | Digestion, the body's warmth, ageing | How much it draws from what it eats, how fast it lives, and at the top whether it keeps its own warmth | Each cell digesting for itself | A gut with two ends; a longer gut for plants; warm blood, which is speed everywhere at the price of much food |
| **Wind** moves and swells | Breath; the winds through the limbs | Breath taken in, and force and quickness of movement | The beating of hairs on a skin | Gills, then lungs; muscle in sheets, then in blocks; nerves |

**The four hang together, as the texts say**: "founded on the earth, held together by the water element, maintained by the fire element, and spread about by the wind element." In the engine that is a rule, not an ornament:

- No element may run far ahead of the others. Wind (muscle) is worth nothing without water (blood) to feed it and earth (a frame) to pull against. Fire burns only what wind brings in as breath. So each element's worth is capped by the ones it rests on, by formula, and a body is only as able as its weakest element allows.
- That gives the grades of bodies that the record shows without naming them: cells together (all four near nothing); two layers (a little fire, a little wind); three layers (water rises, and the others can follow).

**What is seen of the inside:** skin or hide (earth at the surface: its pattern is `pattern.rs`), eyes and other doors of the senses, glands that open outwards (venom, slime, ink, light), and what the body does. Nothing else.

**The six doors** stay as they are in `sea/senses.rs`: eye, ear, nose, tongue, body, mind. A door is a part of the body like any other; what it is worth follows from the place (an eye in the dark is worth nothing). They are on the lab's creatures, and none runs ahead of the inside: past sight in the skin, an eye is held back by the body's wind (`Senses::within`). Sight in the skin is the eye door at its faintest; a tremble of the water felt on the skin is the body door, and from far it is the ear's: no seventh sense.

**What this replaces.** Today the lab has stand-ins for parts of this: `guard` (earth), a rule of thumb for how thick each grade of body may be (water), nothing for fire, flags for wind ("it moves", "it swims"). The inventions of today's list that are really grades of the inside (a front and a back, canals) become what they are: thresholds of the elements.

### Earth at the surface: hides, armour and natural weapons

The owner: "there should be the means for things like for example scales, or ceratinous growths like horns, claws, talons, beaks. these have their own hardness to them ... armour, or natural weapons. such things should have a more mineralised look to them, keep it within scientific bounds"; "armored hide too like in the case of a rhinoceros"; "or the sunfish's qualities".

What covers a body and what it strikes with are the earth element where it shows. Three numbers say what a covering is, and they are not the same thing:

| | What it is | What it is good for | Living examples |
|---|---|---|---|
| **Thick** | How deep the hide is | Keeps a wound from what matters; in the sea, a float and a frame as well | The sunfish's layer of jelly under the skin: a quarter of a small fish's weight and nearly half of a large one's. It floats the fish and is what its muscles pull against |
| **Tough** | How much a blow it soaks up in giving way: fibres, crossed and ordered | Turns a point without breaking; bends with the body | The rhinoceros: skin three times as thick as an animal of its size should have, of straight fibres in an ordered weave. It is the stuff, "rather than just its disproportionate thickness", that makes it armour |
| **Hard** | How little it gives: horn, lime, glass, and at the top teeth | Spreads a blow, blunts a point; is itself a point or an edge | Scales, shells, plates; horns, claws, beaks, spines |

**Hard stuff comes in grades**, and a line climbs them one at a time:

| Grade | Stuff | Where |
|---|---|---|
| 1 | Horn: the body's own fibre, hardened | Claws, beaks, horn, the scales of reptiles, baleen |
| 2 | The same with lime laid into it | Shells of crabs |
| 3 | Lime | Shells, corals, the plates of urchins |
| 4 | Bone and tooth | Skeletons within; teeth |
| 5 | Glass | The needles of glass sponges |
| 6 | Tooth tipped with iron | The rasps of some snails and their kin, the hardest things any animal makes |

(This table is from general knowledge and was not checked.) Harder is dearer to lay down, heavier to carry, and more brittle. A grade is a rung: it needs the one before.

**Hard things have their own geometry.** They are laid down from a root and never reshaped. So every one of them is a cone, straight or curving by the same share all along its length: a horn, a claw, a beak, a tusk, a spine, a shell. That is the same spiral as in `docs/research/body-plans.md`, for the same reason.

**The look.** The owner asked for a more mineral look for these, and here it is right: what is hard is drawn with three flat sides and sharp edges, pale and dull beside the flesh it grows from, and it does not sway.

**Built today**, as a first step: an outgrowth of the frame has a hardness that slides like its other measures, in lines that can lay down hard stuff. Hard rods are spines and horns, hard jointed ones claws, hard flat ones plates. They catch nothing any more; they cost more than flesh; and hard points that stand out as far as the body is long halve what is eaten of it. That last number is a stand-in until section 5 is built.

**Scales, as the owner set them out** (24 December): "scales could work similar to moss in that they layer over the body except around the mouth orifice, eyes, and whatever passes for limbs." That is how they will be built. Moss in this engine is not a shape: it is a cover laid over a surface by an amount that differs from place to place, through which what lies beneath still shows (`planet.wgsl`, `moss`). So a coat of scales is:

- one number for the line, **how much of the trunk it covers**, sliding from nothing like any other measure, in lines that can lay down hard stuff;
- an amount at each place on the body that the grower works out and the surface is drawn by: full on the trunk's flanks and back, **fading to nothing towards the mouth, around each eye, at the root of each outgrowth and along the outgrowths themselves**, and thinner where the body bends most;
- its own surface, from `pattern.rs` (scutes and flakes are there), its own colour from what it is made of, and its hardness and weight in the body's reckoning: it guards what it covers and nothing else, so the bare places are where a strike goes in (section 5).

A coat begins as a few hard grains in the skin and closes over ages: no leap. It needs the mouth and the eyes to be places on the body first, which is the rung of the doors.

**Not built:** thickness and toughness of the hide as numbers of their own; the grades; scales as a covering of the trunk (the surface patterns for them exist in `pattern.rs`: scutes, flakes); beaks and teeth, which need a mouth that is a part of the frame.

## 4. Moving

One reckoning for every body in every medium. The medium is four numbers: how heavy it is, how sticky, how much of a body's weight it carries, how much air it holds.

| | Sea water | Air | Fresh water |
|---|---|---|---|
| Weight carried | Nearly all | None | Nearly all, a little less |
| What resists | The medium: drag by shape and skin | The ground, and the body's own weight | As the sea |

**In a fluid.** Top speed is where the power of its muscle (wind, by the bulk of the trunk that can serve as muscle, warmer is faster) equals the power that drag takes (the body's wetted surface and its cut across, by its shape, at that speed cubed). Shape is read off the frame: how long for its width, where widest, what sticks out. Skin: hardness roughens it, grooves in the hide undo that. The drive is read off the frame too: a flat tail on a body that bends (a wave), paddles (rings of flat outgrowths), a jet (a hollow body), hairs (the very small).

**On the ground.** Speed by length of leg and how often it swings, up to the pace at which a body of that leg must leave the ground; the pull of the world sets that pace. Weight must be carried: legs under the body, earth in them, by the cut through them against the weight above.

**The hump.** A sprint lasts as long as the store of fuel; a large body needs longer to reach its speed than its store lasts. So top speed is reckoned with both, and the fastest are of middling size, in any medium.

**Turning.** By the surfaces a body can push sideways with. A body of two sides has them; a round one has not. That is to be reckoned, not granted: it is the test of whether two-sidedness earns its keep in the lab.

**What it is for.** Catching, getting away, reaching new ground, and paying less to cover distance. Section 6.

**Rungs** (each needs the one before; each begins slight):

1. Hairs that beat: creeping at a hair's breadth a second. (Founders have it.)
2. A body that squeezes itself along: muscle in sheets against a skin held taut. Needs a little wind.
3. A stiff rod along the back: the body bends as a wave and does not shorten. Needs earth along the axis.
4. Muscle in blocks along the rod: the wave grows strong.
5. A flat tail; then fins along back and belly to keep from rolling; then paired fins to steer. Rings of the frame, as any outgrowth.
6. A hide of scales; grooves in them.
7. A float of gas, to stop sinking. With it comes a depth it cannot go below.

Jointed legs are another ladder from rung 2: a hard coat in pieces, then the same outgrowths with joints.

**How to tell it worked.** A spindle four to five times as long as wide comes out fastest for its bulk, without having been told the number. The fastest of a run are of middling size. A body of two sides out-turns a round one. Speeds lie within what is measured for real animals of that size and warmth.

## 5. Striking and being struck

The owner: "objects and creatures etc should carry a damaging property to them when sufficient velocity leads to them slamming into another creature. spiked vs blunt, etc. serrated ... this is tied up in our physics system, so make sure it's congruent!"

**One rule for anything that hits anything**: a tooth, a claw, a spine sat upon, a tail swung, a falling stone, a body thrown against a rock by a wave.

- **The blow** is the energy the striker brings: half its weight times the square of the speed at which the two meet. The speed is section 4's; a falling thing gets it from the world's pull.
- **The contact** is how that energy is brought to bear. Four numbers of the striking part, read off the frame and the earth element:

| | What it is | What it does |
|---|---|---|
| **Fine** | How small the area at the tip | The smaller, the higher the pressure: it opens skin with a light blow |
| **Flat** | A blade against a cone | Goes in with less, and cuts when drawn along |
| **Toothed** | An edge in points | Tears what is tough and stringy, which a smooth edge slides over |
| **Stout** | How well it stands the blow itself | Fine and flat things snap. A part that breaks does its harm once |

A blunt part is one that is not fine: all of its blow goes in as a shock. That is the only way through armour too hard to pierce, and it needs weight and speed.

- **The target** answers with its earth: how tough its hide, how thick, how hard. Tough hide soaks up energy in giving way; hard armour spreads the blow over its area and turns points aside; thickness keeps a wound from what matters.
- **The harm** is what is left of the blow after hide and armour, set against the size of the body. It is one number from a scratch to a kill, by degrees. No rule turns on a border.
- **Glands** that open through a striking part (venom) carry on after the blow: a little harm for a long time. They are seen.

**Why it must be this and nothing simpler**: it is what makes hunting a matter of the two bodies that meet. A spike is worth nothing against a shell and everything against soft flesh; a shell is worth nothing against a hammer; speed makes a light body dangerous. Arms races then run by themselves, and they run down the same ladder for hunter and hunted.

**How to tell it worked.** In seas with piercing hunters, armour rises, and then blunt strikers appear. Spines appear on what is hunted by swallowers. A stone falling on a world of weak pull does less harm than on a heavy one, by the same formula that reckons a bite.

## 6. One chain of food

Today the lab adds up "what hunts" and "what can be eaten" at each site. That becomes a meeting of bodies:

- Whether a hunter **finds** its prey: its doors against the prey's hiding (the place decides which door counts: eyes by day, nose and body in the dark).
- Whether it **reaches** it: its speed and turning against the prey's (section 4).
- Whether it **takes** it: its strike against the prey's earth (section 5), and its gape against the prey's size.
- What it **gets** of it: its fire (digestion) and the prey's bulk.

Each is a share between 0 and 1, by degrees; the four multiplied are what a hunter earns from a kind of prey. A grazer on weed is the same chain with a prey that does not flee. Size then matters as it does in the sea: most hunters take prey a tenth of their own length, because of gape, speed and the worth of the meal, and none of that is written in.

**What a mouthful is**, beyond whether it is caught, is one record for land and sea: `crates/worldgen/src/fare.rs`, the plant line's (how much it gives; what its poison does and how late; what touching it does). Since 24 December every kind of the sea lab carries it. Two things go up the chain with a mouthful and are the same mechanism: **poison**, which the eater then carries without having made it, and **the warm stuff of colour**, which no animal can make (`docs/research/pigmentation.md`).

**Diet shapes the body through fire**: a long ripening for plants needs a long gut, and a long gut is bulk, and bulk is drag. That is why a grazer is not built like a hunter, and it follows from sections 3 and 4.

## 7. The strand: from the sea to the land, by degrees

The owner: "fish obviously dont just leap onto land, they might spend time in shallows or w/e for millennia."

**The place.** The lab's strip gets sites above its first one: shallows that are warm, still and short of air; flats that the tide leaves bare for a share of every day; ground wet only by spray and rain. The tide's height comes from the sky (`heavens`: the moons). A site is a number: the share of the time it is under water.

**The body.** Nothing is "amphibious". Every body bears being out of water for a share of its time, and pays or gains by five things there, each from section 3 or 4:

| What the air asks | Which element answers | First use, still in the water |
|---|---|---|
| Breath from air | Wind: a gut that takes a gulp of air | Warm, still shallows where the water holds little |
| A body held up | Earth: stiff fins to prop with, then a frame that carries | Pushing along the bottom among weed |
| Not drying | Earth at the surface: a hide; slime (a gland) | Lying bare at low tide for an hour |
| Seeing in air | The eye door: larger, on top of the head | Looking out over the water for prey |
| Moving without water's push | Section 4, on the ground | Wriggling from pool to pool |

Every one of them pays off first in the water, where the body already lives. None is for the land. That is what the record shows (eyes before limbs, fingers on animals with gills), and it is what keeps this free of leaps: selection never has to reward a thing that is useful only later.

**What draws a line up the strand**: no large hunters there; food washed up; air. **What holds it back**: weight, drying, the young. The young are the last tie: eggs in water hold a line at the shore until it carries water with its eggs.

**Where the lines hand over.** A kind that spends most of its time out of water is given to the land lab with its frame, its inside and its doors, as the notes in `docs/life.md` foresee. The plants went the same way earlier, by the same strand, and the land lab has their ladder (`docs/plant-ladder.md`).

**Order on the ladder** (each begins slight, each needs the one before): air gulped in the gut; fins that prop; a neck (the head turns without the body); eyes on top, larger; fingers in the fin; a frame that carries the belly off the ground; a hide that keeps water in; an egg that carries its own water.

**How to tell it worked.** In no run does a kind's share of time out of water change by more than a step. Breathing air arises before propping, propping before carrying. It takes some tens of millions of years, not one. On a world with no tide it takes far longer or does not happen.

## 8. The way back

The owner: "land life returning to water, fresh or salt."

It needs no rules of its own. It is the same strand walked downwards by a body that brings the land with it:

- It **keeps its lungs**: wind from air, for good. So it must come up, and its dives are as long as its store.
- It **keeps its warmth**, if it has it: then it needs a thick layer under the hide, and a large body loses less. So those that return grow large, as they have.
- Its **legs slide into flippers** by section 4: in water a broad short limb earns more than a long thin one. Its body slides into a spindle by the same.
- Its **bones** grow heavy while it wades (ballast pays where it must stay down) and light again when it swims fast in open water. Earth sliding up and down, as the record shows.
- **Fresh water or salt** is one more number of the place, and a body's range of salt it bears is inherited, as agreed with the plant line.
- Its **young**: an egg with its own water must be laid on land. That ties it to the shore until it bears its young alive.

**How to tell it worked.** Lines that return do so by way of the shallows, over millions of years. None regains gills. Those that go furthest are large. Flippers, a spindle and a tail fin come out alike in lines that are not kin.

## 9. The rungs so far, and those missing

Built in the sea lab, each tied to what it needs:

`soaking` → `canals` (a body that pumps) → `a skeleton of glass`
`soaking` → `polyps that sting` → `colonies` → `a skeleton of lime` or `of horn`; → `algae in the flesh`; → `a bell to swim with`
`soaking` → `combs that beat`
`soaking` → `a front and a back` → `tubes` or `a shell` → `a shell that floats`; → `a body of plates` → `legs of water`; → `microbes that feed it`
weeds: `a holdfast and blades` → `bladders of gas`; → `roots in sand`

Built on 24 December, out of this order because the owner asked for them and because they stand on what is there already:

- **The inside as four elements** (section 3): `sea/inside.rs`. Earth took the place of the armour number; water and wind together say how thick a body may be and still be fed; fire is how much it draws from its food and how fast it lives, and how much air it needs; wind is the water it moves past itself and the force it walks and seizes with. Each is worth only as much as those it rests on carry. **The build sets how far each can go** (cells together; a body that pumps; a hollow that digests; three layers), and **an invention needs an inside grown up to it**: a hollow that digests needs some fire, a head some fire and wind, hard stuff a skin to lay it into. After 600 million years the lab's window names most animals "a hollow that digests", some "cells that have begun to differ" or "cells together"; none had reached "blood, a gut, muscle" in the seas looked at. Heads arose in 4 of 5 seas in 1,000 million years; the chance of that invention was raised from 0.07 to 0.16 when it began to need an inside, which is a choice like all such chances.
- **The strand** (section 7), the sea's side: `docs/strand.md`.
- **Eaters grow used to poison** (section 6): every animal has a number for it, with an upkeep. A poison guards the less the more used to it those are that eat at a place; what is used to it eats what others must leave, and keeps of the poison only what it can bear. Three seas after 600 million years: 25 to 48 kinds of about 108 sicken or worse (it was 89 to 95), 4 to 13 are poisonous (30 to 38), none deadly (3 to 17). Armour rose again, from 0.17 to about 0.26; kinds with light of their own are 95 of 380.
- **Colour by part**: outgrowths hold more of a body's vivid stuffs than its trunk, by a number that slides (`docs/research/pigmentation.md`).
- **Light and flow shared by height** (the plant line's finding on land, `docs/life.md`): a stand takes from another by how much taller it is.
- **Colour from what a body is made of**: `docs/research/pigmentation.md`. How well a thing is seen is reckoned from the light that is left and what lies behind it; *who* sees waits for the doors.
- **Open water as a room of its own.** What is afloat stands in the way of what is afloat and not of the ground, and has the more room the deeper the sea (a quarter of a floor's room over shallows, four times over the deep). What is afloat cannot graze or eat mud. After 600 million years two seas of four held 15 and 24 kinds afloat, of 110; after 1,200 million, three of three held 12 to 33.
- **The bell as a body.** A polyp that has been set free may tip over by small steps and hang mouth down: the frame's measure of standing now runs below nothing, to -1. A bell beats, and works the more water the more hollow it is and the further it has turned over; that number is a stand-in until moving is reckoned. In one sea of three, after 1,200 million years, 13 of 29 kinds afloat were bells, 10 to 27 cm across, with 16 to 25 arms. In the other two none had the invention. The old builder of bells (`sea/medusa.rs`) and its exotic kinds are still not used: what a frame cannot say (a float with a sail, a colony strung along a stem) cannot arise.
- **Poison and sting** by the shared record, costing growth and guarding against what eats; poison and the warm stuff of colour handed up to who eats.

Missing, in the order to build them:

| Rung | Needs | Begins as |
|---|---|---|
| The four elements in place of the stand-ins | Section 3 | The numbers the founders would have: near nothing |
| The six doors on the lab's creatures | The elements | A patch of skin that tells light from dark |
| Moving reckoned | Elements, frame | Section 4, rung 1 |
| A stiff rod; muscle in blocks; a flat tail | A front and a back; wind; earth | A thread of gristle |
| A hard coat in pieces; jointed legs | A front and a back; earth | A thicker skin with seams |
| Striking and withstanding reckoned | Moving | Section 5 |
| One chain of food | Doors, moving, striking | Section 6 |
| A float of gas; the weight of the water as a cost of its own | Moving | A pouch of the gut |
| The strand | Tides from the sky; all of the above | One site that falls dry for an hour |
| The way back | The land lab's animals | The same strand |
| The first act: single cells | Nothing | The first cell, the only thing that is fixed |

## 10. What stays wrong until then

- **No fishes.** There is nothing in the lab yet that could make one: no stiff rod, no muscle in blocks, nothing judged by its speed. The bodies that crawl do so on rows of feet, because that is all a front and a back can grow today.
- **What swims earns nothing by moving.** The owner asked (24 December): "why would swimmers be losing? is this congruent with the science?" It was not: open water is the largest place there is and jellies are among the oldest animals. Two of the causes are mended (below, "Built on 24 December"). The third stands: speed is not reckoned, so what swims cannot chase, flee or follow its food, and no body is ever shaped by the water it moves through. That is "moving reckoned".
- **Hunting is a sum, not a meeting.** Section 6.
- **The sea was far too poisonous; mended the same day** (section 9). What stays wrong: eaters are still a sum at each place, each with one number for all poisons. No eater learns which kinds to leave, so there are no warnings.
- **Weeds are still mostly crusts.** Since light is shared by height a few rise to 5, 17 and 69 m; most do not. Nothing rewards a wide canopy over a small foot.
- **A body has no youth.** One border stands in for it: a weed must be able to live, small, on its own ground.
- **Gravity shows little** in the sea lab, and rightly: water carries most bodies there. It will show on the strand, in armour that must be carried, and in bone.
- **The lab's seven ways of feeding are still a list**, and so is its list of inventions. Sections 3 to 6 are what lets both follow from the body.

## 11. The kingdoms part in the first crust

The lab used to begin with two founders, a crust of weed and a crust of
sponge: the split between plant and animal was taken as done. Now it
begins with one crust, of cells without walls, that soaks up what is
dissolved. The kingdoms come out of it, by what a line's cells take up:

- **Light-eaters kept in every cell, and a wall round each: a weed.** Only
  where there is light. The wall holds the body up for nothing and shuts
  the cell off from swallowing, from muscle and from nerve. So a weed has
  no doors, which is the rule for plants, now with its reason.
- **A wall, and threads that soak up the dead: a rot.** Walled like a weed,
  fed like an animal. It lives on what has settled in the mud and does
  not have to go to it.
- **Cells kept bare: an animal.** Everything an animal builds (canals,
  polyps, combs, a front and a back) stays open to it.

Both steps come only to a crust that has built nothing else, and a wall
is for good: no walled line takes an animal's invention, and none loses
its wall. The first crust stays, as before, and where none is left one
forms again; so a weed can arise more than once, from crusts that are
not each other's kin, as the green, red and brown weeds of Earth did.

Measured, five seas of 600 million years: the first weed after 6 to 14
million years, the first built animal after 10 to 28, the first rot
after 2 to 73. At the end each sea held its 34 kinds of weed and 75 or
76 of animal, and one rot or none.

**Weak points.** On Earth this happened among single cells, a thousand
million years before bodies; here it happens in the lab's first crust,
which stands for them. On Earth the light-eater came first and the wall
after; here they are one step. A rot hardly holds on: it is counted
among the animals and gives way to them, it has no inventions of its
own (no threads drawn, no fruiting body), and it wears a crust's skin.
Nothing ashore knows of it yet. A sponge's skins (pores, sieves, pipes,
cells) are now only a sponge's and the first crust's: what has polyps or
combs no longer wears them.

## 12. Rot on the land, and fungi at the roots

What the land lab (`descent/evolve.rs`, `descent/fungi.rs`) already had
before this: a rotting crust comes ashore with the first green mat;
fungi live on bare wet ground, turf, litter, dead wood and living
trunks; what they eat of litter and dead wood becomes soil; and a plant
earns more on better soil. So rot on land was there, and it was there
from the start, as on Earth.

New here:

- **A sixth place for a fungus to live: the roots of living plants.** It
  lives on the sugar of the plants that stand at a site, and its threads
  break rock into soil. Any line of fungi can come to live there, as any
  can come to live on wood.
- **What the plants have of it.** Where such fungi hold ground, a plant
  finds the ground better than it is, by up to six tenths of what the
  soil lacks, and gives up to a tenth of what it earns. So on bare rock
  the partnership pays, and on the best soil it costs a little. It asks
  nothing of the plant: no invention, and no roots, as the first plants
  of Earth's land had such fungi before they had roots.
- **The sea hands its rots ashore,** as it does its weeds: what holds the
  top of the strand goes through the same door, and the land takes it
  as a fungus.

Measured, three lands of 400 million years: fungi at roots from the
first million years on; at the end 12, 18 and 21 of the 40 kinds of
fungus lived there. The first mat on bare rock earns 0.013 more with
them than without (of a rate around a twentieth); on the best soil
0.005 less.

**Weak points.** The numbers (six tenths, a tenth) are set by hand from
what is measured in living plants, not derived. A fungus at roots feeds
on how much plant stands at a site, not on what those plants earn. Every
plant is a partner to every such fungus: there are no pairs, no plant
that cheats, none that has given the partnership up. Half of all kinds
of fungus at roots may be too many; nothing holds it down but crowding.
Whether the land's plants now spread to poor ground sooner than before
was not measured. Nothing on land eats rot yet, because there are no
animals on land: that is the next rung, and the door ashore still has
no branch for them.

## 13. A quality pass: shells, rings, worms' skins, tails

- **A coil is wound as a shell is.** A trunk coiled half a turn or more
  widens by the same share with every turn and stands just so far from
  its axis that each turn lies against the one before: the one way a
  coil can grow at its mouth alone and keep its shape. How fast it
  widens is how pointed its hind end is (1.3 to 3.5 times a turn);
  `rise` draws the old turns out to one side, from a flat spiral to a
  spire. Below half a turn a trunk is only bent, and between half and a
  whole turn it passes from the one into the other, so nothing leaps.
  What a shell bears it bears on its outside. Before, a coil was a
  spindle bent round, thick in the middle and thin at both ends, with
  its turns through each other.
- **Rings, not a saw.** A waist between two pieces is no deeper than a
  quarter of the piece's length (it was half).
- **A worm's skin.** A soft body with a fore end, lying, with nothing on
  it, wears warts, rings, colour or bare skin and nothing else. With
  nothing near that it can make, a misfit skin falls back on what its
  build makes first (a sponge its pores, a worm its warts and rings)
  and no longer always on bare skin.
- **No wave or tail on a ball.** Muscle in blocks and a tail come only to
  a body that lies and is longer than it is wide (girth at most 0.6).

**Weak points.** The mouth of a shell is closed over like any end, not
open with a lip. The size a coil is reckoned to have (`worth`) is still
the old estimate and not the wound shell's. A body that has the wave
may still grow round afterwards; nothing but drag holds it. The weeds
are mostly a dome with a tuft: the holdfast outweighs the blades. A
drum lying on its side with eyes on its end still comes up. Seen on
one sheet of 48 bodies from three seas, not counted.

## 14. What holds a sea back: a measurement

Counted in three seas of 1000 million years, with the test
`what_holds_a_sea_back` (ignored; run it with `--ignored --nocapture`).
The lab now keeps a `Tally` of what was tried and what came of it.

1. **Nothing makes a body long, so nothing swims by a wave.** Of the
   kinds with a fore end, the middle one is as wide as it is long (0.72
   to 1.06); half of them lie. Muscle in blocks could have come 1137 to
   2180 times and was barred every time. No tail came in any sea. A
   crawler earns nothing by being long: no gut that digests more for
   its length, no crawling that goes by length. Speed is rewarded, but
   only once there is something to drive it. The rule of section 13,
   that a wave comes only to a long lying body, is right and turned a
   weak spot into a shut door: before it, tails came, on balls.
2. **Every kind with a fore end that is left has a shell, a tube or a
   body on fives:** 17 of 17, 32 of 32, 18 of 18. The naked ones, worms,
   which are where fish come from, do not last. Why was not found.
3. **Polyps take the room.** The animals stand at their most (76 kinds)
   in 92 to 94 parts in a hundred of all steps, and 41 to 55 of them
   are polyps. Whatever comes new must put something out. A rot was
   made 18 to 22 times a sea and none is left; combs 2 to 4 times, none
   left; sponges 1 to 4 kinds, bodies on fives 1 to 5, legs 1 or 2. The
   limit is by kingdom only: one build can fill it.
4. **Selection is weak.** Thirty-one in a hundred variants would earn
   more than their parent; four in a hundred take its place. A better
   variant wins about one time in eight, because what it gains is small
   against the measure `SURE`. A line takes 235 to 1057 changes in 1000
   million years, each of a few parts in a hundred.
5. **Bodies stay small.** The middle animal is 1 to 4 cm; the smallest
   stand at the least size there is.
6. **For most inventions the throw is what is missed,** as meant. Lime
   and horn are held back four times in ten by an inside not yet grown
   to them.

**Not measured.** Whether a variant that changes every measure at once
hides good changes behind bad ones (it is how `vary` works; the count
of 31 in a hundred says it is not the worst of it). Why the naked
kinds die. What the limit of 76 costs against a larger one.

## 15. A trial: the kinds of the table as families

The owner, looking at the lab's bodies beside the kinds of the table
(`dwellers.rs`): "our prebaked creatures were more complex, more
exciting to look at", and that this had been said several times and
nothing done with it. Both are so.

The trial, `examples/families.rs`: a family is the kinds of the table
of one build (the jellyfish with a bell, the clams, the anemones). A
member is two of those crossed, with every measure off by up to a third
or so: size, counts, width, thickness, colours, surface, and for a
jellyfish the bell's height, flare, crown, lobes, tiers, tentacles and
arms. It is grown by the growers the table's kinds have always had.
Sixty members were drawn, twenty of each family.

What it shows: every member is whole and reads at once as what it is,
and no two are alike. The lab's bodies after 1000 million years do
neither.

**Weak points.** Nothing chooses a member: no place, no pressure, no
history. The measures are off by chance and not for a reason. Only
three families, drawn once and looked at, not checked by any test
(format and lint pass; the whole suite was not run again, since only
an example was added). Crossing two kinds can give what no grower was
made for; none broke on this sheet. The clams differ least.

## 16. A beast of the land, designed

Asked for by the owner: a hybrid of a rhinoceros and a Komodo dragon "in
the prebaked style", from code alone, its patterns too; then with fewer
polygons, "more ps2", its hide "in line with ps2/morrowind", without
dithering, and with eyelids. It is `crates/worldgen/src/beast.rs`, drawn
by `examples/beast.rs`. One line was added to `lib.rs`.

- **Body.** One skin over 43 cuts from tail to snout, 36 of them when
  crunched; the folds of a rhinoceros part it into bands, and each kind
  of band wears its own hide. The first one stood high and looked mild;
  at the owner's word it now lies low, is long between its legs and winds
  from the shoulders to the tip of its tail, and its hips turn with it.
- **Head.** Cut in planes (`angular`): a flat crown, a ridge over each eye
  and a hollow under it, with the shadow painted in; spikes at the corners
  of skull and jaw; eyes slanted to the front; ears laid back.
- **Hides.** Beads, bosses, cracks and horn, each grown as heights by
  what makes the real one, then painted: light from above, brown dirt in
  the pits, stains, 64 by 64 points and 24 colours. Read smoothly.
- **Marks.** One reaction of two stuffs over the whole hide. It gives
  loops on the trunk and rings on the tail by itself, because the tail is
  thin; a test holds it to that.
- **Eyes** lie in the head between two lids. `eye` takes how far they are
  shut, from 0 to 1, so that they can blink; nothing blinks yet.

**Weak points.** It is designed and not evolved, and has no measures to
vary yet, so it is one beast and no family. It does not move and is not
in the game: its corners carry more than the game's plants and sea life
do, so it needs a drawing step of its own. The scales are drawn out long on the legs.
The bodies of the sea have no lids; most fish have none either.

## 17. The upright monitor, and one painted skin

A lizard that stands as a person does: `beast/upright.rs`, drawn with
`--example beast -- out.ppm upright`. The first try, a person in a
lizard's skin with gold on it, was thrown out by the owner; the pictures
that came with the "no" showed what was meant. No real person was a
model for either. It wears nothing: "clothes come later".

The owner then said to look at how Morrowind, King's Field and Queen's
Domain treat their textures. Looked up: the guidelines of Project
Tamriel, who make new content in Morrowind's style (values pressed into
the darker half, warm and cool run into each other, lumps of middling
size, the same size of dot over a whole model, a texture that brings out
the model's shape), and reviews of the other two (tiny unfiltered
textures; mud on purpose; dots seen up close). That none of them wraps a
creature in a repeated pattern is a conclusion from this, not something
the sources say.

`beast/paint.rs` therefore paints one skin of 256 by 256 for a whole
beast: light from above, dark where parts meet (measured from how much of
the body stands around a spot), scales that are drawn in some patches and
lost in others, dirt that has run, stains, 96 colours, no dithering, no
smoothing. It is painted in space, so scales run on over joints.

The horned beast has since been painted the same way, at the owner's word,
and the repeated hides of section 16 are gone from the code. It is some
ten metres long, so its skin is 512 by 512: its dots are about as large
as the other's. Its marks lie under the dirt, worn off in places.

After that the owner had it built anew, with the head reworked "entirely":
`beast/horned.rs`. It is squat now, a short deep trunk clear of the
ground on thick bent legs. The first head was made of spikes and an open
mouth; the second is one skull, a rhinoceros's, with a lizard's long shut
lips, few teeth, a small sunk eye and one great horn. The lesson from the
upright monitor: one clean shape before any ornament.

Where two parts of a body meet, the paint of each now runs over into the
other (the owner saw an arm that ended like a sleeve). What is small, as
an eyelid, and what is horn, keeps its own.

**Weak points.** Dots change direction where one part meets the next.
Painting takes some seconds, so a skin must be made once and kept. Nothing moves, nothing
is in the game, and the arms look thin beside the trunk. Waiting: a
leopard with a wombat, a kangaroo with a crocodile, a nuthatch with a
pteranodon.

## 18. The quilled hound, and whites in the eyes

The owner gave a small beaked dinosaur with bristles and a cave hyena, to be
crossed by the same principles: `beast/quilled.rs`, 3036 faces, a skin of
320 by 320. The hyena's are the high shoulders, the sloping back, the round
ears, the fur and its stripes; the dinosaur's are the beak, the long tail,
the bare scaled shanks with three toes, and the crest.

- **Fur** is a new hide in `paint.rs`: locks that lie back and down, each
  dark where it comes out from under the one before it.
- **Stripes** come from the same two stuffs as the other marks. The only
  difference is that they are laid down while the body is still thin all
  over (`young` in `marks`), and what is thin takes bands.
- **Eyes** have whites on all three beasts. On a lizard or a rhinoceros the
  white hardly shows in life; here it is a choice, at the owner's word.
- **The eye is one painting, and so is what lies round it.** A first try had
  a clean iris as a face of its own and a bright glint, and it looked like
  glass stuck on. Now white, iris and slit run into each other, dull and
  dirty, under the shadow of the lids; each lid has one fold; the skin round
  the eye lies in a shallow hollow. Deep wrinkles, and bags below the eye,
  were tried and looked tired. An eye has 38 dots across. The
  face of the hound and of the horned beast is painted twice as fine as
  the rest; the upright monitor's is not. Finely painted, with a dull eye and
  much white, it lost its bite: coarse scales, a burning iris that fills the
  gap, and a sliver of white gave it back.
- **Where two parts meet the darker paint wins.** Before, a pale trunk
  bleached a dark limb that grew out of it.

**Weak points.** The crest is made of loose spikes, not hair. The tongue and
gums are plain colour. The upper locks of the ruff stand out more than the
lower. It does not move and is not in the game.

## 19. The upright ones as a people

At the owner's word they differ now: `Upright` in `beast/upright.rs`.

- **Two races.** Umber: brown and olive, red of eye. Slate: grey-blue,
  starved until the ribs show, its eyes yellow in the white too.
- **Two sexes.** He has a frill on rays round the neck, which can be spread
  or laid back (`frill`). She is heavier in the limbs, bent, with a hump,
  and has a thick ridge of cartilage over the eyes.
- **Fangs** (`fangs`, 0 to 1) from what they were to well past the lower jaw.
- **Eight fins** (`Fin`), each to be told by its outline alone: a saw of
  scutes, one round sail, two swept blades, long spines, two rows in a V, a
  waving ribbon, a fan on the nape, a broad leaf along the tail. Hers are
  the great ones; his are less than half as high.
- **His colours** (`show`): fin and frill are blood and gold, amber and
  verdigris or verdigris and orange in the umber race; violet and yellow,
  cobalt and ice or rose and cyan in the slate. Hers are those of her back.
- **Each its own** (`Upright::born(race, seed)`): lighter or darker, warmer
  or cooler, leaner or heavier, height, stoop. Most lie near the middle of
  their race. The same seed gives the same one.

- **Its own figure** (`own`, `beast/figure.rs`): what is drawn on fin and
  frill tells one from the other before colour does. One of six kinds (eyes,
  bands, rays, net, blots, zigzags) with all measures rolled, a second
  marking at rim or root, and seven great spots set down freely. The figure
  is the same on both sides of a frill, the great spots are not. A frill has
  its own number of rays, its own scallops, and here and there a ray that
  was broken off. Where there is no web, whole scutes wear the figure.

Joints are bone and do not thin when flesh does, which is what makes the
starved ones look starved.

Checked: 120 rolled ones are whole, stand on the ground and have under 5000
faces. **Weak points.** Webs are single sheets, so they must be drawn from
both sides. Every one needs a skin of its own, which takes a while to paint:
a crowd needs a few skins that are shared. Frill and fangs do not move yet.

## 20. What the men wear

At the owner's word, after pictures of the dress of desert peoples; the parts
were taken, not the pictures. `beast/robe.rs`, `beast/crown.rs`,
`beast/wear.rs`.

- **Six garbs** (`Garb`) of the same few parts: striped; pieced, with a hood
  and a veil of beads; stitched, a cloak with a veil of coins; tasselled, all
  black with a wound ring on the hood; mirrored; tiered, tied and dyed in
  rings. The three with a hood hide frill, headdress and fin.
- **Fourteen headdresses** (`Headdress`): rays, moon, sun, plumes, horns,
  serpent, laurel, net, shell, tower, coral, turban, fangs, lotus. Their
  metal and stones are each man's own.
- **All of it is painted** as the hides are. What is worked into a cloth is
  grown from where on it a spot lies: patches, stitches, beads, coins,
  mirrors, dyed rings, and a figure in every other stripe. Metal is hammered,
  stamped, engraved and tarnished; stones are cut; beads are drawn singly.
- Dyes, the order and width of stripes and the size of figures are each
  man's own.
- **The fitting room** (`beast/fit.rs`, `examples/fitting.rs`). Every triangle
  knows what part it is of. From the skin a line goes in, and if it meets
  cloth before it has left the body, the body pokes through there. Put on the
  leanest, heaviest, most and least bent of both races, the worst went from
  some 5100 square centimetres to about 220; most are under 160. `Fit` lets a
  garb out or in, and moves its hem. A page shows the same with sliders.

A dressed one has about 4200 to 5000 faces and a skin of 512 by 512.

- **The women wear a loincloth** in the style of the same six garbs: a sash
  with strands and a clasp, a long cloth before, and a flap over each hip, so
  that tail and fin are free. No more than some 50 square centimetres poke
  through on any body, mostly a hand that brushes the cloth.

**Weak points.** The cloth is one sheet, seen from both
sides.
What lies under it is still drawn. Hands that brush the skirt are counted as
poking through it. The lean slate one in tiers fits worst.

## 21. How they move

`beast/motion.rs`. An upright one has 31 bones, laid into the body it has.
A pose says where hips, feet and hands are and how the back is bent; knees
and elbows follow from the length of the bones, the tail from the ground.
Every movement is a pose for every moment, by formula, so it can be asked for
at any time and in any order.

- **Walk.** He goes 0.98 metres in a second, light, with his feet high. She
  goes 0.57: slower, wider, longer on both feet, swaying over the one that
  bears, with a drop at every step that runs up into the back.
- **Attack.** Drawn back slowly, let go at once, held a moment. He spreads his
  frill and rakes with one hand; she brings both down with her weight. Jaws
  open on both, and there is a mouth in them now.
- **Sit**, **sleep** (curled up, tail round, eyes shut, breathing) and
  **meditate**: half lotus, the right foot on the left thigh, the hands in the
  lap, the back straight, the lids low.
- **Cloth** hangs on the same bones, is pushed out of legs, trunk and tail,
  and spreads where it meets the ground. In the fitting room it also comes a
  little after what draws it.
- **Collision.** Hands and elbows do not go into the trunk or the thighs.
  `Rig::rods` gives all the flesh as rounded rods that move with the bones:
  what the game can ask for walls, for others and for what claws reach.

Checked for both sexes, robed and not: no bone is stretched, nothing jumps
(all but a blow stays under 7 metres in a second), what goes round closes, the
feet that bear stand still, no hand is in the trunk, nothing is in the ground.

**Weak points.** They are not in the game, so they meet no walls, no slopes
and not each other. There is no turning, running or stepping up, and nothing
between one movement and another but from standing. A spread fan of a robe
still comes to sharp corners on the ground.

## 22. What is under the skin

After a film the user gave, in which a body is built from the bones out and
set by its girths. `beast/body.rs`, `under.rs` and `soft.rs`.

- **Layers.** Every cut through trunk and limb holds so much frame (bone, and
  what the ribs hold), so much muscle and so much fat, as shares of the cut.
  The skin goes where they put it: as thick as the root of what is in it. The
  two races and sexes are now four pairs of numbers, how much muscle and how
  much fat, and look as they did before. Ribs show as far as nothing covers
  them, and shoulders carry the arms as far out as the chest is wide.
- **Girths and weight.** Neck, chest, waist, hips, tail root, upper arm and
  thigh in centimetres, and kilos from the volume of each layer. Common ones:
  brown he 450 and she 610 kg, grey he 290 and she 330. `Upright::measured`
  goes the other way: it makes one that has the girths it is told.
- **Peeled.** `Beast::peeled` gives the fat, the muscle or the bones alone,
  on the same skeleton, so that they move too.
- **Soft flesh.** Seven places sway: belly, throat, tail root, thighs and
  upper arms. How often one swings follows from how deep its loose flesh is.
  How far off it is at a time is the sum of what pushed it just before, so it
  needs no memory. In a walk her belly rolls 1 cm, a fat one's 2, and
  a starved man's not at all. It takes the pull of the world it is on.
- **Clothes** are cut to arm, thigh and neck.

Checked: layers lie in each other however much there is of them; a girth asked
for is met to 2 mm and the others stay; nothing leaps; the bones are within the
skin; no garb shows more than 205 square centimetres on any of eight bodies.

**Weak points.** The shares, weights and stiffness of flesh are chosen, not
measured on animals. The muscles are painted on one smooth shape, not made one
by one. The fitting room adds measures up in straight lines, so that far out
and with many at once its figures are a little off. `Rig::sways` looks at the
bones 30 times for one moment: for a crowd it must be worked out beforehand
for each movement, as the fitting room does.

## 23. People

`beast/human.rs`, `hair.rs`, `visage.rs` and `clay.rs`. A man and a woman, and
every build between lean, strong and heavy. No model and no picture: all of it
is formed and painted by the code.

- **Clay.** Bodies are told as how far a place is from the skin; lumps of
  bone, muscle and fat are pressed together, and few faces are laid over them,
  close together where there is something to see. Muscle shows where no fat
  covers it. Fat lies on his belly, and on her hips and thighs.
- **Heads are drawn to measure.** At first they were lumps too, and the jaws
  were wrong: the mouth lay 10 mm too high. Now a head is a profile, a width at
  every height, and a rounded section between. The measures are means of
  people: 100 adults in southern Spain (Lopez-Mateos and others, 2019: face
  135 mm wide in men and 128 in women, jaw 114 and 108, nose 37 and 31, mouth
  51 and 47), and two more studies for lips, chin and profile. A test holds
  the faces to them. The old rule that a face falls in three equal parts was
  not used: measured, it fails in most people.
- **What tells the sexes apart.** Him: a ridge over the eyes, brows low and
  straight, a longer nose with a hump, thinner lips, a wide jaw, an apple in
  the neck, the shadow of a beard. Her: an upright forehead, arched brows,
  larger eyes, fuller lips, a narrower jaw and neck.
- **Faces are painted**, as in the games of 2002: the sides of the nose, the
  sockets, the lips, the hollow of the cheek are light and shadow on a plain
  form. On skin the light runs on from face to face; hair and cloth stay hard.
- **Hair** of about 1100 to 1500. His: bowl, page, cropped, tonsure, long,
  curls; and stubble, short, full and forked beards, and a moustache. Hers: two
  plaits, a crown of plaits, coils over the ears, loose under a circlet,
  gathered in a net, one plait behind.
- **Linen.** He wears braies, she a shift.
- **Faces.** `features.rs` has twenty measures, each running from one end of
  what is found in people to the other, and eleven faces that are settings of
  them: oval, round, square, long, heart, diamond, broad, hawk, fine, gaunt
  and weathered. There are men and women of each. A test holds all 22 to about
  two standard deviations of what was measured in their sex, and wants each
  two to differ. Whoever chance makes has one of them, moved a little.
- **Six more styles**: his combed back, parted at the side, and knotted at
  the crown; hers a bob, a swept fringe, and a low knot with a pin.
- **Paint of the body**, `anatomy.rs`: collarbones, breast, belly, back, ribs,
  elbows, knees, knuckles and nails, the more the less fat lies over them. And
  on skin and hair lies what lies on the beasts: baked light, warm into cool,
  stains and dirt.
- `Human::born(seed)` rolls build, height, skin, hair, eyes and features. The
  common man weighs about 67 kg and the woman 54.

**Weak points.** Up to 7500 faces, more than the upright ones: too many for a
crowd, until a plainer one for afar is made. They have no bones and do not
move yet. His jaw is 5 mm wider than was measured, and hers 3 mm narrower. The measures are of Europeans; other skins have the same bones
under them, which is not so in life. All are adults of no certain age. They
are not in the game.

## 24. The three that were still owed

Three designed beasts, ordered long ago as pairs of animals. They follow the
quilled hound's rules: a spine of cuts, few flat faces, one small painted
sheet, eyelids, nothing generated by a model of pictures.

| Beast | From | File | Faces |
|---|---|---|---|
| Burrow leopard | leopard, wombat | `beast/spotted.rs` | 2,870 |
| Croc leaper | kangaroo, crocodile | `beast/leaper.rs` | 3,162 |
| Cragwing | nuthatch, pteranodon | `beast/cragwing.rs` | 2,517 |

New and shared: a paint for feathers (`Hide::Plume`), rosettes for a coat
(`Beast::rosettes`), and armour plates that sit on a slope.

They are drawn with
`cargo run --release -p tc-worldgen --example beast -- <out> leopard`, or
`leaper`, or `cragwing`.

Weak points:

- They are not in the game.
- The rosettes stretch into stripes on the legs, because a leg is painted from
  the same sheet as the body.
- The feathers read as rows of tiles from close by.

## 25. How those three move, and why

**Bones** (`beast/frame.rs`). One layout of 31 serves all three: six in the
back, a jaw, two ears, six in the tail, and four limbs of four, of which the
front pair may be legs, arms or wings. A pose says where feet stand and how
the back is bent; the rest follows from the length of the bones. Wing skin
hangs on no bone: it is stretched between the arm and the line from flank to
wing tip, so it folds when the wing does. Lids shut.

**Acts** (`beast/acts.rs`, one file for each kind). Every act is a pose for
every moment, by formula, and says how far it has carried the beast. A foot
that bears stays where it stands, in a curve and on the spot too.

| Beast | What it does |
|---|---|
| Burrow leopard | stands, walks (rolling, a wombat's), stalks, runs, leaps, digs, shuts its hole with its rump and kicks, sleeps |
| Croc leaper | stands listening, creeps on five (the tail is the fifth), feeds and throws its head back to swallow, hops, kicks from its tail, bites, scratches, basks with open jaws, sleeps |
| Cragwing | stands glancing, hops, climbs down head first, hammers with its whole body, spreads its wings and sways, takes off, flies, glides, lands, sleeps with its bill on its back |

**Ways** (`beast/ways.rs`): what each does when, and where it goes. It has
errands: one act along a way that is fixed when it begins, so where it is at
any moment is a formula. A new errand is chosen when the last is done or when
what it senses changes. Sensing is `sea/senses.rs` as it is: a door, an
object and attention meet, feeling comes with that, and an urge from the
feeling. The kinds differ in their doors and in what is pleasant to them.

- The leopard keeps near its hole and sleeps by day. What comes slowly it
  stalks, and leaps at from 4.2 metres. From what comes fast it runs home,
  and there it turns its back.
- The leaper feeds, and basks at noon. It stands up to look at whoever comes,
  goes off in leaps, and kicks or bites whoever is within 2.3 metres.
- The cragwing lives on the crags. On the ground it spreads its wings at who
  comes near, and flies when he comes nearer.

**Room.** Each takes three rounds of the ground, for head, trunk and tail. It
chooses only ways on which these are clear of crags and of each other, stops
for one that crosses, and flies round crags.

**Checked.** At rest the bones change nothing; none is stretched; nothing
jumps; what goes round closes; bearing feet slide less than 3 cm; no body goes
more than 7 cm into the ground. In 40 minutes of the yard, with someone about
who walks and runs: none in a crag, none in another, none leaping from place
to place, and every act seen. The same seed lives the same.

**Cost.** 2.8 ms for the bodies of fifty at once on one core of the machine
this was made on, without drawing. Deciding costs next to nothing.

`examples/pen.rs` is the same code built for a browser: the page of the yard.

**Weak points.**

- Not in the game. The ground is taken to be flat, and crags to be upright
  blocks with flat sides: no slopes, no steps, no water.
- They keep clear of each other but do nothing with each other: no hunting,
  no young, no herd. A kick or a bite does not move or hurt anyone.
- When one act goes over into another, feet slide for a third of a second.
- Body parts of one beast may pass through each other: a tail through a leg
  when it is curled up.
- The senses were made for water. Reach by ear and by scent is taken over
  from there and is not measured for air.
- The quilled hound, the horned one and the people have none of this yet.

## 26. What they are like, what they see, and what they weigh

Asked for: ways that follow from what a beast is like and what it sees; a
cragwing that holds on to what is there instead of standing on a wall; and
weight, wind and strength in all their movements.

**Nature** (`beast/nature.rs`).

| Beast | Lives | Its own kind | Takes fright | Light | Weighs |
|---|---|---|---|---|---|
| Burrow leopard | by hunting | keeps away | little | seeks shade | 370 kg |
| Croc leaper | by what it finds | likes it near | fairly | seeks sun | 313 kg |
| Cragwing | by not being caught | flocks | easily | hardly minds | 74 kg |

Of many ways it could go, a beast takes the one it likes best, weighed all
along: shade, its own, what frightens it, walls to keep to. The leopard comes
from where it is not seen and against the wind, and is a stone when it is
seen. The leaper goes to where others have dug. When one cragwing flies up,
so do those near it. How near is too near follows from how easily it takes
fright. Anyone may be food, hunter, kin or nothing to another; `ways.rs` reads
that from how the two live.

**Eyes.** How far each eye is turned aside is measured on the body as it is
built. What both eyes see is known for what it is; one eye notices what
moves, and little that is still; the rest is blind, and so is what a crag
hides. Measured so, the leopard turned out to have the eyes of something
hunted. They now look ahead.

| Beast | Both eyes | Either eye | Blind behind |
|---|---|---|---|
| Burrow leopard | 53 degrees | 286 | 74 |
| Croc leaper | 21 | 318 | 42 |
| Cragwing | 6 | 334 | 26 |

**Holding on** (`beast/cling.rs`, `beast/yard.rs`). A crag has ledges on some
sides, and two sides of six are sheer. The cragwing hangs as a bat does. Each
foot and each thumb looks for a ledge of its own within reach; as the body
goes on they let go one by one and take the next. It stays only with three
holds or more, one of them above it, that bear its weight and the wind on it.
It does not fly to where there are none, and leaves when a gust is too much.
None of this is a pose made beforehand.

**Weight** (`beast/heft.rs`). Every joint is a weight on bones of fixed
length. It is pulled down by the yard's gravity (`gravity::Pull`), blown
about, and thrown by its own going; muscles draw it to where the act wants
it, as hard as they can and no harder. What is heavy is slow. With no
strength in it a beast falls in a heap.

This part is stepped, 120 times a second, and is no formula: it answers to
what happens. Where a beast is and what it does never depends on it, so it is
only needed for those in sight. It comes out the same however often it is
asked.

**Wind.** The beasts have no wind of their own beyond one function,
`Yard::air(place, moment)`. Every joint, nose, hold and flight asks it for the
air where that is. A wind for the whole world goes in there, and nothing else
in the beasts has to change. For now it is a plain wind with gusts, slowed
near the ground and behind crags.

**Checked.** A sheer side never holds one; a storm takes it off some ledges;
nothing hangs with fewer than three holds in 40 minutes. By day the leopard is
in the shade 72% of the time, where a random place is 11% of the time. While
stalking a person it is out of their sight 70% of the time against 59% by
chance, which is a small gain. The same shove moves a cragwing six times as
far as a leopard. Limp ones fall, lie still and stay in one piece.

**Cost.** 2.8 ms for fifty at once on one core, weight and all.

**Weak points.**

- The ground is still flat. Feet look for no footing on it as they do on rock.
- A shoved beast sways and comes back to its place. It does not stumble or
  fall over, and nothing a beast does shoves another.
- Limbs of one beast still pass through each other, most of all in a heap.
- The bill can touch the rock when it hammers there.
- No leopard has caught anything: what it leaps at is always let go.
- The quilled hound, the horned one and the people have none of this.

## 27. One pull for all of them

The owner's word: gravity is universal, a single value, and nothing exists
outside of it. It does not have to know of the beasts; it works on their
bone, muscle and fat, and they lean towards the way of going that suits them
best under it.

**What was wrong.** Weights and speeds were typed in by hand. The muscles were
given three quarters of the weight for nothing, and a trunk was held up
without its legs. All of that is gone.

**The body** (`beast/brawn.rs`). The shape that is drawn is cut across, bone
by bone. Each cut holds shares of bone, muscle and fat, which are the same for
all beasts. So each stretch has a weight, and a thickness of muscle that pulls
with 25 newtons to the square centimetre and no more. What a leg pushes with
follows from its muscle and from how far knee and hock stand off the line from
hip to foot. The drawn bodies turned out far heavier than the numbers typed in
before: 370, 313 and 74 kilograms, not 62, 84 and 14.

**The ways of going.** Of all steps and bounds a body could make, by length,
time and share on the ground, those are left out that ask more of a leg than
it has, or go faster over a stiff leg than the pull brings it down. Of the
rest it takes the one that costs least food for a metre. Nobody told it which.

| Pull (m/s²) | Leopard | Leaper | Cragwing |
|---|---|---|---|
| 1.6, Moon | bounds always | hops always | hops, flies |
| 3.7, Mars | walks, flees in bounds | walks upright, flees in hops | waddles, flies |
| 9.8, Earth | the same, leaps up to 3.9 m | the same | waddles, flies at 6 m/s |
| 19.6 | walks, leaps 1.6 m | walks slowly | does not fly, nor hold on |
| 39 | walks slowly | drags itself | drags itself |
| about 55 | walks slowly | lies where it is | lies where it is |
| about 114 | lies where it is | | |

The leaper used to go slowly on hands and tail, as kangaroos do. With a body
of true weight that fell in at every step: its two arms push 2,700 newtons at best, held straight, and
it weighs 3,100. It now walks on its hind legs, one after the other.

**The force** (`beast/heft.rs`). Every joint has the weight of the flesh about
it. All that the muscles do together is no more than the feet that are down
can push, the holds bear, or the wings press down. Off the ground a beast
falls like a stone. Nothing says that one too heavy goes down: it does.
A cragwing whose holds or wings no longer bear it falls off its crag.

**The back** (`beast/heft.rs`, for whatever has these bones). Two faults made
necks fold and bodies fly about. Muscles drew each joint to a place in the
world, which nothing in the air can do; and a foot that came down was set on
the spot the act had planned, which threw the whole body after it. Now legs,
holds or wings move the middle of the body, as far as there are any under it.
Muscles only keep its shape, wherever that middle is. A foot stands where it
came down and is set right a little at a time. Each joint of the back gives so
far and no further, the neck most and the trunk least. The head weighs what
its own volume weighs. A leap is a true throw, and no harder than it need be.

**Turning on the run.** The leaper broke when it turned at speed. It was led
round an even curve through the air, where nothing can turn. Now it flies
straight and all of the turn is made while its feet are down
(`Gait::beside`), and it lies over by as much as its speed and the pull ask.
A leg is swung from the hip, so a foot is as quick as the thigh is strong;
before, feet came down 40 centimetres short. No run begins at full speed: the
first bounds from a stand are shorter. The cragwing's hop is the same hop.
Turning and straight, left and right, on three worlds, the trunk stays within
36 centimetres of its way and a foot within 40 of its mark (the leaper on
Earth within 14 and 33).

**Tuning.** How a body goes after its act is four numbers, the same for
whatever has bones, in one place: `Tuning::SET` in `beast/heft.rs`. Muscles
and legs stand at 115%, by the owner's word; spine and looseness at 100%. The
page "The beast yard" has a slider for each and copies what is set there.

**Knees and arms.** The leaper seemed to sink through its hips when it ran.
Its body followed its act to a few centimetres; the act was wrong. A foot half
a metre long was held heel up in the air, which drove the knee 30 centimetres
above the hip. It is laid down at once now, running and walking, and a test
asks it of every beast. When it swallows it lets go of the ground, so that its
arms hang bent and are not drawn out like sticks.

**What is set.** The shares of a cut, the pull of muscle, the cost of holding,
stepping and swinging a leg, and how well feet grip are rounded figures of
real beasts, one for all. The poses are still drawn by hand; the pull sets
their time, length and height.

**Checked.** Each stands in a world with four tenths of the pull it can bear,
and is down on its belly at one and six tenths of it. A leap comes down when
the pull says. Feet do not slide in any of the ways of going on Earth. With
the pull changed while they live, nothing jumps, and at twice Earth's none
flies or hangs.

**Weak points.**

- Bones do not break and hearts do not fail. The leopard stands up to more
  than twenty times Earth's pull, which no real beast of its weight would for long.
- Which style it takes changes at once at some pull, not by degrees.
- The size of a beast does not answer to the pull. What cannot stand there is
  shown as it is; it is not made smaller or thicker in the leg.
- The cragwing's wings are small for its weight. On Earth it flies, at one and a half times that it does not.
- Air is as thick as Earth's on every world.
- Speed is held down so that they can turn within the yard.
- What it does in the air is drawn: a body that is thrown differently lands up
  to three quarters of a metre off and steps back to its place.
- How far a joint gives is one set of numbers for all, not read off the bones.
- A run still ends at once: only its beginning is by degrees, and only for the
  leaper.
- Friction is only in how narrowly they turn; feet never slip.
- The quilled hound and the horned beast have none of this yet.
- No shared field of air is in `main` yet; `Yard::air` waits for it.

## 28. All of them, and what it does to them that they meet

**Twelve kinds on one skeleton.** To the leopard, the leaper and the cragwing
come the squatter, the rollback, the condor, the bog horse, the silverleap,
the lizard people and people. They have the same bones, the same weighing, the
same forces and the same senses. Only `beast/skeletons.rs` tells where the
joints of each are; what any body can do is in `acts/plain.rs`, which reads
leg, belly and snout and does with them what such a body does.

**What people showed.** They were put in to test the model, and it failed them
first: a man weighed 31 kilos. The hide was measured by plumb lines, and a
body that stands is open below. It is measured three ways now, and the way
that meets the fewest holes counts. A man then came out at 75 kilos, walks at
0.9 m/s, runs from a little above that and lopes on the Moon. Real people
stroll faster, at 1.3. By the owner's word people weigh from 67 to 90 kilos,
by height and by bulk (`Human::weight`); their strength is still measured.

**Three rules it needed,** for all alike, after real animals: the heavier, the
straighter the legs; what has a thick tail has a leg muscle in it; and it can
lean somewhat over whichever legs are the stronger. Without the first the bog
horse, 946 kilos, could not walk; without the second the lizard people could
not run.

**Meeting.** `beast/bump.rs` asks nobody what they are. A blow is as hard as
both are heavy and as fast as they close. While flesh gives, the legs of each
push against it: as hard as muscle can beyond what it carries, and no harder
than feet grip. What legs do not take moves the body. Whoever is moved faster
than a foot can be set under it falls, and so does whoever is struck harder
than its legs can push. Who sleeps, leaps or lies has no legs to set against
it. The one that walks among them is a body like any other.

| who runs into whom | the first | the second |
|---|---|---|
| man, 1.2 m/s, into a woman | -0.7 m/s | 0.7 m/s |
| man, 4 m/s, into the bog horse | stopped, falls | not moved |
| bog horse, 4 m/s, into a man | hardly slowed | 4.4 m/s, falls |
| leopard, 2 m/s, into a man | -0.2 m/s | 2.0 m/s, falls |
| rollback as a ball, 4 m/s, into the silverleap | stopped | 0.3 m/s |

Bodies in sight also keep out of each other piece by piece (`Body::gives`).

**Climbing.** People climb by the rule of the cragwing: no ledge, no hold. Feet
stand on ledges, fingers hang from them, one of the four moves at a time, and
all that the holds bear must be more than the weight and the wind. It goes as
climbers do, for legs are stronger than arms: a foot is set high, the leg
pushes the body up over it, and only then the hand of the other side reaches.
A stiff back turns one hip in to the stone; the lizard people's looser back
bends from side to side, elbows and knees out, as a gecko's does. Fingers are
as strong as the arm is. Where the pull is six times Earth's, none climbs.

**Hours.** Each kind is of the night (leopard, squatter), of the day (cragwing,
condor, silverleap, people), of dusk and dawn (leaper, rollback, lizard
people), or of neither (bog horse, which naps). Drowsy, it walks where it would
have run, nods where it stands, and does not get up for food. Whoever is
threatened is awake at once.

**Sleep.** Each lies down until its own hide meets the ground: on its belly, on
its side with an arm under its head, on its legs with the bill on its back, or
rolled up. Jaws and beaks are hinges and nothing else.

**Checked.** Sixty tests of the beasts and of the pull. Six times ten minutes
in the yard: none goes into a crag or through another, 190 blows and 36 falls.
Four people in four yards were on the wall for some 15 minutes each, up to 5.6
metres, and came down 50 times without a fall. Fifty of them cost 5.2 ms for
one picture on one core, all twelve kinds mixed.

**Weak points.**

- Nobody is hurt, by a blow or by a fall. They lie a while and get up.
- Who lands on whom from a wall or from the air is only told once it is down.
- Rounds on the ground decide who meets; an arm or a wing does not count.
- The bog horse reels when it turns narrowly at a gallop, and its hips roll.
- The silverleap's knees come up beside its hips when it bounds.
- People weigh more than their drawn bodies hold, the women most.
- Lizard people in robes have not been tried on this skeleton.
- People do not get up onto the top of a crag, nor round a corner of it.
- A run that ends still ends at once.
- The shares, the grip of fingers and how far a body gives are rounded figures.

## 29. Fish by hand, and what can be made of them

**Parts, not models.** Twelve were made after pictures: a placoderm with a
shearing jaw (*Dunkleosteus*), a flying fish, an opah, a fighting fish, a cod,
a king salmon, a tarpon, a sardine, a porcupine puffer, a frilled shark, a
monkfish and a giant squid. Each is a set of numbers (`Genes`,
`beast/fish.rs`): a trunk told at twelve stations, a jaw, an eye, fins by the
place they grow at, a skin, a way of swimming, light, and what few have
(barbel, spines, frills, armour, lure, tags, arms, a false eye). The
*Dunkleosteus* has no teeth but bare bone (`Jaw::blade`), after a skull on
show: above, on either side, two fangs and a blade that bulges down behind
them; below, one fang that stands up, a deep notch and an edge. They are in the
front of the mouth only, under a snout that stands over them. Its armour has a
joint behind the head, and plates on cheek and shoulder. Any part fits
any other, for all is told in shares of the length. The squid is told the same
way: its nose is where its arms grow.

**Two ways on from there.** They can be used as they are. Or they are a stock
of parts: `Genes::cross` takes each part whole from one parent or mixes two of
a kind, and `Genes::drift` moves the numbers a little, never past set bounds.
Neither chooses. Whoever selects gets a body that says itself what it weighs
and how fast it is. **The evolution lab does not use this yet, and nothing of
it was changed.** To join them, its selection has to be given these genes; the
bounds in `drift` are then the parameters it works within.

**Thirteen hybrids** (`fish/hybrids.rs`): four small (11 to 33 cm), five of
middle size (60 to 95 cm), four large (1.9 to 3.6 m), each of the parts of two
or three of the twelve. One of them, the falsefin, is a squid that has fins on
its back and its head and an eye near its hind end. It swims tail first, so
from afar it is a fish; prey takes fright at 1.1 m and not at 3.0.

**Light** is a part too, in six kinds that living things have: lantern rows, a
lamp, red cheeks, flashing dots, running waves, and lit fin rays. It swells and
runs along the body at a rate of its own, and is dimmed by day.

**How they swim** follows from the shape (`fish/swim.rs`): muscle behind the
head against skin and fins that drag, and a tail that beats the faster the
smaller it is. The cod does 4.0 m/s in a burst, the tarpon 5.4, the puffer 2.3.
Water bears them, so under it the pull matters only for what they are heavier
than water. Over it, it is all that matters: leaps, and how fast a flying fish
must be before its wings carry it, are the pull's doing and nobody else's.

**How they turn.** Who is in no haste comes round to what it wants, the larger
the more slowly, and begins and ends a turn softly; who flees or strikes does
it at once. The head turns first and the bend runs back along the body as fast
as the water goes by, so the tail comes last and a change of mind makes an S.
It leans into the turn, and puts out the breast fin on the inside. How suddenly
a calm one starts to turn is down from 0.81 to 0.54 rad/s² for the middle one,
and from 18 to 9.5 for the worst in a hundred.

**What they do** (`fish/life.rs`): they keep to their own, to a depth and to
hours; hunt what fits into their mouth, flee from whom they would fit into,
puff up, lie in wait, take crumbs. Bodies are five balls in a row that follow
their bend, and two more for arms. Where two touch they are pushed apart by
their weight; a blow is taken by both, less what their muscle holds against
it, turns them if it is off their middle, and stuns whoever is thrown faster
than it could throw itself. Stone and ground stop them.

**Squids** swim by their mantle now: it fills slowly, for three quarters of a
stroke, and is squeezed in the last quarter, and all the push comes then. So
they go by darts. The arms bloom out as it fills and are swept together by the
squeeze, their ends last; each has waves and a curl of its own besides, and
stays behind in turns. The funnel under the head turns to where the water has
to go.

**Schools** (`life/school.rs`). Nobody leads. Each minds the seven nearest it
can see: off from who is too near, along with where they go, to where they
are. By day a school streams; some go round in a ring for a while; by night it
comes loose; hunted, it draws into a ball that turns. It parts before a hunter
and closes behind it, and fright runs from one to the next. Measured with 45
sardines: streaming 0.83 of them go one way (loose: 0.12), in the ring 0.9 go
round, and the ball is 3.5 lengths about its middle where the stream is 4.7.

**Hunting and killing** (`life/hunt.rs`). How one kills follows from its mouth
and what is about it (`Kills::by`), so hybrids and young have a way without
being told: *gulps* (most), *sucks* (monkfish), *shears* in two what does not
fit in (Dunkleosteus), *snags* with hooked teeth, shakes and works it down head
first (frilled shark), *grasps* with two tentacles and folds eight arms about
it (squid), *crushes* (puffer). A hunt is stalked from below and behind, struck
for a second or some, and paid for with breath. Those that hunt together take
turns. Who strikes into a crowd often misses. By night whoever lives by day
sees half as far, and what lives in the deep comes up.

What is caught is locked to what holds it: both go by one place and one turn
(`Sea::gripped`), the tentacles end on it and the arms go round its real
thickness, so neither slips. It fights by its own muscle and may get off,
wounded. A puffer that blows itself up in a throat is spat out.

**How hard a bite is** (`Able::bite`, in newtons at the front of the mouth).
The force of a muscle goes with its cut, so a bite goes with the mass to the
power of 2/3, and is the weaker the longer the jaw. Held against published
figures, as newtons for one kilogram: spiny dogfish 22, blacktip shark 33,
lemon shark 58, horn shark 78, sevengill 123, sheepshead 270, striped burrfish
1190 (Huber and others, table in PMC2607471). For the largest *Dunkleosteus*
over 6000 N were reckoned at the tip (Anderson and Westneat 2009); its length
is now put at 4.1 m and not at 10 (Engelman 2023), and one of 4.1 m has that
here. Ours has 3.4 m and 4200 N; the puffer, at 1.3 kg, 930. For its weight
the *Dunkleosteus* does not bite hard: it is the blades that make the
difference.

**How deep it goes** (`Sea::wound`) follows from that force, from how much of
the edge meets flesh at once (blades cut as scissors do, a little at a time),
and from what it meets: squid soft, fish with scales more than twice that, bone
armour eight times that of fish. Only what goes right through cuts in two. All
else takes a piece out, which is seen as a red place until it has healed.

**A match.** One that is hunted by somebody it can hurt turns on it, as long as
it is not too badly hurt; else it flees. A squid will now take on what is up to
five times its weight, if its arms go round it, though rather something small.
Its arms hold with half of what their muscle could pull (300 kPa; 315 were
measured in a longfin squid), 7600 N for the giant. What it holds drags it
along, turns it, tears itself loose by its own strength, and snaps at the arms;
the beak bites behind the armour, and arms over the gills let it breathe badly.
*Dunkleosteus* against giant squid, twelve times: it won eight and the
squid three, after 18 to 226 seconds, once neither, and never at one bite. A squid that has killed
something too large eats an eighth of its own weight and leaves the rest.

**How a squid eats.** Not whole: its gullet goes through the middle of its
brain, so it can only have small pieces. The two tentacles catch, and let go
once the arms have it (not one that is so heavy that all are needed). The arms
go round it once and keep their ends free, bring it to the beak when it is
dead, and hold it there aslant; the beak bites it off from the head on, and
crumbs sink. A cod takes some 14 seconds, in which it can be taken from it.

**Dying.** Wounds bleed, blood is smelled and makes hungry. One that dies has
cramps, each weaker, gasps, rolls over, pales (squids go white) and goes limp;
what had air in it rises belly up, and sinks after half a minute; the others
sink at once.

**Who eats it.** Something is only eaten up if the eating goes undisturbed.
Whoever is struck, hurt or put to flight lets go: what still lives swims off
wounded, and what is dead drifts there with what is missing from it, and is
food for all. Smaller ones find it. The stronger (weight, and how hungry it
is) eats first, a weaker one goes round and waits, two alike ram each other
and the loser keeps off for nine seconds, a stronger one tries to take from a
weaker what it holds, and what is very small picks in between. This also keeps
the sea clean: a body nobody finds is gone after 140 seconds, and there are
never more than 16 pieces about.

**Depths.** The sea has a reef on one side, then a shelf, then a slope down
into the dark. It would not fit at its true size, so one metre of it stands for
15 (`DEPTHS`): 62 m are 930. Only depth is told that way; lengths and speeds
are true. Each kind has a band by day and one by night (`Way::day`, `night`)
and a number for how much it keeps to the ground (`floor`). It goes up and down
within that all the time, steers to where the water is deep enough, and does
not follow prey or a carcass out of it. For the twelve the bands are rounded
from what is reported of them: opah 100 to 400 m by day and 50 to 150 by night,
frilled shark up at night, giant squid 500 to 950 by day, sardines lower and
loose at night, tarpon leaping most at dusk and dawn, the puffer at the bottom
in its hours of sleep. Those of the hybrids, and the Dunkleosteus, are guesses.
It is darker the deeper it is, and they see less far there.

**The lure works.** Small ones that are at ease go now and then to look at a
lure over one that lies still; from farther if it shines.

**Checked.** Twenty tests. In four tries of four minutes each, a
Dunkleosteus had a salmon each time (11 to 159 seconds, always in two
halves), the frilled shark a sardine each time, the squid a cod in some 27 to
30 (eaten up), the tarpon a sardine in 7 to 44, and the monkfish a sardine three times. 150
seconds with all of them: nobody deeper in another than 11 % of the shorter
one's length, none in the ground or out of the world, 9 eaten. All 24 kinds
kept to their depths, by day and by night, 96 % of the time or more. A squid
left alone ate all of its cod; struck, it dropped it with a third missing, and
four salmon had the rest in 5 seconds. A Dunkleosteus at 4 m/s sends a cod off
at 3.3. 160 crossings, each drifted ten times at the largest step: all are
whole and can swim. The same sea comes out the same.

**Cost.** 109 at once in the browser: 0.9 ms for a step and 14 ms if all of
them took a new shape; the page leaves out what it cannot see and gives the
small and far ones a new shape every third frame, which comes to 3 ms. Painting a new one takes
some 0.4 to 0.8 seconds.

**Weak points.**

- Fins, spines and the outer half of the arms do not touch anything.
- Whoever is hunted may be overlapped by its hunter just before it is caught.
- The flying fish skims and hops some 30 m, but no higher than a hand.
- None of them got off in the tests; that is rare as it is set.
- The arms go through each other, and through others than the one they hold.
- The bite of a large squid has not been measured in newtons by anybody I found;
  12 for one kilogram is a guess. So is how much less flesh a squid withstands
  than a fish, and how harm is counted from a wound.
- Whether giant squid and *Dunkleosteus* are a match can never be known: some
  360 million years lie between them.
- Long soft fins let a tail beat slowly here; that is for the eye, and does not
  slow the fish.
- That the stronger takes from a weaker what it holds has no test of its own.
- Kin eat their dead too; no kind is kept from that.
- Pressure and cold do nothing: a fish out of its depth is only on its way back.
- What is eaten comes back from outside after half a minute or so: there is no
  growth, no birth, no hunger that kills.
- The fighting fish is of fresh water; see 30 for the pool it is in.
- Muscle, drag, and how much a burst spends are rounded figures, set by eye
  against what is known of a few real fish.
- Fins are not see-through, though light falls through them.

## 30. Beasts of dead seas, and twenty more that live

Asked for: ten prehistoric sea animals as a pool of their own to breed from,
and twenty more fish of today, all after pictures of them.

**Who.** Dead seas (`fish/stock/ancient.rs`): *Helicoprion*, *Stethacanthus*,
*Xiphactinus*, *Tylosaurus*, *Ophthalmosaurus*, *Elasmosaurus*, *Endoceras*,
*Anomalocaris*, *Cephalaspis*, *Tiktaalik*. Of today (`fish/stock/modern.rs`):
bluefin tuna, swordfish, great white shark, hammerhead, manta, moray,
lionfish, ocean sunfish, halibut, clownfish, Moorish idol, beluga sturgeon,
barracuda, longhorn cowfish, oarfish, parrotfish; and from rivers pike, wels,
koi and piranha. The fighting fish is in that last pool now too.

**What is new to breed with** (`fish/build/odd.rs`, each told by one number):
a spiral of teeth in the lower jaw, a sword or a snout, a hammer with an eye
at either end, horns forward or back, a board with teeth on the back, bone
plates in five rows, eleven pairs of lobes that row one after the other, two
jointed limbs before the mouth, whiskers, eyes on stalks, both eyes on one
side, a shell, hard bands of colour, fins torn into separate spines.

**Twelve new hybrids** (`fish/hybrids/across.rs`), each of parents from
different pools or ages: Emberlobe, Fanlit, Hornbox (small); Whorlpike,
Veilmanta, Shieldcat, Oarlure, Lacewalker (medium); Gallowneck, Hammerjaw,
Thornlance, Palanquin (large). One with a straight shell and a lionfish's
spines was thrown out because it was not liked; Lacewalker took its place.

**The jaw of *Helicoprion*.** At first its spiral hung under the chin and it
had other teeth besides. A scan of the best fossil (Tapanila and others, 2013)
shows that the spiral filled the whole lower jaw and that there were no other
teeth. It is so now: a deep chin, and one round saw that stands in it.

**What had to change for them.**

- What touches is made of more balls for those that are long and thin, and
  there are balls on the wings of rays, on swords and on hammers
  (`fish/life/body.rs`). The first twelve have what they had, except the frilled
  shark, which has eleven in place of five.
- How hard one bites has a second bound: the muscle has to have room in the
  head. Without it the long-necked one bit with 12,000 newtons; now some 900.
- What is larger than 3.5 m steers up and down no more sluggishly than that,
  and stays under water with all of it.
- One with short arms now reckons its reach from its middle; before, it never
  struck.

**Checked.** All tests of the beasts and of the pull. In a crowd of all of
them, more than 200, for 150 seconds, no two stayed deeper in each other than
13 % of the shorter one's length; at the moment of a crash it was up to 48 %,
and a sixth of a second later they were apart. The test allows 15 % now, where
it was 12 % for the smaller crowd. Every one of the hunters
was set on many others, some 370 hunts of 45 seconds: nothing broke, and nothing
left the world.

**Cost.** All 67 kinds at once, 200 creatures: 0.9 ms for a step in the browser,
20 ms if all of them took a new shape at once, which never happens, as the page
only shapes what it can see. The skins of all are 4.7 MB to load.

**Weak points.**

- Colours, hours and depths of all that died out are guesses, and so is the
  body of *Helicoprion*: only its jaw is known.
- *Elasmosaurus* is 8.2 m here and not 10.3, to fit this sea.
- Between the balls of a long neck there is still room for a small fish.
- River fish are let into the sea with the others; there is no fresh water yet.
- *Endoceras* seldom catches anything that is quick.
- The lionfish and the piranhas often go without in two and a half minutes.
- Poison, warm blood, and the sword as a weapon do nothing yet.
- The clownfish has no anemone, and the manta nothing to sift.

## 31. What one does that others do not

Asked for: look up how each of them lives, and give each fish some of that.

**How.** A habit is a number from 0 to 1 in the genes (`fish/habits.rs`), so it
is handed down like a fin, and an evolution can choose by it. There are thirty.
Which kind has which stands in one table (`fish/stock/habits.rs`). A hybrid has
those of the one whose body it has, and some of the other parents'.

- In peace (`fish/life/acts.rs`): basks, breathes, dives, hangs, hovers, grubs,
  dens, buries, guards, loops, flares, grazes, cocoons, props, peers, rounds,
  begs, gapes, darts, is cleaned.
- In a hunt (`fish/life/hunt.rs`): slashes, corners, breaches, sneaks, springs,
  would rather have squid, gorges, goes mad at blood.
- When hunted: inks, is poisonous.

**What of it is known.** Sunfish warm themselves at the top after they were deep
down; tarpons come up for air; mantas turn over backwards where there is much
to sift; hammerheads school round a sea mount by day and part at night;
lionfish blow water at small fish, which turn to face it; swordfish slash;
oarfish were seen hanging upright; cowfish blow sand away; some parrotfish
sleep in slime. Of the frilled shark nobody has seen a hunt: that it hovers
with its mouth open is a guess of others. All habits of the dead are guesses.

**No body is moved by a habit.** It says where it wants to go, or how it holds
itself; its fins do that, by force, in the same water. Fright and hunger end it.

**Weak points.** Ink and poison work by a rounded chance. Nobody learns that
another is poisonous. The anemone is only a picture and a place. Who is cleaned
has nobody to clean it.

## 32. Climates, and what lives where

Asked for: that some appear only in some climates and in some sorts of place;
animals of each climate, hybrids of them in patterns from the same climate, and
kin of those there are already, as the blue lizard people are of the green.

**How.** Each has a span of warmth it can live in, of the same kind as the
dwellers of the sea floor have (`sea/dwellers.rs`), and a sort of place: open
water, ice, open ground, kelp, grass, reef, the deep, a river
(`fish/climate.rs`). The warmth of the water at a depth is the world's own
(`sea::warmth`). So there is no list of who lives in which climate; it follows.
The giant squid lives under all but the ice, for the deep is alike; the polar
cod only at the pole; halibut are met in the cold and mild. In water that does
not suit it one goes slower. `Place::covers` says over which covers of the
sea floor a world would put it; that is not used yet.

**Who is new.** Twenty-five (`fish/stock/kin.rs`):

- ice: Greenland shark, Arctic char, polar cod, crocodile icefish, colossal
  squid;
- cold: spotted wolffish, porbeagle, golden redfish, herring, lumpsucker,
  muskellunge;
- mild: garibaldi, leopard shark, wolf eel, Humboldt squid;
- warm: mahi-mahi, sheepshead, blue marlin, peacock flounder;
- tropical: ribbon eel, emperor angelfish, yellowfin tuna, white-spotted
  puffer, mandarin dragonet, redtail catfish.

Thirteen hybrids (`fish/hybrids/climes.rs`): Rimewarden, Floeveil; Brinefox,
Kelpwraith; Saddleray, Cinderkraken; Gildlance, Convictmaw; Mazequid,
Ringserpent; and three that are kin of older hybrids in another sea: the rime
Lacewalker, the kelp Whorlpike and the reef Hammerjaw.

New in the skin: stripes along the body, and rings round spots.

**Weak points.**

- The spans of warmth are rounded; those of the dead are by what is thought of
  their seas.
- North and south pole are one here: the char and the icefish would never meet.
- There are no seasons and no currents in this piece of sea.
- The ice is a picture: nobody bumps into it, and who needs air goes up through
  it.
- River fish still swim in the sea.
- Some of the new ones are only built like the one they are made from: a
  garibaldi is of the clownfish's family, a wolf eel is no eel.
- Three checks were made easier to pass for this many kinds: only those over
  30 cm are watched for jerky turns; those may be sharper than before (one in a
  hundred up to 15 rad/s², was 13); and one needs to be seen in its own depths
  half of the time, not six parts in ten.
- 191 of the 204 habits were seen in the test; the other 13 are not proven.

Found on the way: a wolf eel that left its den was pushed down into the sea
floor by the rock. A stone no longer pushes anyone into the ground.

## 33. Children of hybrids

Asked for: ten more, each of two hybrids, with something new in them that
follows from what both parents are, though neither shows it.

**How.** Bodies are in `fish/hybrids/second.rs`. What is new is a habit like all
others, so it is handed down and can be bred away or on; what it does to those
about it is in `fish/life/risen.rs`. Each has a test that has it do its work
and compares that with the same animal without the habit
(`fish/tests/second.rs`). In numbers, as last measured there:

- **Choirling** (Glimmerling, Falsefin): keeps in step, passes for another; so
  a shoal keeps the shape of one large fish, and hunters flee from that.
- **Blightbell** (Cinderkraken, Thornlamp): ink and poison are poisoned ink.
  Poisonous animals are immune to it.
- **Hearthshield** (Shieldcat, Emberlobe): a shield and a home are a home that
  swims. The small flee under it and are not seen there.
  At first that did them harm: twice to four times as many were eaten, for
  they swam past the hunter to get there. Now they go to it only if it is close
  and not behind the hunter, and it comes to them and drives off whoever hunts
  there, if that is not much heavier than it. Over 18 pairs of hunter and prey
  155 were eaten by it, and 208 where it did not care.
- **Novaveil** (Veilmanta, Silkpod): a flash on a great deal of cloth. A great
  white had it 8 times in 12 without the flash, and never with it.
- **Sunderling** (Ringserpent, Kelpwraith): leaves its tail; that grows again
  in 80 s.
- **Bellringer** (Thornlance, Moonray): both gulp air; it spends that on a ring
  of bubbles about a shoal.
- **Hoarmaw** (Thimblemaw, Rimewarden): a tunny beside it goes at less than
  half its pace; a shark of the ice does not mind.
- **Almsfin** (Fanlit, Floeveil): cleans wounds, and nobody hunts it.
- **Steeplejaw** (Gallowneck, Oarlure): stands as weed. A dozen times as many
  herring are within its reach as else, for they hide by it.
- **Gantlet** (Brinefox, Convictmaw): one drives, the others go round. Nine
  strikes in ten came with another behind the prey; without, three in ten.

**Put right on the way.**

- Heads ended in a flat plate that was also inside out, so it was dark. They
  have a round front now, and the lips go round it.
- Whoever has armour threw its head back to bite, boxfish too; now only those
  with large jaws do.
- Whoever ate something right above or below swung its head to and fro.
- A half of a bitten koi was drawn as a plank between both halves. The shapes
  were right; the page wrote two of them into the same memory within one
  picture. It takes fresh memory now. That was not seen to happen here, so it
  is not proven that this ends it.

**Weak points.**

- Some of the comparisons are of few hunts: the shoal was robbed 0 times in 12
  against 1, the weed had 8 against 4.
- A shoal that is a giant frightens only those that would eat it.
- A tail that was dropped is no loss: it swims as fast without it.

## 27 December 2026: the caves, the Wicklings, and joined into main

At the owner's word all of this line's work goes into `main`: the beasts of the
yard, the fish, those of the caves, and the pages they are looked at on
(`tools/pages/`). What it says of itself:

- Those of the caves: `docs/research/cave-life.md`. The colony that is one
  animal: `crates/worldgen/src/colony.rs`.
- Light, water, mist, the torch, the wormhole, the gate of the ancient
  builders: `docs/research/cave-light.md`. On the page only.
- **The Wicklings** (`beast/delver/wickling.rs`): midges that carry their own
  light, with hives of resin on the tips of stones that hang, roads of scent,
  queens, dukes, alarm and war. About one hive to a kilometre.
- **The air** (`vapour.rs`): what it holds of water, when that falls out as mist
  and dew.

Not joined with the caves of the world: their rooms have countries only on the
branch `volcanism`.

## 34. Five more, each of two or three animals, and a solid body for all

The owner chose the animals and agreed to a design of each before it was
built: "work on these. keep the build principles in mind", "just look what
the lizardman did", "remember body collision". So the upright monitor is
the template: one spine, limbs along lines of places, one small painted
skin, few large faces.

| Beast | Made of | File | Size | Skin | Faces |
|---|---|---|---|---|---|
| Cliff squatter | day gecko, tokay gecko, toad | `squatter.rs` | 1.6 m long | 256 | 2,540 |
| Rollback, walking and rolled up | three-banded armadillo, trilobite | `rollback.rs` | 1.5 m long | 256 | 2,856 and 1,638 |
| Condor (made anew as the roc, section 35; the first one walks the world) | jackdaw, Pesquet's parrot | `roc.rs` | 1.25 m tall | 256 | 2,525 |
| Bog horse | feathered cob, spotted salamander | `bog.rs` | 1.6 m at the withers | 512 | 3,226 |
| Silverleap | red-necked wallaby, gorilla | `silverleap.rs` | 1.9 m to the crown | 512 | 2,506 |

Each is drawn with `--example forms -- out.ppm NAME`, NAME being
`squatter`, `rollback`, `rolled`, `roc`, `aloft`, `bog` or `silverleap`.

**What is shared** (`parts.rs`): warts, ragged strips of hair, long
feathers, sheets from a function, two kinds of eye (one with lids, one flat
and round as a bird's), spots laid by hand, and the paint of feathers, fur
and wet skin.

**Weathering.** The first pictures were too clean and too bright beside the
lizardman. `weathered` is one step that the five go through last: every
colour is dulled towards brown, the brightest are pressed down furthest,
and what goes near the ground is caked with it. Eyes are painted too
(`Hide::Eye`): clouded, dark under the lid, never the brightest thing on
the beast. The two older beasts do not go through it; they were painted
muddy by hand, and look as they did.

**The solid body** (`body.rs`): rounded rods, taken from the numbers that
draw the beast, so that the two cannot differ. All seven beasts have one;
the two monitors had none before. `walks` says where someone ends up who
goes at a beast, `pushes` how to get out of it, `bumps` how two beasts part.

Tests hold every beast to this: it reaches no further than it is drawn; its
weight lies over its feet; no limb passes through the rest of it; nobody
walks through it, from sixteen sides; two that stand in each other come
free.

**From the owner's looks at it.** The condor's first eye was a ball with
lids, a mammal's; it stood upright like a person; then it stood well but
had no ferocity. What gave it that: a straight ridge of bone across the top
of the eye, the head low and thrust out, an open beak, hackles up, wings
half lifted, long talons. The silverleap's eyes went from the sides of its
head to the front, close together under one ridge. The rollback's eyes were
dark patches; they are turrets with rows of lenses now.

**For whoever makes the other creatures.** `Hide` has four new members,
`Beast` has `solid` and `dabs`, `shut_jaw` lays its own rods. A new beast
gets its body from `trunk(spine)` and `bone(part, places)`.

**Weak points.** Nothing moves yet, and nothing is in the game: the solid
body is tested, but no walker in the game asks it anything. Hair, feathers
and spines are not solid. The rolled rollback is one ball, without its
spines.

## 35. One gate, a second pass, and the roc

**One gate** (`kinds.rs`). Every beast is asked for by its `Kind` and grown for
the pull of its world: where less pulls it is larger and its limbs thinner.
Nobody can make one that does not heed gravity. The laws monitor has a row for
the beasts; three things are owed there (wind, warmth, water), and its limit
went from 8 to 11 for them.

**Second painted pass**, on the owner's word that some "still dont belong
alongside others"; the squatter and the monitors were the measure and keep
their paint. The bog horse was "too goofy": low hanging head, sagging mouth,
small sunken eyes, ribs, a wet rag of a mane. The rollback is closed behind and
grown over with lichen; the silverleap is mangy and duller.

**The condor became the roc**: "make it so that big bird can fly. make it more
like a Roc. A rare beast", "copy quetzalcoatlus forelimb launching". It walks
on its folded wings, throws itself into the air with them, and soars. Whether
it can is reckoned: [research/great-flyers.md](research/great-flyers.md).

- `roc/motion.rs` says where every joint is at a `Moment`: standing, at any
  point of the launch, at any point of a wingbeat. `roc.rs` lays body and
  feathers along those joints. The faces are the same ones throughout, so one
  skin serves and it can be moved in the game.
- **In balance**, on the owner's word that "its legs feel wrong. rework it
  towards a new anatomical equilibrium". The first hind legs were a small
  bird's, bent double and bearing nothing. Now 56 parts in a hundred of its
  weight are on the arms and the rest on legs that stand nearly straight; in
  the air they trail behind it. The test found that the wings lifted in front
  of its weight; they are swept further back.

- **Its coat.** First washed out, then in patches of its parents' colours
  ("selectively applied"). Now, as the owner has it: "its puffy scarf of
  plumage should be white and striking, the rest dark and reddish". The first
  answer was red all over ("where's the black of the jackdaw"): a trace of red
  in so dark a colour takes it over. So the black is pure and cold, and the red
  shows on the belly, beneath the wings and at the roots of the feathers.
- **A brush for feathers** (`Hide::Quill`): a pale shaft, slanting barbs, slits
  where they came apart. Large feathers had been painted as matted fur, bald
  spots and all, which made the blotches.

Pictures of it moving: `beast -- x roc film=DIR for=30`.

### Flight, for everything with wings

The owner: "have the wing flaps be variable in intensity and have a tangible
effect on elevation. this is an important mechanic which will be used by all
avians". So flight is a system and not a pose:

| Page | Says |
|---|---|
| `flight.rs` | what a body can do in the air: from weight, span, wing, pull and air |
| `flier.rs` | what happens: a weight on wings, moment by moment, and how hard it chooses to beat |
| `wings.rs` | what is seen of that: swing, bend, lean, steering, the level head |
| `roc/motion.rs` | where the roc's own joints are for it, and its launch |

- **Strokes lift.** A stroke throws it up and on while the wing goes down; it
  falls a little while the wing comes up. Metres a second won by effort
  0, 0.3, 0.6 and 1: roc -1.2, 0.6, 2.1, 4.1; condor -0.8, 0.8, 2.3, 4.3;
  jackdaw -0.5, 1.1, 2.6, 4.5. The same rules; nothing is set by kind.
- **It chooses** at the top of each stroke: all it has when it is slow or far
  too low, otherwise in spells, one of a few heavy strokes, another of many
  light ones, with glides between. Hard strokes tire it. In still air the roc
  beats for a third of the time, over rising air not at all.
- **A new bird** needs `Flight::of(mass, span, area, pull, air)` or a body, a
  `Flier`, and a pose from `Wings::of`. It is told what it wants (`Wants`): how
  high, and how far to lean; and what the air does there.
- **It turns by leaning** (`Course`). What its wings carry then points aside as
  well as up and takes it round, in the circle that speed and pull make of it:
  the roc 71 m to its middle, a jackdaw 13 m, at the same lean. Less is left to
  hold it, so a turn costs height, and it must fly faster for one.
- **It soars** (`Course::Soars`) by feel: where the lift grows it leans less and
  goes on, where it fades it leans more and comes back, as glider pilots do. In
  a column of warm air 100 m to its edge it finds the middle and rises 100 m in
  two minutes without a stroke; one that flies straight on sinks.
- **The launch** is a throw: down on bent arms, a moment's stay, then the push,
  and it leaves the ground at the speed its muscle comes to. From there it
  only flies as a thrown thing does, until the first stroke, near the top,
  catches it. It then hangs some six metres up for four seconds while it wins
  speed.

**Weak points.** Nothing of this is in the game yet. The feet of the roc do not
walk. The hands hold still in a launch while the ground under them would give.
The solid body on the wing is made as the standing one is, but only the
standing one is tested for people running into it. The launch is drawn for Earth's pull: on
other worlds its throw is a little off. Nobody has told a flier yet where the
air rises; the winds and warm grounds of the world know.
