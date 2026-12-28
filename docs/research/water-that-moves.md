# Water that moves: how it is done elsewhere, and what fits here

Read on 28 December, because the falling water still looks like a striped
curtain. Plain words; what is a plan is called a plan.

## What large games do

None of them work out a whole river or sea as a true liquid while one plays.
They put four cheaper things together:

1. **A surface with a picture that flows.** Rivers are a flat or bent skin.
   A map says for every place which way and how fast the water goes; the
   ripples are slid along it, two copies half a beat apart and faded over
   each other so that nobody sees them start again. This is the common way
   for rivers since about 2010. We do this already (`water_strokes`), and we
   need no map, since our rivers know their speed by formula.
2. **Waves by sum.** The open sea is many waves added up. No liquid at all.
3. **Baked film.** Falls and rapids in the costliest games are worked out
   beforehand, for hours, by a film-grade solver, and then stored as a skin
   with flowing pictures on it, or as a moving skin. The game only plays it.
   This cannot be had here: our falls are not known beforehand.
4. **Many small things on top.** Lumps and sheets thrown as particles, foam
   cards, mist. Most of what reads as "water" at a fall is this layer, not
   the skin behind it.

## What truly works a liquid out while one plays

- **Water as a height on a grid** ("shallow water"). Every square of ground
  holds a depth and a speed; each tick water goes to lower neighbours. Fast
  (one pass on the graphics card), goes round stones, fills hollows, makes
  bores and eddies by itself. Cannot fold over: no free fall, no breaking
  wave. A 256 x 256 grid is cheap; it covers some hundred metres round the
  walker at 0.4 m, not a planet.
- **Grid and particles together.** The known cure for the weakness above:
  where the grid water goes over an edge or breaks, it is handed to
  particles, which fall freely, and are given back where they land. Shown
  running with rivers, cliffs and falls as far back as 2010.
- **Particles only** (each drop pushes its neighbours). Tens to hundreds of
  thousands on a strong card; a bath or a fountain, never a river. The
  drops are then drawn as one smooth skin on the screen rather than as balls.
- **Full grid in space** (film solvers). Not for play at our sizes.

## Measured against our rules

- *By formula, not by stepping; same seed same result.* A liquid worked out
  tick by tick breaks this if the world leans on it. It does not if it is
  **only for the eye**: where the water is, how deep, how fast, where it
  falls and where it lands stays with the formula (rivers, `falling_water`).
  The stepping part may only dress it. Nothing that walks, grows or wears
  asks it anything.
- *Nothing that costs time in every frame without a measurement.* Each part
  below has a fixed count and must be measured on a real card before it
  stays.
- *One size of paint, hard edges, few polygons.* Drops drawn as flat hard
  dabs of the one size suit this better than a smooth glassy skin.

## What is wrong with the fall now

It is one skin of four-cornered faces from edge to pool with stripes slid
over it. A skin has no thickness, cannot part and close, shows every strand
that ends early as a bar, and from the side is a sheet of paper.

## Plan

1. **The fall out of drops, not out of a skin.** The formula already gives,
   for every strand, the path, the time, how torn it is and how much water.
   Throw clumps along these paths on the graphics card: place = path at
   (time - birth), so no stepping and no memory; a clump is a dab that grows
   and whitens as it is torn, thick water as large lumps close together,
   thin as loose drops. Tens of thousands a fall, fewer far off. Gaps are
   then real gaps between water, not holes in a sheet. The skin stays only
   from far away, where it is a pale band.
2. **Foot of the fall.** Where clumps land: spray thrown up and out on the
   same rule (path by formula), rings on the pool, the mist that is there.
3. **Near water as a height on a grid, for the eye only.** Some 100 m round
   the walker, fed by the formula at its rim (depth and speed there are
   given, not found). Inside, water goes round stones, piles before them,
   leaves a wake, swirls in the pool under a fall. Far water stays as it is;
   at the rim both are the same by construction.
4. Not planned: particles that push each other, film solvers, baked film.

Unchecked: cost of each on a real card; whether clumps of the one paint size
read as water from 1 km; whether the grid's rim can be hidden in fast water.
