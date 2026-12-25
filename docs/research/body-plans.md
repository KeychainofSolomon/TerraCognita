# Research: how bodies are shaped, and how a line can find shapes nobody drew

Written by the ocean line on 24 December 2026, for `crates/worldgen/src/sea/frame.rs`. What is marked † was read in the sources listed at the end; the rest is general knowledge of the field and was not checked again.

## The question

The sea lab could only step between some thirty bodies drawn by hand. The owner: "figure out ways for the lab to invent shapes you didn't draw", "in line with our aesthetics", and of the first test sheet: "some of these animals look more like mineral shapes", "the shapes that the physical world inclines towards".

## 1. Bodies can be reckoned, not only listed

There is a field for this, theoretical morphology. Its method: describe a kind of body by a few numbers, lay out every body those numbers allow, and see which of them life uses.

- **Coiled shells are three numbers**†: how fast the tube widens with each turn (W), how far it stands from the axis it coils around (D), and how far each turn is drawn out along that axis (T). Flat ram's horns, snails, clams and whelks are all the same rule with other numbers. Most of the space those numbers span has never been lived in†.
- **A space of skeletons.** The same was done for skeletons as such: rods, plates and cones, inside or outside, one piece or many, grown at the edge or replaced. Living things "converge repeatedly" on the designs that growing matter can build†.
- **Fronds that are one rule applied to itself.** The first large beings, 575 to 541 million years ago, were fronds that branch, and whose branches branch the same way, up to four times over. The rule can be written down, and it "maximized body surface area", which fits beings that fed by taking dissolved food through their skin†. That build is gone.
- **Symmetries nobody has any more.** Three-sided animals lived then, discs with three arms†. So did bodies whose left and right halves are shifted against each other by half a piece. Four, five, six and eight are with us; three is not, and there is no reason of physics why.

**What follows for the engine.** A body is a short list of measures. Its build is not chosen from a list; it is whatever the measures amount to, and the name is read off afterwards. Then a line that slides its measures by small steps can arrive anywhere in the space, also where no living thing is.

## 2. The shapes the physical world inclines towards

A body made of random measures looks like a mineral: shards, slabs, spikes. Living bodies do not, because the same few physical causes shape all of them. The classic statement is a century old: "the form of an object is a diagram of forces"†. The causes that matter here, and what the grower does about each:

