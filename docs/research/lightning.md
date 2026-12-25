# Research: lightning. How it comes about, how strong, where it goes, what it does

Looked up on 25 December 2026 by the planetary line. Nothing here is built. A claim marked † was read today in a source listed at the end; one marked ‡ is from general knowledge and was not checked today.

**Asked by the owner:** "do research into the science of lightning, storms, strength of lightning, how it affects weather, terrain. damage to life. how lightning paths, branches. how high up it is in the sky, how far it can travel down. colouration variance, luminosity!" Sound is left out: "sound is low priority for now".

## The answer in short

1. **Lightning is made by ice.** Soft hail and ice crystals strike each other where there is also water colder than freezing, and come away with opposite charge†. That zone lies between about 0 and -40 degrees†. So a cloud must reach well above the freezing height, with a strong updraught in that zone†, or it does not flash however hard it rains.
2. **Most flashes stay in the cloud.** A storm usually begins with flashes inside the cloud and turns to ground strikes later, as the ice comes down†. About three in four never reach the ground‡.
3. **A strike is a leader and then a return.** A faint leader feels its way down in steps, branching; when it meets the ground the bright stroke runs back up the path it found†. More strokes follow down the same path, which is the flicker†.
4. **The path is jagged because the leader sees only tens of metres ahead**†, and it branches where a step divides into a fork†.
5. **Its colour is white; the air between it and the eye does the rest**†: far lightning reddens as a low sun does†.
6. **What it does to the world:** it sets fires, above all the kind of flash whose current keeps flowing†; it kills the largest trees of a forest†; it melts sand and rock to glass†; and it feeds the soil with nitrogen†.

## 1. The storm that makes it

| | |
|---|---|
| **What charges it** | Soft hail (graupel) and ice crystals bounce off each other among droplets of water below freezing; that is the most efficient charging known†. Without all three together, hardly any† |
| **Where** | The zone from about 0 to -40 degrees†. On Earth that is some 4 to 10 km up in warm air and lower in cold‡ |
| **What it needs** | A strong updraught through that zone†. More ice, more flashes: the ground-strike rate goes up in step with the amount of ice†. So: warm moist air below, cold above, and a cloud that is tall |
| **How the charge lies** | Usually three layers: positive high, negative in the middle, a little positive low‡. Some storms are the other way round† |
| **In the engine today** | "Warm, and raining hardest". No height of cloud, no ice. `falling.wgsl`: `strike` |

What follows for the engine: the cause can be had cheaply once the weather has a top (see the clouds, 0.36.0, and `research/wind.md`). A cloud flashes if its top stands well above the freezing height, and the more the higher. Cloud-top height is also what the atmosphere's modellers use to reckon flash rates†.

**How often.** Earth has some 44 flashes a second‡, far more over land than sea: a reckoning by cloud height gives about 9 a second for all the oceans together†. Most are over the warm continents in the afternoon‡.

## 2. Kinds of flash

| Kind | Share | Looks like |
|---|---|---|
| **Inside a cloud, or cloud to cloud** | About three in four‡ | The cloud lights from within; no bolt, or a crawler along the underside |
| **To the ground, negative** | Most ground strikes†. | The branching bolt, flickering with two or three more strokes† |
| **To the ground, positive** | A small share‡ | One stroke, very bright, often from the anvil far from the rain, about ten times the current† |
| **"From the blue"** | Rare | Leaves the side of the cloud, runs far through clear air and comes down away from the storm† |
| **Upward** | From towers and peaks | Starts at a tall thing and branches upward into the cloud† |
| **Sheet-like giants** | In the greatest storm systems | One flash along a cloud deck for hundreds of kilometres: the record is 829 km†, and one lasted over 17 seconds† |
| **Above the cloud** | Rare | Red sprites, blue jets†. Seen from far off or from orbit |
| **In a volcano's column** | With great eruptions | Ash charges as ice does. See `research/wind.md` |

## 3. One strike, step by step

