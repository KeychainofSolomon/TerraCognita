# Fungi: their forms, their surfaces, and what is in them

The owner on 24 December 2026: "fungi should be addressed. they dont even
have textures yet like the others. look into fungal patterns much like we
did elsewhere with plant and sea labs. look into their caps, their stems,
and whatever else might warrant texture (keeping in mind texture
evolution). likewise fungi shapes are OFF rn, i believe, they're still
using the old model?"

Sources are at the end. Where a line is from general knowledge and was not
looked up, it says so. Nothing on this page is built except what section 7
says.

## 1. Where fungi stand in the engine

They are the old model, as the owner thought.

| | Plants since 0.28.0 to 0.30.0 | Fungi today |
|---|---|---|
| Body | Numbers that slide; the build is a name read off them | One of thirteen forms from a list: two kinds of cap, bracket, ball, star, club, cup, cage, arms, veil, spines, jelly, column |
| A child | Its parent, a few parts in a hundred changed | Keeps the form, or takes another from the list and has its sizes drawn afresh |
| Selection | A line slides in its own place | A child is set down as half its parent |
| Drawing | Ten routines (to become one) | A routine for each form |
| Surface | Bark as a picture; a leaf drawn from its own 28 numbers | **None.** One flat colour on the cap, one on the stem. A solid shape has no place on a picture at its corners, only a colour |
| Colour | From where it is at home | One of fifteen named colours, each allowed on certain ground. One carries a reason written in by hand ("red: a warning") |

## 2. What a mushroom is, which decides everything else

General knowledge, not looked up: the fungus itself is the web of threads
in the ground or the wood. What is seen is its **fruit**: built to cast
spores and for nothing else. It feeds nothing and catches no light.

So for the lab: what a fungus holds of a site is its threads; what is drawn
is a fruit paid for out of what the threads earn; and every part of the
fruit has one use to be weighed against its cost, **more spores carried
further.** That makes fungi simpler to give costs and uses than plants.

| Part | What it is for |
|---|---|
| A stalk | Lifts the spores into moving air |
| A cap | Keeps rain off the spore-bearing face, which works only dry (general knowledge) |
| Gills, tubes, teeth | More face for spores under the same cap. Worked through as geometry: gills give up to twenty times the face of a flat underside; short gills set in between the long ones keep them evenly apart as the cap widens, and that worked-out pattern matched photographs of real caps |
| Flesh that lasts | One building, many seasons of spores: the same trade as a thick leaf |
| A shelf on a trunk | Height without a stalk |
| A ball that bursts, cups that rain empties, a smell for flies, light in the dark | Other carriers than wind, each where its carrier is |

## 3. The order in which forms arose

A family tree of 5,284 kinds of mushroom-forming fungi, dated, found:

- The first fruits were **crusts** lying flat on what they grew on. More
  complex forms came from these.
- The **cap on a stalk with gills** arose **many times over, in lines not
  related**, and lines that have it split into new kinds faster. Its
  authors call it a key innovation.
- A later study of the same group counts 462 changes from one form to
  another across the tree, with the first ancestor a crust living on dead
  matter.

For the lab this gives the fungi's ladder, and two things to correct:

| Rung | Needs | The lab today |
|---|---|---|
| Threads | | Not shown; right |
| A crust | Threads | The founder; right |
| A shelf; or a club | A crust | "Shelves" and "fingers" need nothing; right enough |
| A cap on a stalk | A stalk | Right |
| Gills, tubes, teeth under it | A cap or shelf | **Missing as a rung**: the underside is not modelled |
| A closed ball | **A cap** (general knowledge: puffballs and stinkhorns descend from capped kinds that stopped opening; the later study tests whether that step is ever undone) | **Wrong:** "a ball that bursts" needs nothing |
| A cage, arms, a veil of net | A closed ball | Come with the smell for flies; to be made rungs |

The cup fungi and the lichens belong to another great branch. Not looked
into here.

## 4. The fruit as numbers

Proposed, in place of the thirteen forms. As with plants, a form becomes a
name for where the numbers stand.

| Number | From | To | Names it gives |
|---|---|---|---|
| Stalk: height, thickness | none | tall | a crust has none |
| Cap: width, arch | a funnel | a bell | funnel, flat cap, dome, bell |
| Where the stalk sits | middle | at the side, then none | toadstool, fan, shelf |
| Open or closed | open | never opens | cap, half-closed, ball |
| Forking of the stalk | one | a bush | club, coral |
| Underside: depth of its folds | smooth | deep | smooth, veined, gilled |
| Underside: plates, tubes or teeth | plates | teeth | gills, a maze, pores, spines |
| Flesh: soft, tough, jelly; one season or many | | | mushroom, conk, jelly |
| How many from one foot | 1 | a tuft | |

