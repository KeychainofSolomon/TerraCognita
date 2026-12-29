# Gates: a mouth in one place that opens on another

The plan, what is built, and what is not checked. The research is in `docs/research/portals.md` (how a gate looks) and `docs/research/gates-and-worlds.md` (what a gate does to the worlds it joins).

This began as a side path of the falls line and sits on the branch `falls`. No mouth is drawn in the running world yet. One thing in the world is different: a round level floor, eighteen metres across, where the world's gate stands, and one on the moon.

## The idea, in short

A gate is a round mouth with three numbers: how wide the mouth is, how long the tunnel behind it is, and how far out from the rim space is still bent. From those three, one rule says, for any angle a watcher looks at, whether they see through to the far place or still see their own, and where on that place's sky their sight ends. The rule is worked out once into a short table for where the watcher stands; drawing then only looks angles up.

## What is built (step G1)

| | |
|---|---|
| `crates/worldgen/src/gate.rs` | The rule (`Gate::sight`), the table (`Table::of`, `look`, `toward`, `data`), how thick each copy of the far place shows (`copies`), a page in plain words, and a plain picture for looking at without the engine |
| `terracognita --gate` | Writes `gate.txt`, `gate.bmp` and `gate-walk.bmp` beside the program |
| `docs/gate.bat` | Double-click: runs that and opens all three |

