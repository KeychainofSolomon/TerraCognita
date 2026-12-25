# The strand: the way from the sea onto the land, and back

The owner on 24 December 2026: "can our current growth model lead
evolution onto land yet?" It cannot. "what's the 'bridge'?" This page.
"ok, start working on that." And: "careful not to spaghetti code it, it
needs to be congruent".

This page belongs to both lines of life, the plant line and the ocean
line. It says what the bridge is, what is built, who builds the rest and
in what order. Change it where it is wrong.

## What it is

The ocean line set the design down the same afternoon, from its side
(`docs/sea-ladder.md`, sections 7 and 8, on the branch `ocean`), and this
page takes it over:

- **The shore is a place, not an event.** Sites above the sea's first one,
  each under water for a smaller share of the time: shallows, flats the
  tide leaves bare, ground wet only by spray.
- **Nothing is "a land plant" or "a land animal".** The share of its time
  that a body is out of the water slides, by small steps.
- **Everything the air asks pays first in the water**, where the body
  already lives. Selection never has to reward what is useful only later.
- **The way back is the same strand walked downwards.** No rules of its
  own.

Why this needs no special rule: both labs already work the same way since
0.30.0. A line slides in its own place; a new kind is made when a line
parts in two by where it lives. A kind whose range reaches up the strand
parts, and the upper half goes on sliding under the conditions of its own
place. That is all coming ashore is.

## The rule against tangle

Two labs each keeping their own shore would be two shores. So:

**Three things, each written once, in one file that belongs to neither
lab, and both labs read them.** The file is
`crates/worldgen/src/strand.rs`. A lab adds terms to its own reckoning; it
does not write these again.

| # | What | In the file | State |
|---|---|---|---|
| 1 | **The place.** A level on the shore and the tide give the share of the time it is under water | `under(level, tide)` | Built, 0.32.0. The tide is taken to rise and fall as one even wave. With two moons it does not; when the sky gives the true course, the inside of this function changes and nothing that calls it does |
| 2 | **What air asks of a body**, each as one formula that holds on both sides of the waterline | `stands(stuff, across, gravity, out)` | The first is built, 0.32.0, and the land lab uses it. More below |
| 3 | **What crosses.** A kind is handed from one lab to the other as one small record in which neither lab's own types appear | `Ashore`; the land lab's door is `Land::arrive` | Built on the land's side, 0.32.0. The land's two founders, which were made inside the lab out of nothing, now arrive through it; while no sea hands it anything, the lab hands itself the same mat and crust |

Which lab keeps the books of a kind is a matter of bookkeeping, not of
what the kind earns: the ocean line's proposal is that a kind which spends
most of its time out of water is handed to the land lab. That is a border,
but only of naming, like "tree" for a plant over three metres. It is safe
exactly as long as point 2 holds: the same body in the same place earns
the same in either lab, because both reckon the air by the same formulas.

## What air asks, formula by formula

The ocean line names five things; here they are with where each stands,
for plants as well as animals.

| What the air asks | One formula for both labs | State |
|---|---|---|
| **A body held up** | How tall a column stands before it bends under its own weight: by its stiffness, its thickness, what it weighs and the world's pull, and by the share of its time the water carries it. Greenhill's result of 1881; record trees follow its shape | **Built: `strand::stands`.** The sea lab has the same formula in its own file, with the same constant, and is asked to call this one. Whether its measure of the foot is half the thickness, as here, is to be checked when it does |
| **Not drying** | What a body loses to dry air in its time out, against a skin that holds water; and what that skin costs it in the water, where it takes in through its whole surface | Next on the land's side: a plant's water-holding skin as a number. It is rung 2 of `plant-ladder.md` |
| **Salt** | The range of salt a body bears, against the salt of the place | Next, with the skin. The ocean line has asked for fresh water with a number for its salt |
| **Breath from air** | For an animal a gut that takes a gulp; for a plant, pores in a skin that would otherwise shut it in | Animal: the ocean line's ladder. Plant: rung 6 of the plant ladder |
| **Seeing, and moving, in air** | Animals only | The ocean line's |
| **The young** | The last tie: what breeds in water stays by water | Plants: the lab has it as a rule with a border ("without seeds a plant earns a quarter on dry ground"). To become a number, with multiplying (stage 8 of the plan) |