The cage, the arms and the veil are a closed ball that opens as a net.
They wait for their rung.

## 5. Surfaces: how each is made, and which way of making it is

The ocean line has built one framework for the surfaces of all living
things (`docs/patterns.md` and `pattern.rs` on the branch `ocean`): eleven
ways a surface is made, each with a few inherited numbers; the body's
girth decides how the pattern comes out; and one function for descent.
Fungi should be points in that space, not a second system. Every fungal
surface found falls under one of the eleven, with three things missing
(section 6).

How each is made in the living thing is from general knowledge unless a
source is given.

### On the cap

| What is seen | How it is made | Way | What a line inherits |
|---|---|---|---|
| **Warts and patches** | A skin wraps the whole young fruit. The cap swells under it and tears it; the pieces stay as warts, and the rest as a cup at the foot of the stalk, of the same colour and make as the warts | Cracking, of a skin over a surface that grows | How thick the skin; how early it stops growing; how well the pieces stick |
| **Scales**, flat or shaggy | The cap's own skin stops growing before the cap does and breaks into pieces, in rings | Cracking; scutes where they stand up | The same, of the cap's own skin |
| **A cracked cap** | A dry skin shrinks and splits into tiles | Cracking, by drying | How readily; how wide the tiles |
| **Zones**, ring within ring | Growth in pulses: each leaves a band, in colour or in hair. On a turkey-tail hairy and smooth bands alternate and the rim is palest | Laying on at a rim | How many; how unlike; whether in colour or in nap |
| **Streaks from the middle** | Fibres lie along the way the cap grew | Fibres | How coarse; how dark |
| **A dark middle** | The oldest part | A gradient by age | How much |
| **Lines at the rim** | The gills show through thin flesh | **Not among the eleven** | Follows from the underside and how thin the cap is |
| **Slime, shine, a bloom** | A finish, not a figure | | One number |
| **Folds like a brain** | A skin that grows faster than what it lies on | Buckling | As the sea's |
| **Pits and ridges** (a morel) | | Packing: honeycomb | |

### On the stalk

| What is seen | How it is made | Way |
|---|---|---|
| **A ring** | A second skin from stalk to rim covered the gills; when the cap opens it tears at the rim and hangs from the stalk | A part, not a surface |
| **A cup at the foot** | The lower half of the skin that made the warts | A part |
| **Bands, snakeskin** | The stalk lengthens under a skin that does not | Cracking, on a thin part |
| **A net of ridges** | | Branching |
| **Tufts and dots** | | Packing |
| **Fibres along it** | | Fibres |

Here the framework's rule of shape does the work without anything written
for fungi: **the same inherited skin gives warts on the wide cap and bands
on the thin stalk**, as its rule gives a spotted cat a ringed tail. That is
what a parasol and a fly agaric show.

### Under the cap

Gills, tubes, teeth, a maze, veins. At the detail the engine draws, a
relief in a picture and not a shape. Gills run from the stalk outward and
new short ones are set in as the cap widens (segments about an axis, with
branching where they fork); tubes are packed (honeycomb); a maze is the
stripes of the first way.

### On a shelf

| What is seen | How it is made | Way |
|---|---|---|
| **Zones** | A hard shelf lives for years and adds a zone at its rim each season; on a hoof fungus the years can be counted | Laying on at a rim: the plainest case of it anywhere |
| **A crust that cracks** | Age and drying | Cracking |

### Lichens and crusts

Tiles of a cracked crust; rings spreading from a middle; lobed rims.
Cracking, rosettes, laying on at a rim. Not looked up.

## 6. What the framework lacks for fungi

To be asked of the ocean line in `docs/life.md`:

1. **A middle and a rim.** A cap is round. Its figures know where the
   middle is: zones go round it, fibres run from it, warts are laid over
   it. The framework lays flat tiles and leaves the laying to the grower.
   So the grower gives every corner of a cap its distance from the middle
   and its place round it, and "runs one way" then means "from the middle
   out" or "round the middle". This is the plant line's work and needs no
   change to the framework, only that both lines know it.
2. **Laying on at a rim** is the way fungi need most, and its builders
   call it weak today.
