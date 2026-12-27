# Research: a portal as a wormhole, and why it is cheap to draw

Looked up on 25 December 2026, after the owner pointed at an explorer on the web that shows a wormhole one can look through and fly through: "learn how this works because this is INCREDIBLE tech for when we want to implement portals". Nothing here is built. It is kept for when portals come.

Footing: † read on the day on the pages named at the end; ‡ from general knowledge, not checked; ∑ reckoned here.

## In short

1. **The picture is one small table.** A round wormhole looks the same from every side. So where a ray of sight ends depends on one number only: how far from the middle of the mouth it is aimed. Work that out once for some hundreds of aims, and every pixel of the picture just looks its answer up†.
2. **What it looks up is a direction in one of two skies**: the sky of the world the watcher stands in, or the sky of the world on the other side. Each sky is a picture of everything round the mouth†.
3. **So a portal costs one table and two pictures of surroundings.** No ray is followed while the picture is drawn. That fits this engine's budget and its look.
4. **What it does not give by itself** is things close to the mouth seen rightly from the side. The method treats each world as far away. Section 4.

## 1. The shape, in three numbers

All lengths in radii of the mouth, since a wormhole twice the size seen from twice as far looks the same†.

| Number | What it is | The explorer starts with | The film it is modelled on used |
|---|---|---|---|
| **Radius** | How wide the mouth is | 1 | |
| **Throat length** | How long the tunnel is between the two mouths | 0.5† | 0.01† |
| **Lensing width** | How far out from the rim the space round the mouth is still bent | 0.1† | 0.05† |

A long throat shows the far world small, at the end of a tube with many mirrored copies along its walls. A short one shows it filling the mouth. A wide lensing width smears the near world's sky in a broad ring round the mouth; a narrow one gives a crisp edge.

The space, as the page gives it†: along the tunnel runs a length ℓ, nothing at its middle. At each ℓ the tunnel is a sphere of radius r. Inside the throat (within half the throat length of the middle) r is the mouth's radius. Outside, with M = lensing width ÷ 1.42953 and x = 2(|ℓ| − half the throat) ÷ (πM):

    r = radius + M × (x × arctan x − ½ × ln(1 + x²))

Far from the mouth r grows as fast as ℓ: ordinary flat space.

## 2. The table

A ray of sight leaves the watcher at an angle α from the line to the mouth's middle. Its one number is b = (r where the watcher stands) × sin α†.

- **b less than the radius:** the ray goes through, into the other world†.
- **b more than the radius:** it comes close, swings round and returns to the watcher's own world†.
- **b just at the radius:** it circles the rim for ever†. That is the mouth's edge in the picture.

How far round the mouth the ray swings on its way is a sum along its path of b ÷ (r × √(r² − b²)) for each step of ℓ†. The swing says where on the far sky (or the near one) the ray ends. Each further half turn of swing shows one more whole copy of that world, smaller and nearer the rim, every second one mirrored†. A ring where the swing is exactly half a turn is the place where one point of the far sky is smeared into a circle†.

The explorer works out about 800 rays for where the camera stands, and each pixel looks up its angle†.

**Tried here, and it agrees with the page**∑. The page gives a table of how thick each copy of the far world shows, for four throat lengths, seen from six radii away with the film's lensing width: sixteen numbers, from 8.2 degrees down to 0.00002†. Worked through here from the page's formulas alone, with the watcher six radii from the mouth, all sixteen come out as the page has them. So the formulas above are the whole of it. 800 rays took about a second in a slow scripting language; in the engine's language that is a few thousandths of a second. The table needs making anew only when the watcher's distance from the mouth changes.

**Three things that make the table smaller still:**

- Inside the throat nothing needs summing: its share of the swing is throat length × b ÷ (radius × √(radius² − b²))†. Only the two flared ends are summed.
- b is the same at both ends of a ray†. So one table serves a watcher on either side, if the two mouths have one shape.
- The copies pile up against the rim, each thinner than the last. The table should be fine near the rim and coarse elsewhere.

### How many copies are worth drawing

The throat's length decides it†:

| Throat length (radii) | 1st picture | 2nd | 3rd | 4th |
|---|---|---|---|---|
| 0.01, the film's | 8.2° | 0.26° | 0.0003° | 0.00002° |
| 1 | 6.5° | 1.5° | 0.24° | 0.06° |
| 4 | 3.9° | 2.3° | 1.1° | 0.48° |
| 8 | 2.5° | 2.0° | 1.4° | 0.85° |