| Cause | What it makes | In `frame.rs` |
|---|---|---|
| **A skin held taut from within.** Soft bodies are bags of water under slight pressure. Pressure makes domes and cylinders, never corners | Rounded ends, swollen middles, waists between pieces | The trunk's outline is a quarter of an ellipse at each end. A blunt end is a dome, a fine end an egg's tip. Only an end of no width comes to a point |
| **Fibres wound around a soft cylinder** let it lengthen, shorten and bend without kinking; at an angle of about 55 degrees it holds the most†. That is why worms are cylinders | Worms, arms, tube feet, tentacles: all round, all tapering | Soft outgrowths are round, taper to their tip and bend all along; only what has joints bends at joints |
| **Branching that carries a load or a flow.** Where a stem parts, the cuts through the branches add up to about the cut through the stem (the old painters' rule), or their cubes do, where the stem carries a fluid†. Measured leaves and trees lie between the two† | Branches that thin as they multiply, by a fixed rule | A bud is thinner than what it buds from by the number of buds to the power of minus 1/2.4, between the two rules. Its thickness is not a free measure |
| **Leaves that must not shade each other.** Each new leaf stands 137.5 degrees on from the last around the stem. That angle gives every leaf "the maximum exposure to light"†, and it arises by itself where new buds are pushed away by the last ones† | Spirals of leaves, scales, seeds | Repeated whorls of outgrowths along a trunk stand on from one another by that angle |
| **Moving through water.** Least drag for a given bulk at a length of about four and a half times the width, widest a third of the way back†; from three to seven times costs only a tenth more† | The spindle of every fast swimmer | Not yet a pressure in the lab: nothing there is judged by its speed. See `docs/sea-ladder.md` |
| **Waves.** In surf, corals of the same kind grow as low mounds; in calm water as branches; in dim water as flat plates that catch the light†. Flattening with depth is widespread† | Squat in the shallows, tall where it is still, flat in the dusk | The lab reckons the water's pull on a body from its side face, its height and its foot, and the light it catches from its upper face |
| **Its own weight.** A column buckles when it is taller than the cube root of (its stiffness times the square of its foot, over its weight in water and the world's pull) | How tall things stand on a given world | Reckoned for every body that stands |
| **Symmetry shows.** A five-sided animal has a five-sided body | Stars, urchins, sand dollars | The trunk is drawn with as many corners as the body has sides (three sides: six corners; two sides: an even number) |
| **Piercing.** A point that is finer and flatter goes in with less effort and breaks more easily; there is no one best spike, only a trade† | Fangs, spines, stingers of many shapes | For the system of harm, not built: `docs/sea-ladder.md` |

### Sacred geometry, where biology leads into it and where it does not

The owner: "look a bit into sacred geometry too but not as a dominant guideline unless biology leads into it."

| Figure | Does life arrive at it? | Used |
|---|---|---|
| The golden angle, 137.5 degrees | **Yes.** In most plants, for a reason of physics (above)† | Yes, for whorls along a trunk |
| The spiral that keeps its shape as it grows (logarithmic) | **Yes.** Shells and horns, because a thing that only adds to its rim and keeps its proportions can grow no other way† | Yes: a coil turns the faster the thinner it is |
| The golden ratio in the nautilus shell | **No.** It is a spiral of that family, but measured shells do not have that ratio: "It is not."† Eighty shells averaged nearer 4 to 3 | No |
| Fivefold symmetry | **Yes**, in one great group of animals; and three, four, six and eight in others | As a count that slides by one. No number is preferred |
| Six-sided packing | **Yes**, wherever round things crowd on a surface | In the surfaces (`pattern.rs`: packing), not in the frame |
| The five regular solids in tiny glass skeletons | **Doubtful.** The famous drawings are a hundred and twenty years old; whether creatures of exact such shapes exist has been questioned† | No |

So the rule kept: a figure enters the grower when a cause in the left column of the table above produces it, and for no other reason.

### Symmetry: why bodies have it, and the case against the usual answer

The owner: "look into symmetry in nature ... look up the science to it, and its counterpoints."

| Claim | For it | Against it, or beside it |
|---|---|---|
| **Two sides are for moving.** A body that goes one way needs a front, and to turn it needs equal surfaces to push against on both sides | Reckoned from drag alone: two-sidedness is the only symmetry that gives the greatest force for a turn†. Nearly all animals that move by themselves have it† | It may be older than moving: studies of early development suggest two sides first arose in an animal that sat still, perhaps because a gut with a way in and a way out moves food better†. So the first cause and the cause that keeps it may differ |
| **Symmetry is selected for** | Symmetric bodies do work better at many things | **It may also come for nothing.** A symmetric body needs less to be said to build it, since a part is described once and repeated; so random changes to the building rule make symmetric bodies far more often than lopsided ones, before selection has acted at all†. Shown for small building blocks of life; whether it carries up to whole bodies is asked, not settled† |
| **Bodies are symmetric** | Outside | Inside, hardly ever (heart, gut, liver). And outside there are true exceptions: flatfish, snails, crabs with one great claw. Some of these began as an accident of growth to either side and only later became fixed to one† |
| **Around a centre is for sitting still** | Food and danger come from all sides alike to what does not move: polyps, sea lilies | The five-sided animals come from two-sided ancestors and mostly crawl |

**What follows for the engine.** Both causes are in the frame already, and they should stay two things:

- *It comes for nothing.* Rings are said once and repeated by the symmetry; pieces of a trunk are one piece repeated. A lopsided body would need more measures than a frame has. That is the cheapness of symmetry, built in, as the argument above has it.
- *It is kept for moving.* Not built: nothing in the lab is yet judged by how it moves or turns. When it is (see `docs/sea-ladder.md`), a body of two sides must turn better than one of five by its own physics, not by a rule that says so.
- *The exceptions cannot arise* (weak points, below). Left and right of a two-sided body are one measure.

## 3. The look

Bodies are built of few corners and flat faces, as everything in this project. What changed after the owner's remarks:

- **Whole.** Every outgrowth begins in the middle of the trunk it grows from, every bud within the trunk it buds from. A test builds 200 bodies and fails if any part's foot lies outside all others.
- **Closed, with faces that look outwards.** Every part is a closed solid. A blade is a solid pressed flat, not a sheet, so nothing has a back. A test adds up the volume each part encloses and fails if it is less than nothing, which is what inside-out faces would give. The example that draws the sheets now leaves out faces that look away, as the engine may, and nothing vanishes.
- **Organic by rule, not by smoothing.** The table above. No face was rounded off.

## 4. What is built

`sea/frame.rs`: the measures (a trunk; up to three rings of outgrowths; a symmetry; budding; a coil), a slide of all of them by small steps with counts by one, what a line may do with them (`Allow`, widened by inventions), what a body is worth by its measures (`Worth`: height, bulk, surface, thickness, catching and lit faces, reach, foot and lever, legs), its name in words, and the grower.

A walk of 6,000 random slides passes through some 2,400 differently named bodies. In the lab, selection keeps few of them: see `docs/research/sea.md`.

## 5. Weak points

- **Three rings at most**, one trunk, one rule of budding. A body with a head unlike its tail, or two kinds of buds, cannot be said. A crab's claw against its walking legs can (two rings), a lobster's ten different pairs cannot.
- **No fins along the back as one piece, no webs, no shells of two valves**: a shell is a coil or a hard trunk. A clam cannot arise as a clam.
- **Bodies that swim are drawn as bodies that stand.** The bell of a jellyfish is not among the measures.
- **The left and right of a two-sided body are always alike.** The shifted halves of the early beings, and every lopsided animal (flatfish, fiddler crabs, snails' insides), cannot arise.
- **Budding is at the far end only.** Mats of polyps side by side, as most reef corals are, cannot be said; they come out as bushes.
- The numbers in the table (the power of 2.4, the tenth of thickness of a blade, how far a body may be from round) are choices within what the sources allow.
- Seen only as sheets of still pictures made here, never in the engine, never under the RETRO look.

## Sources

- Shells as numbers: [Raup's model, explained](https://mun.ca/biology/scarr/Raup_model.html); [a study using it, with its history](https://academic.oup.com/evolut/article/77/8/1864/7197689); [the method reviewed](https://mdpi.com/1424-2818/15/3/431).
- A space of skeletons: [Thomas and Reif, abstract](https://cambridge.org/core/journals/paleontological-society-special-publications/article/design-space-for-animal-skeletons-implications-for-patterns-of-macroevolution/52C768DF0571D93131C74D1A6921CDC4).
- Fronds: [Hoyal Cuthill and Conway Morris 2014](https://pmc.ncbi.nlm.nih.gov/articles/PMC4246981). Three sides: [a new species of Tribrachidium, 2024](https://www.cambridge.org/core/product/4E762B87340EEAB9E78530F25A5EE8C2/core-reader); [a three-sided fossil from China](https://pmc.ncbi.nlm.nih.gov/articles/PMC10831930).
- Form as a diagram of forces: [On Growth and Form, about the book](https://en.wikipedia.org/wiki/On_Growth_and_Form); [its legacy](https://link.springer.com/10.1007/s13752-023-00449-x).
- Fibres around soft bodies: [the 1958 paper revisited](https://cob.silverchair.com/jeb/article/211/3/289/18082/FOUNDATIONS-OF-ANIMAL-HYDRAULICS-GEODESIC-FIBRES); [the diversity of such skeletons](https://cob.silverchair.com/jeb/article/215/8/1247/11327/The-diversity-of-hydrostatic-skeletons).
- Branching: [veins of leaves between the two rules](https://pmc.ncbi.nlm.nih.gov/articles/PMC3877374); [the painters' rule](https://www.southampton.ac.uk/%7Ecpd/pies/Grove.html).
- The golden angle: [Fibonacci numbers and nature](https://r-knott.surrey.ac.uk/Fibonacci/fibnat2.html); [Douady and Couder 1996](https://pdodds.w3.uvm.edu/files/papers/others/1996/douady1996a.pdf).
- The nautilus: [Bartlett 2018](https://link.springer.com/10.1007/s00004-018-0419-3); [the myth, step by step](https://emis.muni.cz/journals/NNJ/Sharp_v4n1-pt04.html).
- Symmetry: [two sides and turning, Holló and Novák 2012](https://pmc.ncbi.nlm.nih.gov/articles/PMC3438024); [two sides before moving](https://vufind.lboro.ac.uk/PrimoRecord/cdi_proquest_miscellaneous_68725886); [symmetry for nothing, Johnston and others 2022](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8931234/), and [their reply on whole bodies](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9282226/); [how lopsidedness becomes fixed, Palmer](https://pmc.ncbi.nlm.nih.gov/articles/PMC34474).
- Glass skeletons: [the doubt, on the talk page](https://en.wikipedia.com/wiki/Talk:Radiolaria).
- Drag and length: [a review of dolphins' swimming](https://health-sciences.wcupa.edu/sciences-mathematics/biology/fFish/documents/1991MRDolphin%20swimming.pdf); [the figure of 4.5](https://eprints.staffs.ac.uk/1525/1/Naemi%20et%20al%20%202012.pdf).
- Corals by waves and light: [shapes along depth and light](https://res.mdpi.com/d_attachment/diversity/diversity-11-00044/article_deploy/diversity-11-00044.pdf); [flattening with depth](https://researchonline.jcu.edu.au/17400/4/04Chapter3.pdf).
- Piercing: [Anderson 2018](https://bohrium.dp.tech/paper/arxiv/812828684762218496); [no single best shape](https://www.sciencenews.org/article/spike-claw-stinger-shape-piercing-tools).

## Rules against one part lying in another (24 December, from the owner's pictures)

The owner sent pictures of bodies that looked wrong and asked that the generation make fewer of them. Each was a rule the grower lacked. They are written as rules of growth and not as repairs, and the two that are also true of living things are in the reckoning as well, so that the lab cannot earn by what cannot be built.

| What was seen | The rule | Where |
|---|---|---|
| Bodies in loose stripes | Only what is thin as a blade may wear a surface with holes; a solid wears its nearest whole relative | The grower (`Skin::holes`, `Skin::whole`) |
| Arms crossing in a star at the crown; a ring of arms standing off the body | An outgrowth leaves the trunk at its skin, within its true outline, and its root is sunk inside | The grower |
| Many wide blades lying in one another | **What grows around a stem shares its girth.** Each outgrowth is no wider than the arc it has among its neighbours, which widens as it leans away | The grower **and the reckoning** (`Frame::room`, `most_wide`): more arms means narrower arms |
| Buds lying in one another as blocks | **Buds that leave one place must clear one another**: each no wider than the gap that opens between them, which is small where they spread little | The grower **and the reckoning** (`Frame::thins`) |

## Shapes that living things do not make (the owner's question, 24 December)

"what are some shapes that don't really occur in biological life? that could be another rule." From general knowledge, not looked up: flat faces meeting at sharp edges, flat ends, ledges and stair-steps, sharp inside corners at a join, the same thickness all along, a branch thicker than its stem, parts repeated at exactly one size, odd high counts of symmetry, rings and handles, wheels, a sealed hollow, a heavy top on a thin stalk. Crystals make the first of these because they grow by flat layers; tissue grows under pressure and tension, which rounds it.

The owner and this line agreed how that squares with the look that is wanted (hard-edged, flat-faced, not soft clay): **flat faces are how a shape is drawn; a slab is what a shape is.** Outlines follow how things grow, and are still drawn with few, flat faces. A faceted dome, not a brick.

Built as rules of the grower:

| Rule | What it does |
|---|---|
| **No end is flat** | A blunt end closes as a dome, as long as about four tenths of the end's half-width. The exceptions are an end that is a mouth and a foot that stands on the ground |
| **What stands wider than it is tall is a cap** | Widest where it holds on, rounding over to its top: a limpet, a crust of coral, a drop on a table. The squatter, the more wholly so. A hollow one is the same cap cut off at its rim: a bowl |
| **A cut is round** | A trunk without a symmetry of its own is drawn with at least six corners; three or four are a crystal's |
| **Pieces blend** | Between a waist and a belly the outline swells; no wedge, no zigzag |
| **A waist is no deeper than its piece is long** | A body of many short pieces is ribbed, not a saw |
| **A join fills in** | An outgrowth flares where it leaves the trunk |
| **Nothing points into its own trunk** | Where the trunk widens towards the way an outgrowth leans, it may lean only as far as clears that slope: arms that droop from a narrow top stand off the shoulder below |
| **In a hollow body the wall is all there is to root in** | Roots lie in the wall and not in the hollow, where they would be seen |

One fault was in the sheet and not in the bodies: it looked at them **from below**, and showed the flat foot that a crust stands on. It looks from above now, as a diver does.

Still wrong, from the owner's pictures of the evening ("nonsensical"): **buds on a squat body.** A crust's buds stand on its top as small copies of itself with a few blades, which is no way a crust grows. A crust grows at its margin, and a massive colony's buds *are* its dome. And a lying body of several pieces can still look like a flight of steps.

Not ruled yet: counts of symmetry (they drift one at a time; in life a small base number is doubled or repeated, or the count is a loose "many"); parts of one size where life grades them; how large an outgrowth may be against its body.

**On a coil only the outer side is free** (ruled the same evening): outgrowths stand on the outer half of a coiled trunk and share that half, as a shell bears its spines on its outside. Not yet ruled, and still to be seen: a trunk **of several pieces** can bend back into itself; and nothing says how large an outgrowth may be against its body.

