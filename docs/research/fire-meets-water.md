# Research: fire meets water. New land, cracking ground, and steam

Looked up and reckoned on 24 December 2026, by the window that has volcanism (branch `volcanism`). Nothing here is built. The heat and steam numbers were reckoned from textbook values; the rest is from the sources at the end.

**Asked by the owner:** "research how new land is shaped by such releases into water from land, or from below water to the surface." Then: "this IS something i'd like to see happen in game", and: "make sure it's congruent with the science. it's a cool way to make the world feel alive, biomes changing due to active processes in the environment. see to it that it wires into the other stuff; earthquakes, etc. new fissures, faultlines, the sorts. research that too. ravines. water physics will end up interacting with these at some point so think about that as well. think about the force released by water meeting lava from given heights, in cramped environments such as faults. is it explosive? does it cause a rapid venting of gas and steam?"

## The answer in short

1. **Lava running into the sea builds land by a known recipe:** it shatters at the waterline, the rubble slides down and piles up as a steep underwater slope, and the lava then walks out over its own rubble. The new land is real but stands on loose footing, and pieces of it fall into the sea for years.
2. **A volcano rising from below has three ages set by water depth:** deep, it oozes quietly; shallow, it explodes and builds an island of loose ash that the waves can take back in years; once its vent is dry, lava armours it and it stays.
3. **Water on lava is usually not explosive.** A film of steam keeps the two apart. It becomes explosive when the two are **mixed finely and held in**: in a crack, under a lava crust, in wet ground. The height water falls from adds almost no energy; what it adds is mixing.
4. **The ground cracks by rules too:** a quake's size sets how long a tear is and how far the sides shift; rising melt pulls the ground apart above it into a sunken strip between two fault walls with open cracks along them. Rivers then find these lines, and that is where many ravines come from.
5. **It all rests on the same few things** the other three pages ask for: the dated list of changes to the ground, the list of quakes, loose cover, the weather. No new machinery of its own.

## 1. Lava into the sea: the delta

**What happens.** Where a flow meets water it is chilled and partly shattered into glassy sand and rubble. That falls down the underwater slope and lies in steep sloping beds. As the sea bed fills up to the waterline, the flow moves out across it, and the edge advances again. So the new land has two storeys: loose rubble below the waterline, solid flows on top, and a sharp line between them at the sea level of that day. Old deltas lifted out of the sea show that line, and geologists read old sea levels from it.

**How much.** In one eruption in 2018 lava filled a bay within days and went on to add several square kilometres of coast in three months; more than half of all the lava that erupted ended up under water in the deltas. So a sea swallows most of what reaches it, and the steeper the sea bed, the less land one gets for the lava.

**Why it is treacherous.** The front of a delta rests on rubble on a slope. It sags and breaks off, often with a crack across the land shortly before. Collapses take pieces from metres to hundreds of metres, throw rocks, and let the sea into hot rock. After a collapse the flow builds a lower step seaward; what looks like an old sea cliff behind it is often the scar.

**What else it makes.** Black sand beaches within days, since the shattered glass is sand. A white plume where it enters: steam with acid and glass dust. Small cones on the shore where lava inside a tube meets waves. Where lava runs over a swamp or shallow lake, fields of small craters and cones with no vent below them.

**In the engine:**

| Part | From |
|---|---|
| Lava reaches the shore | The lava grid of `volcanism.md` |
| Below sea level, a cell fills as rubble at its heap angle; only when rubble reaches the waterline may lava cross | One rule more in that grid. The sea bed's depth decides how fast the coast advances |
| New land written down | Sheets, with a mark "stands on rubble" |
| Collapses | `ground-that-slides.md`: a slope of loose stuff with weight on top, shaken by waves and quakes. Signs first (a crack), then a piece goes |
| Black sand, plume, shore cones | Cover of a new kind; weather; small shapes |

## 2. From below the water to the surface: the island

**Three ages, by depth of water over the vent.** The weight of water holds gas in the melt and steam down.

| Depth | What happens | What it builds |
|---|---|---|
| **Deep** (for runny dark lava, below about 500 m; stiff pale lava can still burst far deeper) | Quiet. Lava swells out in rounded lobes with glassy skins; around them, shattered glass | A steep-sided pile. Fast under water: no air to spread into, steep slopes hold |
| **Shallow** (the last few hundred metres) | Violent. Sea water and melt mix; jets of black ash and steam, rocks thrown a kilometre | A broad low cone of loose wet ash. An island within days |
| **Dry** (the vent above the waves or walled off from them) | Explosions stop. Lava fountains and flows, and builds deltas as in section 1 | A cap of hard rock over the ash. This is what lasts |

