# The deep: how water makes a net of caves

26 December 2026. The owner on the first version: "these too linear. look into
the math behind formation of caves, the fundamentals that cause it. refer to
data on cave layouts." And before: "the deeper into the earth you go the more
magical it gets, though other worldly laws like physics and erosion continue
to apply naturally." Built in `delve.rs`, `caves.rs`, `cavewater.rs`,
`warmth.rs`; seen with the cave monitor.

## 1. What decides the shape

| What is known | How it is used |
|---|---|
| **Water through a crack grows with the cube of its width.** Twice as wide lets eight times as much through, which eats more, which widens it (Dreybrodt, Gabrovšek). A few cracks win and the rest stay hair-thin. | Each crack of the rock has a width by chance, few of them wide (a lognormal lot). A way that has once been used costs less for the next water. |
| **Many inlets, few outlets, give branches** like a river's, joining downward. Floods that press into the rock around, or sour water that rises, give **mazes** with loops (Palmer 1991, 2007). | Each age sends water from many sinks to one level of springs. Floods then force loops between neighbours that lie close but far apart by way. |
| **Above the water table water falls; in it, it goes flat** to the spring (Paris and others 2021; KarstNSim 2024). | Down costs almost nothing above the table; level costs least within it. Hence wells above and long galleries below. |
| **The table sinks** as the valley outside is cut. Old galleries are left dry, storey over storey. | Several ages, each with its own level. The oldest storeys are dry; the lowest has the lakes. |
| Walls retreat by **0.01 to 0.1 cm a year** at the most; a cave one can walk in takes 10,000 to 100,000 years (Palmer 1991). | The cause and age set how much rock is gone. |
| **Width grows with the root of the water** that runs. | Trunk ways wide, side ways narrow. |
| Real caves measured as networks: most junctions of three ways, short loops few, fractal dimension of their hollows about 2.8 at small sizes (Collon and others 2017; Jouves and others 2017; Curl 1986). | What the pictures of `delve` are held against. |

**The way it is worked out.** A lattice of possible cracks fills the block of
rock (34 m by 34 m by 22 m, each point moved by chance along the joints and
beds). From the spring, once, the cheapest way from everywhere is found
(Dijkstra backwards); each sink follows it down. Used ways get cheaper and the
next age begins. So the net is nobody's drawing: it is where water would go.

The deepest found so far: **2,341 m** down and some 60 km of ways. The
deepest of the Earth is Veryovkina, 2,209 m.

## 2. How warm

- Rock warms by about **25 degrees a kilometre**: less in the old hearts of
  continents, more in young belts, up to hundreds by a volcano. It holds
  everywhere, by `Planet::warmth_below`, not only in caves.
- **Running water carries the heat off.** That is why Krubera is 4 to 7
  degrees at 2 km. Falling, it warms by its own fall: 2.3 degrees a km.
- So a deep cave is **cold where water runs and hot where it does not.** A
  side room without water at 1,600 m is at 45 degrees: nobody stays.
- **Naica:** gypsum beams up to 11 m grew in still water at 54 to 58 degrees
  over about a million years, just under the 58 at which one sulphate turns
  into the other. So beams grow great only in rock of that warmth.

## 3. Floods

- What falls outside comes in after hours. In Covadura more than 150 mm in
  two hours came through 5 to 6 hours later.
- In a well the water stands up: in Krubera it has been found 228 m over its
  ordinary level.
- By `Cave::floods`: how high it rises goes with the rain, with how much land
  drains in, and with how narrow the way out is. The monitor draws the height
  for any rain, and which rooms stay dry.

## 4. Lakes that no rain above feeds

- **They exist.** Dragon's Breath in Namibia: about two hectares, 100 m under
  the Kalahari, a window into the ground water of a wide land. It hardly
  answers to a storm.
- Lakes beside a river in Bohemia, 40 to 190 m from it, only rise and fall a
  little with its floods; the river's water does not come in.
- **It hardly dries up.** Cave air is all but full of water. In Kartchner some
  8 mm a year come in and about half of that goes off as vapour; if the air
  went from 99.4 to 98.7 parts of a hundred, twice as much would go.
- **Drip and cloud:** warm wet air rises from the lake, meets a colder roof
  and falls as drops. True cloud needs a hall high enough, or two airs that
  mix: Son Doong has its own clouds in summer, Cloud Ladder Hall in China
  hangs in fog.
- **So: people can live there**, over the greatest flood, by a lake of the
  wide ground water, near moving air. Derinkuyu held perhaps 20,000, with
  wells to the ground water and shafts for air. `Cave::homes` finds such
  rooms and tells why.

## 5. Light, from the owner's fifteen pictures

Measured, not guessed: half of each picture is darker than 17 to 20 parts of a
hundred, a tenth is under 10. The lightest tenth is a **band at mid height,
far off, behind the scene**. 60 to 100% of the colour is blue to cyan, some
violet; one picture sets orange fungi against it.

So `deep_air`: the haze is lit low and far, dark under the roof, and what is
near stands before it. Its hue drifts from teal through blue to violet over
hundreds of metres. It begins at 70 m down and is whole at 900.
**This light is the world's own magic, not science.** Nothing on Earth lives
by its glow underground except to hunt (glowworms, 487 nm). Everything else
down here keeps to law.

## 6. The world above goes

From 70 m of rock on, the ground above is let go, as if one rose from it, and
is asked for again on the way up. The owner: caves "start to act as a loading
screen for that world, while loading out the world above".

## 7. Rooms

What a room looks like is its history (`chamber.rs`): eaten out of beds that
yield unequally; opened upward along cracks; let down bed by bed once no water
bore the roof; its rubble under it, two fifths larger than it was as rock;
cut through again by its stream. Passages do the same on a small scale.

## 8. Not done

- No clouds or rain in halls; no breathing mouths, cold traps, heavy gas.
- No sinking rivers, no springs as second mouths.
- A flood stands as one sheet; it does not rush.

Done since: floods rise and fall by the rain of the last days, frost and thaw
(`lingers::underground`, `Cave::floods`); one swims in lakes and floods; roofs
have fallen in near the surface.

## Sources

Palmer, *Origin and morphology of limestone caves* (1991) and *Cave Geology*
(2007). Dreybrodt, Gabrovšek and Romanov, *Processes of Speleogenesis* (2005).
Paris and others, *Synthesizing Geologically Coherent Cave Networks* (2021).
Gouy and others, *KarstNSim* (2024). Collon and others, *Statistical metrics
for the characterization of karst network geometry and topology* (2017).
Jouves and others (2017). Curl, *Fractal dimensions and geometries of caves*
(1986). García-Ruiz and others, *Formation of natural gypsum megacrystals in
Naica* (2007). Van Driessche and others, *Ultraslow growth rates of giant
gypsum crystals* (2011).
