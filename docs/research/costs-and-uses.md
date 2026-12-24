# What each part of a plant costs, and what it is good for

The owner on 24 December 2026, on leaves that all end "lobed, toothed,
spined" because those traits cost nothing in the lab: "they do need cost
and a use. look into how to facilitate that."

This page is the looking-into. It is stage 2 of `docs/game-plan.md` and is
built next, on the footing of 0.30.0. Sources are at the end; where a line
is from general knowledge and was not looked up, it says so.

## The finding in one paragraph

Botany has one well-tested account of what a leaf costs and earns, the
**leaf economics spectrum**: across 2,548 kinds at 175 sites, leaves lie
along one line from cheap, thin, short-lived and fast-earning to costly,
thick, long-lived and slow-earning, largely whatever the growth form or
the climate. The cost of a leaf is what it weighs for its area; its income
is what it earns for as long as it lasts. Later work derives the link
between a leaf's weight and its length of life from the leaf earning the
most over its whole life, and finds that light, warmth and the length of
the growing season select along it. **That is the coin.** For the single
traits laid over it (teeth, lobes, leaflets, hair, wax) the evidence is
much thinner than textbooks suggest: several of the uses usually given
have been tested and not found, and the lab has two of those written into
it today.

## How to facilitate it: four things

1. **One coin and a length of life.** Every part is paid for once, when it
   is built, in the same coin as everything else the lab reckons, and the
   payment is spread over how long the part lasts. A leaf gets a length of
   life, read from how thick and tough it is. Without this, a thick leaf
   can only ever be worse than a thin one, and evergreens cannot arise.
2. **A use has a cause in the place.** Each part's use is written as "does
   this, where that is present". Where the cause is absent the part is
   cost alone and shrinks. The causes are things the place already has or
   is to get through the door of stage 3: strong sun, dry spells, frost, a
   short season, wind, small eaters, large eaters.
3. **Unsettled is said to be unsettled.** Where botany has not settled
   what a trait is for, the lab gives it its cost, the best-supported use
   marked as a guess, and no more. It does not invent a firm reason.
4. **A test for every part.** Since 0.30.0 a kind slides in its own place,
   so this can be tested directly: hold a place fixed, let a kind slide in
   it, and see which way the part goes. With its cause absent it must
   shrink; with its cause present it must grow.

## Part by part

"Today" is what the lab's `Leaf::worth` and `body` do in 0.30.0.

### Leaves

