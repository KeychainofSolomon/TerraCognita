# Research: what falls from the sky

Looked up on 25 December 2026, after the owner gave a window this one task: "simulate a real meteor shower/fall. also asteroids. comets. that's all you do. document them, and their impact on the terrain. research frequency, the physics, what happens when they enter the atmosphere, how they travel. how they look. impact and how they wire into our geological systems within the world."

This page is the research. The plan that follows from it is `docs/falls.md`. It builds on section 3 of `landforms-and-deep-time.md` (the shapes of craters and how they wear) and does not repeat it.

**Its footing.** Every number is marked:

- † read on the day in the source named at the end;
- ‡ from general knowledge, not checked on the day;
- ∑ reckoned here from a formula that is named.

What is not checked is listed again at the end. Earth's numbers are given because they are the ones measured; in the engine each is a setting or follows from the world (rule 5).

## In short

1. **One body, one row.** Everything that falls, from a grain of dust to a mountain, is the same thing with other numbers: what it is made of, how wide, how fast, at what slant, from which direction, when. What happens to it follows from those numbers, the world's air and the world's pull. Nothing needs a special case.
2. **Size decides the fate, in four steps**∑: a grain is a streak of light and is gone; a boulder breaks, flares and drops a few cold stones; a house to a tower bursts in the air and flattens what is under it; a hill and upward reaches the ground and digs a crater twenty times its own width.
3. **It is rare in the measure it is great.** Each step of ten in width is some hundreds to a thousand times rarer. A watcher sees streaks every night, a fireball every few nights, a stone on the ground once in a lifetime, a crater never. So the engine must hold both: a sky that is busy every night by formula, and great falls that are a matter of the Ages.
4. **A comet and a shower of meteors are one thing.** A shower is the world passing through the dust a comet left along its path. Same date every year, same point of the sky, same speed.
5. **This world has a source Earth has not:** its belt of rubble. What is worked loose from it meets the air at 11 km/s, as slowly as anything can, mostly at a shallow slant, mostly near the equator and flying east. That is this world's own kind of fireball. Reckoned with the world's own moons in section 10: of rubble that leaves the belt, about one piece in sixty reaches the world.
6. **A crater is a stamp; what follows is a pulse.** The hole is a formula for a shape, put down at a date and worn by the same rivers as everything else. The dark, the cold, the layer and the dying are the four fading effects `landforms-and-deep-time.md` already names.

## 1. What is out there, and how it travels

| Body | What it is | Made of | How heavy for its size |
|---|---|---|---|
| **Dust** | Grains shed by comets and ground off asteroids, under a millimetre | Stone, soot, ice long gone | |
| **Meteoroid** | A grain to a boulder, before it meets air | As below | |
| **Asteroid** | Rock left over from the building of the planets, from a boulder to hundreds of kilometres | Stone for the most part; one in about twenty of those that fall is iron‡ | Stone 2,000 to 3,000 kg/m³, iron about 8,000† |
| **Comet** | A dirty ball of ice from the cold outer reaches | Ices with dust and dark tar | 500 to 1,500†; about 600 as a middle value† |

**The names of the light and the stone.** The body in space is a meteoroid; the streak of light it makes is a meteor; what lands is a meteorite†. A meteor brighter than the brightest planet is a fireball; one that ends in a burst is a bolide†.

**How they travel.** Everything out there circles the sun on an oval, by the same law that `gravity::orbit` already holds. A body's path is five numbers; where it is on a date follows from them by formula, without stepping. Three things move bodies onto paths that cross a world's:

- **A slow drift.** Sunlight warms a turning rock, and the warm side glows the heat away later in its day; that is a faint push which, over millions of years, walks small asteroids inward or outward‡.
- **Gaps.** Where a rock's year stands in a simple step with the year of a giant planet, the giant's tug adds up at every round and stretches the rock's path until it crosses the inner worlds‡. The drift feeds the gaps; the gaps throw.
- **A passing pull.** The far cloud of comets is stirred by passing stars, and a comet falls sunward on a path millions of years long†.

**Where comets come from.** Those with a year under 200 years come from a belt beyond the outermost planet; those with longer years from a round cloud reaching to about 100,000 times Earth's distance from the sun, and one round can take 30 million years†.

**How fast they arrive.** Between 11 and 72 km/s at Earth†. Both ends follow from the world and are not settings:

- the least is the speed of a fall from far away onto the world: its escape speed, 11.2 km/s for Earth∑;
- the most is a body on the fastest path the sun allows, met head on: the world's own speed round the sun times (1 + √2), 72 km/s for Earth∑.

Typical: 17 km/s for asteroids, 51 km/s for comets†. A world moves at about 30 km/s, so what it overtakes or what catches it up from behind arrives slowly, and what it runs into arrives fast†.

**The slant.** A body may come at any angle. The likeliest is 45 degrees from the ground†; straight down and grazing are both rare.

### This world's third source: the belt

The belt of rubble lies along the green moon's path, 210,000 km out. What it is, where its rubble can stay, and what becomes of rubble that leaves it, is reckoned with this world's own moons in section 10. In short: what falls from it meets the air at 10.8 to 11.1 km/s, just under the slowest that anything from outside can arrive; mostly at 6 to 35 degrees, where a fall from the sun's realm is likeliest at 45; mostly within 20 degrees of the equator; mostly flying east. A rock at 10 degrees crosses 60 km of height in about 350 km of path and takes half a minute to do it; one at 45 degrees takes 8 seconds∑ (flat ground assumed).

## 2. How often

### By size, on the whole of Earth

