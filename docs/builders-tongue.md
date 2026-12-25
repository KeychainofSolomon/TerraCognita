# The ancient builders' tongue: the rules

**These are rules, not advice** (the owner's word, 25 December 2026). They
hold for everything written in the builders' script, by anyone, anywhere in
the project. The language is to stay whole without more rules than these:
no rule is added, bent or dropped except by the owner.

The code is the measure: `crates/worldgen/src/tongue.rs` (signs, roots,
words) and `crates/worldgen/src/reckoning.rs` (mathematics). `Line::told`
refuses a word that breaks a rule; `Line::faults` names what is wrong with
a saying. Where this page and the code differ, the code is right and this
page is to be mended.

## How a sign is read

![The 64 roots](pictures/builders/roots.jpg)

1. **There are 64 roots, in 8 families of 8.** There will be no more.
2. **The stem tells the family.** It is a curved line with one loop.
3. **The wedges at its foot tell which of the family**, by counting from 0
   to 7: an upright wedge is one, a slanting one is four.
4. **The sound follows the sign.** The family gives the beginning, the
   count gives the end. One sign, one sound, one meaning.

| Family | Begins | 0: -a | 1: -e | 2: -i | 3: -o | 4: -u | 5: -ai | 6: -an | 7: -ong |
|---|---|---|---|---|---|---|---|---|---|
| water | m- | water | river | rain | deep | cold | wash | drink | still |
| earth | k- | stone | crystal | metal | dust | mountain | root | heavy | skin |
| sky | s- | light | sun | moon | star | fire | wind | air | dark |
| the living | n- | person | body | seed | beast | food | blood | child | hand |
| the mind | l- | word | memory | dream | name | see | count | song | unknown |
| making | t- | thing | make | hold | give | join | break | turn | tool |
| places | h- | place | door | under | over | within | far | gate | world |
| being | y- | be | time | sleep | wake | live | die | wait | return |

## How a word is made

![The first hundred words](pictures/builders/words-1.jpg)

5. **A word is one, two or three roots** joined by one bar. Never four.
   Never the same root twice.
6. **The wider comes first** and what follows narrows it: *place, live* is a
   house; *person, over* is a ruler.
7. **Or the thing comes first and what befalls it last**, as in a saying:
   *skin, break* is a wound; *sun, wake* is dawn. There is no third way.
8. **Order is meaning.** *Water, stone* is ice; *stone, water* is an island.
9. **One word, one meaning.** Before a new word is carved it is put in the
   list (`WORDS`), which a test keeps free of two that sound alike. A
   combination that is taken is taken.

## How something is said

10. **Where, who, what, deed**, in that order. Any may be left out but the
    deed. The deed is last. Every saying ends in one.
11. **A thing hangs from its bar. A deed stands on its bar.** The same roots
    may do either.
12. **Time is a loop on the deed's bar:** at its beginning, done; at its
    end, to come; none, now.
13. **"Not" is a wedge over a deed.** Only a deed can be not so. A thing
    cannot: say that it is not there (*door, not be*).
14. **A number stands before what it counts.** Its wedges stand large and
    alone, without a bar, in eights; a loop is nothing.
    Said aloud: *-wa* after a deed that is done, *-we* after one to come,
    *wo-* before one that is not; a figure begins with *w-* and ends by its
    count (one *we*, two *wi*, three *wo*).
15. **There is no word for "and" or "of".** What stands side by side
    belongs together.
16. **There is no "I" and no "you".** There is only *person*.
17. **There is no "before".** Say what was not yet, then what was: *the
    person had not lived; the house was made.*

## How it is used in the world

18. **A sign never lies.** Over a door that says well there is a well, or
    there was one.
19. **Nothing is translated for the player.** No label, no marker, no glow
    to say: read this. It is learned from where it stands.
20. **A room's name stands over each door that leads to it;** its saying
    runs along its walls, on pillars and on the stones made for writing.
    Writing stands nowhere else.
21. **A saying is cut whole.** If its stone is too short it is cut smaller,
    not cut off.
22. **The poems that were used to find words are not put into the game.**

### In caves (planned)

![A cave wall from before the script was made even](pictures/builders/cave-wall.jpg)

The oldest writing: deep scratches, not paint.

23. **Deep gouges, gone over many times,** wide where the hand began and thin
    where it ended. No bars yet; loops are made of short straight strokes.
24. **They are seen by the player's own light and its shadow.** A stroke
    that points at the light is hard to see; one must move to read a wall.
25. **One wall, one idea.** What it names is near by, or was.
26. **Not every scratch is writing.** Beasts have claws.
27. **The drier and more closed the cave, the more is left.** The builders
    are some 250 million years gone: what is left was buried or sealed.

## Mathematics

![The mathematics](pictures/builders/mathematics.jpg)

It has signs of its own, made of the bare wedges and loops. It is to be
simpler than ours, never the reverse.

28. **A line of reckoning runs between double lines.** Nothing else does.
29. **Quantities hang from a bar, deeds stand on one.** A deed takes what
    stands just before it. There are no brackets and no order of working.
30. **There is one ladder:** join, join by times, grow by times, one, two and
    three wedges.
31. **An undoing is the same sign the other way up.**
32. **Turning is counted in square corners.** A whole turn is 4. The one
    number of the circle is the *bow*, a quarter round over its radius
    (1.5708).
33. **A small loop over a quantity is a grain of it;** to heap grains is to
    undo that.
34. **A line that is carved is true.** Each is worked out by a test before.

| Told as | Deed | Ours |
|---|---|---|
| `+` | join | plus |
| `-` | unjoin | minus |
| `past` | reach past | minus, but never below nothing |
| `*` | join by times | times |
| `/` | share out | divided by |
| `^` | grow by times | power |
| `root` | what grew? | root |
| `log` | how often? | logarithm |
| `corner` | across a corner | √(a² + b²) |
| `uncorner` | back from across | √(a² − b²) |
| `tilt` | slope to turn | arctangent, in corners |
| `untilt` | turn to slope | tangent, in corners |
| `height` | turn to height | sine, in corners |
| `unheight` | height to turn | arcsine, in corners |
| `heap` | heap the grains | integral |
| `=` | is level with | equals |

The law of a gate, whole (`reckoning::GATE`). A test works it out as it is
carved and finds the same gate as our own formula in `gate.rs`:

```
way throat past bend / = slope
least slope tilt d.way * heap + = width
d.time d.way bow width * d.turn * corner uncorner = d.lived
```

## How it is told in code

Words apart by spaces, roots joined by `-`, numbers in ordinary figures. A
deed ends in `!`, `!<` if done, `!>` if to come; `~` before it is "not".

```
root person water drink!            below, a person drinks water
door ~be! within dark be!           there is no door; within it is dark
1 moon be!< moon break!<            the moon was one; the moon broke
```

![Sayings, with sounds and roots](pictures/builders/sayings.jpg)

## Every word

![The later words](pictures/builders/words-2.jpg)

**Kin and company:** mother = person, live, give (*nayuto*); father = person, seed, give (*nanito*); sibling = person, root, join (*nakaitu*); family = person, join (*natu*); ancestor = person, root (*nakai*); friend = person, hand, join (*nanongtu*); stranger = person, door (*nahe*); elder = person, time (*naye*); ruler = person, over (*naho*); teacher = person, word, give (*nalato*).

**Living together:** city = place, join (*hatu*); home = place, return (*hayong*); market = place, give, return (*hatoyong*); road = far, join (*haitu*); law = word, stone (*laka*); oath = word, hold (*lati*); trade = give, return (*toyong*); war = hand, break (*nongtai*); peace = hand, still (*nongmong*); justice = count, still (*laimong*).

**The body:** birth = door, live (*heyu*); health = body, live (*neyu*); sickness = body, break (*netai*); wound = skin, break (*kongtai*); heart = body, blood (*nenai*); bone = body, stone (*neka*); breath = body, air (*nesan*); voice = body, word (*nela*); hunger = food, wait (*nuyan*); old age = time, heavy (*yekan*).

**What is felt:** love = blood, join (*naitu*); hatred = blood, dark (*naisong*); anger = blood, fire (*naisu*); fear = dark, see (*songlu*); hope = light, wait (*sayan*); joy = light, within (*sahu*); grief = rain, within (*mihu*); courage = fire, within (*suhu*); shame = under, see (*hilu*); longing = far, dream (*haili*).

**What is thought:** wisdom = memory, deep (*lemo*); truth = word, light (*lasa*); lie = word, dark (*lasong*); secret = word, under (*lahi*); question = word, unknown (*lalong*); answer = word, return (*layong*); story = word, memory (*lale*); idea = dream, seed (*lini*); madness = dream, break (*litai*); beauty = light, see (*salu*).

**The unseen:** god = over, unknown (*holong*); soul = air, within (*sanhu*); ghost = person, air (*nasan*); demon = beast, dark (*nosong*); prayer = word, over (*laho*); blessing = word, live (*layu*); curse = word, die (*layai*); sacrifice = blood, give (*naito*); fate = time, stone (*yeka*); afterlife = world, die (*hongyai*).

**Land and weather:** sea = water, world (*mahong*); lake = water, still (*mamong*); ice = water, stone (*maka*); island = stone, water (*kama*); forest = seed, join (*nitu*); cave = stone, within (*kahu*); desert = world, dust (*hongko*); volcano = mountain, fire (*kusu*); earthquake = stone, wake (*kayo*); storm = wind, break (*saitai*).

**Time:** day = time, sun (*yese*); night = time, dark (*yesong*); dawn = sun, wake (*seyo*); dusk = sun, sleep (*seyi*); winter = time, cold (*yemu*); summer = time, fire (*yesu*); year = time, return (*yeyong*); beginning = time, root (*yekai*); past = time, memory (*yele*); future = time, dream (*yeli*).

**What lives:** bird = beast, air (*nosan*); fish = beast, water (*noma*); snake = beast, root (*nokai*); insect = beast, dust (*noko*); tame beast = beast, hand (*nonong*); egg = beast, seed (*noni*); flower = seed, light (*nisa*); fruit = seed, food (*ninu*); leaf = seed, skin (*nikong*); mushroom = seed, dark (*nisong*).

**What is made:** bread = food, fire (*nusu*); salt = stone, food (*kanu*); wine = water, dream (*mali*); cloth = skin, make (*kongte*); ship = tool, water, over (*tongmaho*); wheel = tool, turn (*tongtan*); blade = tool, break (*tongtai*); gold = metal, sun (*kise*); coin = metal, count (*kilai*); medicine = drink, live (*manyu*).

**Those who are sung of:** we = person, within, join (*nahutu*); mankind = person, world (*nahong*); guardian = person, see, hold (*naluti*); measurer = person, count (*nalai*); maker = person, make (*nate*).

**What they hold:** might = hand, mountain (*nongku*); almighty = hand, world (*nonghong*); kingdom = world, hold (*hongti*); glory = name, light (*losa*); work = hand, make (*nongte*).

**The worlds:** heaven = world, over (*hongho*); middle-earth = world, within (*honghu*); earth = world, stone (*hongka*); ground = stone, under (*kahi*); roof = stone, over (*kaho*).

**Mind and duty:** mind = memory, within (*lehu*); thought = word, within (*lahu*); duty = word, heavy (*lakan*); praise = song, over (*lanho*); wonder = unknown, see (*longlu*).

**When and how much:** first = count, root (*laikai*); after = time, wake (*yeyo*); eternal = time, still (*yemong*); every = thing, count (*talai*); holy = light, still (*samong*).

**From the story round it:** poem = word, song (*lalan*); poet = person, song (*nalan*); harp = tool, song (*tonglan*); feast = food, song (*nulan*); stable = place, beast (*hano*).

**The narrow house:** grave = place, die (*hayai*); house = place, live (*hayu*); wall = stone, hold (*kati*); key = tool, door (*tonghe*); soil = dust, root (*kokai*).

**Who is met there:** worm = beast, under (*nohi*); corpse = body, die (*neyai*); visitor = person, return (*nayong*); farmer = person, seed (*nani*); soldier = person, hand, break (*nanongtai*).

**How it is:** loneliness = within, cold (*humu*); loathing = blood, cold (*naimu*); dimness = light, sleep (*sayi*); silence = word, still (*lamong*); void = dark, world (*songhong*).

**Broken and mended:** ruin = place, break (*hatai*); restoration = break, join (*taitu*); prison = place, hold (*hati*); flood = river, break (*metai*); wilderness = world, unknown (*honglong*).

**What drives one on:** virtue = blood, light (*naisa*); goal = far, wait (*haiyan*); action = hand, live (*nongyu*); tears = rain, body (*mine*); flame = fire, live (*suyu*).

**The battle:** shot = fire, far (*suhai*); flag = skin, wind (*kongsai*); victory = hand, over (*nongho*); fame = name, world (*lohong*); monument = stone, memory (*kale*).

**What comes after:** spring = time, seed (*yeni*); tomorrow = sun, return (*seyong*); breeze = wind, child (*sainan*); garden = place, seed (*hani*); bridge = stone, river, over (*kameho*).

## What it owes

- **Cuneiform:** wedges, the deed last, the wider word first, words made of
  words. Not its hundreds of signs with many sounds each.
- **The Tai Viet script of the Tai Dam:** loops and running stems. Not its
  way of spelling sounds: this script has no letters.
- Its order is that of made languages, not grown ones. An older, less even
  form for the oldest places is proposed, not decided.
