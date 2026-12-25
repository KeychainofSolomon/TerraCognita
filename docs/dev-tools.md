# Tools for those who build this

Made on 25 December 2026 at the owner's word ("build some dev tools so you all can do things more easily without wasting too much time"). For every line. Add to it: a tool written to look at one thing is worth keeping if anyone will want to look at that kind of thing again.

## Before a commit: `tools/check.sh`

    tools/check.sh quick              about five minutes
    tools/check.sh full               about twenty-five without a graphics card
    tools/check.sh quick weather::    quick, and the tests named as well

One line for each check, and of a check that fails only the lines that say why. `quick`: format; the lint exactly as the build has it (warnings fail); the tests of lava and gravity; the world's checksum; the drawing code; and that no name of a person, tool or company is in what is about to be committed. `full` adds every test and the self-test. The build runs the full set on every push to a pull request, so `quick` is enough before most commits; run `full` after taking another branch in.

## The build: `tools/build.sh`

    tools/build.sh            this branch
    tools/build.sh main

One line: the commit being built and where each half stands; and a second with the address of the Windows download once there is one. A build takes about 45 minutes; a branch is built only while it has a pull request open.

## Finding things in a world: `dev find`

    cargo run --release -p terracognita --example dev -- find eruptions 20 --runny --land
    cargo run --release -p terracognita --example dev -- find volcanoes 20

No graphics card is needed, and it answers in seconds. Eruptions are listed soonest first; **the number in the first column is the eruption's name for the other commands**, and stays the same whatever is left out by `--runny` (silica under 54) and `--land` (vent above the sea). North and east are degrees.

## Lava from above: `dev map`

    cargo run --release -p terracognita --example dev -- map 5 --hours 12 --out map.png

Steps eruption 5 to twelve hours in and draws its lava from above, as wide as shows all of it: open lava yellow, skinned lava dark red, set stone black, a white mark at the vent. Seconds, no graphics card. Use it first: most questions about where lava went are answered here without drawing the world.

## Pictures of the world: `dev look`

    cargo run --release -p terracognita --example dev -- look 5 --hours 12 --night --stand beside,above --out pictures

| Word | Means | If left out |
|---|---|---|
| `--hours H` | How far into the eruption | 10 |
| `--day`, `--night` | Move on from there to the next moment of day or night | The moment as it is |
| `--stand` | From where, several with commas: `front` (15 m before the lava's far end, looking back at the vent), `beside` (14 m beside the open lava furthest out), `above` (300 m up), `vent` (120 m from it) | `front,beside` |
| `--up M` | Metres above the ground | 3 |
| `--size WxH` | The picture's size | 960x540 |
| `--out` | The folder | `looks` |

It prints the moment, where the sun stands, where the lava lies, and how long each picture took. Without a graphics card a picture takes half a minute to some minutes, **and some places take far longer than others**: eruption 5 (far south, bare) draws in a minute or two, eruption 6 took nine. If a place is slow, take another eruption before waiting.

## In the game: going to an event

In the panel, beside "Go to a volcano": **Go to an eruption: the soonest / one in a storm.** Sets the world's time to a moment while that eruption runs and stands the walker 260 m from its vent. The benchmark's last part uses the same choice.

## What these do not do yet

- Find storms, or say in `find eruptions` whether one has a storm over it or when the sun is up there.
- Go to a place by its degrees.
- Trigger other events: a blast, a column's lightning, a flood.
- Show lava moving: every picture is a still.
