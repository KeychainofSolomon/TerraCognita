# The builders' order: how the insides are laid out

What is the same in all they built, so that a visitor knows a room of theirs
at once, and what differs from house to house. The code is the measure:
`crates/worldgen/src/within.rs`, `within/rooms.rs`, `within/things.rs`, and
the stone in `crates/app/src/build_lab.rs`. The script is in
`builders-tongue.md`.

## The same everywhere

- **One cell**, 4 m wide. A floor is made of cells; walls, ways through,
  pillars and ceilings follow from what lies side by side.
- **One chain** of carved links along the foot of every wall and pillar,
  half a metre high.
- **One line of writing** on the walls, at 2.9 m. It is the saying of that
  room. A room's name stands over every door that leads to it.
- **One ceiling**: quarter rounds that join into a labyrinth.
- Everything else on the stone is plain. What is carved has its place.
- **All of it is old**: flakes, cracks, faded signs. What has fallen lies at
  the foot of what it fell from.

## What differs

- **Fifteen plans** for a floor, each turned and mirrored: one room, two,
  four, a crossing, a nave, a heart with a way round it, a row, rooms bent
  like L, G, T and Z, a court, a comb, a hook, and the labyrinth.
- **Parts of a room lie higher**, with steps before them.
- **Pillars** are of one kind within a room, and of another in the next.
- **Forty-seven kinds of room**, each with its name, its saying and what
  stands in it: a well, a dining hall, an archive of disks, sleeping
  quarters, a scrying pool; and some that nobody can explain, such as a
  stair to nowhere, one chair, a room that looks back.

## Below

Under 15 in 100 of those that can have it a stair goes down into a
**labyrinth**: passages that part, turn and meet again, no two alike, with
chambers off them. It is far wider than the house above it.

## Rules that a test holds

- From the door one can walk into every room and back.
- Nothing that stands in a room cuts it in two or blocks a way.
- No plan has a gap in its walls.
- A name is read as `tongue.rs` reads it, and breaks none of its rules.

## Not done

- They stand in the building lab only, not yet out in the world.
- The wall of numbers for the school, and the law of a gate, hidden where it
  is hard to reach.
- Nothing in them can be used: no lamp lit, no disk read.
