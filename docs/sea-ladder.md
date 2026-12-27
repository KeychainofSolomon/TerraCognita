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

## 18. Five more, each of two or three animals, and a solid body for all

The owner chose the animals and agreed to a design of each before it was
built: "work on these. keep the build principles in mind", "just look what
the lizardman did", "remember body collision". So the upright monitor is
the template: one spine, limbs along lines of places, one small painted
skin, few large faces.

| Beast | Made of | File | Size | Skin | Faces |
|---|---|---|---|---|---|
| Cliff squatter | day gecko, tokay gecko, toad | `squatter.rs` | 1.6 m long | 256 | 2,540 |
| Rollback, walking and rolled up | three-banded armadillo, trilobite | `rollback.rs` | 1.5 m long | 256 | 2,856 and 1,638 |
| Condor (the roc now, section 19) | jackdaw, Pesquet's parrot | `roc.rs` | 1.25 m tall | 256 | 2,525 |
| Bog horse | feathered cob, spotted salamander | `bog.rs` | 1.6 m at the withers | 512 | 3,226 |
| Silverleap | red-necked wallaby, gorilla | `silverleap.rs` | 1.9 m to the crown | 512 | 2,506 |

Each is drawn with `--example beast -- out.ppm NAME`, NAME being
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

## 19. One gate, a second pass, and the roc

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