**The picture** is nine gates in a square. Down the page the tunnel grows longer: a window (a fiftieth of the mouth's radius), a short tunnel (one radius), a long one (four). Across the page the watcher comes closer: six radii away, two, and a little over half. The near place has a cold sky ruled with lines every fifteen degrees; the far place a warm one with one great round body in it.

**What it shows, seen where it was built:**

- The far place sits whole inside the mouth, turned about, as in a glass ball.
- The near sky's lines bow round the mouth and close into a ring just outside it.
- With a long tunnel the far body shows again as thin arcs nearer the rim: the further copies.
- Close to, the far place fills the view.
- Right at the rim lies the endless pile of ever thinner copies, each finer than a dot. There the picture fades to one even colour (`Table::takes_in` says how much sky one dot takes in). With a short tunnel some speckle still shows just inside the rim.

**Checked:**

- Nine tests, all passing. The chief one: the sixteen numbers the source gives for how thick the copies show (four tunnel lengths, four copies each) come out of `gate.rs` as given.
- Also: far from the mouth space is ordinary and a look clear of the mouth is not bent; a look at the middle goes straight through; inside the rim is the far place and outside the near; the table reads as the rule does; a gate twice the size from twice as far looks the same; the same question twice gives the same answer.
- Making one table (800 lines of sight) takes a few thousandths of a second.

**One choice made, to be known:** seen through a gate the far place is turned about (left for right, up for down), as the rule gives it when both places keep their handedness, so that a thing carried through is not mirrored. The source's own pictures were not compared dot for dot on this.

## Built after: the walk through, and how two places are joined (part of G5)

**The walk.** `Gate::sight_along` and `Table::along` take the watcher's place anywhere on the length of the tunnel: outside in the near place, inside, or out beyond in the far place. One number carries them through. `gate-walk.bmp` shows seven stands from four radii outside to four radii beyond, looking onward (top) and back (bottom):

- Onward: the ball grows, fills the view, and opens out into the far sky with its body; no jump anywhere.
- Back: the near sky draws together behind and becomes a ball in the far sky, the same sight as at the start with the two places changed over.

**The join: a finding, and a correction.** It was said to the owner that a gate "needs no facing, only a place and a size". That holds for how it *looks*. It does not hold for where a traveller *comes out*. Because nothing carried through a gate may come out mirrored, no join can be straight-on and upright from every side at once. There are two honest kinds, both built (`Join`):

| | `Join::turned()` | `Join::level(line)` |
|---|---|---|
| From any side | Straight on, same heading | Along the line: straight on. Across it: out on the side one went in, heading back, in the other place |
| Which way up | Rolled half a turn about the heading | Upright always |
| Dropped in from above | Falls on downward out of the far mouth's underside | Comes out of the far mouth's top, rising |
| Fits | Gates in open space | A gate standing on the ground |

`Join::carry` gives what becomes of a traveller's heading, up and right hand. The pictures use `turned`.

**Checked:** four more tests (thirteen in all): the walk has no break; the gate is the same from its other end; neither join mirrors what is carried, and each does what the table above says; at the rim one dot takes in whole turns of sky. `cargo fmt` and `cargo clippy` clean (the same two older rules set aside). The whole of the world generator's tests were run before this part (251 passing); after it only the gate's own and the program's, since nothing else was touched.

## Built after that: gates that stand in the world (G1b)

At the owner's word: "a gate should be at most twice human size. put in a placeholder frame that contains them"; "put 1 on the moon and 1 somewhere in the world, there must always be at least 2 in world gen that survive, and they link together"; "include a way to find one in the game".

| Asked | Built |
|---|---|
| At most twice human size | `gate::PERSON` (1.8 m) and `gate::GREATEST` (2). `Gate::new` holds every mouth to 3.6 m across. The gates that stand are that wide |
| A stand-in frame that holds the mouth | `Frame::archway` in `gate/stand.rs`: a doorway of plain stone across the line through. Two posts on wider feet, a round arch of nine stones with a prouder one at the crown, and a sill let into the floor; 5.7 m wide and 4.9 m tall over all, the opening 4.3 m wide. (First built as plain rings; the owner asked for "a door-archway style stone placeholder".) Written as `gate-frame.obj` by `--gate`. **It is a shape in a file; the running program cannot yet draw loose shapes** (the same wall the falling rock's body stands at) |
| One on the world, one on the moon, always, linked | Every world and every walkable moon has one place chosen by one rule (`Site::choose`, by way of `Planet::gate`). `Gates::of` pairs the world's with the moon's (the third moon, the one that can be stood on); each leads to the other. A world is never made without them: if no place passes the rule, the gentlest dry one is taken |
| That survive | The rule: at least 40 m above the sea, clear of tides and waves, and under 2,500 m; ground that rises or falls no more than 2 m across the floor; clear of every lava flow the world is made with, those of eruptions yet to come as well; and no cliff where the floor's edge eases back to the ground. The place does not hang on when it is first asked for |
| A way to find one | The key **B**, or "Find the gate" in the panel: the first press tells how far and which way; the second sets you down twelve metres south of it, looking along the line through it. On the moon the same key finds the moon's |

**What marks the place.** The ground itself: within 9 m of the gate it is made level (`Site::level`, laid into `Planet::ground` after the craters), and eases back to its own shape over the next 14 m. This is the one thing that changes a world's ground; `GENERATOR_VERSION` is not raised on a branch, but the planetary line should know.

**This world's two** (seed as in the settings): on the world at 42 degrees south, 179 west; on the third moon at 46 north, 92 east. (Before the join into `volcanism` they stood elsewhere: see the log.)

**Checked:** seven tests in `gate/stand.rs` (a place is always found and always the same; fresh rock is passed over; the floor is level and the ground beyond its own; the way to a gate is told rightly; two gates that lead to each other; no gate wider than two people are tall; the frame holds the mouth and leaves the walker's lane clear) and one of the whole world in `terrain.rs` (the real world and a moon each have their gate on level dry ground at every fineness, the ground beyond meets the floor without a cliff, and a copy of the world has the same gate). `--gate` run on the real world.

## Built after that: through it (0.44.0)

At the owner's word, of the mouth in the running world: it "causes lag and
doesn't even transport you", and "just points to empty space".

- **The bending** is made beforehand for every distance, on threads (`Shelf`),
  and only read while the picture is drawn: 0.009 ms in place of 80 to 1200.
- **The far place itself** is what the mouth shows (G4). Within 90 m it is made
  ready with its ground, then painted from the middle of its own mouth: six
  sides of 640 dots, four frames apart, and after that one side every ninety
  frames. The light is kept as it is, and developed only with the near picture.
- **Going through** (G5): `Doorway::through`, `PlanetWorld::beyond_gate`,
  `app/src/passage.rs`. Who comes within the mouth stands in the far place in the
  next frame. The world he left is kept, so the way back is as short.
- Seen: `--example passage` walked up, through, and stood on the moon with the
  view that the mouth had shown. `tests/away.rs` comes back by the gate.

## What is not built

| Step | What | Needs |
|---|---|---|
| G6 | Things passing through, cut at the mouth on each side | the passage |
| G7 | A gate with a branch (three mouths) | the passage |
| | What a gate does to air, sea and ground (`gates-and-worlds.md`) | Owner's decisions; the volcanism line |

## Cost

- Nothing drawn. In making ground: one multiply and one compare for each point asked, to find that it is not at the gate. Not measured.
- Choosing the place: once for each world, some thousands of looks at the ground at most; a fraction of a second.
- When drawn: one table of 800 numbers remade only when the watcher's distance from the mouth changes, and one look-up for each dot the mouth and its ring cover. Not measured.

## Files

- **New:** `crates/worldgen/src/gate.rs`, `crates/worldgen/src/gate/stand.rs`, `docs/gate.bat`, `docs/portals.md`, `docs/research/portals.md`, `docs/research/gates-and-worlds.md`.
- **Touched:** `crates/worldgen/src/lib.rs` (one line); `crates/worldgen/src/seed.rs` (`Gates = 17`, at the end); `crates/worldgen/src/terrain.rs` (the volcanism line's file: a shared `gate` beside `fallen`; `Planet::gate`; `ground` lays the floor; lava is built on the ground before gates); `crates/app/src/main.rs` (the option `--gate`); `crates/app/src/planet.rs` (`gate_watch`); `crates/app/src/window.rs` and `panel.rs` (the key B, a button); `docs/how-to-run.txt` (one key).

## Not checked

- **Nothing of the gates that stand has been seen running:** the key B, the button, the note, being set down at the floor, and how the level floor looks in the ground. The owner's machine is the first to show it.
- The floor's slope for shading is the ground's own, faded; the ramp round the floor may be lit a little wrongly.
- A gate's place is chosen clear of every lava flow the world is made with. A rock that falls later is not kept from it: a crater dug beside a gate would leave its floor standing in the crater's wall.
- Whether a tree or a rock of the ground's cover stands on the floor.
- ~~The frame's stand-in is not drawn anywhere.~~ Since 27 December 2026 the Builders' arch (`gate/built.rs`) stands in the running world, with a mouth of 2.5 m that shows a made far place, and the near light bent round it up to the arch (G2 and G3, `render/src/gate.wgsl`). G4 and G5 since 0.44.0; G6 and G7 are not built.
- Anything in the running program: nothing is wired into it.
- `gate.bat` on Windows.
- Lines of sight that graze the rim closer than the table's last line are given that line's answer. How that looks at the engine's coarse dots has not been seen.
- The rule supposes a watcher standing still. Moving fast is not covered.
- The join for a gate on the ground supposes the ground is level at both mouths and that up is the same at both.

## For the owner to decide

- Whether gates are to be a line of their own, with their own branch, or stay with falls.
- Which of G2 to G7 is wanted, and in what order. Drawing the frame and the mouth both need a way to draw loose shapes in the running world, which is the render side's to give.
- For gates on the ground: `level`, with its one line through and its coming back out when entered from the side; or `turned`, and arriving upside down; or a third way that breaks the rule and lets the traveller arrive mirrored (not built).

## Decided by the owner

- **A gate finds out for itself which way up it is** (27 December 2026, and this takes the place of the choice below): it joins its two ends so that down meets down. On the ground it is upright (`Join::level`) unless there is a stated reason; where nothing pulls it goes straight on from every side (`Join::turned`). The bending is not to reach past the frame, so the frame is wide. Worked out in `docs/research/cave-light.md`; not built in `gate.rs` yet. (Written here by the ocean line.)
- **Every gate shows the far place the same way, whatever its size** (25 December 2026: "it should be consistent no matter what, so pick the prettier one"). Chosen: turned about, as in a glass ball, which is what the rule gives and what is built. It has no seam on the way through, and it is the look of the source's own pictures.

## Log

- **25 December 2026, night.** The push to `volcanism` was refused: that line had pushed its layers of rock meanwhile. Joined again with that. Two conflicts: `lib.rs` (both kept) and `seed.rs`, where both lines had taken the number 15 on the same day. The layers of rock keep 15, since it is their branch; `Falls` moved to 16 and `Gates` to 17. **What that changes:** the belt's great rocks are other rocks than before (the same count and kinds, other sizes and paths, so a number given to `--fall` means another rock), and the gates stand in other places. Nothing of either was in main. On the joined code all 279 tests of the world generator pass, and the other crates'; `cargo fmt` clean; `cargo clippy` clean with the same two older rules set aside.
- **25 December 2026, evening, later.** The owner first said "join it into main". The branch `falls` carried 48 changes of the volcanism line that main does not have, so the owner was asked, and said: "merge it into volcanism actually, that might work for now". Done: `falls` (falls, craters and gates) joined into `volcanism` as it stood then. One conflict, in `CHANGELOG.md`, where both had written at the top; both kept. On the joined code all 276 tests of the world generator pass, and those of the program, the drawing, the streaming and the bearings; `cargo fmt` clean; `cargo clippy` clean with the same two older rules set aside. Not seen running. Main is untouched.
- **25 December 2026, evening.** The stand-in frame remade as a stone archway at the owner's word. Its tests pass (the mouth hangs clear inside it, the way under it is clear, stone stands on both sides and over).
- **25 December 2026, later in the afternoon.** The owner asked for a short clip of passing through from the world to the moon, ten frames. There is no graphics card where this is built, so the running program could not be filmed. Instead `--gate` now also writes `gate-through.bmp`: ten stands on the way through this world's gate, with the bending worked by the engine's own rule and the `level` join, and made-up scenery (a day sky and green ground here; a black sky, grey ground and the world hanging in it there). It is not the engine's drawing. `picture_of` in `gate.rs` takes any two skies. Nothing committed; nothing pushed.
- **25 December 2026, afternoon.** At the owner's word: gates held to twice a person's height; the stand-in frame; one gate on the world and one on the moon, always, linked; the key B to find it. Went wrong on the way: the whole-world test passed alone and failed among the others, which showed two true faults. The place hung on the moment it was first asked for (it looked at lava as of that moment), and the ground could drop steeply just past the floor. Both mended: the place now looks at every flow there will ever be, and asks for gentle ground three times as far out. All 263 tests of the world generator pass, eight of them for gates that stand; the program's tests pass; `cargo fmt` and `cargo clippy` clean (the same two older rules set aside). Nothing committed; nothing pushed.
- **25 December 2026, later.** At the owner's word ("keep working"): the watcher anywhere along the tunnel, the walk picture, the even colour at the rim, and the two joins. One test of the walk was wrong as first written (it took the rim sweeping past for a break) and was mended. Nothing committed; nothing pushed.
- **25 December 2026.** At the owner's word ("work on portals"), step G1 built: the rule, the table, the picture, `--gate`. The first run of the tests did not end: the summing never settled where a line of sight turns, because the number under the root is lost in rounding there. A floor was put under it and the summing told when to stop; all tests then passed in under a second. Nothing committed; nothing pushed.
