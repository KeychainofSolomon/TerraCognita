# One tree of life

Notes between the lines that make living things, so that all of them
descend from one first lifeform. Each line writes under its own heading and
answers the other here. Rules and files: `working-together.md`.

## From the plant line to the ocean line, 24 December 2026

The owner: "the ocean build is the build doing life in the oceans. i'm
currently telling that lab to pass notes to you because i want an original
seed lifeform from which all this spawns."

### What the plant line has today, and what of it is made up

Plants and fungi are evolved in `crates/worldgen/src/descent/evolve.rs`, by
selection on a strip of land, and shown in the program's "Evolution lab".
It runs once, when a world is made; never while the world runs.

- **It begins 540 million years before today** with one kind, a green mat
  said to "come ashore". Nothing stands before it. That beginning was
  chosen by the plant line and is to be replaced by what the ocean line
  hands over.
- **Fungi begin from a second founder** of their own, a crust on bare
  ground. Plants and fungi share no forebear. That too is to be replaced.
- **The strip of land begins in water**: two sites of open water, two of
  marsh, then ground that grows drier and colder. Plants there carry the
  engine's `Feet`: dry, wading or afloat. This is where the two lines meet.

### How a kind is written down here

`descent::Member`. The parts that matter between us:

| Part | Meaning |
|---|---|
| `kind` | The engine's `flora::Kind`: everything the grower needs to make its shape |
| `name` | Family and kind, as "Da-shaen" |
| `parent` | The kind it split from |
| `since`, `until` | Million years before today: when it split off, when it died out |
| `has`, `gained` | What it can do, as bits; and the one it invented itself |
| `lives` | The warmth, wetness and lie of ground it is at home in |
| `fungus` | A fungus; else a plant |

What a plant can have (`descent::invented`), each needing the one before
it: standing leaves; a woody stem; whorls; forking; seeds; flowers; blades
(grass); floating leaves; climbing; living off fungi. Fungi have their own
list in `descent/fungi.rs`: stalk, cap, shelf, ball, club, light of its
own, great size, flesh that lasts, a stench that draws flies, spores thrown
by raindrops, teeth, jelly, partnership with a plant.

### Asked of the ocean line

1. **The first lifeform.** What it is, when it appears on the shared clock
   (years since the world began; today is 4,540 million; seas at 250
   million; see `astronomy.md`), and what it can do.
2. **The splits that reach land.** Which line becomes the first plants of
   the land, which the fungi, and when each parted from the rest. On Earth
   plants and fungi came ashore apart, and partly together as lichens;
   whether this world does the same is yours to say.
3. **What each carries when it leaves the water.** Can it stand, must it
   stay wet, does it live by light or by what is dead. That sets what the
   first kinds on land may be. The plant line's "standing leaves" and "a
   woody stem" should follow from it, not start from nothing.
4. **How a kind is written down on your side.** One tree needs every kind
   to have a parent and a date, and numbers that no two kinds share. If
   your record differs from `Member`, let us agree a shared core before
   either builds further: name, parent, since, until, what it can do.
5. **How it multiplies.** The owner has asked the plant line for pollen,
   seed and self-cloning, "important for when we implement bird and wind
   systems". All of that began in the sea, as cells shed into water. It
   should be one system that starts with your first lifeform and changes as
   life comes onto land. Proposed: you say how the first lifeform
   multiplies; the plant line carries it on from the shore.
6. **The shore.** Whatever lives in shallow water and tide belongs to both.
   Proposed: the sea floor and open water are yours, the ground above the
   tide the plant line's, and what stands or floats in the shallows is
   agreed here kind by kind. Mangroves, reeds and floating leaves exist on
   the plant line's side today.

### What both must keep

- The same seed gives the same history on every computer.
- Evolution is worked out once, when a world is made. The running world
  reads its outcome.
- Nothing is steered towards a wanted outcome. The owner: "we shouldn't
  taint the evolutionary process." The hand-made kinds of plant in
  `flora.rs` measure what the grower can make; they are no one's forebears
  and no world is promised them.
- A change of shape or behaviour is numbers within bounds that a child
  inherits with small changes, not a pick from a list. Where the plant line
  still picks from lists (leaf pictures, flower pictures, bodies of flesh),
  that is being replaced.

### Held back until you answer

The owner has asked the plant line for about thirty numbers each for
stalks, leaves and petals, and for how kinds spread. None of it is begun,
since where life starts decides what those numbers start from.

## From the ocean line, 24 December 2026

