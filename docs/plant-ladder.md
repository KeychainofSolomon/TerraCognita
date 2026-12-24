# The ladder of plants: a check of what comes after what

Asked for by the owner on 24 December 2026: "do a congruence and hierarchy
check for steps, we need this to be foolproof from earliest to most
complex". This page checks the land lab as it stands at 0.28.0 against
that, says where it fails, and sets down the ladder it should have. Nothing
here is built yet.

## Verdict

**Not foolproof.** The rebuild of 0.28.0 made sizes change by small steps.
It did not touch the ladder itself, which is still the first sandbox's
list of ten "inventions". That list has rungs missing, rungs in the wrong
order, and things on it that are not rungs at all. And three kinds of
change still leap although the test of leaps passes, because the test
looks at eight numbers and not at the rest.

## 1. The ladder today, rung by rung

| Today | Needs today | Fault |
|---|---|---|
| (the first film) | | Sound. But it has leaves from the start: a leaf picture is part of every kind. The first land plants had none |
| standing leaves | nothing | Two rungs in one: standing up, and leaves. Standing came first, on bare stems |
| a woody stem | standing | **A rung is missing before it: pipes that carry water.** Height needs pipes; wood is pipes laid down year on year. Today a plant goes from a film to wood |
| forking | a woody stem | **Wrong order.** Forking in two is the oldest thing land plants did, before leaves, wood and roots. And it shows only on plants of 3 m and more |
| whorls | a woody stem | Not a rung. Rings of boughs are a count (boughs at a joint) on a stem with a leader |
| seeds | a woody stem | **A rung is missing before it: spores carried by air**, and one more: keeping the young on the parent. Seeds need neither wood nor anything else today |
| flowers | seeds | Order sound. Comes far too soon in some seeds (52 million years) |
| blades (grass) | standing | **Wrong order.** Grass is a flowering plant and a late one. Today it can come third |
| floating leaves | standing | Order sound: floating plants are land plants gone back. But the leaf picture is swapped in one step |
| climbing | standing | **Incongruent.** It needs a stem and something to climb. Today it does nothing but mark mats |
| living off fungi | standing | Sound in kind (a loss, not a gain), not drawn by lot |
| roots | come with wood | Not on the list at all, though they are a rung. A thread at first, which is right |

## 2. What still leaps

The test `no_child_leaps` passes. It checks height, slenderness, width,
depth, splay, spray, wood, stems, and that at most one rung is gained. It
does not check:

| Leaps | How |
|---|---|
| **The picture** | What the grower makes is read off the numbers at borders: a herb becomes canes at 2 m, a bush becomes a tree at 3 m, wood counts from 0.12. The numbers cross smoothly; the plant on the screen changes whole. Forking is the worst of these |
| **Odd roots and trunks** | Walls of root, standing on roots, roots from boughs, swelling, thorns: each begins at 0.14 from nothing, and drops from 0.1 to nothing |
| **The leaf** | A leaf is one of sixteen pictures; changing it is a jump, however akin the two |
| **Feet** | Dry, wading, afloat: three states. A step is all there is |
| **Flower colour** | Drawn by lot when flowers first come |
| **All fungi** | Untouched by the rebuild. A fungus child is still handed a whole new form from a list, with fresh measures, and its rungs come at the old rate, two hundred times a plant's. Half the lab does not keep the rule |

## 3. Two rules for one thing

- **How tall a plant may stand** is set twice: by a rule ("without
  standing, 4 cm; else by its wood") and by a reckoning (a stem of its
  thickness and stiffness buckles). Only the reckoning should stay. A rule
  beside it hides whether the reckoning works.
- **The count of kinds in a line** means little since kinds split in half
  and near-twins are counted as one again. A measure of pace needs steps
  that are real changes.

## 4. The ladder as it should be

One table in the code, from which the lab draws rungs, the window names
them and a test checks them. Each rung: what it needs, its smallest form,
and which numbers it frees to slide. **Nothing may be on it that is only a
size or a share**; those slide without a rung.