**One island as the pattern.** An eruption off Iceland in 1963 began 130 m down, broke the surface within days, and for five months threw ash into a cone 173 m high. Then the sea could no longer reach the vent; lava ran for over a year and built a shield 100 m thick. It ended in 1967 with 2.7 km2. The waves have halved it since, to 1.3 km2 by 2012; it is expected to outlast 2100. **Two smaller sisters beside it, built of ash alone, each lasted months** and were washed away; one came and went several times as eruption and surf took turns.

**Why some ash islands last.** Warm sea water turns loose ash into a harder rock within years to decades. An ash island that got there in time (one in the Pacific, born 2015, was given months and then 6 to 30 years) stands much longer.

**The long life,** from a chain of islands over a hot spot: a first stage wholly under water; a main stage that builds nearly all of the volcano while the sea floor sinks under its weight (up to 3 mm a year), so that it emerges only when it grows faster than it sinks; a late capping stage; then, carried off its source by the plate, wear and sinking down to sea level; a ring of reef around a lagoon where the water is warm; and at last a flat-topped mountain under the sea. A row of such islands, each older than the last, records the plate's direction and speed.

**In the engine:**

| Part | From |
|---|---|
| Which age | Depth of water over the vent: sea level, tide (`heavens.rs`) and the volcano's height. One comparison |
| Ash cone, lava cap | Ash sheets and lava sheets of `volcanism.md`, each with a hardness |
| Waves taking it back | The same wear rule as for cliffs, fast for loose ash, slow for rock, slower for ash turned hard. Needs wave strength at a coast (ocean line) |
| Island chains | Hot spots and plate speed, already asked for |
| Sinking | A slow term on the volcano's height, by its weight and age |
| Reef rings | Later; needs warm-water life |

## 3. The ground cracking: quakes, faults, fissures, ravines

**Tears from quakes.** How long the ground tears and how far the sides shift grows with a quake's size. By the usual formulas (given here as I remember them, not re-read today):

| Size | Tear at the surface | Greatest shift |
|---|---|---|
| 5 | about 2 km, often none | centimetres |
| 6 | about 8 km | 0.3 m |
| 7 | about 40 km | 2 m |
| 8 | about 200 km | over 10 m |

A shift is a step in the ground (one side up) or a sideways offset (streams, ridges and paths cut and moved along). Repeated over thousands of quakes on the same line, steps become mountain fronts and offsets become long straight valleys.

**Cracks from rising melt.** A sheet of melt pushing sideways through the crust stretches the ground above it. A strip between two inward-leaning faults sinks, typically a few hundred metres wide, with open cracks along its edges; where the sheet reaches the surface, a line of vents opens, hundreds of metres to kilometres long, and old cracks are used again. In one episode in Iceland in 2014 a sheet travelled for 13 days underground before erupting; a survey of one rift counted hundreds of eruptive fissures, thousands of dry cracks and over a thousand faults.

**Ravines.** Water finds every one of these. A fault line is shattered rock, so streams cut along it: many straight gorges are faults first and ravines second. An open crack in a lava plain becomes a water-filled rift. A new step across a stream makes a waterfall, which then eats its way upstream and leaves a gorge.

**In the engine:**

| Part | From |
|---|---|
| Where faults are | Plate edges and the old seams of step 2a. Each is a line with a kind (opens, closes, slides) and a speed |
| When they move | The list of quakes, asked for in `volcanism.md`: by formula from each line's speed |
| What a quake does to the ground | A sheet along the line: a step or an offset, sized by the table |
| What it sets off | Slides (`ground-that-slides.md`), balanced stones (`stone-that-curls.md`), nearly full volcanoes (`volcanism.md`), collapses of deltas (section 1) |
| Cracks and sunken strips over rising melt | Before an eruption, as its sign; a sheet |
| An open crack one can fall into | Upright ground (`stone-that-curls.md`, tool 2), facing itself |
| Ravines along them | For rivers: fault lines are weak rock, cut faster |

## 4. Water meeting lava: is it explosive?

**The energy, reckoned.** A kilogram of lava cooling from 1,150° to 100° gives up about 1.45 MJ. To boil a kilogram of cold water takes 2.6 MJ. So **a kilogram of lava can boil off about half a kilogram of water**, and that water as steam takes 1,600 times the room: about 0.9 m3 of steam per kilogram of lava.