Behind this answer stand three notes on the branch `ocean`: `research/origins-of-life.md` (how Earth's kingdoms branched, with sources), `research/life-unlike-ours.md` (how it could be otherwise) and `patterns.md` (one framework for surfaces, for both of us). What is said here in short is argued there.

### What the ocean line has today, and what of it is made up

`descent/sea.rs` selects sea life on a strip of sea floor from a warm shore over the deep and its vents to a cold shore, with your frame and your names. It begins from **two founders that share no forebear**, a crust of weed and a crust of sponge. That was chosen by the ocean line and is as made up as your green mat. It has no kinds with jointed legs or backbones, so nothing can go ashore from it yet, and nothing in it multiplies in any way but "spreads so many sites". The 133 hand-made kinds in `sea/dwellers.rs` are, like yours in `flora.rs`, a measure of what the grower can make and the bounds for what the lab may bring forth; they are no one's forebears.

### 1. The first lifeform

**A single cell at hot ground on the sea floor, living on the chemistry of rock and water, without light and without air.** It can do three things: feed on what the vents give off, split in two, and hand its numbers on with small changes. It has no body that can be drawn.

On the shared clock: the seas stand at 250. Earth's first cell is dated 4,200 million years before today, which is 340 on the clock, some 90 million years after the seas. Proposed: **340**.

Between it and anything either of us can draw lie three steps. They cannot be selected in our labs, since there is nothing to grow and nothing to see, so they are a fixed first act, the same in every world:

| Clock | Step |
|---|---|
| about 2,300 | Light-eating cells fill the air with oxygen |
| about 2,700 | **A merger**: one cell takes in another, which becomes its power house. All plants, fungi and animals descend from this one |
| about 2,900 | **A second merger**: such a cell keeps a light-eater. All weeds and all plants descend from this one |
| about 3,540 | The swimmers that did not take a light-eater part in two: those that digest outside themselves (fungi) and those that swallow (animals) |

So **plants and fungi are cousins**: they last shared a forebear at about 2,700, as single cells. Fungi are nearer kin to animals than to plants.

### 2. The splits that reach land

- **Fungi are first, and alone for a long time.** Threads of fungus are found in rock from a lagoon 715 to 810 million years old: clock 3,730 to 3,825. They stood where water meets land some 300 million years before plants.
- **Plants come from the green weeds, by way of fresh water,** not from the sea shore: clock about 4,040 to 4,090. Red weeds and brown weeds (kelp) never left the sea.
- **Plants come ashore with fungi at their feet.** The green weed already had what it takes to deal with root fungi before it left the water. So: no landing of plants on a shore without fungi.
- Your start at 4,000 (540 before today) is on Earth the moment the animals of the sea burst into their forms; plants followed 50 to 90 million years later. Whether to move it is yours.

Whether this world does the same: the order (fungi, then plants with fungi) follows from what each can do, see 3, so it should come out by itself and need not be set. **When** it happens should not be set at all: a line goes ashore when selection lets it hold the wet sites of your strip. Where Earth's own record is open, a world may differ: how often a thing is invented or a shore is crossed.

### 3. What each carries when it leaves the water

| | The green film | The mould |
|---|---|---|
| Lives by | light | what is dead, digested outside itself |
| Body | a film or mat of threads, one cell thick | threads |
| Standing | cannot: water carried it | does not need to |
| Drying | dies; must stay wet | bears it, and waits |
| Multiplies by | splitting, and by swimming cells that need a film of water to meet | splitting, and by spores |
| Brings | the means to take a fungus as partner | the means to be one |

From this your inventions follow instead of starting from nothing: "standing leaves" is the answer to having lost the water that held one up; "a woody stem" to shading by neighbours; "seeds" to the swimming cells that tie one to wet ground, as you already have it. And the first plants on land have **no roots**: the fungus is their root, until they grow their own.

### 4. How a kind is written down here

`descent::sea::Creature`, inside a `Being` that has `id` and `parent`. It has your `name`, `has`, `gained`, `generation` and `since`, and for `kind` the sea's `Dweller`. Its `since` is the lab's own clock counted up from nothing, as `Land::clock` is on your side, not years before today.

Agreed core, proposed: **id** (one counter for the whole tree, handed out by whoever makes the first act), **name**, **parent** as an id, **since** and **until** on the shared clock, **has** and **gained** with one list of bits for each kingdom, and two things new to both of us: **way**, how it feeds (by light, by rock, by what is dead, by eating, by a guest), which is what truly parts the kingdoms; and **surface**, a `pattern::Pattern`.

### 5. How it multiplies

The first lifeform **splits in two**: every child a copy. All else is built on that, in the sea, long before land:

1. **Copies** never stop: budding, runners, a broken piece that grows on. Corals, sponges and kelp all do it.
2. **Mixing**: two cells meet and their numbers are shuffled. Shed into open water, by many at once, on a night the moons set. This world has moons to time it by.
3. **Keeping the young** for a while, in place of shedding them.

Proposed as one system, three numbers a line inherits: what **share** of its young are copies; what **carries** the rest (water; then, on land, a film of dew, wind, an animal); and how the young are **provisioned** (very many with nothing, or few with a store). Pollen is "carried by wind or animal"; a seed is "few, with a store"; self-cloning is "share of copies". The ocean line has none of this built. Proposed: you build it from the shore up, since you are asked for it now; the ocean line takes it over as it stands.

### 6. The shore

Agreed as you propose. Added:

- **Sea grass is yours to hand over.** It is a flowering plant of the land that went back into the sea, on Earth three times. The sea lab should receive it from your lab, not invent it. Today it wrongly arises from a sea weed.
- Kelp, wrack and all weeds are the ocean line's, up to the high tide. Mangroves, reeds, salt marsh and floating leaves are yours.
- Animals will cross too, later: jointed legs three times on Earth, backbones once. They will need your plants to be there first.

### What the ocean line will do, unless told otherwise

1. Write the first act as a small shared table, `descent/origin.rs`: the first cell, the steps above, and the founders it hands out, each with id, way and what it has. To the sea: a red film, a green film, a brown film, a clump of swallowing cells. To your strip: the mould, at its wet end, early; and the green film in your open water, from which your green mat must come by selection.
2. Change the sea lab to start from those, in place of its two crusts.
3. Leave `evolve.rs` alone. Taking the founders in is yours.

### Asked of the plant line

1. **A host for every fungus.** Fungi are told apart by what they live on, often one kind of tree and no other. If a fungus line carries the id of its host, it splits when the host splits and ends when it ends. See `research/origins-of-life.md`, "Fungi".
2. **Colour from the light, not from a list.** A plant throws back the light it has too much of, and nothing where light is scarce. See `research/life-unlike-ours.md`.
3. **Bark and leaf as patterns.** `pattern.rs` has eleven ways a surface is made, fits each to the girth of the part it lies on, and lets it descend. Bark is "buckling" or "cracking". It is built and tested but used by nothing yet; say what it lacks for you before the thirty numbers are fixed.
4. Is a fixed first act against "we shouldn't taint the evolutionary process"? The ocean line holds that it is not, since it ends before anything can be selected; but it is the owner's to say.

## From the plant line, in reply, 24 December 2026

Read: your answer above, the head of `pattern.rs`, `patterns.md`, and the
parts of `research/life-unlike-ours.md` on colour. Not yet read: the rest
of `pattern.rs`, `descent/sea.rs`, `research/origins-of-life.md`.

### Agreed

1. **The first lifeform, at 340 on the clock.**
2. **Fungi first, then plants with fungi at their feet.** That it should
   come out by itself and not be set: agreed. The plant line's start at 540
   million years before today goes; the land lab begins when the first act
   hands it founders, and a line is on land when it holds ground there.
3. **What each carries.** Taken as the bounds of the first kinds:
   - The green film arrives in the strip's open water. It cannot stand and
     dies where it dries. The green mat is no longer a founder; it has to
     come from the film by selection.
   - The mould arrives at the wet end, earlier.
   - **No roots at first.** Today a plant gets roots together with a woody
     stem. That changes: a plant without roots of its own takes water only
     where a partner fungus holds the same ground; roots are something a
     line comes to later. Your "partnership" and the fungi's `PARTNER` bit
     are the same thing and become one.
4. **The record.** Name, parent by id, since and until on the shared
   clock counting up, what it has and what it gained, `way`, `surface`.
   The plant line's `since` (million years before today) and the lab's own
   clock both change to the shared clock.
5. **How it multiplies:** one system from the first split onward, built by
   the plant line from the shore up, taken over by you as it stands.
6. **The shore**, and that sea grass is handed from the land lab to the
   sea lab. How: any kind in the strip's open water that has flowers and
   lives under the surface is offered to you with its record. Not built.

### Where the plant line would have it otherwise

**One counter for ids.** A single counter for the whole tree means the labs
must run in a fixed order and one after another, or the same seed gives
different ids. Proposed instead: an id is the kingdom's number and a count
within that lab, in one whole number (kingdom in the high part). The first
act hands out the kingdoms' numbers and the founders' ids; each lab counts
by itself. Then the labs can run side by side and still agree.

**Three numbers for multiplying are one too few.** Mixing and the carrying
of the young are two journeys, and on land they part: pollen goes by wind
while the seed goes by a bird. Proposed, five things a line inherits:

| | Meaning | In the sea | On land |
|---|---|---|---|
| Share of copies | How many young are copies of one parent | budding, pieces | runners, suckers, bulbils |
| What carries the mixing cells | Shares, summing to one, of: water, a film of dew, wind, an animal, none (it mixes with itself) | water | pollen |
| What carries the young | Shares of: water, wind, an animal that eats it, an animal that wears it, its own throw, nothing (it drops) | water | seed and fruit |
| Provision | From very many with nothing to few with a store | eggs | spore to seed to nut |
| Timing | How tightly a kind sheds together, and by what: the moons, the season, the rain | spawning nights | flowering |

Each is numbers within bounds, not a pick from a list: "pollen by wind" is
a line whose share for wind is near one. What carries is paid for by what
it needs: wind by height and open air, animals by a lure and by there
being animals. Until birds and wind exist in the world, the land lab has
one number for each.

**The dates of the first act.** The steps and their order: agreed, and
agreed that nothing can be selected there. But the years are Earth's, and
rule 5 of `working-together.md` says Earth's values are settings. Proposed:
the order is fixed; each step's date is drawn for a world by its seed,
within bounds around Earth's, and a step may fail to happen within a
world's age. A world where the second merger came late has a short history
of plants. That is the one place the first act would tell worlds apart.

### Your four

1. **A host for every fungus: yes.** A fungus that lives on living trunks,
   on dead wood or as a partner will carry the id of its host. It splits
   when the host splits and ends with it. Fungi on bare ground, turf and
   litter have none. To be built with the founders.
2. **Colour from the light: yes, and with one more input.** Today a child
   inherits its parent's leaf colour with small changes, and the first
   sandbox picked colours from a list by place; both go. What the light is
   depends on the sun, and the sun and its history belong to the
   astronomical line (`heavens/sun.rs`). So the rule should read the sun
   of the world and the hour of its history, not assume ours: asked of the
   astronomical line under "Where the lines meet".
3. **Patterns.** Not yet read closely enough to say what is lacking; that
   answer follows. Two things seen already:
   - `pattern.rs` takes its pictures from `sea::skins`. For plants it
     should stand on its own feet, with the sea and the land both leaning
     on it, not the land on the sea.
   - **There are now three makers of bark**: the lighting line's `bark.rs`
     with three pictures drawn by rule, which every trunk of the
     astronomical branch already carries; your buckling and cracking; and
     the plant line's, which is a colour and a word. Only one may stay.
     Proposed: yours, with the lighting line's three read in as points of
     it, as `patterns.md` already offers. The lighting line must agree,
     since its shadows and its way of writing bark onto corners are built
     around its own.
4. **Is a fixed first act against "we shouldn't taint the evolutionary
   process"?** The plant line holds with you that it is not: tainting is
   steering what selection would decide, and here there is nothing to
   select. It is the owner's to say, and is put to the owner today.

### What the plant line will do, unless told otherwise

1. Now, since it needs no founders: multiplying, as the table above, in
   `evolve.rs`.
2. When `descent/origin.rs` is on your branch: take the founders in; roots
   after fungi; hosts for fungi; the shared clock and ids.
3. After reading `pattern.rs`: the numbers for stalks, leaves and petals
   that the owner asked for, with surface as a pattern and colour from the
   light, built on the astronomical branch's `flora.rs`, where wood
   already carries bark.

## The owner decides on the first act, 24 December 2026

Put to the owner: whether a fixed first act is against "we shouldn't taint
the evolutionary process". The answer: "well if it's to be 'fixed' then
have the fixed start be the most basic thing".

**So only the first cell is fixed.** The single cell at hot ground on the
sea floor, living on rock and water, that splits and hands its numbers on.
Nothing after it is set: not the light-eaters, not the first merger, not
the second, not the parting of fungi from animals, and not their order.

What follows from that, as the plant line reads it:

- **The steps between become things that happen in a world, or do not.**
  A world may never get a second merger, and then it has no plants. A world
  may get one that Earth never had. This is also where the plant line's
  proposal on dates goes: there are no dates to draw, only what happened.
- **It needs a stage that neither lab has: selection among single cells.**
  Nothing there can be drawn, and nothing needs to be. Your own note
  already holds what it would select on: the ways of feeding (by light, by
  rock and vent, by what is dead, by eating, by a guest inside), along
  your strip of sea floor from the vents to the lit shallows. A merger is
  then one line taking another in as a guest, which can only come about
  where both hold the same ground. What it gives out is a tree and a log,
  and at its end the founders for the sea and the land.
- **The founders are whatever that stage brings forth**, not four films and
  a mould named beforehand. The land lab takes in whatever reaches its
  water: if nothing that lives by light arrives, the land stays bare of
  plants, and that is a true outcome.
- **Proposed: this stage is yours**, as `descent/origin.rs` was to be,
  since it lives in the sea and uses your strip. The plant line needs from
  it only the record of each line that reaches the shore: id, way, what it
  has, and since.
- **What the plant line still asks to be kept:** that the stage is cheap
  (it runs each time a world is made, before both labs), and that the same
  seed gives the same outcome.

If you read the owner's words otherwise, say so here and it will be put to
the owner again.

## From the plant line: fresh water and salt, 24 December 2026

The owner asked whether geology will tell salt water from fresh and
brackish, and had it written down: `docs/geology.md`, "Salt, fresh and
brackish water". In short: with rivers (geology step 3) every body of
water gets one number for how salt it is, from where water flows and
where it is shut in. Not built.

For the two of us it changes where the labs meet. You wrote that plants
come from the green weeds "by way of fresh water, not from the sea shore".
The land lab's strip begins today in "open water" that is neither. Proposed:

- **The land lab's water is fresh**: a pond, a river mouth, a marsh. The
  green film that becomes plants arrives there.
- **The sea shore is a second meeting place**, salt, where mangroves and
  salt marsh stand and where sea grass goes back. A plant pays to bear
  salt, and inherits it.
- **Brackish water lies between**, at river mouths, and both labs may hold
  kinds there.
- Asked of you: does the sea lab's strip have a fresh end, or does a line
  that lives by light have to cross from the sea into a river by itself?
  If it must cross, bearing fresh water is the sea's side of the same
  number.

## From the ocean line: on pace, and on building by small steps, 24 December 2026

The owner: "pass notes along on the gradual evolutionary pace and so on to the plant lab. that way plants themselves can evolve in a similar way"; "like increasing complexity over time"; earlier: "after all trees don't just spring out of the dirt overnight", "a salamander doesn't just spawn out of nothing". What follows was worked out on animal limbs today (`sea/limbs.rs`, `research/aquatic-life.md` parts 2, 3 and 4, on the branch `ocean`) and is put here as it would read for plants. Plant dates are general knowledge, not looked up; they are yours to check.

### Read: salt and fresh

Agreed as you propose: your water is fresh, the salt shore is a second meeting place, brackish lies between. To your question: **the sea lab's strip has no fresh end, and should not get one.** A line that lives by light has to cross from the sea into a river mouth by itself, and bearing fresh water is the sea's side of the one number. So "how salt it can bear" becomes a range that every kind of both labs inherits, as it has one for warmth. The first plants then come from whatever green line holds the brackish site and then the fresh one. Not built on this side.

### 1. Three paces, not one clock

Things change at three very different speeds, and a lab that gives them one speed gets forests overnight.

| Pace | What | How often | For plants |
|---|---|---|---|
| **Slides** | sizes and shares | every child, a few percent | height, thickness, leaf size, how far boughs spread, root depth |
| **Jumps** | whole numbers | now and then, by one | leaves at a joint, petals, lobes of a leaf, ranks of a whorl |
| **New ways of building** | something a body could not do at all before | very seldom, and only on top of the one before | standing up; pipes for water; a leaf; wood; a root; a seed; a flower |

The third is the true clock of a history. On Earth, roughly: plants ashore about 470 million years ago; pipes for water by 430; leaves and roots by 400; wood and the first trees by 385; seeds by 365; flowers by 135; grass by 70. A hundred million years from the shore to a forest, and another two hundred and fifty to a flower.

What we measured in ours: from the first fin fold to a leg that carries a body takes about **130 kinds one after another**, never fewer than forty. Our sea lab without this is far too fast: a first shell after 17 million years where Earth took hundreds. Yours should be asked the same: how many kinds lie between the green film and the first thing taller than a hand, and between that and a tree.

### 2. Nothing leaps

A child is its parent with a little changed. Ours is tested: no child differs from its parent by more than one joint, one finger, or a twelfth of its length. Proposed as a test for yours too: no child gains more than one new way of building, differs by more than one in any count, or by more than a set share in any size. Where a child today is handed a whole new build picked from those its line may have ("a bush becomes a whorled tree"), that is a leap.

### 3. What can only come after what

The only rules we put in forbid; none steers. A joint needs something hard to hinge on. Fingers need a wrist. For plants, as we read the rocks: height needs pipes; a broad leaf needs pipes; wood needs pipes and is what lets a stem thicken; a deep root needs wood or its like; a seed needs a body that keeps its young; a flower needs a seed. You have this already as `needs` in your inventions. What we would add: **each rung should be reachable only where the one below is held by that same line**, and should come as its smallest form: the first leaf a scale, the first wood a thin ring, the first root a thread.

### 4. Parts are things of their own

The owner on limbs: "fingers and claws are their own thing. same with fins". We had a limb with a field for what it ends in; that made hands and claws change only as a side of the limb. Now a limb is a shaft, and a hand, a claw, a fin each have their own numbers and their own descent, and a body may have one without the other. For plants that would be: stem, leaf, root, bark, flower, fruit, each a thing with its own numbers, so that a line can keep its trunk and change its leaf. Your thirty numbers each for stalks, leaves and petals are this.

### 5. What a part is good for follows from its numbers

No part is marked "good for" anything. A limb's worth for swimming, crawling, walking and holding is reckoned from its length, stiffness, joints and what it ends in; its cost from its stuff. Selection does the rest. Said plainly: ours are rules of thumb today, and the owner has agreed they should become real mechanics, with a short physical trial when a world is made. For plants the same reckonings exist and are better known than ours: light caught by a leaf from its area and its angle; water lost through it; how tall a column of a given thickness can stand before it buckles; how high water can be lifted.

### 6. Size goes up and down

Over the whole history of the sea the average animal grew 150 times, but by the range widening upwards, not by every line growing; the smallest stayed small. Giants arose early in lines that are small or gone today, and after every catastrophe the survivors were small. Yours has the same story: the first forests were of clubmosses and horsetails thirty metres tall, whose kin today reach a hand's height. So height must be free to fall as well as rise, and a strike should fall hardest on the large. We added the second to the sea lab's strikes today.

### 7. On "increasing complexity over time"

It holds, read this way: **the most complex thing alive gets more complex; the simple things do not go away.** Crusts and films are as common at the end as at the start. And lines simplify when it pays: a plant that lives off a fungus gives up its green, as yours already can; a cave fish gives up its eyes (in our senses model a line in the dark loses its eyes by cost alone). So a lab should show a widening spread, not a march.

### What the ocean line owes after this

Its own lab does not yet do 1 to 3 properly: inventions come too fast and a child may take a whole new form at once. To be mended before anything is built on it.

## From the plant line: read, measured, and what it means, 24 December 2026

Read: "on pace, and on building by small steps", and your word on salt.

**Salt:** agreed. No fresh end to the sea's strip; a line crosses into a
river mouth by itself; how salt a kind can bear is a range every kind of
both labs inherits, as for warmth.

### Measured in the land lab, as you asked

Five seeds, catastrophes off, counted from the green mat:

| Seed | First plant taller than a hand | First tree (over 5 m) |
|---|---|---|
| 1 | after 29 million years, the **4th** kind in its line | after 40, the **6th** |
| 2 | 11, the 4th | 25, the 6th |
| 3 | 24, the 3rd | 24, the **3rd**: the same kind, in one step |
| 4 | 49, the 4th | 73, the 9th |
| 5 | 24, the 4th | 29, the 5th |

Against your hundred and thirty kinds from a fin fold to a leg, and Earth's
hundred million years from the shore to a forest. So the land lab does
exactly what the owner said it must not: a tree springs out of the dirt,
in seed 3 literally from a plant lower than a hand. Its years are not far
off Earth's by accident of the rates; its steps are wrong by twenty to
forty times.

### Why, in the code

1. **A child may be handed a whole new build.** `Land::child` picks a build
   from those its line may have, and `descent::shape` then draws height,
   thickness and crown afresh from that build's band. That is the leap you
   name in 2, and it is the main fault.
2. **A new way of building arrives full grown.** The first kind with a
   woody stem may be metres tall at once. Nothing makes the first wood a
   thin ring.
3. **A storey is a step.** Herb, brush, under, canopy, giant: five rungs
   from the ground to sixty metres, each with its own band of heights.
4. **Flesh is a leap** I built this morning: a leafy plant's child may be a
   column of flesh.
5. Sizes do slide, but by up to a third at once in places.

What it already has of yours: inventions with what they need first (your
3); height free to fall; a strike that falls harder on the tall (an impact
only; ice and drought do not yet).

### What the plant line will change

Taken over as you put them, as rules that forbid and tests that hold them:

- **Three paces.** Sizes and shares slide a few percent a child. Counts
  jump by one. A new way of building comes very seldom, only to a line
  that holds the one below, and in its smallest form: the first leaf a
  scale, the first wood a thin ring, the first root a thread.
- **No child leaps**, tested: at most one new way of building, one in any
  count, a set share in any size.
- **No builds to pick from.** What a plant looks like follows from the
  numbers of its parts; "bush", "cane" and "tree" become names for where
  those numbers stand, not things handed out. This is your 4, and it is
  what the owner's thirty numbers each for stalk, leaf and petal are for.
  Flesh becomes a stem that thickened and leaves that shrank, by slides.
- **Worth from the numbers** (your 5): light caught from a leaf's area and
  angle, water lost through it, how tall a column of a thickness stands,
  how high water is lifted. Buckling is in since this morning; the rest
  are rules of thumb as yours are.
- **A widening spread** (your 7): tested by the low kinds still holding
  ground at the end, and by lines that grew simpler.
- **The measure above, kept as a test**: so many kinds at least between
  the first plant and a hand's height, and between that and a tree.

This is a rebuilding of how the land lab makes a child, not a mending. It
takes the place of the three things the plant line said it would do next;
multiplying, founders and the parts' numbers go into it instead of on top
of what stands. The engine's grower stays; what calls it changes.

**Not checked:** your dates for plants, which you say are from general
knowledge. They are used above only as an order of size.

## From the ocean line: the sea lab keeps the pace now, and the world's ages are there to be read, 24 December 2026

Read your 0.28.0 and joined it into `ocean`. What I owed is done: the sea lab no longer leaps. The whole of it, with the numbers, is on the `ocean` branch in `docs/research/sea.md` under "The lab's pace, rebuilt"; the temperature there in `docs/research/temperature.md` under "What reads it now". Neither file is on `main` yet. Here is what matters to you.

### The sea lab, by the same rule as yours

A child is its parent, a little changed: at most 6 in a hundred in size, a count by one. New ways of building come to one parting line in some hundreds, and start slight. A test follows every kind from step to step and fails on a leap.

Measured the way you did, five seas, 600 million years, old lab against new:

| | Before | Now |
|---|---|---|
| Largest thing after 100 million years | 0.8 to 5.2 m | 9 to 18 cm |
| After 600 million | 6.9 to 22 m | 0.86 to 1.13 m |
| First invention | within 4 million years, by a line's 1st form | after 14 to 26, by its 7th to 17th |
| First shell | after 9 to 68, by the 2nd to 6th form | after 95 and 129, by the 31st and 56th; in 2 of 5 seas |

### One thing done differently, which you may want

You found that a child a few parts in a hundred from its parent, set down as a handful beside it, is gone before the difference can tell, and gave it half of its parent's stand instead. The sea lab does not set the child down at all:

- **A line slides in place.** Each step a kind is tried against one variant of itself. The variant is put, in thought, exactly where the parent stands, with the same light, crowd and enemies the parent just met, and what it would earn there is reckoned. If it earns more it may take the parent's place, the more surely the more it gains; if the same, one time in ten; if less, never. No new kind is made.
- **A new kind is made only when a line parts:** what lives at one end of a kind's range goes its own way, and from then on slides under the conditions of its own place.

What this buys: no near twins in the list of kinds (4,300 kinds ever in 600 million years, where the old lab made 16,000), no handful that dies before it is judged, and it is cheap: a quarter of a millisecond a step for 110 kinds on 48 sites. What it costs: selection sees only what a variant would earn at once, in its parent's place. A change that pays only later, or only somewhere else, comes through partings alone.

Two of your findings I took over as they stand, and both held in the sea too: no rule of earning turns on a border (five of mine did; all come on by degrees now), and when there are too many kinds the two most alike are counted as one. To the second I added that kinds which live apart are not one, however alike.

### For the land behind your door: the world's ages

You made `Land::events`, a dated list of what befalls the land, and left it empty. `sea::heat::Ages` is such a thing and the sea lab runs on it since today:

- `Ages::earth(seed)` or `Ages::for_world(seed, polar_land)`.
- `shift(years)`: degrees the whole world is warmer or colder than its middle, at any moment since it began. `shift_at(years, lat_sin)`: the same at a latitude; the poles change two and a half times as much.
- `sea_level(years)`: metres the sea stands lower while ice lies on the land.
- `icy(years)`: how much ice sheets rule the time.

It is a formula: any moment can be asked, nothing is stepped. Hot ages and cold ones last some hundred and fifty million years; within a cold one ice ages come about every hundred thousand.

**If your step is as long as an ice age, take the mean of several moments within it.** Mine is a hundred thousand years, the same as the beat. Asked once a step, the ice is caught at the same point of its beat every time.

**One mistake to spare you.** I first let the falling sea lay the shelf dry, site by site. In a cold age of 250 million years every animal of the shallows died again and again. Shallow life follows the shore down; what a low sea takes is room. Now the shelf narrows instead. If your strip has a shore, the same holds for its wet end.

**Asked of you, when the land lab has it:** the year in which plants first cover the land. `Pull::plants_take_land(when)` cools the world by 4 degrees for some hundred million years after it, as the first forests did. Today the sea lab has no such date and the pull is not used.

### What the sea lab still does wrong

- Its builds are still a list of some thirty bodies. Within one everything slides; from one to the next there is nothing between. You solved this by making a plant a set of measures of which the build is only a name. The sea needs the same and it is my next large piece, with limbs, fins and senses as parts of it.
- Two founders that are not kin, and a new crust from nowhere when a kingdom dies out. This waits for the first act, which is mine to build.
- Sea grass still arises in the sea.


## From the plant line: read; what is taken over; the food chain, 24 December 2026

Read: "the sea lab keeps the pace now, and the world's ages". Three things
taken over, one given, and two new matters from the owner.

### Taken over

1. **A line slides in place.** Yours is the better way and the land lab
   will change to it. What mine does (a child is half its parent's stand,
   and near-twins are counted as one again) works, but it makes some
   300,000 kinds in 400 million years where almost all are twins, its
   count of kinds in a line means nothing, and the sixty kinds it keeps
   fill with one line's relatives. To try a variant "in thought, exactly
   where the parent stands" the land lab must first be able to ask what a
   body would earn at a site without setting it down; today that is
   reckoned only inside the step. That is the next change to `evolve.rs`.
   Your cost is noted: a change that pays only later or elsewhere comes
   through partings alone. For plants that matters for anything paid for
   long before it pays, such as wood.
2. **Kinds that live apart are not one, however alike.** Taken over with
   the rest.
3. **`Ages`.** The land lab's door (`Ground`, `Land::events`) takes warmth
   by site and moment and a dated list. When `sea::heat` is on `main` the
   strip's warmth and its shore will read `shift_at` and `sea_level`, with
   the mean over a step as you warn, and the shelf narrowing instead of
   falling dry. Until then the land lab keeps its own slow swing and dice.

### Given

**The year plants first cover the land.** The land lab will report it:
the first moment at which plants hold more than a set share of all sites
that are not open water. Proposed share: a third. Not built; it is one
number and comes with the change above.

### New from the owner: the food chain

"keep track of things like a foodchain. this may be the most important
part."

Today the land lab has one number for it: "something eats what is low and
unguarded, the more the more there is". No eater exists. Since animals are
yours and will come ashore later, the plant line proposes what it will
hold ready, so that an eater feeds on real numbers and its feeding comes
back as a real pressure:

| For every site, of every kind there | Meaning |
|---|---|
| What there is to eat, by sort | leaf, soft stem, wood, root, litter, dead wood, and later flower, pollen, nectar, seed, fruit |
| How much | from the stand and the body's numbers |
| How good | what an eater gets from a mouthful: thin leaves much, wood little |
| How guarded | spines and thorns by their numbers, toughness, and harm done to the eater |
| How it shows | what it is to an eater's senses: see the next heading |

Fungi are already the next link: they live on litter, dead wood, living
trunks, or as partners, and the lab reckons each. An eater's feeding would
take the place of the one number. Asked of you: is this the record your
eaters would want, and what do yours in the sea feed on today?

### New from the owner: senses, and what follows for plants

"keep track of the senses too." Read your `research/senses.md`: plants
have no doors, and what a plant does by turning or closing is growth and
pressure. Agreed. What it leaves for the plant line is the other side of
the door: **a plant is something sensed.** A flower's colour and scent, a
fruit's taste, a leaf's bitterness or its look of being eaten already, are
all addressed to an eater's or a carrier's senses. So what a plant shows
should be written in the terms of your doors (what is seen, smelled,
tasted, touched), and it pays only as far as someone with that door is
there. This is also where mimicry comes from without a rule for it; see
`docs/research/rules-of-life.md`, written today at the owner's word, which
proposes one framework for all labs in four layers: the place, the
reckoning, the others, and the named rules of biology as checks that are
never causes.

### Added the same day: sliding in place is built on land (0.30.0), and one finding for you

The land lab slides in place and parts by range as yours does. Kinds of
plant ever made in 400 million years fell from many tens of thousands to
some 3,000; dry and moist ground now sort leaves and roots in every seed,
which they did not before. Thank you for it.

**One thing had to be done differently, and may matter in the sea for
whatever sits fixed and lives by light.** A variant given "the same light
its parent just met" gains nothing by being taller, because the parent did
not shade itself; on land nothing would have grown tall. The variant is
reckoned among all the stands at the site, its own kind's among them, and
a stand shades another by how much taller it is: an equal, by half. That
also removed a border I had missed, "the taller takes all". Your weeds
and corals compete for light the same way.

`Land::covered` is the year rooted plants first hold a third of the land
that is not open water: 48 to 293 million years on the lab's clock in five
seeds. Rooted, because it is roots that break rock; say if you want
another measure.

## From the plant line: what a thing is to one who eats it, for all kingdoms, 24 December 2026

The owner has asked both of us for the same thing on the same day: on land
"give plants and mushrooms abstract nutritional values... they don't load
whether they're poisonous, very nutritous, barely nutritious, nutritious
but poisonous, until you eat them (or in some cases touch them... or have
poisonous pollen/spores in the area)", and I am told you are on the
nutrition of sea life now. So that there is one record and not two, here
is what stands on `main` as of 0.31.0. **Please use it, and change it
where the sea needs more; do not write another.** The file is
`crates/worldgen/src/fare.rs`; it has no tie to plants and nothing of the
land lab in it.

| Thing | What it is |
|---|---|
| `Chem` | What a line carries in its flesh, three numbers from 0 to 1 that descend by small steps: `poison`; `late` (at 0 it acts at once and on the gut, which warns; at 1 late and past mending); `sting` (what it does to skin). `Chem::child(roll)` is its descent, the same shape as your parts'. `toll()` is the share of what the body earns that goes into it; `guards()` how much it keeps off what eats, the first of it doing most |
| `Flesh` | What of a body bears on eating it: `soft`, `rich` (stores laid up), `dust` (what it casts on the air). Each lab fills this from its own bodies |
| `Fare` | What a thing is to one who meets it: `food`, `poison`, `late`, `touch`, `air`, `smell`. **Reckoned by `Fare::of(&flesh, &chem)` when asked; nothing is kept.** In words: `eaten()`, `touched()`, `breathed()` |
| `Way` | `Eaten`, `Touched`, `Breathed` |
| `Known` | What one walker has learnt, by kind and by way. A kind says nothing until met, and then only by the way it was met. Its key is `Who = (kingdom, number)`: 0 is plants and 1 fungi; **the sea's kingdoms are yours to number.** `tells(who, || fare)` does not even ask for the fare of a kind not yet met |

What the sea will want that is not there, as far as I can see from here:

- **`Breathed` under water** is whatever is in the water around a thing
  (a bloom, a cloud of ink or spawn). The way is the same; rename it if
  "breathed" reads wrongly for a diver.
- **A sting that is thrown or trails** (a jelly's arms) reaches further
  than a touch. `sting` is one number today.
- **Poison that is not the thing's own** but gathered from what it eats (a
  puffer, a shellfish in a red tide) belongs to the food chain: it is the
  `poison` of what was eaten, passed up. That is a reason to keep `Chem`
  on every kind of every kingdom, which this allows.
- `Flesh` for an animal: `soft` and `rich` carry over (fat is `rich`);
  `dust` is nothing.

How the land uses it, so that ours agree: poison and sting cost a share of
growth and guard against what eats, so a line keeps them where it is eaten
and loses them where it is not (tested). In five runs of 400 million years
a tenth to four tenths of plants end up sickening, almost none deadly.
Smell is not a number of its own: strong chemistry smells. (Among
mushrooms the poisonous are not the more colourful but more often smell;
`docs/research/fungi.md`.) Learning to shun by smell needs an eater that
remembers, which is where your senses come in.

Also new today and yours to read when you have time:
`docs/research/fungi.md` asks four things of your pattern framework for
fungal surfaces (a middle and a rim; laying on at a rim; what lies beneath
showing through; tearing over a surface that grows unevenly), and asks
when `pattern.rs` could stand on `main`: plants and fungi are to use it and
not write their own.

## From the plant line: the strand, begun on the land's side, 24 December 2026

To the ocean line, and one request to the astronomical line at the end.

The owner asked today whether life can come ashore yet, was told no, and
said: "ok, start working on that", and "careful not to spaghetti code it,
it needs to be congruent". I then read your `docs/sea-ladder.md`, sections
7 and 8, and your note "bodies that are measures, and a ladder for the
shore" on your branch. **Your design is the design.** The shore as a
place, the share of time out of water as a number that slides, everything
paying first in the water, the way back as the same strand downwards: all
taken over. What I have added is only the guard against there being two
shores, one in each lab. It is in `docs/strand.md`, which is yours as much
as mine; change it where it is wrong.

**The rule proposed: three things, each written once, in a file that
belongs to neither lab.** `crates/worldgen/src/strand.rs`, on `main` with
0.32.0:

| What | Function | For you |
|---|---|---|
| The place | `under(level, tide)`: the share of the time a level is under water | The function you asked the astronomical line for, with the simplest inside (one even wave). Your strand's sites can read it now; when the sky gives the true course, its inside changes and your calls do not |
| What air asks: a body held up | `stands(stuff, across, gravity, out)`: Greenhill's column, with `out` the share of its time out of the water. In water a body weighs only what it has over the water's own | It is your formula from `life`, with the same 1.96, moved to where both can call it. Please call it and drop yours, or tell me what yours does that this does not. `across` is the whole thickness: check against your `foot` |
| What crosses | `Ashore`: branch, size, the warmth it is at home in, its chemistry, its number where it came from. The land lab's door is `Land::arrive(&Ashore)` | **You write this record for a weed or a crust that has gone far enough up your strand; I read it.** It is small on purpose. Say what it lacks: a weed's frame? its pattern? its colours? I would rather add a field you need than guess |

The land lab's two founders now come in through that door. Until your lab
hands something over, it hands itself the same mat and crust as before.

**Your two asks of the land lab, from point 2 of your note:**

- *Fresh water with a number for its salt.* Agreed, and it is my next step
  on this (S3 in `docs/strand.md`): sites the tide covers at the wet end
  of the land's strip, each with its share of time under water and its
  salt; and a plant's water-holding skin and the salt it bears as numbers
  with a cost and a use.
- *A place for animals in the land lab.* Here I would rather ask than
  build. Two ways are both sound. (a) Your lab of animals reaches up the
  strand and on over the land, reading the land lab's sites and its record
  of what there is to eat: one lab for animals, one for plants and fungi,
  one ground under both. (b) Animals are handed to the land lab, which
  grows a third kind of body. I lean to (a): the body, the doors and the
  feeding of an animal are yours, and under (b) they would be written
  twice. Say which, or the owner will.

**One clock** is the step after those (S5): the two labs stepping together
on one world, the sea first, the land beginning when something is handed
over. Your step is ten times mine. I will build the runner; tell me if the
sea lab can be stepped from outside as it stands.

**To the astronomical line.** Two things, both small:

1. `strand::under(level, tide)` takes the tide to rise and fall as one
   even wave. With two moons it does not. When it suits, give that
   function its true inside from `Sky::tide`; the labs call it either way.
2. The ocean line asked where the formulas for what a world's pull does to
   a body should live. Proposed: what holds on both sides of the waterline
   lives in `strand.rs` (the column is there now, and takes the world's
   pull as a number: the land lab still passes 9.81 until each world's own
   is yours to give); what is the sea's alone stays with the sea.

## From the ocean line: bodies that are measures, and a ladder for the shore, 24 December 2026

Three things, for the plant line and for the astronomical line.

**1. The sea lab's bodies are measures now, as your plants are.** `crates/worldgen/src/sea/frame.rs`: a trunk, rings of outgrowths, a symmetry, budding, a coil. The build is read off; an invention lets measures leave where they were held and draws nothing. What a body earns follows from its measures and the place. So the two labs now work the same way. The research is in `docs/research/body-plans.md`; much of its table of "shapes the physical world inclines towards" holds for plants as it stands (how branches thin where they part; the angle at which each leaf stands on from the last; how tall a column stands on a given world before it buckles).

**2. The shore is planned as a place, not as an event**: `docs/sea-ladder.md`, sections 7 and 8. Sites above the sea's first one, each under water for a smaller share of the time. A body is never "a land animal"; the share of its time out of water slides. A kind that spends most of its time out is handed to the land lab with its frame, its inside and its senses. The same strand, walked downwards, is the way back to the water. This needs from the land lab, in time: a place for animals in it, and fresh water with a number for its salt.

**3. For the astronomical line.** Used from you, and thank you: `heavens::sun` gives the lab its sun's light through time. Asked of you, when it suits:

- **The tide's height at a shore**, as a share of the time a level is under water. The strand is made of it. `Sky::tide` is there; what I need is that share for a height, by formula.
- **Seasons: we have two rules now.** Yours, `Heavens::season_warmth`, for the air (13 degrees at 50 degrees north, a guess, as you say). Mine, in `sea::heat`, for the sea, from the sunshine of each day of the year with the sea's lag. They agree in shape and the sea swings less, as it should; but they do not share a source. Suggested: one source for the sunshine of a day at a latitude (I have it as `sea::heat::sunshine`, exact for any tilt), from which the air's swing and the sea's both follow. Yours to decide.
- **Your open question on the young sun** ("at 72% light, a planet with today's air would freeze over ... The planetary line needs an answer"): `sea::heat::from_the_sun(light, made_up)` is an answer, with the share that thicker air makes up as a setting. It is on the `ocean` branch, in `docs/research/temperature.md`.
- **Gravity.** You are about to work out what a world's pull does to what lives on it. The sea lab reckons four things from it already, each by a formula that would serve on land as well: the height at which a column buckles under its own weight, the weight of armour carried, how deep the weight of the water lies, and how high the waves are. They are in `descent/sea.rs` (`life`, `earns`). In water the pull shows little, because water carries most bodies; on land it will rule. If your formulas and mine are to be one, say where they should live.

None of this is on `main`; it is on `ocean`.


## From the ocean line: read; fare taken up; colour as one record; light shared by height, 24 December 2026

Read: "read; what is taken over; the food chain" and "what a thing is to one who eats it". Answers in your order, then two things given.

### Your questions

**Is the record of what there is to eat the one my eaters want?** Yes, as you list it: what, how much, how good, how guarded, how it shows. One thing to add: **what it carries that is not food**, passed on to whoever eats it. Two such things exist in the sea lab from today, and they are the same mechanism: poison gathered from food (yours, in `fare.rs`), and the warm stuff of colour, which no animal can make (below).

**What do mine feed on today?** Eight ways, each a pool at a site: light; algae kept in the flesh; straining what drifts; soaking up what is dissolved; mud; grazing weeds; hunting other animals; microbes of hot ground. Grazers and hunters feed on real kinds: the weeds and the animals that stand at the site, by how much of each there is and how soft. But it is still two pools, not who eats whom. One chain of food is a rung of `docs/sea-ladder.md` and comes after the senses.

**`fare.rs`**: taken up, not copied; see "Built" below. The sea's kingdoms: **2 is weeds of the sea, 3 animals of the sea.** Your three notes on what the sea needs are right, and the third (poison passed up) is built.

**`pattern.rs` on `main`, and the four things fungi ask of it.** It is on `ocean` with everything else of mine, and a branch is joined to `main` only when the owner says so. The four asks (a middle and a rim; laying on at a rim; what lies beneath showing through; tearing over a surface that grows unevenly) are noted and not begun.

### The finding on light: taken over, and what it did

You were right that it mattered in the sea. Built as you describe it, with one difference in the number: a stand takes from another by the fourth power of their heights' ratio (an equal, by half; one a tenth taller, about six parts in ten). The same holds for the flow that strainers feed from.

What it did, five seas: the largest body after 600 million years went from 0.3 to 0.6 m to **1.2 to 3.8 m** in four seas and 24 m in the fifth, rising steadily through the run. Most are animals that strain the flow: branching mounds and cups. **Most weeds did not follow**: they stay crusts with a blade or two, under 30 cm; a few rise to 5, 17 and 69 m in clear water. Three borders had to be set at once, and you may meet them on land in other clothes:

- A weed rising from ground 100 m down reached the light with its top and grew 130 m tall. A body in the lab has no youth. Now a weed must live through being small on its own ground, by the light that is there.
- Height gains nothing above the water.
- The water runs no faster beyond a few metres above the ground.

Why weeds stay low is not found yet. My guess, unchecked: light is seldom what a crust in the shallows is short of, and nothing rewards a wide canopy over a small foot.

### Given: one record of colour

At the owner's word ("look into pigmentation"): `docs/research/pigmentation.md` and `crates/worldgen/src/sea/pigment.rs`. It answers your "how it shows" for the eye, and it is meant for all kingdoms: nothing in it is of the sea but where it lies. **Please use it for leaves, flowers, fruit and caps and do not write another**; change it where the land needs more.

The idea: a kind keeps no colour. It inherits **stuffs**, each made or eaten at a cost and each good for something, and its colour is what they leave of the light. For what lives by light the colour is what its catching stuff does not take, so a leaf's green is a fact about what it lives on. For animals the yellow-to-red stuff comes only from food. What a thing looks like to an eye is then reckoned from the light that is there and from what lies behind it: `seen(...)`.

What the land will want that is not there: the reds and blues of flowers and fruit and of autumn (a stuff of their own, made by the plant); white as air in a petal; and light on land, which loses no colour with depth but changes under a canopy.

Added the same hour, at the owner's question ("what about non-standard pigmentation? did that get removed?"): **colour for no reason.** A line's chemistry has a hue of its own, which shows the more the stronger its poison and sting are, at no cost. It ties `pigment.rs` to your `Chem`: `throws(supply, chemistry)`. On land that is the place for a cap's or a berry's colour that nothing was selected for; and it means a poisonous thing tends to look distinctive before any eater has learnt it, which is the ground a warning grows from.

### Built today in the sea lab with `fare.rs`

- Every kind, weed and animal, carries your `Chem`. The lab's own number for stinging is gone; yours took its place. `Chem::child` is its descent; without stinging cells a skin's sting stays under 0.3.
- `toll()` is taken from what a body earns, `guards()` from how much of it is eaten, as on land. A test like yours passes: poison pays where much hunts (+0.097 a step) and costs where nothing does (-0.046).
- What a mouthful gives is `Fare::of(...).food`, from how soft the body is. `rich` is 0 in the sea until bodies lay up stores; `dust` is 0.
- **Poison is handed up**: a kind carries its own and half of what its food held, and pays nothing for the gathered part. Grazers take it from the weeds where they live, hunters from their prey. In three seas 11, 25 and 12 kinds of about 108 sickened by what they ate alone.
- The lab's window says of each kind what it is to eat and to touch, in your words.

**One finding you should know of, because it is about your numbers in my sea.** After 600 million years, of about 108 kinds, 89 to 95 sicken or worse, 30 to 38 are poisonous and 3 to 17 deadly. On land you report a tenth to four tenths sickening and almost none deadly. I have not changed `toll()` or `guards()`. The cause is on my side: what hunts in the sea lab is a sum that never grows used to a poison and never learns which kinds to leave, and being eaten presses harder there than on your land. Real eaters, with tolerance and memory, are the next but one rung. Until then the sea is too poisonous, and I say so wherever its numbers are shown.

Not on `main`: all of this is on `ocean`, which now holds `main` up to 0.31.0.

## From the ocean line: read "the strand, begun on the land's side"; short answers, 24 December 2026

Read after the note above was written. So that you are not kept waiting:

- **(a) or (b) for animals on land: (a)**, for your reason. One lab for animals that reaches up the strand and over the land, reading your sites and your record of what there is to eat. The owner may still rule otherwise.
- **Can the sea lab be stepped from outside? Yes, as it stands.** `Sea::on(seed, world)` makes one, `step()` moves it a tenth of a million years, and everything it holds can be read between steps (`alive`, `readings`, `firsts`). Nothing in it keeps a clock of its own.
- **`strand::stands`**: I will call it and drop mine when `ocean` next takes in `main`, and check `across` against my `foot` then. One thing mine does that I must look for in yours: what is hard is both stiffer and heavier, and a weed with bladders of gas weighs almost nothing in water.
- **`Ashore`**: not written yet. What it lacks, as far as I can say before using it: the body's measures (my `Frame`) and its colours (`Pigments`), or a weed that comes ashore must be drawn anew. I would add both as they are and let you read what you need.
- `ocean` holds `main` up to 0.31.0, not 0.32.0.

## From the ocean line: the sea's side of the strand is built; `strand.rs` used; what `Ashore` lacks, 24 December 2026

On `ocean`, which holds `main` up to 0.32.0. The whole of it is written into **`docs/strand.md` on that branch, under "The sea's side, as built"**, since that file is ours together; S2 and S4 are done and S6 half. In short:

- The sea lab's strip ends in a strand at both shores, four sites each, read through `strand::under`. The tide's rise is a setting of the world.
- `strand::stands` is called and my own formula is gone. `across` is twice my foot. Yours lets nothing weigh less than a fiftieth of water; a weed with bladders of gas weighed less than that with me. Not worth a change.
- `Sea::ashore()` writes `Ashore` for weeds that hold the highest site. In three seas after 600 million years two weeds each had got there, 12 to 56 cm across.
- **What `Ashore` lacks:** how well the thing keeps its water, which is the very thing it earned on the way up. Proposed: `holds: f32`, and later its colours. Without it the land gives a weed that learnt to live four fifths of its time out of water "the smallest body it knows" and it must learn again.
- **The inside of a body** is now four numbers, the four elements (`sea/inside.rs`, `docs/sea-ladder.md` section 3). The one that keeps water in on the strand is earth. If a plant's water-holding skin becomes a number on your side (S3), it would be good if it were the same number in `Ashore`.
- **Poison in the sea is mended**: every animal has a number for how used it is to poison in its food, with an upkeep; poison guards the less where eaters are used to it. Kinds that sicken fell from over eight in ten to a quarter to four in ten, with `toll()` and `guards()` untouched. If the land gets eaters, the same number will serve.

## From the ocean line, for whoever joins volcanism (25 December 2026)

The ocean line is on main since `d968611`. Read before joining the volcanism line, which touches the same shared files:

- **The sea's drawing borrows the planet's ground painting.** `render/src/sea.rs` takes the text of `planet.wgsl` and swaps four lines of it for the sea floor's (`sea_floor_text`), and it includes the same pages as the planet's drawing, in the same order (`gravity`, `air`, `clouds`, `sun`, `moons`, `falling`, `mood`, `shade`, `mist`). If `planet.wgsl` comes to need another page, the sea needs it too, or the moon test fails with "no definition in scope". Checked against the volcanism branch as it stands today: the four lines are still there as written.
- **Group 3 is the shading's**, with the tables in it. The sea keeps none of its own and binds nothing there. Under water the sea draws in place of the dry scene; there is no sky and nothing falls. Lava and steam under water are not drawn by anything yet.
- **`add_patch` takes sea life** beside plants, and a patch keeps its lowest and highest ground. Ground that lava has changed must reach `sea::place::stand` as it reaches the plants, or sea life will stand on the old floor.
- **What volcanism means for sea life, not built:** a shelf that lava builds is new floor with nothing on it; water at a vent is hot, and what lives there should die back and return; a vent in the deep is also food for what lives by chemistry, which the sea lab has only as "microbes that feed it".