### On the margin

A column that would buckle at 94 m is not a tree of 94 m. Record trees
stand well short of their buckling height, by a factor usually given as
two to four. Whether that is a margin kept against wind, or only shows
that water and not weight sets a tree's height, is argued in the
literature. The lab uses four (`strand::MARGIN`), as a stand-in for wind,
which nothing reads yet. When the labs read wind, the wind takes its
place.

## What is built, measured

Version 0.32.0, the land's side.

- `strand.rs` with `under`, `stands`, `Ashore`, and their tests.
- The land lab reckons how tall a stem stands by `stands` in place of its
  own rule of thumb. The limits it gives are about half the old ones for
  the same stem, so a plant must be stouter to be as tall. Five seeds, 400
  million years: trees in five of five, after 154 to 321 million years;
  tallest ever 6 to 18 m (before: 10 to 17 m). Not worse, and now physics.
- The land's founders arrive through `Land::arrive`. A test hands the lab
  another record (larger, at home in the cold, poisonous) and finds it
  standing at the wet end as given.

## What is to be built, in order

Each step leaves both labs working.

| # | Step | Whose |
|---|---|---|
| S1 | **Done.** The shared file; the column; the door on the land's side | Plant |
| S2 | **Done, 24 December** (below). The sea lab calls `strand::stands` and `strand::under` in place of its own; says what `Ashore` lacks for a weed and for a fungus | Ocean |
| S3 | **Sites the tide covers, on the land lab's strip**, at its wet end, each with its share of the time under water and its salt. A plant's **water-holding skin** and **the salt it bears** as numbers that slide, each with a cost and a use. This removes the last rule in the land lab that turns on a border: "a plant that does not stand needs wet ground" | Plant |
| S4 | **Done, 24 December** (below). The strand in the sea lab: sites above its first one, read from the same function | Ocean |
| S5 | **One clock.** The two labs step together on the same world: the sea first, the land beginning when something is handed over. Today each runs alone, the sea's step ten times the land's | Both; the plant line builds the runner |
| S6 | **Half done**: the sea lab writes `Ashore` for weeds (`Sea::ashore()`). No crust of the rotting kind exists in the sea lab to hand over. The sea lab hands a weed and a crust over; the land lab stops handing itself its founders | Ocean writes `Ashore`; plant reads |
| S7 | A place for animals on land: the land lab's sites and its record of what there is to eat, read by the ocean line's animals | Both. See the open question |
| S8 | The way back: `Land` hands a kind to the sea by the same record | Both |

## The sea's side, as built (ocean line, 24 December)

**The place.** The sea lab's strip of 48 sites now ends in a strand at both shores: four sites each, lying at 0.8, 0.4, 0 and -0.4 of the tide's rise, so out of the water 0.80, 0.63, 0.50 and 0.37 of the time by `strand::under`. The tide's rise is a setting of the world (1 m on a world like Earth; a slider in the lab's window). Without a tide the top two are land and the others sea: a line and no strand, as your note says.

**What it asks**, each by a share of the time out and none by a border:

| | Under water | Out of it | What answers it |
|---|---|---|---|
| Feeding | As before | What feeds from the water does not feed. What lives by light does, as far as it stays wet. What walks does, as far as it can carry and move itself | Earth (a skin), wind and earth (to walk) |
| Drying | None | The more in sun and warm air | **A skin that holds water: the earth element.** A crack to sit in. Bulk: what is thin dries first |
| Weight | `strand::stands(.., out = 0)` | The same call with the share of time out | Stiffer stuff, a wider foot, or staying low |
| Breath | From the water | It holds its breath or draws it from the air; the hotter it burns the shorter it can | Wind |
| Warmth | The water's, swinging little | The air's, swinging more than twice as far | Bearing more degrees, at the price that has |
| The sun | Dimmed by the water | Full | The stuffs of colour, a hard coat (`pigment.rs`) |
| Being eaten | By what hunts in the sea | A fifth of that: what hunts from the sea does not reach it | Nothing needed: this is what the strand offers |