Two rules, both for the whole planet. For small bodies, counted by satellites that watch for bursts in the air: so many a year of at least a given energy = 3.7 × (energy in kilotons)^−0.90 (Brown and others 2002; the paper is confirmed†, its two numbers are from memory‡). For large ones: years between = 109 × (energy in megatons)^0.78 (Collins and others 2005; read from a garbled copy, where the 109 could not be told from 10⁹; 109 is what gives the paper's own examples‡). Reckoned for stone at 17 km/s∑:

| Width | Energy (megatons) | One every (small-body rule) | One every (large-body rule) | What it is like |
|---|---|---|---|---|
| 1 m | 0.00005 | a week | 19 days | A fireball brighter than the full moon; a few stones |
| 4 m | 0.003 | 10 months | 1.3 years | |
| 10 m | 0.05 | 10 years | 11 years | |
| 20 m | 0.4 | 64 years | 57 years | Chelyabinsk, 2013 |
| 50 m | 7 | 760 years | 490 years | Tunguska, 1908 |
| 140 m | 150 | 12,000 years | 5,400 years | Reaches the ground |
| 300 m | 1,500 | | 32,000 years | A crater 5 km wide |
| 1 km | 54,000 | | 540,000 years | A crater 14 km wide; the whole world feels it |
| 10 km | 54 million | | 120 million years | The end of an age |

Read elsewhere, for comparison: a body like Chelyabinsk every 10 to 100 years†; Tunguska every 200 to 300 years by an older count†, or every 500†; over 140 m about every 25,000 to 30,000 years†; over 1 km every 500,000 to 700,000 years†; about 10 km every hundred million†. The two rules disagree by a factor of two to four above 100 m. That is how well this is known.

On land alone: a crater of 1 km every 50,000 years, one of half a kilometre every 20,000†. Seven tenths of everything falls in the sea.

### The small things, which are nearly all of it

| What | How much |
|---|---|
| Dust that reaches the ground | 5,200 tonnes a year†, as grains of a few hundredths to a few tenths of a millimetre |
| Larger stones that reach the ground | Under 10 tonnes a year† |
| Fireballs (brighter than the brightest planet) | Several thousand a day over the whole world† |
| Falls that leave stones | 10 to 50 a day over the whole world; 2 to 12 where someone could find them† |
| On one square kilometre | One fall of stones in 50,000 years† |
| Each step brighter | About a third as common† |

### For one watcher, on a clear dark night with no shower

| Time | Meteors an hour |
|---|---|
| Evening, in the poor season | 2 to 4† |
| Morning, in the poor season | 4 to 8† |
| Evening, in the rich season | 4 to 8† |
| Morning, in the rich season | 8 to 16† |

**Why mornings are richer:** by morning the watcher stands on the side of the world that faces the way it travels, and runs into what the evening side only lets catch up. Two to three times as many, and faster†. In the engine this is one number: how squarely the watcher's sky faces the world's direction of travel.

One fireball as bright as the brightest planet in 20 hours of watching; one much brighter in 200†. Reckoned from the day's count over a circle of 400 km: about five a day over one spot, half of them by day and unseen∑, which agrees.

### Through the Ages

- **The beginning was far heavier.** What was left from the building of the planets fell for the first several hundred million years (stage 2 of `landforms-and-deep-time.md`). How long and whether in one late burst is argued‡.
- **It has not been even since.** Craters on Earth's moon wider than 10 km and younger than a thousand million years show that the rate rose by a factor of 2.6 about 290 million years ago†, most likely because a large asteroid broke up and fed the inner worlds for a long time after‡.
- So the rate is a curve over the Ages with a steep beginning and a few steps, not one number. A break-up in the asteroid belt is a dated event like any other, and a world may have its own.
- **This world:** the moon's break 250 million years ago filled the sky near the world with rubble. For some millions of years after, falls from the belt must have outnumbered all others by far. That is a pulse on the curve, and it thins as the belt thins.

## 3. Showers

A comet sheds dust at every pass of the sun. The dust keeps to the comet's path, thick near the comet and thin elsewhere†. When the world crosses that path it meets the dust: on the same days every year, since the crossing is a place on the world's own path†.

- **The radiant.** The grains move side by side. Seen from the ground their streaks seem to spread from one point, as rails seem to meet far off†. The point is where the stream comes from; it rises and sets like a star, and the higher it stands the more meteors are seen†.
- **How it swells and fades.** It rises, peaks and falls away. Some peak within hours, some last several nights†.
- **Speed is the shower's own**: 35 km/s for one great shower of Earth, 59 for another, 72 for the fastest, under 11 for the slowest†.

| Shower of Earth | At best, an hour, under a perfect sky | Seen in truth: town / edge of town / dark country | Speed | From |
|---|---|---|---|---|
| Perseids | 100† | 10 / 20 / 50† | 59 km/s† | A comet† |
| Geminids | 120† | 20 / 50 / 75† | 35 km/s† | An asteroid, or a comet gone quiet† |
| Quadrantids | 120† | 5 / 10 / 25† | | |
| Leonids | 20† | 3 / 5 / 10† | 72 km/s† | A comet‡ |
| Taurids | 5† | 1 / 2 / 3† | | A comet‡ |

Even a great shower is one or two meteors a minute†. A lesser one gives 1 to 5 an hour†.

**Storms.** When the world crosses a young, thick strand of dust: 13,000 an hour in 1885; about 40 a second for an hour in 1966†. One comet gives a storm about every 33 years, as often as it returns†. A storm is a night to remember for a lifetime; it is not weather.

**For the engine.** A shower needs no table of its own. It is a comet's path that passes close to the world's path. From the two paths follow the date, the radiant, the speed and (from how lately the comet passed) the strength. A world's calendar of showers is then a fact about its comets.

## 4. Comets in the sky

- **The body** is a few kilometres across, seldom over 16†, dark as soot‡. It cannot be seen itself.
- **The head.** As it nears the sun its ice turns to gas and carries dust off: a cloud round the body that can be 15 times as wide as Earth†. This begins at about three times Earth's distance from the sun‡.
- **Two tails**†. One of gas, straight, thin, bluish, pointing exactly away from the sun, driven by the sun's wind. One of dust, broad, pale yellow-white, curving back along the path the comet has come. Tails reach millions of kilometres, at times more than Earth's distance from the sun†.
- **So a tail does not trail behind like smoke.** It points away from the sun. A comet leaving the sun flies tail first.
- **When it is seen.** Near the sun, so low in the west after dusk or low in the east before dawn, for some weeks, moving a little against the stars from night to night‡. It does not streak. To the eye it stands still.
- **How bright** goes steeply with nearness to the sun, about as the fourth power, and with the square of nearness to the watcher‡.
- **How often.** A comet plain to the naked eye every few years; a great one, with a tail across a good part of the sky, about once in ten‡.
- **Ends.** Each pass costs it some metres of its skin‡. Some break into a string of pieces; some fall into the sun; some go dark and are then asteroids to look at‡.

A comet that hits is like an asteroid that is lighter, weaker and three times as fast: for its weight nine times the energy, for its size about twice (it is a fifth as heavy), and it bursts higher∑.

## 5. Meeting the air

### What is seen

| | |
|---|---|
| **Where the light is** | Between about 120 and 80 km up; fast ones begin higher, slow bright ones reach lower† |
| **What glows** | The air squeezed hot ahead of the body, and the body's own stone boiled off and torn away‡. Not friction |
| **The streak** | Under a metre wide and tens of kilometres long† |
| **What makes it** | A grain of sand to a pebble, most under 1 to 2 grams† |
| **How long** | Under a second for most; some seconds for a fireball‡; tens of seconds for a grazer∑ |
| **Colour from the body** | Yellow from sodium, green from nickel, blue-white from magnesium; iron shows too† |
| **Colour from speed** | Slow and faint tends to red and orange, fast to blue† |
| **A glowing train** | Left above 80 km, mostly by fast ones; lasts seconds, seldom minutes† |
| **A trail of smoke** | Left below 80 km; dark dust, seen by day, twisted by the winds up there within minutes† |
| **Flares** | Sudden brightenings: each is a breaking† |
| **Seen by day** | Only if far brighter than the brightest planet† |

### What is heard

Nothing at first: the light is 80 km away and more. A boom, or a string of them, 1.5 to 4 minutes later, and only from a fireball that reached below about 50 km†. Some hear a hiss or crackle at the very moment of the light; it is reported often and not explained for certain†. (Sound is low on the owner's list; this is noted for when its time comes.)

### What happens to the body

1. **It slows** by the air it must push aside. A body is stopped when it has pushed aside about its own weight in air. So a grain stops high in thin air, and a mountain does not notice the air at all.
2. **It breaks** when the press of the air on its face (the air's thickness times the speed squared) exceeds its strength†. Stones from space are far weaker than the pieces found on the ground: 0.1 to 1 MPa at the first breaking, 1 to 10 at the last, where a sound stone bears 30 or more†. They are cracked through. The one fall measured best broke mostly at 1 to 5 MPa†. A rule for strength from heaviness: ten to the power of (2.107 + 0.0624 × √(kg/m³)) pascals; 0.3 MPa for stone†.
3. **Broken, it spreads** sideways like a thrown handful of gravel, which makes it wider, which slows it harder, which spreads it faster. When it is about seven times its first width, all its remaining energy goes into the air at once†. That is an airburst.
4. **Or it reaches the ground** first, if it is large or strong enough.

### The four fates

Reckoned by stepping the three rules above through Earth's air, and tried against what happened∑:

| Tried against | Reckoned | In truth |
|---|---|---|
| Chelyabinsk: stone, 19 m, 19 km/s, 18 degrees | Bursts at 34 km with half a megaton | Burst at 29.7 km†, about 500 kilotons† |
| Tunguska: stone, 55 m, 15 km/s | Bursts at 10 km with 7 megatons | Burst at 5 to 10 km‡ with about 10 megatons†; forest laid flat over some 2,000 km²‡, no crater |
| Meteor Crater: iron, 45 m, 12.8 km/s | Hits at 8.8 km/s; crater 1.21 km | 1.2 km† |
| The fall that ended Earth's great reptiles: 10 km as mostly given†, to 14 km; 20 km/s | Crater 120 km for 10 km, 160 km for 14 | About 180 km†. The rule gives too little here, or the body was larger than mostly given |

| Fate | Stone, at usual speed and slant | What is seen and left |
|---|---|---|
| **Streak** | Up to about a hand's width | Light only. The dust settles over years |
| **Fireball with stones** | A hand to some metres | Flares, a trail of smoke, booms. The light stops at 15 to 20 km, when it has slowed to 2 to 4 km/s†. From there the pieces fall unseen, at 0.1 to 0.2 km/s by the end†, and land barely warm†, strewn over an oval some kilometres long with the largest pieces furthest along‡. Pits of a hand to a stride |
| **Airburst** | Some metres to about 100 m | A light brighter than the sun; then, a minute or more later, the blow: windows at 20 m; a forest thrown down outward from the middle at 50 m, with trees left standing but stripped right under the burst‡ |
| **Crater** | From 100 to 150 m | Section 6 |

**What shifts the steps:**

- **Iron** is strong and heavy. A piece of 5 m still bursts, but only 10 km up; one of 45 m makes a crater∑.
- **Comets** are weak and fast. One of 100 m bursts at 12 km; one of a kilometre reaches the ground∑.
- **Shallow and slow** (the belt's falls) break later and lower their stones more gently: a third of a metre is already slowed whole at 40 km; 60 m bursts at 29 km; even 300 m, coming in at 10 degrees, bursts 3 km up and digs nothing∑.
- **The air.** Thin air or none: everything reaches the ground at full speed, every grain digs a pit, and there are no meteors at all. That is the follower moon. Thick air: nothing small arrives, and a world has no small craters (Venus, in `landforms-and-deep-time.md`). How high the air reaches follows from the pull (`Pull::reach`), so this needs no setting.
- **The pull** sets the least speed and the size of the hole.

## 6. Meeting the ground

### The hole

Three stages, over in seconds to minutes‡. The body stops within about its own length and turns to vapour with as much rock again. A bowl opens, far wider than the body: the passing hole. Then the pull closes in: the walls slide down, and in a large one the floor springs back up into a hill or a ring.

The passing hole's width, in metres†:

    1.161 × (body's heaviness / ground's heaviness)^⅓ × width^0.78 × speed^0.44 × pull^−0.22 × sin(slant)^⅓

- **A bowl** ends 1.25 times as wide as the passing hole†, about a fifth as deep as wide, with a raised rim.
- **A complex crater** ends 1.17 × (passing width)^1.13 ÷ (turning width)^0.13 wide, in kilometres†. The turning width, where bowls give way, is 3.2 km on Earth† and goes as one over the pull. It is shallower for its width: 0.4 × width^0.3 km deep† (the source says this rule was later replaced; not followed up).
- **The rim** stands 0.07 × (passing width)⁴ ÷ (final width)³ high†.
- **Into water** the first number is 1.365†; the sea bed is dug only if the body is wide against the depth of the water‡.
- **Rule of thumb:** the hole is ten to twenty times the body∑. Tried against four falls (section 5): right for a bowl of 1.2 km, a third too small for the one great crater tried.

The forms as they grow (bowl, middle hill, ring of hills, many rings), and what a crater looks like after millions and thousands of millions of years, are in `landforms-and-deep-time.md`, section 3.

### What is thrown out and what is melted

- **A blanket** of thrown rock round the rim, thinning as the cube of the distance: thickness = (passing width)⁴ ÷ (112 × distance³)†. Its layers lie upside down on the rim: what was deepest is on top‡.
- **Beyond the blanket**, blocks fall singly and dig small craters of their own, in chains and clusters‡.
- **Melt.** Rock melted = 8.9 × 10⁻¹² m³ for each joule, times the sine of the slant†. It lines the floor as a sheet and is thrown out as glass: drops, beads and splashed lumps, strewn hundreds to thousands of kilometres one way‡.
- **Broken rock** fills the floor under the melt: 0.032 × width³ in a bowl†.
- **A slant** does not make the hole long unless it is under some 15 degrees; it throws the blanket to one side, away from where the body came, and leaves a bare wedge behind‡.

### What it does around itself

From the energy alone, and so the same rules at every size:

| Effect | Rule | At 1 km of stone | At 14 km |
|---|---|---|---|
| **Ball of fire** | Radius in metres = 0.002 × (joules)^⅓†; it shines for minutes, and what sees it burns | 12 km∑ | 180 km∑ |
| **What catches fire** | By the heat that arrives: 0.25 MJ/m² lights leafy trees, 0.38 grass, for a 1-megaton fall; more is needed as the fall grows, by the sixth root of its energy† | | |
| **Quake** | Strength = 0.67 × log₁₀(joules) − 5.87†; it travels at about 5 km/s† | 7.8∑ | 10.1∑ |
| **Blast** | A wall of wind. Over 40 m/s throws down a third of the trees; over 62 m/s nine in ten† | | |
| **Thrown rock arriving** | On paths like thrown stones; minutes to an hour far away | | |
| **A wave**, if it falls in the sea | Great near by, argued far away‡ | | |

The quake reaches furthest: the blanket and the blast fall away much faster with distance†.

### Small falls on the ground

Most stones that land have slowed to the speed of a fall: a stone of a fist makes a dent, one of a head a hole it half buries itself in‡. They are dark with a thin fused crust, cold, and of three kinds: stone, iron, and the two mixed‡. They last longest where it is dry or frozen, and gather where ice carries them together or wind bares them‡.

## 7. What a great fall does to the whole world

The fall that ended Earth's great reptiles is the one studied, and three things thrown into the high air are held to blame, in argument over their shares†: fine dust of ground rock, soot from burning forests, and sulphur from the rock it struck.

| What | How long | How much |
|---|---|---|
| **Dark.** Not enough light for plants | Almost 2 years (620 days); back to what it was after about 4† | |
| **Cold** | Fine dust stays up to 15 years† | Up to 15 degrees colder, as a mean over the world† |
| **Kinds lost** | | Three in four† |
| **Warm after** | A hundred thousand years and more (`landforms-and-deep-time.md`) | |
| **A layer** | For ever | A thin line in every cliff of that age: soot, glass beads, metals of the sky |

What is struck matters as much as how hard: rock rich in sulphur or in coal and oil darkens the sky far more than bare granite‡. So the same fall on two places of one world does different harm. That is a thing the engine can know, once it has rock (geology step 5).

**Where the line lies.** From about a kilometre the whole world loses harvests for a year or more‡; from about ten it loses most of what lives. The astronomical line has reckoned this world's own bounds: a body near 190 km boils off the upper sea, near 440 km all of it (`astronomy.md`).

**Does a fall wake volcanoes?** Proposed and argued (`volcanism.md` has it so). Not to be built as a rule.

## 8. What a crater becomes, and what it gives

Beyond the wear that `landforms-and-deep-time.md` gives:

- **A lake**, round, or ring-shaped round the middle hills. Step 1 of geology finds it without being told, since a crater is a hollow.
- **Hot water for a long time.** The melt and the heated rock under a large crater keep water moving through the cracks for thousands to a million years‡. What that leaves is crystals and ores in the broken rock of the floor and the ring‡. **So crystals gain a cause**, beside the one `volcanism.md` gave them: in old craters. And such a place, warm, wet and full of minerals, is one of those proposed for the beginning of life‡.
- **Glass.** Barrens of fused glass near a young crater; strewn beads far away. `world-theory.md` has the glass of the two falls.
- **Iron.** Round a crater made by iron, pieces of it lie in the soil for kilometres‡.
- **Rock found nowhere else**: stone shot through with cones of cracks that all point at the middle, and grains with flat planes through them that only a blow of this kind makes‡. These are how an old worn ring is known for a crater.
- **A wound in the builders' cities.** `world-theory.md` lists an impact among what bares the black frame.

## 9. Where it joins the world

One list of falls, each a row, read by all:

| System | Takes from a fall | Gives to it |
|---|---|---|
| **The sky** (`heavens`) | | The belt's place and plane; the moons, which shield and which throw; the comets' and the world's paths; the two great falls as rows |
| **Gravity** | | Least speed, how high air reaches, the size of the hole, where bowls end, how far rock is thrown |
| **Air and weather** | Dust, soot and sulphur high up; the smoke trail twisted by high winds; a blast as a wind | How thick the air is at each height |
| **Light** | A fireball lights the land and casts moving shadows, by the one place where flashes are added (`flash_sum`, 0.40.0) | |
| **Land** (`plates`, `terrain`) | Craters as stamps before rivers are cut; the blanket; a quake to the list of quakes | What the ground is made of, and its age: old ground keeps more craters |
| **Rock and covers** (geology step 5) | Glass, broken rock, melt, iron, crystals in old craters, the thin layer in cliffs | What was struck: sulphur and coal make it worse |
| **Water** | A hollow that fills; a wave in the sea; rivers bent in a circle | Sea or land at the place, and how deep |
| **Volcanism's ground that changes** | A crater cut in play uses the same door as a new cone or a fallen roof | |
| **Warmth through the Ages** (`sea::heat`) | A dark, cold pulse and a long warm one | |
| **The labs of life** | A dated list of what befell (`Land::events`, the sea's Ages): who dies, the large first | What grows where, and so what burns |
| **Plants in the world** | Forest thrown down outward from a burst; fire; a scorched ring | |
| **The moons** | The same falls with no air: every grain a pit, and a flash on the night side seen from the planet‡ | |

## 10. This world's own sky, reckoned

The owner, on reading the above: "you should run some math on our astrological situation for that, as we do have a visible-from-planet asteroid belt, different moons, and a subtly different gravitational setup." Done on 25 December 2026. Every number of the sky was read out of the engine by the almanac (`terracognita --almanac`; `docs/falls.md`), none typed in.

### How it was reckoned

Grains of rubble were set on paths among this world's four moons and followed, each feeling the world, the four moons on their set paths and the sun, and pulling on nothing itself. 520 grains on the green moon's path for 200 years; 110 strewn from 60,000 to 450,000 km for 100 years. A grain ends when it meets the air, strikes a moon, or passes 1.5 million km, where the sun takes it. Left out: the world's bulge; light's push on dust; grains meeting grains; moons pulling on each other. The samples are small: where a share rests on nine grains, it is said.

### The speeds, from the almanac

| | |
|---|---|
| Slowest that anything from far off can arrive | 11.2 km/s |
| Fastest | 72.8 km/s |
| A grain let fall from the belt | 11.0 km/s |
| A usual stone of the sun's realm (17 km/s on arrival) is moving, far off, at | 12.8 km/s∑ |
| The world draws such stones in from a wider path than its own width | 1.76 times as many as its size alone would catch∑ |
| A loose heap of the old moon's stuff is pulled apart within | 18,360 km of the world's middle. The astronomical line has the moon break at 18,400 |

### A ring of rubble on the green moon's path does not last

With the green moon at its full weight, as the engine has it (380 grains, 200 years):

| | |
|---|---|
| A quarter gone after | 3 months |
| Half gone after | 1.4 to 2.2 years |
| Still there after 200 years | 15 to 16 in a hundred |

| Where what left ended (321 grains) | Share | It strikes at |
|---|---|---|
| Flung out of the world's reach, to go round the sun | 45 in 100 | |
| Onto the follower | 27 | 1.0 to 1.5 km/s |
| Onto the green moon | 22 | 1.8 to 2.2 km/s |
| Onto the fire moon | 4 | 1.0 to 2.3 km/s |
| **Onto the world** | **2** (6 grains) | 10.9 to 11.1 km/s |
| Onto the far moon | 1 grain | 1.0 km/s |

**What was still there stood in two swarms:** 14 grains between 47 and 71 degrees behind the green moon, and 9 between 78 and 104 degrees ahead of it. Behind is where the world's pull and the moon's balance; such swarms are known at the great planets‡. The balancing place ahead, at 60 degrees, is where the follower stands; it keeps its own neighbourhood clear, and the swarm ahead stands beyond it.

**So the belt, as physics has it, is two swarms and not a ring.** A full ring along the green moon's path would have to be made afresh every few years. One honest way to have both: the swarms are the lasting thing, their rocks grind each other, and the dust they make spreads round the whole path and is swept up again within years. The band across the sky is then that dust, thin and always new, and the glints are the swarms' great rocks.

### If the green moon hides its weight

The green moon is a shell world (`astronomy.md` on the branch `built-worlds`): from afar it seems lighter than its ground pull says. With nine tenths hidden, which is only the number in that branch's test (140 grains, 200 years):

| | Full weight | Nine tenths hidden |
|---|---|---|
| Half the ring gone after | about 2 years | 157 years |
| Still there after 200 years | 16 in 100 | 44 in 100 |
| Strikes the green moon at | 1.9 km/s | 0.65 km/s |
| Reaches the world | 2 in 100 | 2 in 100 (3 grains) |

**The shell is what would let a ring stand a hundred times longer.** Still not for the Ages. With the weight hidden, the follower is the heavier of the two from afar, and what lasts gathers about its balancing places instead. This is not in `Heavens`: the engine gives the green moon its full weight for its tide and its month. How much the shell hides is the owner's to say, and it decides what the belt is.

### How the belt's falls arrive

Nine grains reached the world in all. Few; read it as a first sketch:

| | The nine | A fall from the sun's realm |
|---|---|---|
| Speed | 10.8 to 11.1 km/s | 11 to 73, mostly 17 |
| Slant | 6, 8, 13, 17, 22, 22, 28, 34 and 65 degrees | Likeliest 45 |
| Latitude | Six within 13 degrees of the equator; the others at 18, 37 and 46 | Anywhere |
| Flying | Seven eastward, one south, one westward | Any way |

So the earlier guess, that most graze, was too strong. They come in shallow, not grazing: a rock is thrown onto the world by a moon in one great push, not eased down.

### Where else rubble could stay

By the 110 grains strewn wide (100 years; few to a band):

| Distance from the world | What became of rubble |
|---|---|
| Inside 18,360 km | Cannot gather into moons at all. A true ring could stand here for the Ages, as at the ringed planets‡. Not followed |
| 60,000 to 80,000 km, inside the fire moon's path | 10 of 15 stayed, 5 undisturbed |
| 80,000 to 300,000 km, among the moons | 3 of 72 stayed. Nothing lasts here but the two swarms |
| 300,000 to 450,000 km | 13 of 23 stayed, most of them shaken |

### What the lost quarter of the moon would do

The pieces of today hold 74 in a hundred of the old moon. What is not in them weighs 1.9 × 10²² kg (the almanac). The two great falls, 30 and 40 km, weigh 1.6 × 10¹⁷ kg: less than a hundred-thousandth of that∑.

If the rest was strewn as rubble along the moon's path, about 2 in a hundred of it reached the world: 2 to 4 × 10²⁰ kg, a ball 500 to 600 km across, with thirty to sixty thousand times the energy of the fall that ended Earth's great reptiles∑. `astronomy.md` holds that a body near 440 km boils off all the sea. And of the 45 in a hundred flung out to go round the sun, a part comes back over millions of years‡.

**So nearly all of the lost quarter cannot have been loose rubble.** Either the moons of today took it up, and their shares add up to nearly the whole, or it left as something that does not come back. This is the astronomical line's to settle; it is the largest thing this reckoning found.

### What the moons suffer

| Moon | Pull | Bowls give way to hills and rings from | A usual stone arrives at | A belt rock arrives at | A 100 m stone digs | A 100 m belt rock digs |
|---|---|---|---|---|---|---|
| The world, for comparison | 9.81 m/s² | 3.2 km | 17 km/s, if the air lets it | 11 km/s | 2.1 km | |
| Green | 1.29 | 24 km | 13.1 km/s | 1.9 km/s | 3.0 km | 1.3 km |
| Fire | 0.75 | 42 km | 13.2 | 1.1 to 2.3 | 3.4 km | 1.1 km |
| Follower | 0.70 | 45 km | 13.0 | 1.0 | 3.4 km | 1.1 km |
| Far | 0.64 | 49 km | 12.9 | 1.0 | 3.5 km | 1.1 km |

All ∑, by the rule of section 6 with each moon's own pull. On ice the bowls end sooner‡.

- A stone of the sun's realm strikes a moon more slowly than it would the world, since it has not fallen as deep; the weaker pull still makes the hole half as wide again.
- **Belt rubble strikes the moons at one to two kilometres a second**, hardly faster than a moon's own leaving speed. That is slower than the sound in rock: no flash, little melt, a shallow pit and a heap. The follower takes more than a quarter of everything the belt loses; its "dust and craters" has that cause.
- Under the green moon's shell and air, small stones burn as they do on the world. On the other three every grain reaches the ground.
- The moons shield the world from nothing: the largest covers two parts in a hundred thousand of the sky∑.
- A loose heap falling straight in crosses the zone where it is pulled apart in 25 minutes and needs about 35 to be drawn out∑: it arrives stretched, not strung. One that only grazes and misses is drawn into a string, which comes back as a chain‡.

### The great rocks of the belt

The owner: "determine some large-enough objects within the asteroid belt as well which dont render in 3d except once they breach the atmosphere", and "you will have to identify these so we can make dynamic changes to the asteroid belt rather than having it be merely a visual backdrop".

Built as `crates/worldgen/src/rubble.rs`; what it holds and what it leaves out is in `docs/falls.md`. The reckoning behind its numbers:

| | |
|---|---|
| How many of which size | Rubble that grinds itself: for each rock of a width, 5.7 of half that width‡ |
| The greatest | 12 km: set, not found. With it the listed rocks weigh 1.5 × 10¹⁶ kg, less than a millionth of what the moon lost |
| Listed one by one | From 1 km: 498 rocks. From there a rock in the belt shows to the naked eye∑ |
| Too small to list | 10,000 of 300 m and more; 158,000 of 100 m; 3.2 million of 30 m; 50 million of 10 m∑ |
| How bright, when full, taken as dark as Earth's moon | 12 km: brighter than any star (rank −1.7). 5 km: rank 0. 2 km: rank 2. 1 km: rank 3.7. 300 m: rank 6.3, the faintest the eye sees∑ |
| Where | 6 in 10 in the swarm behind the green moon, the rest in the swarm ahead, as the grains that lasted stood |
| One swing about a swarm's middle | 54 days∑ |

**How often one leaves is not known, and it decides how alive the belt is.** In the swarms rubble can stay for the Ages: the code takes a hundred million years to a rock, which makes one listed rock leave in 200,000 years and one reach the world in ten million. If instead the belt is young, or stirred, the same list empties faster. It is one number (`STAYS`), and the owner's to set.

## 11. What a rock from the sky is made of, and where it ends

The owner, 25 December 2026: the body's contents should come "mostly using preexisting biome/mineral conditions"; "when an asteroid slams into the earth it should disperse these things, do research into that"; "include some exotic materials only found on asteroids too"; and asked: "do we have a good variety of minerals right now in-world?"

### What the world has to give, today

Counted in the code on the day (`ground.rs`, `liquid.rs`):

| Kind | Rows |
|---|---|
| Stone | One: "bare rock". No kinds of rock; that is geology step 5 |
| Crystals and salts | Gypsum blades, salt pan, sabkha (with quicksand), quartz spires, frost needles, crystal glade |
| Glass | Glass barrens |
| Odd ground | Red weed, acid flats, fungal forest, glowmire, seep heath, tar lake |
| Liquids | Sea water, swamp water, acid, tar, mire water, quicksand |

**So: no, not a good variety yet.** Four true minerals (gypsum, salt, quartz, ice) and one glass. The volcanism line has looked up the four melts and what they freeze into (`rock-from-melt.md`), with nothing of it built. What a rock from the sky can carry of the world's own is therefore thin today, and grows by itself as the ground table does: the contents are read from that table and not kept in a list of their own.

### The old moon in pieces

The belt is the old moon's rubble, and the old moon was a world with ground. So a rock of the belt is a piece of one of four parts of it:

| Part | What a piece holds | Share of the rocks (a setting) |
|---|---|---|
| **Crust** | Stone, with a skin some metres deep of what lay on that ground. The skin is worked out by the ground table's own rule (`ground::amounts`) for a place on the old moon: green for the most part, dry in places, all of it soil the world's plants bear badly. A small piece can be nearly half skin; a great one hardly any | 10 in 100 |
| **The stone between** | Stone, with clear green crystals in it | 84 |
| **The seam** | Where stone met iron: sky iron set with crystals | 2 |
| **The heart** | Sky iron and what grows in it | 4 |

**What this gives the world a cause for.** Where a piece of the old moon's crust falls, it strews that ground's soil and crystals round its hole. `next-step-geology.md` asked whether fallen pieces of the moon could be why some regions are strange; this is how. Whether odd ground then grows there is the planetary line's to decide: the fall only says what was strewn where.

### What only the sky brings

Twelve rows in a table of their own (`rubble/matter.rs`, `SKY`). Each is a real thing:

| In the engine | What it is | In truth |
|---|---|---|
| **Sky iron** | Iron with nickel, in two kinds grown through each other; cut and etched it shows a woven pattern of crossing bands | Kamacite and taenite. Kamacite is found on Earth only in meteorites†; the bands are the pattern named after Widmanstätten† |
| **Bronze knots** | Knots of iron and sulphur in the iron | Troilite† |
| **Tin-white plates** | Plates of iron, nickel and phosphorus. Wet, they give up phosphorus | Schreibersite; it may be where Earth's phosphorus, which life needs, first came from† |
| **Sky gems** | Yellow-green crystals set in iron like glass in lead | Olivine in the stony irons, from where a broken world's stone met its iron‡ |
| **Shock diamond** | Black grit harder than common diamond | Lonsdaleite: carbon struck by a blow of more than 13 GPa†; found in the iron of Meteor Crater† |
| **Sky lodestone** | A strong magnet that keeps its pull | Tetrataenite, iron and nickel in ordered layers, which only very slow cooling lays down‡ |
| **Forbidden crystal** | Grains whose pattern has five-fold order and never repeats | Icosahedrite, from one fall only‡ |
| **First grains** | Beads of stone packed like roe, and pale crumbs older still | Chondrules and the white inclusions with them‡ |
| **Star grit** | Dust blown out of stars that died before the sun was lit | Grains older than the sun, known for certain only since the late 1980s†; silicon carbide among them‡ |
| **Sky tar** | Black stuff of carbon joined in the ways life uses, made without life | The tar of the dark, soft meteorites‡ |
| **Deep-blue stone** | Blue to violet veins in shocked rock | Ringwoodite: common stone squeezed into the form it has deep in a world; first found in a meteorite† |
| **Metal beads** | Frozen drops of the body that fell | Spherules; those of Meteor Crater are richer in cobalt, nickel, iridium and gold than the iron that fell† |

Three more were lately found in one great iron and nowhere on Earth before†; they could be rows when wanted. The first six belong to the old moon's iron; first grains, star grit and sky tar only to bodies of the sun's realm, which never melted; the last two and shock diamond are made by a blow.

### Where a fallen body's own stuff ends

**Most of what is known comes from one crater**, Meteor Crater, and from reckoning its fall†:

| Slant of the fall, at 16 km/s, iron | Stays solid | Melts | Turned to vapour |
|---|---|---|---|
| Steeper than 45 degrees | about 20 in 100 | about 20 | 30 to 40, partly |
| 45 degrees | 30 | | 25 |
| 15 degrees | 95 | | under 5 |

- **The slant decides more than the speed.** A shallow fall keeps nearly all of its body solid†. Iron begins to melt under a blow of 162 GPa, is all melted at 200, and begins to boil at about 320†.
- **Slow falls leave more.** Meteor Crater's iron struck at only about 12 km/s, which is why so little rock was melted there†.
- **Thrown out or left in the hole:** from half of the body (dry rock, one solid body) to nearly all of it (wet ground, a broken body) is thrown out†.
- **Where the pieces lie**†: lumps of a metre fall back into the hole. Smaller pieces lie on the plain all round, the farthest 3 to 5 km ahead of the fall, for a hole 1.2 km wide. Pieces near the rim are small and were struck hard (over 75 GPa); those far out are larger and hardly struck (under 13 GPa).
- **Melted drops** of half a millimetre to two lie ahead of the fall out to about 2.5 km, thickest just beyond the rim on that side†. The melted rock of the place holds 10 to 25 in a hundred of the body that fell†.
- **A small crater, measured whole**†: a hole 45 m wide in the desert, made by iron of 5 to 10 tonnes. Over five thousand pieces lay in and round it, 1.7 tonnes in all, from under a gram to 34 kg, torn and twisted; one piece of 83 kg had come down whole with its black crust.
- **Broken in the air instead**, a body's stones lie in a long oval under its path, the greatest furthest along†.

**The rule built from this** (`falls.rs`): how hard the blow is is the speed straight into the ground. The three found shares, at 4, 11 and 16 km/s straight in, are joined by straight lines; slower than 3 all stays solid, faster than 50 all is vapour∑. Solid pieces lie in the hole and out to four times its width; melted drops out to twice its width, ahead of the fall; vapour and dust go on the air. Whatever melts freezes as glass (the ground table's own "glass barrens") or, if it was iron, as metal beads.

**What this means for this world.** The belt's rocks come slowly and at a shallow slant, 11 km/s and mostly 6 to 35 degrees: straight into the ground that is 1 to 6 km/s. **By the rule nearly all of such a rock stays solid.** It does not vanish in its own blast as a fast stone from the sun's realm does; it lies about its hole in pieces. So the falls from the belt are how the old moon's stuff comes to lie on the world.

### Not checked, of this section

- The shares of the four parts among the belt's rocks, and how deep the ground's skin lay: settings.
- How much of each rare thing a body holds: traces, set by hand.
- The rule for what stays solid rests on three found points, all for iron at one speed. Applied here to stone and to other speeds without a source.
- Everything marked ‡ in the table of what only the sky brings.

## 12. A body in flight: its path, its turning, its trail, and the shape of the hole

The owner, 25 December 2026: "do the math on how an asteroid moves in flight, how it rotates, etc. its tail, you get it. the crater".

### The path

A body is stepped through the air once, some thousands of small steps, and what is found is kept as a table of at most some hundreds of moments. Any moment of the flight is then read off the table. Four things act on it at each step:

| What | Rule | Footing |
|---|---|---|
| The air slows it | By the air it pushes aside: drag × air's thickness × its face × speed², over twice its weight | The rule of section 5† |
| The world speeds it | By the pull, along its slanting path | Newton |
| It wears away | The share of itself that it loses goes with the speed it sheds times its speed. So what is left when it has slowed from one speed to another is e to the power of −(wear) × (first speed² − last speed²) ÷ 2 | The old rule of one body in the air†. The wear found for stones that reach the ground is 0.004 to 0.008 seconds² per km²†, about 0.005 for the common stone†; 0.006 is taken. For dark soft stone and comets far more, set by hand‡ |
| It breaks and spreads | As in section 5 | † |

**What follows from the wear**∑: a stone that is slowed whole from 17 km/s keeps about four tenths of itself, from 11 km/s seven tenths, from 25 km/s a sixth. The belt's slow rocks keep more of themselves. A body too great to be slowed loses nothing worth telling. (Most real stones lose far more than this, by breaking into dust, which the wear does not count.)

**Where it is.** It flies a great circle over the ground, the way it is headed, from where it met the air. Its place at a moment is that circle, as far along as the table says, at the height the table says. Left out: the world turning under it in the seconds of its flight; a grazing body that skips out again.

**A fall can be aimed** (`Fall::onto`): given the place it is to strike, where it must meet the air follows from its flight.

### Its light

| | |
|---|---|
| How much | A share of the force it loses each second becomes light. A reckoning of a real fall takes about 5 in 100†; a body that lost no stuff, measured at 12 km/s, gave 1.3†. 5 is taken, for all sizes and speeds, which is too simple |
| How bright that is | A meteor of rank 0, the rank of the brightest stars, sends out 1,500 watts as seen from 100 km†; each 5 ranks is a hundredfold. The full moon is about −13 and the sun about −27‡ |
| At a burst | All the force that is left goes into the air while its pieces stop |
| Its colour | From what it is made of and how fast: stone yellow with blue-white, iron yellow with the green of its nickel; slow ones redder, fast ones bluer (section 5†) |

Tried∑: Chelyabinsk comes out between rank −25 and −31 at its brightest, late in a flight of 10 to 40 seconds, some hundreds of kilometres over the ground. In truth it outshone the sun‡. A pebble of a centimetre at 30 km/s comes out as a bright shooting star.

### How it turns

- **In space.** No body wider than 150 to 200 m is found turning faster than once in 2.2 hours: such bodies are heaps of rubble and would fly apart†. Smaller ones are single stones and turn in minutes or seconds†. So: a great rock turns once in 2.5 to 22 hours; a small one the faster the smaller it is.
- **In the air.** The air's press on an uneven body turns it. The turning it adds goes with the press over the body's heaviness and the square of its width, so a pebble is spun to many turns a second within its flight and a mountain not at all∑. The strength of that turning is one number set by hand‡. No stone is spun faster than its own strength holds it together.
- **So what is seen:** a great body crosses the sky without visibly turning. A small one flickers.
- How it lies at a moment is one turn about its own axis; the axis and the body are those of its number.

### What it leaves in the air

| | Where | How long | Footing |
|---|---|---|---|
| **Glowing air** | Above about 80 km (higher on a world whose air reaches higher) | A second or so; minutes behind a very fast body | Where and that fast ones leave it: section 5†. How long: set by hand‡ |
| **Smoke** | Below that | Minutes to hours, the longer the more the body lost there | Where: section 5†. How long: set by hand‡ |

Each stretch of the trail is as thick as what the body lost on that stretch, starts as wide as the body's own wake and widens by about 2 m each second as the air stirs it‡. The trail outlasts the body. Its drift and twisting on the high winds is for whoever draws it: the trail says only where it was laid and when.

### The shape of the hole

One function, `Crater::shape`: how much higher or lower the ground stands than before, at a distance from the middle and a place round it.

| Part | Rule | Footing |
|---|---|---|
| **A bowl** | Deepest in the middle, rising as the square of the distance to the rim | The usual first figure‡ |
| **The rim** | The same all round: it is ground pushed up, not thrown | ‡ |
| **The blanket** | From the rim's height, falling as the cube of the distance; nothing beyond six half-widths | The rule of section 6† |
| **Thrown ahead** | Beyond the rim the blanket is thicker ahead of a slanting fall than behind it, by up to seven tenths more and less; a fall from straight above throws evenly | That it is so: section 6‡. How much: set by hand |
| **A wide crater** | A flat floor out to 0.55 of the half-width, then walls that rise in three steps, each a steep rise and a level bench where a slab slid down | The forms: `landforms-and-deep-time.md`†. The measures: set by hand‡ |
| **The hill in the middle** | Out to 0.22 of the half-width, up to 0.45 of the depth of the floor | ‡ |
| **A ring of hills** | In place of the hill, at half the rim's width, from craters ten times as wide as where bowls end: 32 km on Earth, about 200 km on a moon like ours | Half as wide†; 200 km on the Moon† |
| **Melt on the floor** | The melted rock of section 6 spread over the inner floor; it cools from its faces inward, so in the measure of its thickness squared | ∑, with how fast heat creeps through rock from memory‡ |

Tried∑: what is heaped round the hole is between a third and three times what was dug, for a bowl and for a wide crater. Metres of melt cool in days to years, a hundred metres in centuries.

### Not checked, of this section

- The shares of light, the strength of the air's turning, how long glow and smoke last, how fast the trail widens: set by hand.
- The measures of a wide crater's floor, walls, hill and ring.
- The wear of soft stone and comets.
- That the wear is fed back into the slowing changes the heights of section 5 a little; the four real falls were tried again with it and still stand within their bounds.

## Not checked

The engine will lean on these. Each is to be checked before it is built on, and this page corrected:

1. The two numbers of the small-body rule (3.7 and −0.90), and the 109 of the large-body rule.
2. The rule for the height of breaking in closed form: unreadable in the copy that was read. The reckoning here steps the plain rules instead, and is tried against four falls only.
3. Light for a given size and speed. Nothing was read that turns a grain's weight into a brightness. Rough, from memory: a grain of sand is a faint streak, a pea rivals the brightest stars, a fist outshines the brightest planet, a metre the full moon, and Chelyabinsk the sun‡.
4. Everything marked ‡ about comets (how bright, how often, where the head begins), about the three stages, about strewn stones, hot water in craters, and the wave in the sea.
5. How the rate of falls ran in the first thousand million years.
6. How fast the belt loses its rocks. Not known; one number in `rubble.rs`. The shares of where they end rest on 321 grains, the share that reaches the world on 6 to 9, and the paths were followed for 200 years, not for the Ages.
7. Grazing paths are reckoned over flat ground. The world's curve is left out.
8. The rule of numbers for rubble (5.7 for each halving) and the brightness of a rock: from general knowledge.
9. In section 10 the moons keep their set paths and do not pull on each other; the follower is held where the engine puts it.

## Sources

- The rules of section 5 and 6: Collins, Melosh and Marcus, "Earth Impact Effects Program", Meteoritics & Planetary Science 40, 2005. https://impact.ese.ic.ac.uk/ImpactEarth/ImpactEffects/effects.pdf (read from a copy with garbled formulas; those that could not be read are named above).
- Small bodies counted from orbit: Brown and others, "The flux of small near-Earth objects colliding with the Earth", Nature 420, 2002. https://www.nature.com/articles/nature01238
- Craters on land by size: Bland and Artemieva, "The rate of small impacts on Earth", Meteoritics & Planetary Science 41, 2006. https://journals.uair.arizona.edu/index.php/maps/article/download/15264/15252
- Fireballs, dark flight, sounds, colours, how many fall: American Meteor Society, fireball questions. https://amsmeteors.org/fireballs/faqf/
- Meteors, showers, storms, rates by hour and season: American Meteor Society, meteor questions. https://www.amsmeteors.org/meteor-faq
- Two showers' speeds and parents: Vinkó and others, 2024. https://arxiv.org/pdf/2411.00183
- How weak stones from space are: Popova and others, "Very low strengths of interplanetary meteoroids and small asteroids", Meteoritics & Planetary Science 46, 2011. https://ui.adsabs.harvard.edu/abs/2011M&PS...46.1525P ; Borovička and others, "Small near-Earth asteroids as a source of meteorites", 2015. https://arxiv.org/pdf/1502.03307
- Chelyabinsk and Tunguska: NASA, "Tunguska revisited", 2019. https://www.nasa.gov/solar-system/tunguska-revisited-111-year-old-mystery-impact-inspires-new-more-optimistic-asteroid-predictions/ ; height of the burst: https://www.universetoday.com/articles/we-are-not-alone-government-sensors-shed-new-light-on-asteroid-hazards
- How often by size, for comparison: https://www.skyatnightmagazine.com/space-science/biggest-asteroid-threats ; https://www.scientificamerican.com/article/asteroid-collision/ ; Physics Today 77 (7), 2024, https://aip.brightspotcdn.com/PTO.v77.i7.54_1.online.pdf
- Dust reaching the ground: Rojas and others, Earth and Planetary Science Letters, 2021, as reported by its institute. https://www.cnrs.fr/en/press/more-5000-tons-extraterrestrial-dust-fall-earth-each-year ; larger stones: https://www.space.com/extraterrestrial-dust-falls-on-earth
- The rate through time: Mazrouei and others, "Earth and Moon impact flux increased at the end of the Paleozoic", Science 363, 2019. https://eprints.soton.ac.uk/427921/
- Where a fallen body's stuff ends: an abstract on the fate of the body that made Meteor Crater, European Planetary Science Congress 2010, number 182. https://meetingorganizer.copernicus.org/EPSC2010/EPSC2010-182-1.pdf ; Melosh and Collins, "Meteor Crater formed by low-velocity impact", Nature 434, 2005. https://www.nature.com/articles/434157a ; projectile in the melt: https://ntrs.nasa.gov/citations/20050173922 ; the beads: Mittlefehldt and others, 2005. https://corpora.tika.apache.org/base/docs/govdocs1/292/292239.pdf
- The small crater measured whole: Folco and others, "Kamil Crater (Egypt)", Geology 39, 2011. https://www.media.inaf.it/wp-content/uploads/2011/02/Geology-2011-Di_Martino1.pdf ; https://core.ac.uk/download/80208343.pdf ; https://core.ac.uk/download/80208344.pdf
- Stones strewn from a breaking in the air: https://nationalmaglab.org/library/publications/NHMFL_Publication-8908.pdf
- What only the sky brings: https://en.wikipedia.org/wiki/List_of_meteorite_minerals ; https://en.wikipedia.org/wiki/Kamacite ; phosphorus: https://arxiv.org/pdf/2205.08212 ; shock diamond: https://www.site.uottawa.ca/~tcl/factguru1/meteorites/veryrareironmeteoritemineral_table.html ; grains older than the sun: "Mineralogical evolution of meteorites", Elements 6, 2010. https://repository.si.edu/server/api/core/bitstreams/954165b0-ddaa-4743-99eb-528c77ead833/content ; the three new ones: https://www.nationalgeographic.com/magazine/article/alien-minerals-never-found-on-earth-identified-in-meteorite
- Wear, light and rank: Ceplecha and ReVelle, "Fragmentation model of meteoroid motion, mass loss, and radiation in the atmosphere", Meteoritics & Planetary Science 40, 2005. https://adsabs.harvard.edu/pdf/2005M%26PS...40...35C ; Borovička and others, 2020. https://arxiv.org/pdf/2006.07080 ; a fall reckoned with 5 in 100, and the capsule: https://arxiv.org/pdf/2303.12126
- How bodies turn: https://arxiv.org/pdf/1904.06271 ; https://arxiv.org/pdf/2512.14279 ; https://arxiv.org/pdf/1907.02615
- Comets: NASA, comet facts. https://science.nasa.gov/solar-system/comets/facts/ ; https://spaceplace.nasa.gov/comets/en/ ; Pennsylvania State University, course notes. https://courses.ems.psu.edu/astro801/content/l11_p9.html ; size and heaviness: https://en.wikipedia.org/wiki/Comet
- Dark, cold and dying after a great fall: Senel and others, "Chicxulub impact winter sustained by fine silicate dust", Nature Geoscience 16, 2023. https://www.nature.com/articles/s41561-023-01290-4 ; soot: Bardeen and others, 2017. https://pmc.ncbi.nlm.nih.gov/articles/PMC5594694