3. **What lies beneath showing through**: the lines at a cap's rim. Two
   pictures of one body, one seen through the other where it is thin.
4. **Tearing over a surface that grows unevenly**: a cap grows most at its
   rim, so its skin tears into small pieces in the middle and wide gaps
   outward. Cracking today tears evenly.

## 7. Colour

- **Darker where it is cold.** From 3.2 million records of 3,054 kinds
  across Europe: the mushrooms of cold places are darker, as the theory
  that a dark body warms faster expects. The same study finds differences
  by way of life and by season that warmth does not explain.
- **What colour is for in fungi is otherwise open.** A 2023 review calls
  the role of fruit-body colour unresolved and notes that colours made by
  fine structure seem to be absent in fungi.
- **Red is not a warning, as far as is known.** A study that asked whether
  poisonous mushrooms advertise it found them **no more colourful than the
  edible, but more often with a smell of their own.**

So the lab's list of fifteen colours, each allowed on certain ground and
one "a warning", is to go: it is a rule written in, and the one reason it
gives is not supported. Colour becomes numbers that descend, with dark
against pale as the one use known (warmth in the cold), and smell, not
colour, as what goes with poison.

## 8. What is in them, and why

Why mushrooms are poisonous is **not settled**: keeping off what would eat
the fruit before its spores are cast is the usual reading, and animals
that eat fungi can be very destructive, but the same study treats it as an
open question.

For plants the ground is firmer: defence is paid for out of growth. Across
kinds that trade is well supported, within one kind less so; and an
analysis of fifty studies supports the reading that slow growers on poor
ground put more into standing defences, because what they lose is dearer
to replace.

**Built in 0.31.0** (`crates/worldgen/src/fare.rs`): a line carries how
much poison, whether it acts at once or late, and what it does to skin.
These descend by small steps. They take a share of what the body earns and
keep off what eats, the first of it doing most. What a mouthful gives, and
what eating, touching or breathing by a thing does, are reckoned from
those and from the body when asked. Nothing of it is known of a kind until
it has been met, and then only by the way it was met.

## 9. The order of work for fungi

By the rule of `docs/game-plan.md`: what a thing is made of comes before
what is drawn on it.

| # | Step | Why here |
|---|---|---|
| F1 | The fruit as numbers that slide (section 4); the fungus's reckoning as one question with costs and uses (section 2); a line slides in place and parts, as plants do | A surface cannot be laid on a shape about to be replaced; and nothing can be weighed before selection acts as it will |
| F2 | The ladder of section 3 as rungs, with the ball after the cap and the underside as a rung | So that no form arises before what it needs |
| F3 | One routine that grows any fruit from its numbers, and gives every corner its place on a picture: round the middle and out from it on a cap, round and along on a stalk | Needed by every surface; replaces thirteen routines |
| F4 | Surfaces from the ocean line's framework, once it is on `main`: a skin for the cap, one for the stalk, one for the underside | With section 6 settled between the lines |
| F5 | Colour as numbers; the list of fifteen removed | With F4 |

## 10. Built on 26 December 2026: crossings, marks, webs and rings

By the volcanism line, at the owner's word ("here's more fungi for you to work with and hybridize"; "bring our current fungi into the hybridization mix"; "research the patterns as well"; "the mushrooms on the surface should be small like flowers"; "have fairy rings be rare"). This does F1 and F3 for the fungi of the world, and draws those of the evolution lab with the same routine; the lab still chooses a form from its list.

**The body** (`fruit.rs`): some forty numbers in place of thirteen forms. 27 parents: fourteen taken from the owner's pictures for their traits, thirteen old forms. `Fruit::cross` takes each number from one or the other; `Fruit::settled` makes the child stand (a wide cap has a stout stalk). `dev fungi`, `dev fungi --crossed --seed 5`, and the **Fungus lab** in the panel show them.

**The marks** (`flesh` in `planet.wgsl`, the same in `fungus_lab.rs`), and what they were read from:

| Mark | In the owner's pictures | How fungi make it |
|---|---|---|
| Gills | Long ones from the stalk, short ones set in between toward the rim; they run on down the stalk as threads | As the cap widens the gills part, and short ones fill the gap (section 2) |
| Panels | Some fourteen broad bright panels between dark ribs that fork near the rim; brightest at the neck | Ribs as of a sail; no fungus known does just this |
| Veins | Soft, forking, with flecks of light | False gills: folds of the underside |
| Zones | Rings unevenly far apart, crossed by creases; the rim palest | Growth in pulses at the rim (section 5) |
| Scraps | | The torn outer skin (section 5): close in the middle, wide apart outward |
| Cobbles | Packed bubbles and cups, small in the middle, larger outward | Packing |
| Tiles | | A dry skin that shrinks |

