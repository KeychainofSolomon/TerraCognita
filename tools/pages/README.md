# Pages that show the living things in a browser

Each is one file, `cave.html`, `sea.html`, `yard.html`, `fitting.html`, over the
same code the world is made with (`crates/worldgen/examples/`: `cave.rs`,
`sea.rs`, `pen.rs`, `fitting.rs`). They are for looking at and trying out; the
game does not use them.

`sh build.sh cave <folder>` builds the cave, and `sea` the sea. `yard.html` and
`fitting.html` want their data packed another way, which is not kept here.

`cave.html` is also where the light under the ground was worked out first: the
net of light off water, shadows, mist, the torch, what is seen from under water,
the wormhole and the gate of the ancient builders. What was found is in
`docs/research/cave-light.md`. Its drawing code is for a browser and would have
to be written anew for the game.