| # | Rung | Needs | Smallest form | Frees |
|---|---|---|---|---|
| 0 | **A green film** (handed over from the water) | | a film one cell thick on wet ground | spread |
| 1 | **A skin that holds water** | 0 | a film that survives an hour dry | how dry a place it bears |
| 2 | **Standing** | 1 | a bare green stalk a few millimetres high | height, up to what a soft stalk bears |
| 3 | **Forking** | 2 | a stalk that splits once in two | how often it forks, the angle |
| 4 | **Spores on the air** | 2 | a spore case at a tip | spreading over dry ground |
| 5 | **Pipes for water** | 2 | one strand up the stalk | height and thickness beyond a hand |
| 6 | **A rooting thread** | 5 | a thread; before it, water only where a fungus partner holds the same ground | root depth, width, share |
| 7 | **A leaf** | 5 | a scale on the stalk | leaf size, number, and all the leaf's numbers |
| 8 | **Wood** | 5 | one thin ring | stiffness; thickening with age; bark |
| 9 | **A leader** | 3 | one fork that grows on while the other stays short | a main stem with side boughs; boughs at a joint (whorls are a count here) |
| 10 | **Keeping the young** | 4 | a large spore that stays on the parent | provision for the young |
| 11 | **Seed** | 10 | a kept spore with a coat | life away from wet ground; pollen on the wind |
| 12 | **Flower** | 11 | a few leaves about the seed that draw a carrier | lure, petals, carried pollen |
| 13 | **Fruit** | 12 | flesh about the seed | seed carried by what eats it |

**Not rungs**, since each is reached by slides and counts from the rungs
above, and may be lost again: grass (leaves that grow from the base, a
slide of rung 7 on a flowering plant); climbing (a slender stem that
leans on another: rungs 5 and 3, and a neighbour to lean on); floating
(feet); flesh (a thick stem, small leaves); thorns; odd roots; living off
a fungus (the green given up). A test should hold that none of these
needs a rung of its own.

## 5. What makes it foolproof

Tests that stand over the table, not over one run:

1. **No rung without its needs.** Checked on the table itself: every
   need points at an earlier row. Checked on every child: nothing has a
   rung without having what it needs.
2. **Every rung arrives in its smallest form.** The numbers a rung frees
   stand at their least in the child that gains it.
3. **No number moves that its rung has not freed.** A plant without rung
   5 cannot thicken; one without rung 3 has no fork count.
4. **No leap, for every number a kind carries**, not eight of them:
   roots, trunk, leaf, flower, feet, where it is at home. Whatever is
   added to a kind later is caught by the test without being named in it.
5. **No leap in the picture.** The same test on the grown shape: a child's
   shape differs from its parent's by no more than a set share, measured
   on the shapes themselves. This is the one that today's borders fail.
6. **Losses are allowed, and by steps.** A number may slide to nothing; a
   rung is not unlearnt in one child.
7. **The same for fungi**, on a ladder of their own, written with the
   ocean line since moulds come from the water too.

## 6. The order of work, checked the same way

The plan of five steps had its own fault of order: branching and leaves
are "step 4", but they cannot be drawn until "step 5", the one routine in
the grower for any plant. And step 2 changes the bottom of the ladder
after step 1 was built on the old bottom. Set right, the grower is built
in the order life built the plant, a rung at a time, each leaving a
working lab:

| # | Step | Was |
|---|---|---|
| A | The ladder as one table, with tests 1 to 4 and 6. The lab draws rungs from it. Fungi keep the rule too | new |
| B | The grower's one routine, begun at the bottom: a film, a stalk, a stalk that forks. Test 5 | part of 5 |
| C | Pipes, roots, leaves as scales, wood: each a part with its numbers | part of 4 |
| D | The leader and boughs; the leaf's own numbers; surfaces by the ocean line's patterns; colour from the light | 4 |
| E | Founders from the ocean line; the partner fungus; hosts | 2 |
| F | Multiplying: spores, kept young, seed, flower, fruit, with what carries them | 3 |
| G | The old routines, the sandbox, the browser pages removed | 5 |

E may come as soon as the ocean line's first stage is pushed; it does not
wait for D.

## Not checked

The table's rungs and their order are from general knowledge of how land
plants arose, not looked up for this page. They are to be checked against
the ocean line's `research/origins-of-life.md` and against sources before
step A is built.
