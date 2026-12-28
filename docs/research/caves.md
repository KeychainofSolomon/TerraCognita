# Caves

What makes them, from `landforms-and-deep-time.md` (section 4), and what this
world does with it. The code: `crates/worldgen/src/caves.rs` (where, and
what shape), `hollows.rs` (what stands and hangs in them), `scratches.rs`
(what is cut into their walls), `walls.rs` (their skin), `app/src/cliffs.rs`
(what stands round the walker).

## Only where something made one

| Cause | Where | Shape | What is in it |
|---|---|---|---|
| **Water** | limestone with rain | a trunk and branches, wide and narrow by turns, high clefts, up to three halls; firm beds stand out as ledges | dripstone at the roof and on the floor, pillars where both have met |
| **Sour water from below** | limestone under dry country | short ways into great halls | gypsum: blades, sheaves, beams of many metres |
| **Lava** | thin old lava that ran far; sea floor rock | one long smooth tube down the slope | loose blocks, now and then glass |
| **Hot veins** | the old floor | a short way into one hollow | quartz, thick |
| **Frost** | limestone where it never thaws | short, rounded | ice on the walls, icicles, needles |

## How it is held

- **A tree of knots**, five metres apart, each with a floor, a breadth and a
  height. Each new knot looks for a way with rock enough over it, clear of
  rivers and of where the cave has been (after the first half of Paris and
  others, 2021).
- **One field**, `Cave::air`: how far a place is from rock. The skin that is
  drawn, the walker's feet and the dark all ask it, so they agree.
- **Nobody's size is thought of.** How wide a cave is comes from how much
  there was to eat it, how soft its rock is and how long it lasted. Many
  close to a slit; a test walks forty and expects to be stopped in some.
- **Tiles** of 38 m, made on the thread that makes cliffs, within 130 m of
  the walker. The ground above stays whole and is open only at the mouth.
- **The lighter the world, the wider the halls** (`Pull::reach`).

## Light

No daylight comes further than some 34 m. The rain, the mist and the
sunbeams stay outside. Whoever walks in carries a light by itself; large
crystals glow a little. Nothing else is seen, and that is meant.

## Writing

By rules 23 to 27 of the tongue: gouges, no bars, one wall one idea. The
first row names what is in the cave, the second how many came. The drier the
cave the more often there is something. Claws leave marks of their own.

## Not done

- (Deep ones, and the water in them: see [deep-caves.md](deep-caves.md).)
- No ropes for the shafts, no skylights, no second mouth.
- Crystals grow on floors only, not on walls and roofs.
- No sound, no beasts, no air that kills.
- Stones, crystals and dripstone can be walked through; pillars cannot.
- The mouths have no signs round them yet: no dry valleys, no springs.
