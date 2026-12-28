# Research: steep rock. Ledges, paths up a wall, rock that reaches out, walls built by moss

28 December 2026, branch `boulders`. Asked by the owner with fourteen pictures: "some formations that should be able to form in steep areas to keep them from feeling flat", "these boulders and such can be larger", "so long as they answer to gravity", "some ridges can extend quite far out, we need good variety. rarely rock formations could form natural paths up a sheer cliff to the top", "use all component pieces", "especially keeping in mind erosion and gravity factors".

What was looked up is named at the end. The places are recognised by eye, not from a caption: they may be wrong. What the engine takes from them is the cause, not the place.

## What is in the pictures, and what makes it

| Picture | Rock | Climate and growth | Pieces | What makes them |
|---|---|---|---|---|
| Path under a wall (taken for the Vikos gorge, Greece) | Limestone in thin and thick beds, dolomite far down; a gorge some 1,000 m deep | Mountain country by the Mediterranean, wet winters; broad-leaved wood on every ledge, ivy hanging over the edge | Level ledge with a roof; overhangs in steps; orange where rock broke off lately, grey where it is old; trees out of cracks; fans of rubble | A thin soft bed falls back between two hard ones. Its roof breaks off when it reaches too far |
| Path in a dark gorge (taken for the Cares, Spain) | Pale massive limestone, folded, on end in places | Wet, by the ocean; beech and oak below, bare above | A leaning wall as roof over the way; rubble on the way; ribs between gullies. (The real path was cut by people beside a canal) | A river cuts faster than the walls fall back |
| Mouth of a stream cave (taken for Cave Stream, New Zealand) | Young soft limestone with shells in it | Dry grass and scrub in a basin between mountains, cold melt water | Round passage, scooped walls, polished shelves with pools, black stones, green only as far as light reaches | The stream left its bed, took a joint through the rock and widened it. Scoops: the faster the water, the smaller |
| Fall in a great shaft (a pit in layered limestone, likely the south-east of the USA) | Limestone in level beds under a cap of sandstone | A damp cave, the same warmth all year | Upright shaft in a corner of two joints; fall that turns to threads; blocks from the roof; domes in the ceiling | Water that runs off the cap sinks at its edge and eats straight down |
| Lakes with many falls (Plitvice, Croatia; two pictures) | Tufa: lime laid down by the water itself, on limestone and dolomite | Mild summers, snow in winter; beech wood with spruce; moss in the falling water | Barriers across a valley with a lake behind each; dozens of thin falls side by side; curtains of moss; hollows behind them; green-blue water | Hard water loses its gas where it splashes, and lime settles on moss, about 1 cm a year. The wall grows upwards and outwards |
| A slot fall in a table land (taken for North Clear Creek, Colorado) | Welded volcanic ash, 27 million years old | High and cold, dry; low scrub on top, single spruces | Flat top, sheer walls in upright pillars; the fall in a corner cut back into the edge; green fans at the foot | Ash that welded as it cooled cracks upright. The stream eats back along those cracks |
| Falls one walks behind (Seljalandsfoss, Iceland; two pictures) | Hard lava over softer ash and rubble | Cool, wet, windy; grass and moss | Free curtain, a hollow behind it as high as the fall, a round pool, moss to the reach of the spray | An old sea cliff. Spray and frost eat the soft bed under the hard one |
| Stream over blocks under a wet wall (taken for the fjord land of New Zealand) | Hard dark rock, cut by ice | Very wet | Water in steps between blocks; long thin falls down high walls, cloud on the ridge | Ice left the valleys steep; side valleys end high up |

## The rules, and what holds them back

1. **How far rock reaches out.** A bed held at one end breaks where its own weight pulls its upper side apart. It holds to a length that goes with the root of thickness times strength over pull. By the engine's own numbers (`steady::lip`): a hard bed 2 m thick bears itself, wet, in a storm, with someone standing at its end and half as much to spare, for some 3 m; one 6 m thick for some 6 m. On a moon with a sixth of the pull: about two and a half times as far. Real tongues of rock of 10 m exist and are rare: they are the sound ones among many that broke.
2. **What breaks off lies below.** So under a wall with tongues there are blocks as thick as the beds.
3. **A ledge follows a bed.** Beds lie nearly level away from mountains, so most ledges lead along a wall and not up it.
4. **A way up needs something that slants:** an old slip through the rock, a tilted bed, or a gully filled with blocks. That is why it is rare.
5. **On a steep slope soil goes first.** From some 25 degrees on harder rock looks out, from some 35 it stands out as shoulders and prows with gullies between.

## What is built

| Piece | Where | How |
|---|---|---|
| Shoulders and prows on hillsides, up to some 20 m high and 48 m long, alone or as steps | `outcrops/tall.rs`, `Tall::Shoulder` | Up to nine places in each square of 420 m, by the slope and how bare the country is. Cut along the country's cracks as every outcrop is |
| Tongues of rock out over the hill | `outcrops/tall.rs`, `tongue` | As far as `steady::reaches` lets the bed |
| Blocks as large as a house on such slopes | `outcrops.rs` | Up to some 6.5 m, small ones most often |
| Ledges along a cliff, with roof and floor | `walls/ledges.rs` | About every second wall of layered rock |
| Ways up a cliff | the same | One wall in fourteen of 312 that were asked. Four were walked by a test from foot to top after the weather had been at them: 226 of 226 places open |
| Hard beds that reach out of a cliff | the same | 102 on those 312 walls, the longest 5.8 m |

All of it is laid into the rock before wear and weight are reckoned; what cannot bear itself falls.

## Not built yet

- Tufa: falls that build themselves up. Needs: lime in the water (limestone upstream), a warm enough stream, moss. Then a barrier, a lake behind it, many thin falls.
- The hollow behind a fall, to walk through. The ground under a river is a mesh without an inside; it needs a piece of cliff there (`walls.rs` keeps clear of water today).
- Trees and ivy on ledges; fresh orange breaks beside old grey rock.
- In caves: round scooped passages, shafts with falls.
- Welded ash as a rock of its own. (Upright pillars in the ground there are now: `joints.rs`.)
- Moss as far as spray reaches.

The shapes themselves are read in `walls-read.md`.

## Sources

- Vikos: en.wikipedia.org/wiki/Vikos_Gorge; the geopark's own pages, vikosaoosgeopark.com
- Cares: caving.materials.ox.ac.uk (proceedings 11); en.wikipedia.org/wiki/Picos_de_Europa
- Cave Stream: doc.govt.nz, Cave Stream Scenic Reserve
- Plitvice: np-plitvicka-jezera.hr, on tufa
- North Clear Creek: en.wikipedia.org/wiki/North_Clear_Creek_Falls
- Shafts: nps.gov, Mammoth Cave (vertical shafts at the edge of the sandstone cap)
- Overhangs as beams: Siman-Tov, Katz and Matmon, on boulders below an overhanging cliff
- Iceland and the fjord land: from general knowledge, not looked up