With a short throat the mouth is a window: one picture of the far world and a hair of a second; the film's third copy is a hundred times thinner than a pixel†. With a long throat it is a tunnel walled with copies. And how many copies come out sharp depends on how many pixels the mouth is across: at 24 pixels and a throat of 4, three†. **For this engine's coarse look that means one to three copies and then a smear**: the table can stop there and the band at the rim takes one average colour. The throat's length is the dial for how a portal looks.

## 3. Drawing it

For each pixel inside the mouth's reach∑:

1. Its angle from the line to the mouth's middle: one sum.
2. Look up the table: which world, and how far the ray has swung.
3. Turn the line of sight by that swing, in the plane that holds the watcher, the mouth's middle and the pixel.
4. Take the colour of that direction from that world's picture of its surroundings.

The explorer takes its two skies as pictures of a whole surrounding, twice as wide as high†. For this engine a sky would be the destination drawn from the mouth in six directions, small and coarse, as the look wants; made once for a far place that does not change, or one direction a frame for one that does.

**Going through.** The watcher's ℓ runs from one side through nothing to the other. At the middle one world fills the view ahead and the other the view behind†. Nothing jumps: the picture at the last moment on this side is the picture at the first moment on that side, so the walker is simply handed to the other world there.

### What it looks like in use

From the owner's pictures of the explorer running, 25 December 2026:

- **From outside** (2.6 radii out): a small dark ball hanging over a city, with the far world's sky inside it. The city's ground wells up towards the ball and its skyline bends round it. That bending of the near world is the lensing width at work, on rays that turn back.
- **Close** (0.6 radii out): the ball fills the middle of the view. Inside it the far world shows whole, and near the rim a second, thinner copy of the same planet: the next picture, as the table says. A thin pale ring marks the rim, where it all smears.
- **Through** (4.2 radii out on the other side): the far world's sky, plainly, all round. The mouth is behind.
- **One number carries the watcher through**: the distance from the middle, counted above nothing on one side and below it on the other. Nothing is swapped or cut.

**What that teaches for this engine**∑. The explorer's near world is a picture too, which is why it can bend it. Here the near world is the real ground, drawn in the ordinary way. So the two halves want two means: inside the rim, the table and the far world's picture; outside the rim, in a ring as wide as the lensing width, the frame that is already drawn, looked up a little aside from where each pixel is, as heat haze and water are done in games‡. That gives the welling ground and the bent skyline at next to no cost. And the city in the explorer never shifts as the camera moves, since a picture has no depth: it passes because the camera only moves straight at the mouth. A walker moves sideways as well, so the far world's picture should be of far things.

### Things in front of a mouth, a pair of mouths, and a frame

From two more pictures the owner sent, stills of the maker's film:

- **A ship in front of the mouth.** It hangs before the ball, sharp and unbent, and covers part of it. That much the cheap way gives for nothing∑: whatever stands on the watcher's side, in front of the mouth, is drawn in the ordinary way and simply hides what is behind it. Only what is seen *through* the mouth, or right beside its rim, needs bending.
- **Two mouths side by side, a ship going into one and coming out of the other.** A portal is a pair. A thing passing through can be drawn on the side its middle is on, and cut off at the mouth's ball on each side∑; with a short throat that reads as going in here and coming out there. If the far world's picture is made afresh now and then, the thing shows in it once it is out.
- **Each mouth in the pair shows the other, which shows the first.** The far world's picture, if it is the picture from a moment ago and not a new one each time, gives that endless nesting without drawing anything twice∑.
- **Each mouth sits in a frame of rings.** That is a gift to the drawing: a frame covers the rim, the one place where the picture cannot be right. It also gives a mouth a place in the world, something built. In this world the builders' frames are black diamond (`world-theory.md`); a gate of theirs could be a mouth held in such a frame. That is an idea for the owner, not a decision.

### More than two mouths

The owner sent the title page of a paper on wormholes with three mouths (Emparan, Grado-White, Marolf and Tomasevic, 2020; listed under sources). Its picture shows one wide tunnel from mouth A to mouth B, and a thin side tunnel that opens at a third mouth C and joins the wide one partway along.

What the paper says†, as far as it was read (the first third; see "not checked"):