| Step | What happens | Numbers |
|---|---|---|
| **The leader comes down** | A faint channel advances in jumps and pauses, branching, feeling for the ground | Steps of some tens of metres†; measured close to, 1.3 to 8.6 m each†. About 50 millionths of a second between steps†. Some 90 km/s on average†; about a twentieth of a second from cloud to ground† |
| **The ground answers** | Tall things under the leader send streamers up to meet it† | This is why the tall thing is struck: the choice is made in the last tens of metres |
| **The return stroke** | Light runs up the channel at about a third of the speed of light† | Peak current: typically 30,000 A†, up to several hundred thousand†; the largest measured 340,000 A†. About 30,000 degrees†. A hundred million watts for each metre of channel† |
| **Darts and more strokes** | After 40 to 80 thousandths of a second† a smooth leader runs down the same channel and another stroke follows†; typically two or three† | These are not branched†: only the first stroke shows the twigs |
| **Continuing current** | In some flashes current keeps flowing for a time† | The channel stays lit instead of flickering†. This is the lightning that sets fires† |
| **All of it** | | About a fifth of a second† |

The channel that carries the current is a few centimetres wide‡. It looks far wider because it is so bright.

## 4. Path and branches

- **Why jagged.** Each step goes off in a nearly arbitrary direction†, since the leader senses charge only within about 50 m of its tip†. So the path has kinks at the scale of a step, on top of bends at larger scales.
- **Why branched.** Several short channels form side by side ahead of the tip, and more than one joins up†: a step divides into a fork†. Branches of the same root rob each other: when one steps, the other dims†.
- **Which way the twigs point.** Away from where the leader started: downward for a strike from a cloud, upward for one from a tower†.
- **What the eye sees.** In the first stroke, the trunk bright and the twigs that did not reach the ground dimmer and dying first. In later strokes, the trunk alone†.
- **In the engine today:** a trunk of 26 pieces with kinks at two scales, and four twigs. Right in kind. Wrong: the twigs flash with every stroke; a bolt always starts 1300 m above the camera, not in the cloud; all bolts are alike in strength.

## 4b. Many at once

Asked by the owner on 25 December 2026: "make sure that there's potential for clusters of lightning like multiple strikes at once, etc, depending on right atmospheric conditions, research that".

- **One flash, several places.** About half to six in ten of the flashes that have more than one stroke come to ground in more than one place†. Counted over all flashes: 1.56 places a flash in one study of video†, 1.74 in another, with six at most†. Either the first stroke is itself forked to the ground†, or a later stroke leaves the old path part-way down and makes a new end†: the second stroke does so in six cases out of ten, later ones seldom†.
- **How far apart.** Nearly all such places lie within 6.7 km of each other†.
- **Many flashes in a short time.** How often a storm flashes follows the amount of soft hail and the size of its strong updraught†. When the updraught surges, the flash rate leaps within minutes (a "lightning jump")†; in the strongest storms flashes follow each other more than once a second‡.
- **So "several at once" is two things:** one flash with several feet, which any storm can make, and flashes crowding in time, which only a storm with a strong, deep updraught makes.

What follows for the engine: half of the ground flashes with later strokes get a second foot some kilometres off, lit by the later strokes; and where the charging zone is deep and the rain hardest, a cell flashes twice as often.

## 5. How high, how far

| | |
|---|---|
| **Where it starts** | In the charged zone, some 4 to 8 km up‡, well inside the cloud. What is seen is the part below the cloud's base |
| **Length of a ground strike** | Some kilometres from start to ground‡; the visible part is the height of the cloud base, often 1 to 2 km |
| **Sideways** | A strike can come down kilometres from the rain; safety rules count anything within 10 km as near†. Flashes along a cloud deck have run 829 km† |
| **Into the ground** | Current spreads along the surface and through wet soil, roots and rock joints; a tube of glass in sand can run over a metre deep† |

## 6. Colour and brightness

