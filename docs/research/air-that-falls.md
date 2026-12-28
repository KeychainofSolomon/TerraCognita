# Research: air pressure, and clouds that fall like water

28 December 2026. Asked by the owner: "also cascading cloud effect. we need an atmospheric pressure system. cloud waterfalls". Quick research; nothing here is built.

## The answer in short

1. A cloud waterfall is cold, damp air behind a ridge, under a lid of warmer air. It is heavier than the air on the other side and pours over the lowest saddles.
2. It dissolves on the way down because sinking air is pressed together and warms: about 1 degree for every 100 m (9.8 per kilometre on Earth: pull divided by the heat that a kilogram of air takes). What was cloud is clear air again some hundred metres lower.
3. So three numbers decide: how high the lid lies, how much colder the air under it is, how far below the ridge its damp reaches.
4. The same rule gives fog that fills a valley, the cloth over a table mountain, cold wind down a slope at night, and warm dry wind behind a range.

## What the engine has

Wind for each place, by height and over rough ground (`weather.rs`); how much water air holds (`vapour.rs`); warmth of air and ground, day and year (`warmth.rs`); mist round the camera (`mist.wgsl`). **No pressure anywhere.** The winds are drawn from belts and storms.

## What to build, in order

1. **Pressure by height**, from pull, warmth and the air's weight: one formula. It thins the air on mountains and tells when water boils.
2. **Pressure over the land**: highs and lows. The wind that is there already runs along their lines, so they can be read back from it: no second weather, the same one told in another way.
3. **The lid**: on clear nights and under a high, cold air gathers under warm. Its height and strength from the ground's warmth, the clock and the pressure.
4. **Cold pools**: the ground's shape says where cold air stands, and to what height: up to the lowest saddle or the lid.
5. **The fall**: where a pool stands higher than a saddle it goes over, fast by the root of (pull × how much heavier × how far over), clings to the slope, thins as it warms, and ends where the last drop is gone.
6. **Drawing**: as a thick layer that hugs the ground, in threads down the slope, slow. Heavy enough for a measurement on a real card before it is let in.

## Sources

- Hong Kong Observatory, "Waterfall-like Orographic Clouds" (cloud under a warm layer at some 200 m, seen to run down a ridge)
- Royal Meteorological Society, a picture of fog over the cliffs of Mallorca and what made it
- AccuWeather on a cloud fall at Bluff Knoll: a cold layer under a warm one acts as a liquid
- Elvidge and Renfrew on what warms the air behind a range
