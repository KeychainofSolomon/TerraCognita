# Light and mood: between horror and whimsy

The owner, 23 December 2026: the light is "extremely bland"; bring it "up to 2020 standards at LEAST"; "i don't however want you to use purely realistic lighting. i want something between horror and whimsy"; and "include shadows in that equation". Three pictures came with it.

## What the three pictures share

| Picture | What carries it |
|---|---|
| A wooden bridge under a violet night | Warm moonlight on the wood, violet in every shade. Stars far too large and far too many. A tower that is only an outline |
| A cave with a white opening | Light that burns out to white and falls in shafts. Lavender air. The near ground almost black. One spot of turquoise, one of magenta |
| A town under evening clouds | Peach clouds on a blue-violet sky, dull green and brown walls, and one thing in strong red |

From these, five rules for the light. They add to the two-ink rule in `art-direction.md`:

1. **Shade has a colour of its own.** It is violet, and never just less light.
2. **What is lit is warm**, by sun and by moon.
3. **Dark in front, glowing air behind.**
4. **The sky is told, not measured.** How bright it is follows from the physics of the air; its hue is chosen for each hour.
5. **Strong colour is scarce**: stars, moons, things that glow, the rim of a shadow.

Horror is in 1 and 3: black forms, and air that hides. Whimsy is in 2, 4 and 5: a storybook sky, and lights that are kind.

## How games of about 2020 did it

- **Ghost of Tsushima** (2020). Skies from the physics of air, but its artists could shift the light away from what is correct. The land's openness to the sky is stored, and dims sky light in hollows. Haze is shaded like solid things. In the dark, colours shift as they do for the eye at night (the Purkinje shift). https://advances.realtimerendering.com/s2021/jpatry_advances2021/index.html
- **Elden Ring** (2022). Its first pictures followed real landscapes, and were judged forgettable. The makers then chose painterly pictures and colours impossible on Earth: a sky pushed towards green, mist whose colour depends on the direction one looks in, to part the sunny side from the shaded one. https://game.watch.impress.co.jp/docs/kikaku/1434499.html
- **Days Gone, Ghost of Tsushima**: fine shadows found in the finished picture's depth. Not taken: at 448 lines there is little so fine. https://bendstudio.com/blog/inside-bend-screen-space-shadows
- **Coloured rims of shadow**: the soft edge between light and shade takes a strong colour. A painter's habit, now common in stylised games. https://chosker.github.io/blog/colored-shadow-penumbra
- **Soft shadows over land** by walking towards the sun and keeping the narrowest gap: https://iquilezles.org/articles/rmshadows and, for curved planets, https://arxiv.org/abs/2005.06671

## What is built, and how to tell that it works

| # | What | How | Done when |
|---|---|---|---|
| 1 | Shadows of trees | Three depth maps of the plants around the viewer: from the sun or moon, near and far, and one from straight above | Trees stand on the ground; no crawling edges |
| 2 | Shadows of land | Six height maps made from the ground that is loaded; each pixel walks towards the sun over them | A mountain's shadow is as long as geometry says |
| 3 | Sky light in hollows and woods | Openness worked out from the same height maps; the map from above says what stands overhead | Woods darker than glades at noon |
| 4 | Darkness in corners | From the finished picture's depth | Feet of trunks sit in the ground |
| 5 | Ground mist and shafts | A walk through the air in a picture of half size, shaded by 1 and 2, then smoothed | Shafts between trunks; no dots, no bands |
| 6 | A told sky, violet shade, large stars, warm moon | A new look, "Gloaming". The others stay | Pictures |
| 7 | Plants that glow light what is around them | The nearest few are lamps | Pictures |

Every part can be switched off in the settings and is a line of its own in the benchmark's cost list. **Budget: 4 ms on the development PC for 1 to 5.** An earlier decision was to add no shadows until the frame fits; the owner has now asked for them.