- **The light itself** is like sunlight in its spread of colours†, strongest in the blue, and so bright that the eye sees white†.
- **The air changes it.** Haze, dust, rain and whatever else lies between absorb or scatter part of the white light†. Distant lightning looks red or orange for the reason a setting sun does†.
- **Close to the ground** the last few metres of a channel are often deep red or orange, and a channel going down a tree looks fiery orange† (reported by an observer; not a measurement).
- **Popular rules** such as "blue means hail, red means rain, yellow means dust, white means dry air" are repeated on many pages†. No measurement was found behind them today; they are not to be built in as causes. What is supported is the general rule: the colour is the air's doing, and dust does yellow it.
- **Photographs mislead:** the same bolt comes out blue, purple or orange by the film and exposure†.
- **Brightness.** A return stroke's channel shines many times brighter than the sun's surface for some tens of millionths of a second‡. By night one flash lights the land for kilometres; by day it is seen against the sky but lights nothing.

What follows for the engine, by its own rules: lightning is one white light, and its colour to the eye should come from the same air that reddens the sun (`air.wgsl`), by the distance it has come through. Then far storms are orange, near ones white-blue, and one in dust is yellow, with no table of colours.

## 7. What it does to weather and air

- **Nitrogen.** The heat joins nitrogen and oxygen of the air†. About 5 million tonnes of nitrogen a year, give or take 3†; a tenth or so of all that enters the air this way, and most of it in the high air of the tropics†. Rain brings it down as food for plants‡. Before any living thing could do this, lightning was a main source‡.
- **Ozone** forms from those gases in the high air†.
- **It does not make the storm.** Lightning follows from a storm's ice and updraught; a rise in flashes inside a cloud comes some minutes before the storm's downdraught strikes the ground†, and is used as a warning.

## 8. What it does to the ground

| Ground | What a strike leaves |
|---|---|
| **Sand** | A hollow tube of glass, roughly round, where the current went down†. Common where storms are many† |
| **Soil, clay** | Glassy lumps and tubes† |
| **Rock** | A thin glassy crust at the spot, usually no deeper than centimetres†; burnt-off growth†; marks of shock in the grains like those of a meteorite's fall† |
| **Peaks** | Struck again and again‡; rock split where water in its joints turns to steam‡ |

Small beside rivers and frost. Worth having as something found, not as a shaper of land.

## 9. What it does to living things

- **Trees.** In a forest of Panama one strike killed 3.5 trees outright and damaged 11.4 more†; counted over a year, 5 to 6 dead and over 20 damaged†. Lightning made up four tenths of the deaths of the largest trees there†. It takes the tallest. Across the tropics, land takes about 100 million strikes a year†, and forests with more strikes have fewer large trees and less wood standing†.
- **So lightning is a pressure on height**, of the kind the land lab reckons: a cost that grows with standing above one's neighbours. It is missing from the lab today.
- **Fire.** Any strike can start one, but flashes with continuing current do so most†. Dry storms, where the rain dries up before it lands, are the worst‡. Fire is the larger effect on vegetation by far, and belongs in the list of events with eruptions and falls.
- **Animals.** Most harm is not from a direct hit but from current running through the ground, which goes up one leg and down another†: so the long-legged and those standing together suffer. One flash has killed 21 people sheltering together†. Of people struck, one to three in ten die†.

## 10. Rare things

Asked by the owner on 25 December 2026: "what about rare phenomena like ball lightning".

