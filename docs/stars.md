# Finding the way by the stars

Built on 31 December 2026 (`heavens/stars.rs`, `star_chart.rs`, `storybook` in `mood.wgsl`). The owner:
"i want you to simulate the paths of stars so people can navigate by them in our night
sky", and: "make the main world have a bright pole star, other worlds are up to chance".

## For whoever is out at night

1. **North.** Find the two bright stars that point to the pole (the chart names them), go on in the
   same line as many times as far as it says. On the main world a bright star stands there,
   **the Nail**: all others go round it. South of the equator the other pole is up; two stars point to it,
   and nothing stands there.
2. **How far north or south.** The pole stands as many degrees over the horizon as you are from the
   equator. If the Nail climbs, you go north. (It stands a degree beside the pole.)
3. **A compass.** Each star rises at one point of the horizon and sets at one point, every night of the
   year, as long as you stay as far north. Learn a few that follow each other up from the same
   point, and steer by whichever is low.
4. **The hour and the season.** The sky turns 15 degrees in an hour. By the stars a day is four minutes shorter
   than by the sun, so each night all is a little further on, and once in a year it comes round.
5. **How far east or west.** For that you must know the time at a place you left: a star stands as many
   degrees further on as you have gone east. With a clock, the heights of three stars give both.

At sixty times real speed the sky turns a degree in four seconds.

## How it is made

- **Stars stand still, the planet turns.** Each goes about the pole on a circle of its own. That was so before;
  what was missing is that nobody knew where a star was, and all worlds had one sky.
- **One sky told twice alike.** The drawing code finds a star by sums of whole numbers from the number
  of its cell. The program makes the same sums and so has a list of the 2,900 brighter ones: place,
  brightness, colour. `lot` and `star_in` in `heavens/stars.rs`, `star_lot` and `storybook` in `mood.wgsl`: **change both
  together.** `crates/app/tests/stars.rs` holds the picture against the list.
- **The world's number** goes to the drawing code in `turns.w`, which was free.
- **The main world** is seed 1 (`stars::MAIN`). For it, skies are tried until one has a bright star within 1.2
  degrees of the north pole. For all worlds, until bright pairs point to both poles within 1.5 degrees.
- **Figures:** from the brightest free star always to the nearest, five to eight of them. 57 stars have names.

## Ask it

| Asked | Of |
|---|---|
| Where a star stands now | `Heavens::star_at(star, clock)`, and `stars::seen(up, that)` for height and bearing |
| Its way over a place | `stars::course(star.north(), latitude)` |
| When it rises next | `Heavens::next_rise` |
| How to find a pole | `Stars::north`, `Stars::south` |
| Where one is, by heights | `stars::place_by` |

## Not built, and not checked

- **Planets.** None are in the sky. They would wander among the stars, each on its own path.
- **From a moon** the chart says that it has none: that sky turns another way.
- The axis does not sway, and the air does not lift low stars. Some faint stars of `stars` in
  `planet.wgsl` are still the same on every world, and stand in no list.
- Lines of the chart are drawn over hills that hide the stars.
- No tool in the hand yet (a sextant, a paper chart, a ship's clock): the chart is a window.
- What the figures look like to the owner; the cost on his card.