**The web.** The fungus is its threads in the ground; the caps are fruit at the web's living edge. So caps are not strewn: `fruit::troops` gives each kind webs of some metres to tens of metres, and caps in arcs along their edges, few within, none between.

**Fairy rings** (`fairy.rs`) are a sort of their own (`Stand::Ring`): a web that grew evenly outward from one spore. Rare, one to some hundred square kilometres of land. What they are of and how wide follows from the place: meadow, redcap in woods, blackcap where cold, golden where warm and wet, foxfire on odd soil. Never of great fungi. **Each has a number that never changes, by which it is found again**, for they are to be doors between places later: `Planet::fairy_rings`, `Planet::fairy_ring(id)`, `Ring::holds`.

**Light.** Fungi shine only where there is little light: from dusk, in caves, a trace in deep shade; by full day those that shine are dull and tan. In nature the brightest one known, *Neonothopanus gardneri*, lights by a daily clock, more at night, and draws insects that carry its spores (https://pmc.ncbi.nlm.nih.gov/articles/PMC4382382); another, the ghost fungus, shines day and night (https://pmc.ncbi.nlm.nih.gov/articles/PMC5159592). All known give green light; blue, amber and violet are ours.

**Where.** Under the sky all are small: redcap, blackcap, brown button, golden trumpet, wood embers, lace bride, puffball, coral fingers, foxfire, jelly cup, and shelves on living trunks. The great ones live in caves, with shelves on the walls.

## Not checked

- How each surface is made (section 5), except where a source is given.
- The cup fungi and lichens.
- Whether the steps of section 3 are ever undone in nature; the later
  study tests it and its answer was not read in full.
- What gives light in the dark its use.

## Sources

- Varga and others, "Megaphylogeny resolves global patterns of mushroom evolution", Nature Ecology and Evolution 2019. https://pmc.ncbi.nlm.nih.gov/articles/PMC6443077 and https://research.fs.usda.gov/treesearch/57938
- Sánchez-García and others, "Fruiting body form, not nutritional mode, is the major driver of diversification in mushroom-forming fungi", PNAS 2020. https://pmc.ncbi.nlm.nih.gov/articles/PMC7768725
- Fischer and Money, "Why mushrooms form gills: efficiency of the lamellate morphology", Fungal Biology 2010. https://peeref.com/works/9791815
- On the skin that wraps a young mushroom and what it leaves. https://en.wikipedia.org/wiki/Universal_veil and https://anbg.gov.au/fungi/deathcap-development.html
- On telling warts of that skin from the cap's own scales (a key to the agarics of Australia). https://data.rbg.vic.gov.au/dev/fungikeys/funkey/key/Funkey%20-%20Key%20to%20the%20Agarics%20of%20Australia/Media/Html/Feature%20Fact%20Sheets/Pileus_surface_(hairs_or_scales)_with_pyramidal_warts.htm
- Deacon, "Fungal Biology", on bracket fungi and their yearly zones. https://archive.bio.ed.ac.uk/jdeacon/FungalBiology/bracket.htm
- On the zones of the turkey-tail. https://nature.mdc.mo.gov/discover-nature/field-guide/turkey-tail
- Krah and others, "European mushroom assemblages are darker in cold climates", Nature Communications 2019. https://pmc.ncbi.nlm.nih.gov/articles/PMC6599080
- Krah, "The unresolved ecological and evolutionary role of fungal fruit body coloration", Frontiers in Ecology and Evolution 2023. https://www.frontiersin.org/journals/ecology-and-evolution/articles/10.3389/fevo.2023.1326710/full
- On Sherratt, Wilkinson and Bain's study of poisonous mushrooms and whether they signal it, Nature 2005. https://www.nature.com/articles/4371248a ; and Moore's guidebook to fungi, 13.4. https://davidmoore.org.uk/21st_Century_Guidebook_to_Fungi_PLATINUM/Ch13_04.htm
- "The resource availability hypothesis revisited: a meta-analysis", fifty studies. https://redi.cedia.edu.ec/document/476982
- On growth against defence within and between kinds, 2021. https://par.nsf.gov/servlets/purl/10332722