| Thing | What is known | How sure | For the engine |
|---|---|---|---|
| **Ball lightning** | A glowing ball near the ground, 1 to 100 cm across, drifting at a few metres a second for 1 to 10 seconds†. Measured once: in 2012 in China a ball came up where a bolt struck, 0.9 km from the instruments†; it lasted 1.64 s†, drifted some 10 m sideways and rose 3 m†, began white-violet and went through orange to red†. Its light held silicon, iron and calcium, which the soil there holds too† | The best explanation is that a strike boils soil and the vapour burns in the air as a glowing ball†. One measurement fits it; it is not shown to be the cause of all that is called ball lightning† | Buildable from its cause without inventing anything: now and then, where a strong strike meets bare soil, a small ball that drifts with the wind, fades from white through orange to red within seconds, and takes its colour from the ground it came from. Rare by rule: only ground strikes, only on soil, only the strong |
| **Fire on points** (St Elmo's fire) | A steady blue-violet glow on masts, peaks, horns and treetops under a storm, where the field is strong enough to make the air conduct at a point‡ | Well understood‡ | A sign that a strike is near. Wants what stands highest: the height map |
| **Beaded lightning** | As a channel fades it breaks into a row of bright beads‡ | Seen and filmed‡; why is unsettled‡ | In the fading of the strong strikes |
| **Ribbon lightning** | Wind moves the channel sideways between strokes, so that the strokes lie beside each other‡ | Understood‡ | Follows by itself once later strokes are drawn displaced by the wind |
| **Crawlers** | Flashes that run along the underside of the anvil for tens of kilometres‡; the sheet-like giants of section 2 are these at their greatest | Understood | With the anvil |
| **Above the cloud** | Red sprites, blue jets† and wide rings, seen from far off or from above‡ | Filmed and measured‡ | From orbit and from mountains; late |
| **In a volcano's column** | See section 2 | | The volcanism line's |
| **Fire from the sky that is no lightning** | Lights seen before earthquakes are reported†; nothing was read on them today | Unsettled | Not to be built on |

The rule for rare things here as elsewhere: each is built only as far as its cause is known, and is rare because its conditions are rare, never by a dial.

## What this adds, in the order of the hierarchy

| # | What | Kind | Whose |
|---|---|---|---|
| 1 | **A storm flashes by the height of its cloud above freezing**, not by rain and warmth alone | Cause | Astronomical; needs the top of the weather |
| 2 | **Most flashes light the cloud from inside**; a ground strike is the lesser share, and comes later in a storm's life | Share | Astronomical |
| 3 | **The bolt starts in the cloud and ends at what stands highest** within the last tens of metres | Path | Astronomical for the bolt; planetary for what stands there |
| 4 | **Twigs in the first stroke only**; later strokes show the trunk; some flashes stay lit | Look | Astronomical |
| 5 | **One white light, coloured by the air it crosses** | Look | Astronomical; `air.wgsl` has the rule already |
| 6 | **Strength differs**: most strikes modest, a few ten times stronger, by a spread with a long tail† | Number | Astronomical |
| 7 | **Fire**, by dryness of what stands there and by the kind of flash | Event | Planetary, with the list of events |
| 8 | **Lightning takes the tallest trees**: a cost on height in the land lab | Pressure | Planetary |
| 9 | **Nitrogen from the sky** in rain, more where storms are many | Soil | Planetary; matters most before life fixes its own |
| 10 | **Glass in sand and on peaks** | Found thing | Planetary; late |

## Sources

- National Research Council, "The Earth's Electrical Environment" (1986), chapters on the physics of lightning and on nitrogen: https://books.nap.edu/read/898/chapter/3 ; https://books.nap.edu/read/898/chapter/21 ; https://books.nap.edu/read/898/chapter/48
- US National Weather Service, lightning science pages: https://www.weather.gov/safety/lightning-science-initiation-stepped-leader ; https://weather.gov/safety/lightning-science-negative-charged-flash ; https://www.weather.gov/safety/lightning-science-dart-leaders ; https://www.weather.gov/safety/lightning-fires ; NOAA: https://noaa.gov/node/10764 ; NSSL questions and answers: https://nssl.noaa.gov/education/svrwx101/lightning/faq
- Jiang and others, "Channel branching and zigzagging in negative cloud-to-ground lightning", Scientific Reports (2017): https://www.ncbi.nlm.nih.gov/pmc/articles/PMC5471227/
- On leaders that step, and branches that dim each other: https://par.nsf.gov/servlets/purl/10249792 ; https://par.nsf.gov/servlets/purl/10327125
- Rakov, on return-stroke currents: https://iee.usp.br/sites/default/files/biblioteca/producao/2013/Livros/Rakov.pdf ; extremes: https://www.vaisala.com/sites/default/files/documents/Extreme%20Values%20of%20Lightning%20Parameters_A.%20Smorgonskiy%20et%20al.pdf
- On charging by ice: https://repository.library.noaa.gov/view/noaa/31658/noaa_31658_DS1.pdf ; https://pmc.ncbi.nlm.nih.gov/articles/PMC6220346 ; https://ams.confex.com/ams/pdfpapers/105197.pdf ; Williams and others on flashes in cloud before strikes and downdraughts (1988): https://archive.ll.mit.edu/mission/aviation/publications/publication-files/ms-papers/Williams_1988_ICAE_MS-7958_WW-18698A.pdf ; ice and ground-strike rate: https://mdpi-res.com/d_attachment/remotesensing/remotesensing-17-02676/article_deploy/remotesensing-17-02676.pdf
- Schumann and Huntrieser, "The global lightning-induced nitrogen oxides source" (2007): https://acp.copernicus.org/articles/7/3823/2007/acp-7-3823-2007.pdf ; flash rates by cloud height, land and sea: https://acp.copernicus.org/articles/21/7053/2021/
- World Meteorological Organization, records of flashes: https://wmo.int/media/press-release/wmo-certifies-megaflash-lightning-record-usa ; https://wmo.int/media/press-release/wmo-certifies-two-megaflash-lightning-records
- On colour: https://stormhighway.com/what_color_is_lightning.php ; https://wxguys.ssec.wisc.edu/?p=1402 ; the popular rules, for example: https://www.theweatheroutlook.com/library/1459/lightning
- On several feet to a flash: Poelman and others (2021): https://nhess.copernicus.org/preprints/nhess-2021-12/nhess-2021-12.pdf ; https://nhess.copernicus.org/articles/21/1921/2021/nhess-21-1921-2021.pdf ; https://link.springer.com/10.1007/s00703-019-00702-8 ; distances between them: https://egusphere.copernicus.org/preprints/2024/egusphere-2024-18/egusphere-2024-18-manuscript-version2.pdf ; flash rate and updraught: https://ams.confex.com/ams/97Annual/webprogram/Manuscript/Paper305068/ams2017extendedabstract_stough_carey_schultz_cecil_final.pdf ; https://caps.ou.edu/reu/reu25/finalpapers/Adderley_FinalPaper.pdf
- On ball lightning: Cen, Yuan and Xue, "Observation of the Optical and Spectral Characteristics of Ball Lightning", Physical Review Letters (2014): https://fisherp.mit.edu/wp-content/uploads/2020/04/PhysRevLett.112.035001.pdf ; https://physics.aps.org/articles/v7/5 ; https://physicsworld.com/a/burning-soil-fuels-ball-lightning/ ; https://www.pbs.org/wgbh/nova/article/great-balls-of-fire
- On glass and rock: https://pmc.ncbi.nlm.nih.gov/articles/PMC4964350 ; https://www.nature.com/articles/s41598-021-01559-x ; https://eos.org/research-spotlights/lightning-strikes-may-leave-traces-like-those-of-meteorites ; https://nautil.us/?p=236060 ; positive strokes' current: https://pmc.ncbi.nlm.nih.gov/articles/PMC10356921/
- Yanoviak and others, "Lightning is a major cause of large tree mortality in a lowland Neotropical forest" (2020): https://repository.si.edu/handle/10088/99171 ; Gora and others, across the tropics (2020): https://agris.fao.org/search/es/records/65de567e0f3e94b9e5cdbd5e ; https://stri.si.edu/node/24043
- On harm to people: https://EN.wikipedia.com/wiki/Lightning_strike ; https://wmo.int/node/31223