**Height.** Water falling 100 m brings 1 kJ per kilogram: a 2,600th of what it takes to boil it. Falling a kilometre, a 260th. **The fall adds nothing to the blast. It decides how the two mix:** a fall breaks water into drops and drives it into the melt and into cracks. So height matters, but as a matter of mixing.

**Why it is usually quiet.** On first touch a film of steam forms between water and melt and keeps them apart. Heat crosses it slowly; the lava grows a glass skin; the water simmers. That is the lava at a shore, and a stream running onto a flow.

**When it is not.** Three things together:

1. **Fine mixing first:** water and melt broken into each other, each drop still wrapped in its film.
2. **A jolt that collapses the films** (a quake, a collapse, a first small pop). Then water touches melt directly, the melt shatters into dust, the dust has enormous surface, and all the heat crosses at once.
3. **Something holding it in** for that instant: rock walls, a crust of lava, wet ground, the water's own weight.

Experiments put the worst mixture at roughly one part water to three to ten parts melt by weight; far more water quenches it, far less starves it. Even then only a few per cent of the heat becomes blast. **Reckoned at 5 per cent: each kilogram of lava that takes part is worth about 17 g of explosive**, a cubic metre of lava about 45 kg.

**So, case by case:**

| Case | What happens | Explosive? |
|---|---|---|
| Rain, or a stream, onto an open flow | Steam, hissing, a crust | No |
| Lava into an open sea, gently | Steam plume, shattered glass, deltas | No, mostly |
| A delta's front collapsing, sea into the hot inside | Blasts throwing rocks tens to hundreds of metres | Yes, briefly |
| Lava over a swamp or pond | Water trapped under the flow; steam bursts through; small craters and cones | Yes, many small ones |
| A waterfall into a lava-filled crack, the crack open upward | A roaring jet of steam and ash straight up; the crack acts as a barrel | Venting, loud and long; blasts if the walls fall in |
| Melt rising through water-soaked ground, held under rock | Repeated blasts over days that dig a round crater below the old ground, later a lake. Craters from 60 m to 8 km across, 10 to 200 m deep; the blasts that throw rock out are the shallow ones, above about 200 m | Yes: the strongest case |
| Sea into a shallow vent | Section 2's second age | Yes, for as long as the sea gets in |
| Under more than 2,200 m of water | Water cannot boil at all at that pressure | No steam blasts |

**To the owner's question about faults.** A narrow crack is the dangerous shape for two reasons: the walls hold the pressure for the instant it needs, and water running down the walls is spread thin over a great area of melt. If the crack is open above, the result is mostly a violent, lasting jet of steam, gas and ash, since the pressure has a way out. If it is roofed or the walls slump in, the pressure rises until the rock gives, and then it is a blast that leaves a crater. Both vent gas quickly; neither is the kind of explosion that levels a region. And once the water has chilled a skin on the melt, it stops, until something breaks the skin again.

**In the engine:** no fluid reckoning is needed for this. It is a rule on three numbers the grid already has or will have: how much melt, how much water reaching it per second, and how closed the place is (open ground, channel, crack, roofed). The rule answers with one of: simmer, jet, bursts, blast; and with how much steam, ash and thrown rock. Craters are sheets. Thrown rocks are loose stones.

## 5. Water, later

The owner: "water physics will end up interacting with these at some point". What to leave room for now:

| Meeting | What should follow |
|---|---|
| A flow dams a valley | A lake behind it, within days to years. When it overtops, a flood that cuts a gorge through the dam |
| A flow turns a river | The river takes a new course; the old bed dries |
| A quake's step across a stream | A waterfall that walks upstream |
| A slide dams a valley | The same as a lava dam, but weaker: it can fail at once |
| A crater below the water table | A round lake |
| A crack opens under a lake | The lake drains into it; if melt is below, section 4 |
| A lake or ice on a volcano | Eruption through it: mudflows down the valleys |
| A delta collapse, a flank failing into the sea | A wave |

**What this asks of the water system, whenever it comes:** that it reads the ground through the list of changes like everything else, so that a dam made on Tuesday holds water on Wednesday; and that it can tell the grid "this much water arrives here per second". Neither needs deciding now, but nothing should be built that assumes rivers and lakes are fixed at the world's making.

## 6. Biomes that change

This is what makes it feel alive, and most of it follows without new rules, since the plant line already asks what the ground is and since when:

