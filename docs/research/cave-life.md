# Life in caves

What real cave life does, what follows from it for a world like the Earth, and
what the seventeen designed creatures of `beast/delver` take from it. Anything
marked "ours" is a choice and not a finding.

## Where the food comes from

No light, so nothing grows by it. Food falls in, washes in, is carried in by
animals that sleep there and feed outside (bat droppings are the base of whole
webs), or is made by microbes that live on minerals, as at Movile in Romania.
There is little of it. So most live slowly, and many eat whatever they find.

## What the dark does to a body

Eyes and pigment cost food and are lost. Touch, smell, hearing and the feeling
of currents take over, and limbs and feelers grow long. The olm keeps its gills
for life and can go hungry for years.

## Glowworms (Arachnocampa), for the Vesperhang

- **Moves.** It lives in an elastic tube of silk and slime, up to some 40 cm
  long, and glides to and fro in it. It hardly leaves it. Bouts of work on the
  threads alternate with long stretches of hanging still and glowing.
- **Threads.** 1 to 50 cm long, about 5 mm apart, up to some seventy of them.
  Many are replaced every night.
- **Glows.** In forests at night only. In caves at any hour, and in the species
  with large cave colonies all together, in a rhythm of 24 hours whose peak
  falls around noon outside. A lamp makes them dim.
- **Eats.** Mostly midges; also mayflies, caddisflies, moths, its own adults,
  and crawlers that fall in. The prey is hauled up with the mouthparts, slowly.
  What is too large is cut loose. It can go without food for months.
- **Quarrels.** Neighbours fight, and glow brightly when they do.

In the code: it glides on a line of its own for a third of every 45 seconds, at
3 cm/s at most (ours; it is 3.6 m long where the real one is 3 cm). It hauls at
2 cm/s. The page dims and brightens all of them by the hour, highest at noon.
Not yet done: dimming before a lamp, fights, threads that are renewed.

## Bats and tiger moths, for the Knellwing and the Hushwing

A moth that clicks (Bertholdia) jams a bat's echo: bats caught about one in five
of those that clicked. Ours: `THROUGH` is 0.20, decided once for each hunt.

## Colonies, for the Concord

- Fire ants build towers in the shape of a bell, in which every one bears about
  the same load; they are at ease with some three others on top of them.
- A rhinoceros beetle walks with thirty times its weight and stands with a
  hundred.
- Army ants give up a bridge when it holds more of them than it saves.

From these the engine's tool (`colony.rs`) works out how many a shape needs at
least and how large it can get, from the size and strength of one member and
the planet's gravity. Less gravity, larger shapes. Up to 1200 members.

`cargo run --release --example colony` prints both for any member; see its head
for the settings.

## A garden on one's back, for the Gloamhart

Some weevils of New Guinea (Gymnopholus) carry fungi, algae, lichens and
liverworts on their backs, with mites living in them. The Gloamhart, the deep
grazer, does so with mushrooms. What it eats takes root on the flat of its
shell, and what it bears drops spores where it walks. The sorts are those of its
cave, by the names the world has for its fungi of the dark. Which of them are
poisonous differs from world to world (`fare.rs`); if more than a third of what
one bears is, hunters let it be. The rule is ours.

## What is solid

No limb goes through its own trunk or another's (`delver/touch.rs`), bodies
press each other apart by their weight, and all walk round what grows. Measured
over a minute in three caves: none of 10,600 limbs was in its own trunk, three
were in another's, and trunks were at most three tenths into each other. Limbs
do not yet part from other limbs, and horns are one ball before the head.

## Weak points

- The halls of the page are a stage of 42 by 30 m and no cave of the world.
- `delver/life.rs` is too long and ought to be parted by what it is about.
- Those that were eaten are there again after a while.
- There are no sounds to hear, only rings that show them.
