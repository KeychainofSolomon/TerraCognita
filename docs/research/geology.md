# Research: land and sea floor

What shapes a planet's surface, and the rule it gives the generator. A starting point for Phase 2, not a finished design. Quick survey, 22 December 2026; read the papers in full before implementing them.

## Main conclusion

Land and sea floor come from the **same** cause: moving plates. Generating plates once gives mountains, trenches, volcanoes, ridges and ocean depth together. The sea floor is therefore part of Phase 2, not an extra.

## At the edges of plates

| Meeting | On land | In the sea |
|---|---|---|
| Moving apart | Rift valley, volcanoes | Mid-ocean ridge; new sea floor forms here |
| Ocean floor sliding under a continent | Coastal mountain range with volcanoes | Deep trench along the coast |
| Ocean floor under ocean floor | | Trench and an arc of volcanic islands |
| Continent against continent | Broad, very high range and plateau | |
| Sliding past each other | Long straight valleys, few volcanoes | Fracture zones across the ridges |
| Hot spot under a moving plate | Volcanic field | Chain of islands, ageing into drowned seamounts |

## Sea floor

| Zone | Typical depth | Rule |
|---|---|---|
| Continental shelf | 0 to 200 m | Flooded edge of the continent. Wide on quiet coasts, narrow beside trenches |
| Continental slope | 200 m to about 3,000 m | Steep; cut by canyons, often off large river mouths, with fans of sediment below |
| Abyssal plain | 3,000 to 6,000 m | Old floor buried in sediment. Flatter than any land |
| Mid-ocean ridge | about 2,400 m | Longest mountain chain on the planet. Rough, little sediment |
| Trench | up to about 11,000 m | Narrow, only where floor slides under another plate |
| Seamounts | rise from the plain | Volcanoes. Flat-topped if they once reached the surface |

**Depth from age.** Sea floor cools and sinks as it moves away from the ridge where it formed. Depth grows with the square root of age, then levels off for old floor. A common approximation, to be checked against a source before use: `depth = 2500 m + 350 m x sqrt(age in million years)` for young floor. This one rule produces ridges, slopes and basins without inventing them separately.

## Land

- **Uplift against rivers.** Plates push rock up, rivers cut it down. The *stream power* rule says a river cuts faster with more water and a steeper slope: `cutting = K x area^m x slope^n`. `K` depends on rock hardness and climate.
- **Consequence.** Branching valleys, sharp ridges and mountain heights follow from uplift, rock and rain. This replaces our present mountain noise.
- **Floating crust.** Thick, light crust stands high. When erosion removes rock, the land rises a little in reply.
- **Rock layers show.** Hard layers form cliffs and ledges, soft ones form slopes. Limestone dissolves into caves and sinkholes. Granite rounds into domes. Lava cools into columns.
- **Ice** widens valleys into a U shape and leaves fjords where they meet the sea.
- **Deposits.** What rivers remove must arrive somewhere: fans, floodplains, deltas, the sea floor.

## Papers to build on

| Paper | Use |
|---|---|
| Cortial et al. 2019, [Procedural Tectonic Planets](https://diglib.eg.org/handle/10.1111/cgf13614) | Plates, ridges, ranges and island arcs for a whole planet, without heavy physics. First candidate for the world atlas |
| Cortial et al. 2020, Real-time hyper-amplification of planets | Adds rivers and fine landforms to a coarse planet while exploring it. The same two-tier idea as ours |
| Cordonnier et al. 2016, [Large Scale Terrain Generation from Tectonic Uplift and Fluvial Erosion](https://www.cs.purdue.edu/homes/bbenes/papers/Cordonier16CGF.pdf) | Mountains from uplift and rivers |
| Whipple and Tucker 1999, [Stream-power river incision](https://planetarygeoscience.uchicago.edu/doc/Whipple_and_Tucker_1999.pdf) | The science behind the rule |

Plates, sea floor and large rivers are connected across the whole planet, so all of this belongs in the world atlas, computed once per world.

## Oceans as places

The ocean is a landscape under water, not a surface. To plan for:

| Feature | Phase |
|---|---|
| Real sea floor: shelves, canyons, plains, ridges, trenches, seamounts | 2 |
| Water temperature, currents, and how far light reaches | 3 |
| Kelp forests, reefs, seagrass, and life at volcanic vents | 4 |
| Diving: underwater light, murk and colour; the surface seen from below | 6 |

## Other sources

[Open textbook: sea-floor topography](https://opentextbc.ca/physicalgeology2ed/chapter/18-1-the-topography-of-the-sea-floor/), [CIA World Factbook: bathymetry](https://cia.gov/the-world-factbook/about/archives/2023/field/bathymetry), [NOAA: ocean floor features](https://www.noaa.gov/ocean-floor-features-resource-collection), [Seafloor depth versus age](https://www.wikipedia.org/wiki/Seafloor_depth_versus_age)
