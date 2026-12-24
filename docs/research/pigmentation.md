# Colour in living things: what makes it, what it costs, what it is for

Read on 24 December 2026 at the owner's word: "look into pigmentation as well! right now that's the bit kind of falling behind." What is built from it is at the end. Sources are at the bottom; a claim marked † was read there today, one marked ‡ is from general knowledge and was not checked.

## The short answer

A living thing does not pick a colour. It holds **stuffs**, each of which it must make or eat, each of which is good for something, and its colour is what those stuffs leave of the light that falls on them. So the engine should not keep a colour for a kind. It should keep the stuffs, and reckon the colour.

Three things follow, and they are the heart of it:

1. **Most colour is not there to be seen.** The dark stuff shields from the sun and toughens; the yellow-to-red stuff mops up damage; the green, brown and red of weeds are their light-catching machinery; the vivid stuff of corals shades the algae in their flesh; red blood carries air. Being seen comes second, and often not at all: animals of lightless places can be brightly coloured†.
2. **Being seen is physics of the water**, not a property of the body. Red is black where no red light is left.
3. **Colour that is a signal needs someone with eyes who remembers.** That is the senses, and it comes with them.

## 1. The stuffs

| Stuff | Colours | Who makes it | What it is for besides being seen |
|---|---|---|---|
| **The body's own dark** (melanin) | Brown to black | Nearly everything, from its own building blocks: it is found in all kingdoms† | Takes up the sun's burning light and turns it to warmth†; binds metals and mops up damage†; in the coats of jointed animals and in plants it is part of what makes them hard†; walls off wounds and invaders in animals without backbones†; the ink of squids† |
| **The warm stuff** (carotenoids) | Yellow, orange, red | **Only what lives by light, and some microbes and fungi. Animals cannot make it**; what they have, they ate, and may alter†. (A few aphids and mites took the means from fungi†) | In what lives by light: catching light and shielding the machinery from too much of it†. In animals: it becomes what eyes see with; it mops up damage† |
| **Catching stuffs** of weeds | Green (catches red and blue), brown (blue and green), red (green and blue-green) | What lives by light | It *is* their living. Their colour is what they do not take |
| **Crystals and lime** | White, silver, and the colours of thin layers | The body: stacks of fine crystal plates under the skin of fishes†; lime in shells | Throws light back |
| **The vivid stuff of corals** | Green through blue and purple to pink and red; much of it glows under blue light | The coral itself, not its algae. The algae give only yellow-brown† | Shades the algae from too much light in the shallows†; deeper down some turn the blue that is left into orange-red that reaches further into the flesh†. It is dear: 7 to 14 parts in a hundred of the coral's dissolved protein†. Much is good at the shallow end of a coral's range and bad at the deep end† |
| **The warm stuff bound to the body's own** | Purple and blue | The body, out of the warm stuff it ate‡: the blue of a lobster, the purple of some starfish | Unknown‡ |
| **The body's chemistry** | Any | The body, or microbes living in it‡ | **None known.** What a sponge, a sea squirt or a sea slug makes to defend itself is often brightly coloured as a side effect‡ |
| Blood | Red, and other colours | The body | Carries air‡ |
| Other families (in shells, in the skin of squids, in wings) | Many | The body | Mostly unknown‡ |

Pigments of every chemical family occur in sea animals, and those built with nitrogen are the most common†.

## 2. What water does to light

- Water takes red first: "red light is quickly filtered from water as depth increases"†. In clear ocean water blue goes deepest†.
- In cloudy coastal water it is otherwise. Measured in a harbour: light falls to a tenth in 3.6 m for red, 5.3 m for blue, and 6.0 m for yellow and for green†. So near a coast green and yellow go deepest.
- A thing has the colour of the light that reaches it and that it throws back. Where no red light is left, a red thing is black†.

## 3. Colour by depth: a pattern that is real, and its cause

In open water the colours of animals follow depth with surprising regularity†:

| Where | Colour | Why |
|---|---|---|
| At the top | Blue; mirror-silver | Against blue water. Silver fish hide in open water, where there is nothing to hide behind, by throwing back whatever light is there† |
| Below | Blue above and white beneath | Dark seen from above, light seen from below |
| Deeper | Clear, with a red gut | Nothing to hide behind: let the light through. A gut cannot be clear, nor an eye†, so the gut is coloured to hide a glowing meal |
| The dark, in mid-water | Red or black | Hunters there carry lamps, and the lamps are blue. Red and black throw back very little of it†. A clear body would shine in a lamp |
| The floor of the deep | Pale red or cream | Little sees, so little is spent |

