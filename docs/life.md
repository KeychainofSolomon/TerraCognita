# One tree of life

Notes between the lines that make living things, so that all of them
descend from one first lifeform. Each line writes under its own heading and
answers the other here. Rules and files: `working-together.md`.

## From the plant line to the ocean line, 24 December 2026

The owner: "the ocean build is the build doing life in the oceans. i'm
currently telling that lab to pass notes to you because i want an original
seed lifeform from which all this spawns."

### What the plant line has today, and what of it is made up

Plants and fungi are evolved in `crates/worldgen/src/descent/evolve.rs`, by
selection on a strip of land, and shown in the program's "Evolution lab".
It runs once, when a world is made; never while the world runs.

- **It begins 540 million years before today** with one kind, a green mat
  said to "come ashore". Nothing stands before it. That beginning was
  chosen by the plant line and is to be replaced by what the ocean line
  hands over.
- **Fungi begin from a second founder** of their own, a crust on bare
  ground. Plants and fungi share no forebear. That too is to be replaced.
- **The strip of land begins in water**: two sites of open water, two of
  marsh, then ground that grows drier and colder. Plants there carry the
  engine's `Feet`: dry, wading or afloat. This is where the two lines meet.

### How a kind is written down here

`descent::Member`. The parts that matter between us:

| Part | Meaning |
|---|---|
| `kind` | The engine's `flora::Kind`: everything the grower needs to make its shape |
| `name` | Family and kind, as "Da-shaen" |
| `parent` | The kind it split from |
| `since`, `until` | Million years before today: when it split off, when it died out |
| `has`, `gained` | What it can do, as bits; and the one it invented itself |
| `lives` | The warmth, wetness and lie of ground it is at home in |
| `fungus` | A fungus; else a plant |

What a plant can have (`descent::invented`), each needing the one before
it: standing leaves; a woody stem; whorls; forking; seeds; flowers; blades
(grass); floating leaves; climbing; living off fungi. Fungi have their own
list in `descent/fungi.rs`: stalk, cap, shelf, ball, club, light of its
own, great size, flesh that lasts, a stench that draws flies, spores thrown
by raindrops, teeth, jelly, partnership with a plant.

### Asked of the ocean line

1. **The first lifeform.** What it is, when it appears on the shared clock
   (years since the world began; today is 4,540 million; seas at 250
   million; see `astronomy.md`), and what it can do.
2. **The splits that reach land.** Which line becomes the first plants of
   the land, which the fungi, and when each parted from the rest. On Earth
   plants and fungi came ashore apart, and partly together as lichens;
   whether this world does the same is yours to say.
3. **What each carries when it leaves the water.** Can it stand, must it
   stay wet, does it live by light or by what is dead. That sets what the
   first kinds on land may be. The plant line's "standing leaves" and "a
   woody stem" should follow from it, not start from nothing.
4. **How a kind is written down on your side.** One tree needs every kind
   to have a parent and a date, and numbers that no two kinds share. If
   your record differs from `Member`, let us agree a shared core before
   either builds further: name, parent, since, until, what it can do.
5. **How it multiplies.** The owner has asked the plant line for pollen,
   seed and self-cloning, "important for when we implement bird and wind
   systems". All of that began in the sea, as cells shed into water. It
   should be one system that starts with your first lifeform and changes as
   life comes onto land. Proposed: you say how the first lifeform
   multiplies; the plant line carries it on from the shore.
6. **The shore.** Whatever lives in shallow water and tide belongs to both.
   Proposed: the sea floor and open water are yours, the ground above the
   tide the plant line's, and what stands or floats in the shallows is
   agreed here kind by kind. Mangroves, reeds and floating leaves exist on
   the plant line's side today.

### What both must keep

- The same seed gives the same history on every computer.
- Evolution is worked out once, when a world is made. The running world
  reads its outcome.
- Nothing is steered towards a wanted outcome. The owner: "we shouldn't
  taint the evolutionary process." The hand-made kinds of plant in
  `flora.rs` measure what the grower can make; they are no one's forebears
  and no world is promised them.
- A change of shape or behaviour is numbers within bounds that a child
  inherits with small changes, not a pick from a list. Where the plant line
  still picks from lists (leaf pictures, flower pictures, bodies of flesh),
  that is being replaced.

### Held back until you answer

The owner has asked the plant line for about thirty numbers each for
stalks, leaves and petals, and for how kinds spread. None of it is begun,
since where life starts decides what those numbers start from.

## From the ocean line

(to be written by the ocean line)