| Part | Cost | Use, and where | How firm | Today, and what changes |
|---|---|---|---|---|
| **Thickness, toughness** | More to build for each area of leaf; earns less for its weight | Lasts longer, so the cost is spread over more seasons; stands frost and drought; harder to eat. Pays where the season is short or the ground poor | Firm: the leaf economics spectrum | Costs more and earns less, with no longer life. **A length of life is added** |
| **Size** | A large leaf runs hot by day and cold by night | Takes more light for less twig. Large where wet, hot and sunny; small in dry heat, in the cold, on heights | Firm as a world-wide pattern (7,670 kinds); see `rules-of-life.md` | Width across sets water lost. To be set by the leaf's heat by day and chill by night |
| **Narrowness, small width across** | Less area for the stalk and midrib | Sheds heat, so runs cooler in strong sun | Firm: in 68 kinds measured with heat cameras, the width across the blade predicted its heat strongly | In; kept |
| **Lobes and clefts** | Less blade for the same veins | Often said to cool the leaf. **The same study found the complexity of the edge had no or weak effect on heat**; what counted was width across | Weak. Named uses besides: supply of water to the blade, unfolding from the bud, light let through to leaves below | Lobes cut water loss by a good deal. **Too strong**: they are to count only as far as they narrow the blade |
| **Teeth** | Water lost at the teeth early in the season (the usual account; general knowledge) | **Not settled.** Six explanations were reviewed in 2017; a test on 151 kinds in 2019 rejected two of them and found teeth tied to a short growing season, fitting a head start in spring. Floras of wet ground have more teeth than their warmth would give | The pattern is firm (see `rules-of-life.md`); the reason is not | Neither cost nor use. **To get:** a cost in water, and, marked as a guess, a head start where the season is short |
| **Leaflets** (a divided leaf) | A stalk for the whole leaf | A cheap throw-away twig: leaf spread wide without wood, for fast growth upward in good light. Across 137 forest plots in the Amazon the link to seasonal drought vanished once one family was set aside, and the link to fast growth held | Fair for fast growth; drought not supported | Counts as narrowing the blade. **To get:** less wood needed to hold its leaf, at the cost of the stalk |
| **Hair** | To build; light thrown back that the leaf could have used | Throws back light and heat in strong sun, and shields from the harsh part of sunlight; keeps water drops off or takes water up; hinders small eaters. **A 2016 review found little support for the usual claim that hair cuts water loss by stilling the air at the leaf** | Reflection firm; the still-air effect weak | Cuts water loss by a quarter by itself. **Wrong way round:** it is to act through light thrown back, which cools the leaf in sun and costs it light in shade |
| **Wax** | To build; a bloom of wax throws back light | Wax is the leaf's main barrier against water lost through its skin: taking it off raises that loss many times over. But **more wax has not been shown to lose less**, and in one study plants with faulty wax grew and lost water like any other until drought came, and then could not shut down and died. A heavy bloom also throws back the harsh part of sunlight | Firm that it matters in drought; not that more is better | Cuts water loss always. **To change:** it pays only in dry spells and strong sun |
| **Spines and barbs on leaves** | To build | Against **large** eaters. Across 2,686 kinds of plant and 368 of plant-eating mammal, large eaters, living and extinct, predict where spiny plants are. Plants grow longer spines when browsed and relax them when eaters are fenced out. Spiny kinds do not dominate in shade | Firm | Guard against the one number that stands for all eaters, everywhere. **To change:** two guards, against small eaters and large; spines serve only against large, within their reach, in the open. Until animals come ashore they are cost alone, and stay small |
| **Curl and fold** | Less blade shown to the light | A rolled or folded leaf shows less surface to dry air | General knowledge (grasses in drought); not looked up | Fold cuts water loss; curl does nothing. Both to cost light and save water in dry spells |
| **Fat leaves holding water** | Much to build; slow growth | Carries the plant through dry spells | General knowledge; not looked up | Thickness lowers water loss. To become a store that is drawn on in a dry spell, as the trunk's store is |
| **Stalk** | To build | Holds the blade clear of its own twig's shade; lets it give in wind | General knowledge | Nothing. To get a cost by length and a share in light; its use in wind waits for wind |
| **How steeply a leaf hangs** | Less light at noon | Less heat and water lost at noon | General knowledge | Nothing. To trade light for water in strong sun |
| **Veins and ribs** | To build | More water brought to the blade, so more earned; stiffens a thin blade | General knowledge, partly from a review of traits with several uses | Nothing. To carry the cost that lets a large thin blade be supplied |
| **Tip, base, waviness, where widest** | None known beyond the blade they add or take | A long tip is said to drain rain from leaves of wet forest | Thin | Nothing, and that is right: with no known cost or use they may drift, as much in nature does. They change the outline, not the tally |
| **Gloss** | | No use of its own known | | A free number. To be read off wax and thickness, not to drift by itself |

### On the trunk and the root

Not looked up for this page except spines; general knowledge. To be
sourced before stage 2.3 is built.

| Part | Cost | Use, and where |
|---|---|---|
| Thorns on a trunk | To build | Against large eaters and climbers, within reach of the ground |
| A swollen trunk | Much wood that bears no leaf | Water for dry seasons |
| Root walls | Wood | Hold a tall tree in shallow or wet ground |
| Stilts | Wood | A foot above water or mud |
| Hanging roots | Wood | Prop wide boughs; breathe in drowned ground |
| Deep root | To build and keep, per metre down | Water in dry ground |
| Wide shallow root | To build and keep | The food of the soil; rain before it sinks |
| Wood | To build; in 0.30.0 by bulk | Stands stiff, so bears height |

## What the lab's reckoning needs for this

All of it is added in one place, `earns` and the two records it reads,
which is why stage 1 came first.