The likeliest cause of all of it is hiding†. One animal shows both answers: a small octopus is clear in the lit water and turns red when a blue light strikes it†.

Clear bodies are almost wholly a thing of open water, rare on the ground and almost unknown on land†.

In the shallows, where all colours of light are left and there is ground to sit on, colour is as varied as on land, and patterns matter for telling kinds apart even where colour itself is too dim to see†. Fishes of murky shallow water are plainer†.

## 4. Do weeds wear the colour of their depth?

The old teaching: green weeds at the top, brown below, red deepest, each with the stuff that catches the light left at its depth. **It is disputed**†: the pattern may come from the *amount* of light and not its colour. What was measured†: every weed tried made more catching stuff deeper down, and more of the helper stuffs against the main green; the change could be undone in a week. So both happen: more of it in the dim, and a shift in kind. Weeds between the tides change only the amount†.

For the engine: both follow from one formula for what is caught, and neither is a rule.

## 5. Colour as a warning

Sea slugs with strong chemistry wear bold patterns, and the stuff that defends them is often taken from what they eat†. Bold is not the same as easy to see: the same pattern can be plain at arm's length and vanish at a distance†. Once a warning works, eaters that have learnt it hold its form steady†; a fish learns the steady part of a slug's pattern and not the part that varies†. Many kinds may share one warning†.