- It is built from an ordinary two-mouth tunnel by lowering a small mouth into its throat; that small mouth is the end of a second tunnel leading somewhere else.
- A traveller can go between **any pair** of the three mouths.
- The third mouth must be **small**: narrower than the throat it sits in, and light enough not to make the throat fall shut.
- This is one joined space, not three separate tunnels laid between the three places. The paper marks the difference: one tunnel with a branch, against three tunnels.
- Going through is not a shortcut in time in their case; it takes about as long as going round outside.

What that gives a world of gates∑ (ideas for the owner, not decisions):

- **A network can be a tree, not a web.** Two great gates and a road between them, with lesser gates branching off the road. Ten places need nine joins, not forty-five tunnels.
- **A rule that comes with it for nothing:** a branch gate is smaller than the road it joins. Great gates carry ships; side gates carry people.
- **The inside is a place.** With a branch there is a fork inside the throat, somewhere one can stand and choose. The cheap way of drawing in this note has no inside (section 4), so a fork would have to be a small made place of its own, with a mouth in each wall, each drawn by the same table.
- **What is seen from outside:** looking into A one would see mostly B's sky, and somewhere in it a small round window on C's sky, a mouth seen through a mouth. That is the same nesting as the pair in the stills above, and the same trick of the picture from a moment ago draws it.

## 4. What it leaves out, and what that means for portals

| Left out | Why | What to do |
|---|---|---|
| **Things near the mouth, and anything in it** | The maker says so himself: the live view "only knows about two pictures of the sky", and "you can't put a ship in it, or a floor"†. A tree beside the far mouth is in that sky's picture, seen from the mouth's middle | Accept it, with a coarse look. Or the dearer way below, for a few things only |
| **The rim itself** | Near the rim a pixel covers endless copies. The page notes that ordinary numbers run out there† | Fade to the average colour of both skies in a thin band |
| **A flat doorway** | This is a round mouth in space. A door in a wall that shows another place flatly is another, older technique: draw the other place from a matching camera‡ | Decide which a portal is in this world. The round one is the stranger and the finer |
| **Light and shadow through it** | The far world's light does not fall on the near ground | A glow of the far sky's average colour, as a lamp at the mouth |
| **Its pull** | This wormhole has none: a thing beside it weighs nothing towards it‡ | Nothing for `gravity.rs` to do, unless it is wanted |

### The dearer way: a bent ray as many short straight ones

For his film the maker changed a renderer so that it takes a small step along the curve, asks the ordinary question "does this straight piece hit anything?", turns slightly, and asks again†. That gives real things in both worlds, seen bent, and more: light follows the same curves, so a lamp in one world lights a thing in the other through the throat†. It costs seconds to minutes a frame†.

That is not for a game as it stands. A cut-down kind might be∑: only for the pixels inside the mouth, a dozen steps each, asking only about a handful of plain shapes or the ground's height. It would let a walker see a figure standing in the mouth. Not needed for a first portal.

## Sources

- The explorer and its account of itself: https://www.overvieweffekt.com/explore/wormhole-traversal
- Why the far world shows more than once, and mirrored: https://www.overvieweffekt.com/tools/wormhole-tunnel-images
- The wormhole of three numbers, and rays followed back from the camera to the two skies: James, von Tunzelmann, Franklin and Thorne, "Visualizing Interstellar's Wormhole", 2015. https://arxiv.org/abs/1502.03809 (only its summary was read)
- Named on the explorer's page and not read: https://doi.org/10.1145/3102163.3102180 ; https://www.cse.iitb.ac.in/~paragc/publication/2021-ivapp/
- A tunnel with three mouths: Emparan, Grado-White, Marolf and Tomasevic, "Multi-mouth Traversable Wormholes", 2020. https://arxiv.org/abs/2012.07821 (about the first third was read)

## Not checked

- The explorer's own code was not seen: that it draws by a table in the drawing code is taken from its page's words, "works out about 800 rays" and "each pixel looks up its angle".
- The rays that turn back to the near world were not reckoned through here; only those that go through, which are the ones the page's table tests.
- What a sky made from the mouth costs on the owner's card.
- The three-mouth paper was read only in its first third. Its part on sending word between mouths was not reached, so what its picture's green and red lines mean is not known here. It says nothing about how such a tunnel looks; everything in this note about seeing a mouth through a mouth is reckoned here, not taken from it.
