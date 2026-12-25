# Gravity: one system, and how to join a new system to it

For anyone building something that weighs, falls, flows, floats, stands or orbits. The rule itself is short; this page is the way to follow it without having to think.

## The rule

A world has one pull at its ground and carries it itself: the planet, and each moon that can be stood on. Everything that depends on gravity asks the world below for its pull and takes its numbers from one page of rules. Nothing holds a pull of its own, and nothing writes Earth's as a number.

The owner, on 25 December 2026: "gravity should be UNIVERSAL planetside", "it should not NEED wiring", "perfectly congruent", and for moons "anything requiring gravity on the moons should heed their gravitational conditions".

## Where things are

| What | Where |
|---|---|
| The pull of a world | `planet.pull()` gives a `tc_worldgen::gravity::Pull`. A moon stood on is a `Planet` too, with its own |
| The rules | `crates/worldgen/src/gravity.rs`: methods of `Pull` |
| The pull at a spot at a moment, with moons and sun in it | `Pull::felt`; in the app, `PlanetWorld::pull_at(place)` |
| The same in the drawing code | `g.body.w`, and `crates/render/src/gravity.wgsl`: `world_pull()`, `world_cools()`, `world_reach()`, `world_weather_top()`, `world_falls()` |
| Earth's pull, where a test needs a name for it | `tc_worldgen::gravity::EARTH`, `Pull::EARTH` |

## The tool: what gravity says

    cargo run --release -p tc-worldgen --example pull
    cargo run --release -p tc-worldgen --example pull -- 3.72

Prints every rule for Earth, Mars, our moon and a world of twice Earth's pull, or for any pull given. Use it to see what your system will be handed on a light and on a heavy world, and, once your rule is added, what it gives there.

## Joining a new system: five steps

1. **Take the world, or its `Pull`.** Your function takes `&Planet` or `Pull`, never `gravity: f64`. A test fails on a bare number in a new file.
2. **Find your rule on the page.** If it is there, use it. If not, go on.
3. **Add your rule to `gravity.rs`** as a method of `Pull`: the simplest true law, with a comment that says what it leaves out, and a name for Earth's value as a constant at the top. Rules of thumb for how things go with the pull:

   | What | Goes with the pull as | Why |
   |---|---|---|
   | Weight, pressure under a column, the force on a slope | in proportion | |
   | How thick a stiff flow lies; how tall rock or a mountain stands | in inverse proportion | Its strength against its weight |
   | How high and far something thrown goes; how high air reaches | in inverse proportion | |
   | The speed of a fall through air; of a wave on deep water; of a walk | the square root | |
   | The time of a fall or a swing | one over the square root | |
   | How tall a stem of one thickness stands | one over the cube root | Buckling: see `strand::stands` |
   | What it costs to carry, climb, pump water upward | in proportion | |

4. **List it in `Pull::told`** so the tool prints it, and **test it**: that on Earth it gives the number you know, and what it gives on a light and a heavy world.
5. **If the drawing code needs it**, add the same rule to `gravity.wgsl` under a name beginning `world_`, and add it to the test `the_two_pages_of_rules_agree`.

Then run the tests of `gravity`:

    cargo test --release -p tc-worldgen --lib gravity::

Four of them guard the system:

| Test | Fails when |
|---|---|
| `nothing_brings_a_pull_of_its_own` | Any `.rs` or `.wgsl` file but the two pages of rules writes `9.81`, `9.8` or `0.0065`; or a new file takes `gravity: f64` |
| `the_two_pages_of_rules_agree` | The numbers in `gravity.wgsl` differ from those in `gravity.rs`, or a rule is missing there |
| `on_earth_every_rule_gives_earths_number` | A rule no longer gives Earth's number on Earth |
| `every_rule_is_told` | The list for the tool has lost a rule |

## What the system still owes

In `docs/game-plan.md`, 11.2a, and by line in `docs/working-together.md`.

## Built worlds: shells and rings (begun 25 December 2026, on the branch `built-worlds`)

The owner: "start working on the foundations for ring/shell world gravity". `crates/worldgen/src/built.rs` holds them. The rule above is unchanged: **a built world hands over a `Pull` for its ground like any other** (`Shell::pull`, `Ring::pull`), so nothing that stands, falls or flows there needs wiring or needs to know the ground was made. The page adds only what a built world does differently.

| | A shell (`Shell`) | A ring (`Ring`) |
|---|---|---|
| Where the pull comes from | A heavy core. Above the air, a shell of less than no weight hides it from outside | Turning. What stands on the inner face is pressed against it |
| Which way is down | To the centre | Away from the axle |
| Away from the ground | Falls with the square of the distance, as on any world, up to the shell; outside the shell only what is left of core and shell together (`Shell::at`) | Falls off evenly to nothing at the axle (`Ring::at`) |
| From afar | Weighs `Shell::seems`: this, not its ground pull, raises its tide and holds what orbits it | Weighs what its stuff weighs: not reckoned |
| What is new to feel | Just outside the shell, a thing is pushed away if the shell hides more than all | A moving thing is pushed aside (`Ring::aside`); running with the turning one weighs more, against it less |
| How far it is physics | Newton throughout, but for the shell's stuff, which has never been found | All known |

For the green moon (`docs/astronomy.md`), with a shell 50 km up that hides nine tenths: 1.10 m/s² at the ground, 1.02 just under the shell, 0.10 just over it; a thing must leave the ground at 326 m/s to touch the shell.

**Not built, and owed:**

- No world is a shell or a ring yet. `Planet` has two kinds of land, plates and a moon's; a built one would be a third, or a mark on either.
- `heavens.rs` gives a moon one mass for its tide and its month. A shell world's is `Shell::seems`, not what its ground pull would say. Not wired.
- `Pull::felt` and `Pull::air` take the pull as that of a ball of mass. On a ring "up" is towards the axle and the air thins by `Ring::at`; neither is told this.
- The drawing code (`gravity.wgsl`) knows nothing of either.
- How much a shell hides is the owner's to say; a tenth is only the number in the test.
- Not listed in `Pull::told`: these are rules of a kind of world, not of a pull.
