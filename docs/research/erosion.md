# Erosion: how each kind changes the land, and the one system for it

The owner on 26 December 2026: the forest "feels like it's got way too much evenness of the terrain. practically a flatland, why is that?"; "do research into HOW that changes the terrain"; and **"do not make a separate erosion system. all erosion answers to 1 system."**

## 1. What was wrong

Measured where woods can stand (`examples/evenness.rs`, 160 places): the ground stood 3 cm off a straight line of 12 m, 9 cm off one of 40 m. Plates, rivers, layers of rock, wind and lava shape the ground, each where it is at work, and none of them worked on low land away from a river. One formula ran there from hills of 7 km down to pebbles, each half as high as the one twice its size.

## 2. How each changes the land

| What works | Where it works hardest | What it leaves |
|---|---|---|
| **Rain that runs off** | Where it is half dry. The most soil is lost at 250 to 350 mm a year, less on both sides: with less rain too little runs, with more, plants hold the soil [1]. Bigger later collections of data find a like curve, some a second rise where it is very wet [2] | Valleys. In half-dry country more rain means fewer channels to the area, in wet country more [3] |
| **Creep** | Damp, green, soft ground; frost that comes and goes | Rounded backs; fills small channels again |
| The two against each other | | **Even spacing of ridges and valleys**: they lie as far apart as makes the time that creep needs equal to the time that streams need. So the spacing tells what the rock is and what the weather is like [4] |
| **Wind** | Dry, bare, loose ground | Dunes, stones left behind, long hulls (`sand.md`) |
| Wind at the shore | Flat beaches with sand to spare, where plants catch it | A ridge of dunes along the beach, some metres to tens of metres high [5]; holes torn where the plants fail |
| Wind over cold plains | Beside great rivers of melt water | A blanket of dust, often tens of metres thick. Laid down smooth; rain has since cut it into narrow ridges and steep-sided gullies, for it stands in upright walls [6] |
| **Trees that fall** | Old woods with storms | A pit and a mound to each. After a storm was imitated at Harvard Forest 40% of the mounds stood 1 to 3 m high; after 25 years none over 0.9 m [7]. In sandy ground they last for thousands of years, on 17% of the ground at one site [8] |
| **Rivers** | Where much water comes down steeply | `rivers.md` |

## 3. The one system: `crates/worldgen/src/erosion.rs`

- **The facts** (`Here`): rain, warmth, how hard the rock, how much plants hold, how much is under trees.
- **The laws**: one function each. `rain_takes`, `creeps`, `gullies` (the contest of section 2), `loose_and_dry`, `sand_flies`, `rain_on_rock`, `seeps`, `side_of`, `cuts`, `dust_lies`. Rivers, sands and the wear of cliffs had some of these for themselves; they ask here now.
- **The agents** (`Agent`): whoever takes or lays ground has a name.
- **The account**: while someone listens, each agent notes the metres it took or laid, at the very point, as the ground is made. What was there before and all that was noted add up to the ground; a test holds that to a millionth of a metre.

**To add a way of wearing:** its law into `erosion.rs`, its name into `Agent`, and `note(Agent::Yours, metres)` where it does its work. If the last is forgotten, the monitor says "UNACCOUNTED" in red, and `the_account_adds_up` fails.

## 4. The monitor

In the panel: **"Erosion monitor: what shapes the ground here"**. A map from 120 m to 80 km across, coloured by who did most, by any one agent, by all together, or by rain, plants or hardness; a cut through the land as it is and as it was before anything wore it; and a table of what each took and laid, under the feet or under the mouse. Without the game: `dev erosion --north 40 --east 10 --across 3000 --out map.png`.

## 5. What it leaves out

- The side valleys are a pattern with the right spacing, depth and shape, not courses followed drop by drop. Creeks do follow them.
- What rain takes is not laid down again: no fans at the mouths of gullies, no soil gathered in hollows.
- Ash is cut by rain (gullies on young cones), but wind does not carry it on.
- High bare ridges are not yet scoured by wind.
- How wet a place is comes from the map of climate, not from the rain that ranges hold back (`drainage.rs`).

## Sources

1. Langbein and Schumm, "Yield of sediment in relation to mean annual precipitation", 1958. https://pubs.usgs.gov/publication/70212510 (10 to 14 inches)
2. Mishra and others, on long-term erosion and climate, Earth Surface Dynamics (preprint read). https://esurf.copernicus.org/preprints/esurf-2021-7/
3. Hooshyar and others, "Climatic controls on landscape dissection", citing Melton 1957 and others (only the found part was read). https://efi.eng.uci.edu/papers/efg_210.pdf
4. Perron, Kirchner and Dietrich, "Formation of evenly spaced ridges and valleys", Nature 2009. https://dspace.mit.edu/handle/1721.1/64681
5. On foredunes. https://en.wikipedia.org/wiki/Foredune and https://www.nature.com/scitable/knowledge/library/coastal-dunes-geomorphology-25822000
6. Iowa's Loess Hills. https://pubs.usgs.gov/info/loess and https://iowageologicalsurvey.uiowa.edu/node/356 ; https://en.wikipedia.org/wiki/Loess
7. Harvard Forest. https://harvardforest.fas.harvard.edu/?p=2029
8. Northern Michigan. https://people.geo.msu.edu/schaetzl/PDFs/Pavel-Catena%202016.pdf

General knowledge, not looked up: that frost and roots drive creep; the sizes of dales chosen (1,100 m and down) and their depths, which were set by eye and by the measure of section 1.
