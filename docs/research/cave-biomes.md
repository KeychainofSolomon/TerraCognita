# Countries under the ground

27 December 2026. What the owner has decided, and in which order it is built.

## Decided

- Each comes from what the place is like: warmth, water, depth, air, rock.
  None is laid down by hand.
- **Fungi grow only where they can live:** damp, neither frozen nor hot, with
  something to eat. Where they cannot, there are none, so that each country
  keeps a face of its own.
- **Collapsed roofs only close under the surface.** There alone is the rock
  over a room thin enough.

| Country | Where | What is there |
|---|---|---|
| Flood zone | under the height that floods reach | scoured bare |
| Lake shore | by standing water | thick growth |
| Hot dry rooms | rock near 55 degrees, no water | beams of gypsum, hardly any life |
| Sour caves | sour water from below | sulphur, slime, a food chain of its own |
| Ice pockets | where cold air has sunk in and stayed | ice |
| Collapsed roof | near the surface | a shaft of daylight, a wood under it |
| Slime | wet, dark, much to eat | slime |
| Ruins | where the builders fled when the moon broke | what they left |

## Built (`countries.rs`)

All eleven: the eight above, and fungus woods, halls of dripstone and bare rock
as what is left. Which one a place belongs to follows from warmth, damp, food,
floods, ice, sour water and slime there (`Place`); nothing is drawn by lot.

- **Ruins** are cut halls with pillars, two aisles and a dais, writing on their
  walls, and lights that still burn. The ancient builders of the surface are taken to be that
  forgotten race: they went under when the moon broke.
- **Fungi** come by `Place::fungi`. None in ruins that are dry, in ice, in hot
  rooms, or where floods scour.
- **Fallen roofs** come only where a great room lies close enough under the
  ground that no roof of that width holds. Sun, rain and leaves fall in, and
  what grows outside grows there.
- **Hot rooms** are rare, as rock must be near 55 degrees and dry.

## The cave that is not what it seems

The owner: "a biome that masquerades as a simple cavern, but it's
non-euclidean. there is a way to get through it, however you have to learn the
xeno signs in order to follow the instructions to do so. on the other end it
connects to a dungeon".

- To look at, it is any other cave. Where one comes out hangs on how one has
  walked, not only on which way one took.
- What is written at its forks tells the way. There is no translation: the
  signs are learned in the rest of the world, by where they stand.
- **Every sign is true, here and everywhere.** False marks were thought of and
  refused by the owner: "it'd be unfair to people". Nothing in the game may
  look like writing and mean nothing, or mislead.
- At every single place physics holds; only how the places hang together is
  strange. Whoever walks straight back gets out.
- Beyond it lies a builders' labyrinth (`within.rs`). Those stand in the
  building lab only so far; they need a place in the world, and collision.

It comes after the countries above: it hides best among caves one trusts.