| Needs | For |
|---|---|
| A leaf's length of life, from its thickness and toughness | Spreading the cost of a leaf; evergreen against leaf-dropping |
| How hot a leaf runs: from its width across, hair, wax bloom, how it hangs, and the sun at its height | Water lost; damage in strong sun. Replaces the separate rules for width, hair and wax |
| Dry spells at a site, apart from its mean wetness | Wax, curl, fold, fat leaves, a swollen trunk: all pay only in the spell |
| The length of the growing season | Thick leaves against thin; teeth. Waits for the year (stage 3.2); until then from warmth |
| Two kinds of eater, small and large, each with a reach | Hair and toughness against small; spines and thorns against large. Large eaters are none until animals come ashore |
| Wind | Stalks, broad limp leaves, tall stems. Stage 3.1 |

## Not checked

- The table for trunk and root.
- Costs in real units. The lab reckons in a made-up coin; the leaf
  economics spectrum gives the proportions (weight for area against length
  of life), and those are what will be taken from it.
- Whether the six explanations for teeth have been narrowed further since
  2019.

## Sources

- Wright and others, "The worldwide leaf economics spectrum", Nature 2004. https://experts.umn.edu/en/publications/the-worldwide-leaf-economics-spectrum/
- Shipley, Lechowicz, Wright and Reich, "Fundamental trade-offs generating the worldwide leaf economics spectrum", Ecology 2006. https://conservancy.umn.edu/items/4ff5f6b0-b017-4c2a-83c7-c9b7347aaa6c
- Wang and others, on leaf weight for area and length of life following from the most carbon earned, 2023. https://pmc.ncbi.nlm.nih.gov/articles/PMC9848425
- Díaz and others, "The global spectrum of plant form and function", Nature 2016. https://sciences.ucf.edu/biology/d4lab/wp-content/uploads/sites/23/2020/08/Diaz-etal-2016.pdf
- Leigh, Sevanto, Close and Nicotra, "The influence of leaf size and shape on leaf thermal dynamics", Plant, Cell and Environment 2017. https://researchportalplus.anu.edu.au/en/publications/the-influence-of-leaf-size-and-shape-on-leaf-thermal-dynamics-doe/
- Nicotra and others, "The evolution and functional significance of leaf shape in the angiosperms", Functional Plant Biology 2011. https://publish.csiro.au/FP/FP11057
- Givnish and Kriebel, on six explanations for leaf teeth, American Journal of Botany 2017. https://givnishlab.botany.wisc.edu/Welcome_files/Givnish%20and%20Kriebel%202017.pdf
- Zohner, Ramm and Renner, on teeth in northern floras, American Journal of Botany 2019. https://epub.ub.uni-muenchen.de/69737
- Kowalski and Dilcher, toothed leaves on wet ground, PNAS. https://pmc.ncbi.nlm.nih.gov/articles/PMC140915
- Malhado and others, "Are compound leaves an adaptation to seasonal drought or to rapid growth?", Global Ecology and Biogeography 2010. https://researchonline.jcu.edu.au/27565/
- Bickford, "Ecophysiology of leaf trichomes", Functional Plant Biology 2016. https://www.publish.csiro.au/FP/FP16095
- Sack and Buckley, "Trait multi-functionality in plant stress response", 2020. https://sites.lifesci.ucla.edu/eeb-sacklab/wp-content/uploads/sites/71/2020/09/SackBuckley_2020_ICB.pdf
- Negin and others, on wax and recovery from drought, 2021 (not yet reviewed by peers when read). https://www.biorxiv.org/content/10.1101/2021.06.08.447487v1.full.pdf
- On the skin of leaves as a barrier to water, Journal of Experimental Botany 2019. https://academic.oup.com/jxb/article/70/5/1613/5299407
- Mulroy, on the wax bloom of a rosette plant, Oecologia 1979. https://pubmed.ncbi.nlm.nih.gov/28309493/
- On spines and large plant-eating mammals, 2,686 kinds of plant. https://www.eurekalert.org/news-releases/1136682
- On spines as a defence and when saplings grow them, 2020. https://pmc.ncbi.nlm.nih.gov/articles/PMC6943690 and https://pmc.ncbi.nlm.nih.gov/articles/PMC6943688
- On spines of island plants, with the experiments on browsing, Journal of Plant Ecology 2019. https://academic.oup.com/jpe/article/12/6/941/5499072