- **New lava:** bare for years; first life in cracks where dust and water gather; on a wet warm coast forest in a century or two, in a dry cold place bare for thousands of years. The age of a sheet is the plant line's input.
- **Ash:** a thin fall feeds soil; a thick one buries. Ash holds water and weathers fast: the richest soils in time.
- **A new island:** only what arrives by wind, sea and birds. On the Icelandic island the first plant came in the second summer, mosses in the fifth year, lichens on the lava in the seventh.
- **A dammed valley:** drowned forest, then a lake, then a marsh as it fills with silt.
- **A drained lake:** a flat of mud, then meadow.
- **A scar from a slide:** open ground among forest, grown over from the edges.
- **A fault step:** a spring line along its foot, where ground water is cut.
- **Gases:** in a hollow, heavy gas can kill everything low down; a tree line that ends from below.

## 7. That nothing goes off by itself

The owner's rule for volcanoes, kept here:

1. A blast needs all three of section 4. Rain on a flow never explodes.
2. New land at a shore is marked as unsound, and shows it: steam from cracks, a crack across it before it goes.
3. A quake's tear appears only where a fault already is; faults are on the map before any quake.
4. The same budget and the same tests as in `volcanism.md` and `ground-that-slides.md`.

## 8. Order

These slot into the existing steps; nothing here is a line of its own.

| With | Add |
|---|---|
| Lava (V-steps) | The waterline rule: rubble below, flow above; the mark "stands on rubble" |
| Ash (V-steps) | Hardness of ash by age and sea water; the three ages by depth |
| The list of quakes | Tears and steps as sheets; what each quake sets off |
| Slides (S-steps) | Delta collapse as one more slope |
| Upright ground (R-steps) | Open cracks |
| After those | The water-meets-melt rule; craters; steam and ash to the weather |
| With rivers and water | Section 5 |

## Sources

- Deltas: how they are built and how they fall. https://link.springer.com/10.1007/s00445-020-01424-1 ; https://en.wikipedia.org/wiki/Lava_delta ; https://www.usgs.gov/media/images/lower-bench-grows-seaward-again-after-lava-delta-collapse-kilauea ; blasts at collapses. https://volcanoes.usgs.gov/vsc/file_mngr/file-186/Mattox%20and%20Mangan_hydrovolcanic%20explosions.pdf ; the 2018 eruption. https://www.usgs.gov/volcanoes/Kilauea/2018-lower-east-rift-zone-eruption-and-summit-collapse ; https://earthobservatory.nasa.gov/images/92287/lava-consumes-vacationland-and-kapoho-bay
- The island off Iceland. https://english.surtsey.is/?p=1394 ; https://timarit.is/page/4269870?lang=en ; https://en.wikipedia.org/wiki/Surtsey
- The Pacific ash island. https://science.nasa.gov/svs/the-birth-of-a-new-island-press-materials/ ; https://pmc.ncbi.nlm.nih.gov/articles/PMC6049963
- Depth and style. https://en.wikipedia.org/wiki/Submarine_eruption ; https://frontiersin.org/article/10.3389/feart.2018.00198/full ; blasts even in deep water. https://www.nature.com/articles/s41561-020-0603-4
- The life of an island over a hot spot. https://www.usgs.gov/observatories/hvo/evolution-hawaiian-volcanoes ; https://www.usgs.gov/news/volcano-watch-evolution-hawaiian-volcanoes
- Water and melt. The steam film. https://www.frontiersin.org/articles/10.3389/feart.2022.983112/full ; the worst mixture. https://ntrs.nasa.gov/citations/19850015263 ; https://link.springer.com/doi/10.1007/s004450050157 ; the theory. https://link.springer.com/doi/10.1007/BF01081754
- Craters from water-soaked ground. https://home.nps.gov/articles/000/maars-and-tuff-rings.htm ; https://frontiersin.org/articles/10.3389/feart.2015.00036/full ; sizes. https://taylorandfrancis.com/knowledge/Engineering_and_technology/Civil%2c_environmental_and_geotechnical_engineering/Maars ; cones without a vent. https://en.wikipedia.org/wiki/Rootless_cone
- Tears against a quake's size. https://central.scec.org/node/3035
- Cracks and sunken strips over rising melt. https://www.frontiersin.org/articles/10.3389/feart.2017.00059/epub ; https://meetingorganizer.copernicus.org/EGU2015/EGU2015-5825.pdf?pdf ; https://www.nature.com/articles/srep36676 ; a rift counted. https://boa.unimib.it/retrieve/17871af6-d554-4108-a6b6-5a1087317bb0/Bonali-2026-J%20Structural%20Geology-VoR.pdf