**`strand::stands` against mine.** I call yours and dropped mine. `across` is twice my `foot`. Two things mine did that yours now does a little differently, neither worth a change: a weed with bladders of gas weighed a tenth of what flesh does in water, and yours lets nothing weigh less than a fiftieth of water, so such weeds stand somewhat less tall; and hard stuff is both stiffer and denser, which I pass in as `Stuff` and you need not know.

**What `Ashore` lacks.** It carries branch, size, warmth, chemistry and number. A weed that arrives is given "the smallest body it knows", so its shape, its colours (`Pigments`), how well its skin holds water (its earth) and what it bears of drying are lost at the door, and those last two are exactly what it earned on the way up. Proposed: add `holds: f32` (how well it keeps its water, 0 to 1) and `colour: Pigments` when `pigment.rs` is on `main`. The body's measures can wait until the land's grower could read them.

**Measured**, three seas after 600 million years: every level of the strand is held, by 2 to 4 kinds each (of about 110 in the sea), and 2 kinds in each sea hold the highest: weeds 12 to 56 cm across, at home in water of 24 to 30 degrees. A test holds that a body earns less the higher it lies, never by a jump, and that a skin which holds water costs under water (-0.001 a step) and pays out of it (+0.027 half the time out, +0.069 four fifths out).

**Not built on this side:** fresh water and salt; animals going ashore (the door has no branch for them, and your question (a) or (b) is answered (a) in `docs/life.md`); rain, dew and spray on the strand; the tide's true course.

## Open, and for the owner or both lines to settle

**Answered by the ocean line on 24 December 2026** (`docs/life.md`): for
question 1, (a), one lab for animals reaching over the land; the sea lab
can be stepped from outside as it stands (`Sea::on`, `step`); it will call
`strand::stands` and drop its own when its branch next takes in `main`;
and `Ashore` lacks a body's measures and its colours, which it will add.

1. **Where do land animals live?** Two ways that are both congruent. (a)
   The ocean line's lab of animals reaches up the strand and on over the
   land, reading the land lab's sites and food. One lab for animals, one
   for plants and fungi, on one ground. (b) Animals are handed to the land
   lab and it grows a third kind of body. The plant line leans to (a): an
   animal's body, its senses and its feeding are the ocean line's, and
   would otherwise be written twice.
2. **The tide's true course.** The ocean line has asked the astronomical
   line for the share of the time a level is under water. `strand::under`
   is that function with the simplest inside. The astronomical line is
   asked to give it its true inside from the two moons.
3. **One home for what a world's pull does.** The ocean line asked where
   the formulas for gravity should live. Proposed: what bears on a body on
   both sides of the waterline lives in `strand.rs`; what is the sea's
   alone (the weight of water lying on a body, the height of waves) stays
   with the sea.

## Sources

- McMahon, "Size and shape in biology", Science 1973: record trees against Greenhill's formula. https://www.sccs.swarthmore.edu/users/08/bblonder/phys120/docs/mcmahon.pdf
- On the constant in Greenhill's formula and its hold on real trees, Scientific Reports 2022. https://www.nature.com/articles/s41598-022-06041-w
- Niklas and Spatz, on whether the margin is real or water sets tree height, PNAS 2004. https://pmc.ncbi.nlm.nih.gov/articles/PMC524850
- On the margin as the ratio of buckling height to height, and how it varies. https://pmc.ncbi.nlm.nih.gov/articles/PMC2806166
- The stiffness and weight of wood and of soft stems in `strand::Stuff` are round values from general knowledge, not looked up.