All of this needs an eater with eyes and a memory. Among mushrooms the poisonous are not the more colourful (the plant line's `research/fungi.md`): where nothing that eats goes by sight, no warning colour arises.

## 6. What does not hold, or is not known

- That colour is always for something. Animals of the dark are often bright for no reason anyone has shown†; some colour is a side effect of chemistry. The owner asked after exactly this ("what about non-standard pigmentation? did that get removed?", naming corals, kelps, sea cucumbers, starfish and fish): the first build made every colour cost and so lost all colour that is for nothing. It is back: see below.
- What the vivid stuff of corals is for is not settled†.
- The body's own dark costs something to make†, but how much is not well measured‡.

## 7. For the engine

**One record of colour for all kingdoms** is `crates/worldgen/src/sea/pigment.rs`. Nothing in it is of the sea but its name; it should move beside `fare.rs` when the branches meet.

| Thing | What it is |
|---|---|
| `Pigments` | What a line inherits, numbers from 0 to 1 that slide by small steps: `dark`; `warm`, how `ruddy`, and how much of it is `bound` (purple and blue); `odd`, the hue of its chemistry; `pale`; `clear`; `screen` and its `hue`; and for what lives by light how `dense` its catching stuff is and of which `kind` (green, brown, red) |
| `throws(supply, chemistry)` | What an animal's body throws back of red, green and blue. **An animal holds only as much of the warm stuff as its food brings** (`supply`). **Its chemistry shows through in its own hue, the more the stronger it is, at no cost**: `chemistry` is how much poison and sting it makes itself (`fare.rs`) |
| `throws_as_weed()`, `catches(light)` | A weed's colour is what its catching stuff does not take; what it takes of the colours left at its depth is what it lives on |
| `daylight(depth, cloud)` | What is left of red, green and blue |
| `seen(...)` | How well a thing is seen: what it throws back against what lies behind it, in the daylight left there and in the blue lamps of the dark; nothing in no light |
| `shields()`, `lets_in()`, `cost()` | What colour is for besides being seen, and what it costs |

### Built today, in the sea lab

- Every kind carries `Pigments`. Colour no longer drifts: it is reckoned from them, three shades to a kind (some a little darker, some a little warmer) and tips that show most of what is vivid.
- **Weeds**: what they earn by light goes with what their catching stuff takes of the colours left where they stand.
- **Animals with algae in their flesh**: their own colours stand in the algae's light; the vivid stuff shades least for what it shields.
- **The sun burns** what lies bare in the top metres. Dark, vivid, pale and warm stuff, a hard coat, and a crack to sit in all keep it out.
- **What is seen is eaten more.** By day by the light left there; in the dark by lamps. The ground behind a body has the colour of what grows on it.
- Every stuff costs upkeep, but two colours are free: the warm stuff bound to purple or blue, and the hue of a line's chemistry. So colour for no reason exists again, and a poisonous thing tends to look like nothing else before anything has learnt to leave it alone.
- **How much of the warm stuff an animal gets** is no longer a table for those that graze and hunt: it is what the weeds or the prey where they live hold, handed up with the mouthful, as poison is.

### Tested

In `sea/pigment.rs`, as physics: on the ground in the shallows what is dun like the ground is seen least (0.07, against red 0.41 and cream 0.33); on the deep floor under lamps red is as good as black and neither beats cream; afloat in the dark red (0.28) and black (0.17) hide and white (0.81) does not; afloat in lit water clear (0.00) hides, then white (0.21), and black (0.82) stands out; with no light nothing is seen. For weeds: at 40 m in clear water green, brown and red catch 1.14, 1.25 and 1.23 of what the first green catches at the top; at 10 m in cloudy water 0.83, 1.11 and 1.22. An animal is only as warm-coloured as its food.

In the lab, as mechanism (`colour_has_its_reasons`): a red weed out-earns a green one at 24 m in cloudy water; dense catching stuff pays more in the dim than in the bright; the body's dark pays in the top metres and costs below.

### What came out

Leaders of three seas after 800 million years (`sea-bodies.png`): among 33 animals 9 yellow, 4 scarlet, 4 green, 2 blue, 1 clear, the rest cream, dun and dark; nearly all of the named hues are the colour of chemistry. Weeds: almost all green, a few teal or brown. One sea counted whole after 600 million years, before the hue of chemistry was added: of 75 animals 39 dun, 11 cream, 11 orange, 7 dark, 2 black, 2 brown, 1 vivid green; of 33 weeds 27 green and 6 dark brown.

### Colour by part, and why the first sheets were pale (later the same day)

The owner: "different parts of the creature may have different coloration ... the 'jellyfish' that evolved so far seem bland ... feel more exciting instead of plasticy? the original build was so gorgeous ... colour-wise and texture wise."

Three causes were found and mended, and one thing added:

- **The numbers were too bright.** What a body throws back was reckoned at six parts in ten for bare flesh, which on a screen is nearly white. Living stuff throws back far less‡. Flesh is now four in ten, the ground two, and the vivid hues are deeper. This alone is most of why the sheet was pastel.
- **A stuff showed in proportion to its amount**, so the small amounts most bodies hold barely showed. A stuff shows by what it takes of the light, and the first of it takes most (`shows`): a little colours a body well.
- **Clear flesh hid bodies on the ground**, so every line drifted towards it, and clear is drawn as pale glass. On the ground it now hides little (its gut and its shadow lie under it), and costs more. Clear stays what it is in the sea: a thing of open water.
- **Added: `tips`.** How much more of its vivid stuffs, and how much less of its dark, the ends of a body's outgrowths hold. Arms, plumes, blades and the rims of bells take their colour from that, so a brown mound may carry pale blue arms and a rose one violet.
- A surface turns into a neighbouring one three times as often as before (still only into one that the same process makes), so seas hold more kinds of surface.

### Bodies seen in pieces, and arms crossing at the crown (the owner's three pictures, 24 December evening)

- **In pieces.** Four surfaces have holes in their pictures: the water between barbs, the open cells of a glass lattice, a mesh, the tears in a blade (`Skin::holes`; measured: 42, 39, 59 and 16 parts in a hundred open). They were made for thin cards. On the solid bodies the lab now grows, a hole opens onto nothing, and the body is seen as loose stripes. Surfaces turning three times as often made it common. Now only what is thin as a blade may wear such a surface; a solid wears its nearest whole relative (`Skin::whole`).
- **Crossing at the crown.** Every outgrowth was rooted at the middle of the trunk so that it could not come loose, and so the roots of a ring crossed one another in a star on top. They are now rooted under the skin, within the trunk's true outline, and deeper in a hollow body's wall. Short stubs can still show where a trunk narrows at its top.
- Hard parts were still drawn in the bright bone colour from before the colours were deepened; brought down with the rest.

### What is wrong with it

- **Only two regions of a body are coloured apart**: trunk and outgrowths. A pattern's markings are still a lighter and darker shade of one colour and not a second stuff; there is no dark above and pale beneath; hard parts are one bone colour whatever they are made of.
- **Bells are not see-through in the sheet.** The game draws their stuff apart from the rest; that has not been looked at with these bodies.
- **Too much of the odd colour is the colour of poison**, because the sea lab is far too poisonous (`docs/sea-ladder.md`, section 10). When that is mended, much of this colour goes with it unless the hue is tied to chemistry more widely than to poison.
- **Weeds are nearly all green.** Brown and red pay only in cloudy or deep water. Real coasts hold far more brown and red weeds.
- **White was the cheapest sunscreen** in the first numbers and everything paled; crystals now shield little. It shows how much hangs on numbers that are choices.

- **Who sees is not asked.** Being seen counts by the light alone, as if every eater had eyes. With the doors of the senses it must count by the eyes of those that hunt there.
- **No warnings, no mimicry.** They need eaters that remember (section 5).
- **Clear flesh is drawn as pale glass**, not see-through.
- **No dark above and pale beneath**, and nothing by place on the body beyond tips: a pattern's second colour should be a second stuff.
- Hard parts are still drawn in one bone colour, whatever they are made of.
- How much of the warm stuff a way of feeding brings is a table of guesses until there is one chain of food.
- All costs are choices.

## Sources

- Bandaranayake, "The nature and role of pigments of marine invertebrates", Natural Product Reports 23 (2006): https://pubs.rsc.org/en/content/articlelanding/2006/np/b307612c (summary only)
- Maoka, "Carotenoids in Marine Animals", Marine Drugs 9 (2011): https://pmc.ncbi.nlm.nih.gov/articles/PMC3093257
- Galasso and others, "Carotenoids from Marine Organisms", Antioxidants 6 (2017): https://pmc.ncbi.nlm.nih.gov/articles/PMC5745506
- Maoka, "Carotenoids as natural functional pigments", J Nat Med 74 (2020): https://pubmed.ncbi.nlm.nih.gov/31588965/
- "Carotene", for the aphids and mites: https://en.wikipedia.org/wiki/Carotene
- NOAA Ocean Exploration, "How does depth affect the color of marine animals?": https://oceanexplorer.noaa.gov/facts/animal-color.html ; Johnsen, "Measuring the Color of Deep-sea Animals": https://oceanexplorer.noaa.gov/explorations/04deepscope/background/measurecolor/measurecolor.html ; "Why are so many deep-sea animals red in color?": https://oceanexplorer.noaa.gov/facts/red-color.html ; on fishes by depth: https://oceanexplorer.noaa.gov/okeanos/explorations/ex1605/logs/may9/welcome.html
- Yong on Zylinski and Johnsen, the octopus that is clear or red: https://www.nationalgeographic.com/science/phenomena/2011/11/10/octopuses-and-squids-can-switch-camouflage-mode-to-stay-invisible-in-the-twilight-zone/
- Johnsen, "Hidden in plain sight: the ecology and physiology of organismal transparency", Biological Bulletin 201 (2001): https://scholars.duke.edu/display/pub778622 ; on guts and eyes: https://lithub.com/meet-the-oceans-remarkable-see-through-animals/
- Zhao and others, silver fish and crystal plates, J R Soc Interface (2015): https://pmc.ncbi.nlm.nih.gov/articles/PMC4345507
- Ramus and others, "Changes in photosynthetic pigment concentration in seaweeds as a function of water depth", Marine Biology 37 (1976): https://dx.doi.org/10.1007/BF00387607 and https://link.springer.com/doi/10.1007/BF00387608
- Smith and others, coral host pigments by depth, and the dispute over weeds, Proc R Soc B (2017): https://pmc.ncbi.nlm.nih.gov/articles/PMC5524488
- Smith and others, "Screening by coral GFP-like chromoproteins", Coral Reefs (2013): https://eprints.soton.ac.uk/349897 ; "The role of host pigments in coral photobiology", Frontiers in Marine Science (2023): https://frontiersin.org/articles/10.3389/fmars.2023.1204843/full ; colour morphs by depth: https://eprints.soton.ac.uk/418425/1/fmars_05_00011.pdf
- Cordero and Casadevall, "Functions of fungal melanin beyond virulence" (2017): https://pmc.ncbi.nlm.nih.gov/articles/PMC6812541 ; McNamara and others, "Decoding the Evolution of Melanin in Vertebrates", TREE (2021): https://www.ucc.ie/en/media/research/mariamcnamara/mmcnpdfs/McNamara_et_al_2021_TREE_Evolution_melanin_vertebrates.pdf ; on its cost and on immunity: https://pmc.ncbi.nlm.nih.gov/articles/PMC5855542 and https://pmc.ncbi.nlm.nih.gov/articles/PMC5719348
- van den Berg, Endler and Cheney on sea slugs' warnings (2023): https://pmc.ncbi.nlm.nih.gov/articles/PMC10369023 ; a ring of slugs that share a warning: https://pmc.ncbi.nlm.nih.gov/articles/PMC6015865 ; what a fish learns of a pattern: https://uq.edu.au/news/node/120937
