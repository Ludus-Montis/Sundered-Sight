# Decision 0157-1: After 3b, an MVP dungeon by way of a body and combat, then the dark

- **Status:** accepted
- **Date:** 2026-12-30
- **Supersedes:** in part, Decision 0009's order of slices (the roadmap after terrain): slice 4
  was "something in the dark", and becomes slice 6. Decisions 0023-1 and 0023-2 stand, for
  slice 6.

## Decision
1. **The target is an MVP** (owner, 2026-12-30): one contained, hand-authored dungeon with
   movement, combat, and interacting with the environment and your own equipment. It needn't
   be polished, but the intent must show: what the character believes changes what the player
   does, and can be wrong. Slices 4 and 5 are chosen to reach it.
2. **It is done when** someone else can finish it, or die and start again, and can say what
   their character got wrong.
3. **Slice 4 is the body,** in four steps (Decision 0157-2 says how it works):
   - **4.1 Movement physics:** the capsule falls, jumps and is knocked back.
   - **4.2 Anatomy:** parts and joints as data, and an intended pose, drawn as simple shapes.
   - **4.3 Powered limbs:** the limbs are physical; hits stagger, disarm or knock down.
   - **4.4 Hands and equipment:** picking up, equipping and swinging a weapon at a post.
4. **4.1 and 4.2 can run in parallel;** 4.3 needs both. Slice 4's spec settles where they meet
   first, and each merges in small PRs.
5. **Slice 5 is combat and the dungeon:** a guard with a minimal mind, blows that land on limbs
   and joints (#89), then the whole run from entry to exit.
6. **Combat waits for anatomy** (owner): without limbs and joints to hit, a fight would be
   entirely placeholder.
7. **Crawling, mantling and climbing wait until after the MVP,** on the same body. So do a
   building tool (#156: box fills will do), drawn attacks (#91) and dismemberment.
8. **Slice 6 is "something in the dark"** as Decisions 0023-1 and 0023-2 settle it. Where an
   earlier Decision or spec says "slice 4" of light, acuity, recognition or making out more,
   it means slice 6, unless slice 5's spec takes a piece of it for the guard. Code comments
   that name slice 4 stay until the spec that settles what they cover renumbers them.
9. **Slice 3b finishes as settled** (spec 0130, ending with 3b.3c) before slice 4 starts: the
   dungeon relies on it.

## Rationale
"All that can be done is move a capsule around a small room" (owner). The slices so far each
proved a piece; none was a representative slice of the game. A fixed target says which parts
of each system are needed now and which can wait. Anatomy leads because combat, equipment and
later climbing all rest on it. 3b's hardness and kinds are what make this dungeon this game's:
the same knowledge applies to a wall, a weapon and an enemy.

## Alternatives
| Option | Reason rejected |
|---|---|
| Keep "something in the dark" as slice 4 | More perception before there is anything to do |
| All of movement (crawl, mantle, climb) before combat | Deep in one system, with equipment and objects still unplanned |
| A throwaway fight between capsules first | It would test none of the intended combat, which is decided by limbs and joints |
| A building tool before slice 4 | Box fills can make this dungeon (#156 captures it) |

## Premortem
Six months on, this has failed. Why?
- **The MVP became the whole game.** *Warning sign:* a sixth space or a second kind of enemy.
  *Guard:* anything new replaces something.
- **Every system is thin and none is fun.** *Warning sign:* nobody replays the fight. *Guard:*
  4.4's swing at a post has to feel right before there is a guard.
- **The premise became decoration.** *Warning sign:* ignoring touch and belief costs nothing.
  *Guard:* the guard and the exit both reward what was learned.
- **The dungeon came together only at the end.** *Warning sign:* steps shown in separate test
  rooms. *Guard:* its spaces are roughed out in 4.1, and every step is played there.
- **Anatomy grew for its own sake.** *Warning sign:* a part or property no movement, hit or
  swing reads. *Guard:* 4.2 holds only what the later steps' settled choices name (Decision
  0130-6).

## Consequences
- `docs/roadmap.md` lists slices 4 to 7 as above, with the steps and the dungeon's outline.
- Slice 4 gets its own spec when it starts. The dungeon's spaces are a proposal until a spec
  settles them.
- Code comments that name slice 4 for what is now a later slice are renumbered with that
  slice's spec, `THROWAWAY until 4` markers included; slice 4's own search finds them too.
