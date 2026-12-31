---
status: draft
---

# Spec 0184: A body

Roadmap slice 4. The capsule becomes a body: a jointed figure that falls, jumps, stumbles
when its leg is hit, drops what it holds, ragdolls and gets up; it picks up a weapon and
swings it. The body's shape is settled in Decision 0157-2: a capsule carries the hips, every
other part is a physical body on a powered joint, and one balance decides stability. All of
it is the simulation's truth, deterministic and headless; the client draws what is perceived
of it (#53).

**Unlocks:** slice 5, combat and the MVP dungeon (Decision 0157-1), whose guard uses the same
anatomy and whose hits land by limb and joint (#89).

## Who writes what
Settled with the owner (2026-12-31) for the whole slice: the agent interviews the owner for
each choice and Decision, writes this spec and the red tests in full, then the code in full,
and walks the owner through each step of the process, with the code shown.

## How this spec grows
As specs 0006 and 0130 did: only choices that shape later steps are settled up front, and
each step adds its own settled choices, the public API its tests assume and its acceptance
criteria when it starts.

## Steps
| Step | What the player sees | New pieces |
|---|---|---|
| **4.1 Movement physics** | The capsule walks as before, and falls, jumps the trench and is knocked back; the dungeon's spaces roughed out in fills | Velocity and being on the ground, behind the movement seam (#50, #88); how a reload or return reseeds the world (#158) |
| **4.2 Anatomy** | A jointed figure that stands and walks in place of the capsule | Parts, joints, limits and masses in content; the intended pose; the body's extent from its parts (#57); the pose in what the client is told |
| **4.3 Powered limbs** | It jumps with its own legs; a hit to the leg makes it stumble and catch itself, a harder one ragdolls it, and it gets up | The physics engine; the actual pose; terrain as collision shapes; balance; contacts and senses by part (#141) |
| **4.4 Hands and equipment** | Picking up and equipping one of two weapons, and swinging it at a post, where it bites or skids; a hit to the arm drops it | Objects; a grip; a blade swept through its swing; hardness deciding what it does |

4.1 and 4.2 can run in parallel once this spec settles where they meet; 4.3 joins them
(Decision 0157-1). Every step is played in the dungeon's own spaces.

## Settled
1. **A new spec for slice 4,** numbered after #184.
2. **A hybrid body** (owner, 2026-12-30; Decision 0157-2): carried hips, powered limbs, one
   balance; steady, staggered, down or getting up; the intended pose and the actual pose
   kept apart from the start, equal until 4.3. *Risks:* in Decision 0157-2's premortem.
3. **The order of steps** (Decision 0157-1): 4.1 and 4.2 in parallel, then 4.3, then 4.4,
   each merged in small PRs. Anatomy holds only what a later step's settled choice reads
   (Decision 0130-6).
4. **Abilities stay behind `World::ability(id, sense)`** (Decision 0169-6). Anatomy moves
   them onto body parts behind that one read (#141); "ability" means a capacity and how good
   it is.

5. **The capsule is the seam between 4.1 and 4.2** (owner, 2026-12-31; Decision 0184-1).
   4.1 owns the capsule (height, radius, step height, mass) and its motion (position,
   velocity, on the ground, facing); 4.2 reads the motion to make an intended pose and never
   moves the capsule; the client is told the pose from 4.2 only. *Risks:* in Decision
   0184-1's premortem.
6. **The physics engine is adapted in a crate of its own** (owner, 2026-12-31; Decision
   0184-2): `physics`, from 4.3, with plain data across, facts out and rules kept in
   `game-sim`, and a determinism job on Linux and Windows. *Risks:* in Decision 0184-2's
   premortem.
7. **`physics` adapts Rapier** (owner, 2026-12-31; Decision 0184-3), pinned, swappable
   behind the crate; its build and determinism feature follow later choices. *Risks:* in
   Decision 0184-3's premortem.
8. **Physics gives the same results on every platform** (owner, 2026-12-31; Decision
   0184-4): `enhanced-determinism` on, a Linux and Windows hash job, chaos by reseeding
   (#158), and the simulation's trigonometry through `libm`. A spike put its cost at 0 to 6%.
   *Risks:* in Decision 0184-4's premortem.
9. **The world ticks at 30 Hz; physics may take several steps a tick** (owner, 2026-12-31).
   Decision 0016-1 stands; `physics` steps Rapier in equal substeps of each tick, two (60 Hz)
   unless 4.3's tests show joints need more or fewer. Only physics' cost multiplies: by
   Decision 0184-4's spike, 50 figures at 60 Hz would take some 3 to 5 ms of a 33 ms tick.
   *Risks:* stiff motors still jitter at 60 Hz (warning sign: a standing figure trembles;
   then more substeps or softer motors); substeps creep up until physics dominates the tick
   (warning sign: past four; then revisit the motors, not the rate).
10. **The hips are carried while steady, and held by balance state once disturbed** (owner,
   2026-12-31; Decision 0184-5): real steps along a lifting foot path, joints with ranges of
   motion, no anchored feet, authored get-up poses. Mocks of options A to E are on the spike
   branch. *Risks:* in Decision 0184-5's premortem; its physical phase is 4.3's to make stable.
11. **Recovery climbs a ladder: ankle, hip, step, hop, brace** (owner, 2026-12-31; Decision
   0184-6), one balance rule choosing the rung, the first two while carried; seams kept for a
   learned controller later (#188). *Risks:* in Decision 0184-6's premortem.
12. **Walking is a procedural gait, computed from the body's data** (owner, 2026-12-31;
   Decision 0184-7): the ladder's stepping run as a cycle, every placement planned, bodies that
   differ walking differently. *Risks:* in Decision 0184-7's premortem.
13. **Terrain collides as meshes from the mesher, behind an API that takes volumes** (owner,
   2026-12-31; Decision 0184-8): Rapier triangle meshes from `surface` now, contacts from the
   distance field (#88) possible later behind the same calls. *Risks:* in Decision 0184-8's
   premortem.

## The owner's wants
From Decision 0157-2, to become acceptance criteria in the step that delivers each. They hold
for the player and for creatures alike.

| Want | Step |
|---|---|
| 1. An unhurt biped that stands, walks, turns, stops or takes a step up or down doesn't look unstable, and never staggers by itself | 4.2 (intended pose), 4.3 (actual pose) |
| 2. A hit to the leg can make it stumble; a light enough one doesn't | 4.3 |
| 3. A staggered body tries to regain its balance with its limbs: it recovers if it can place a foot in time, and falls if it can't, or if something stops the foot | 4.3 |
| 4. A hit to the arm can make that hand drop what it holds, which falls as its own object and can be picked up again | 4.4 |
| 5. An impulse beyond the body's stability ragdolls it, and it can get up | 4.3 |
| 6. The same hits give the same result | every step |

## Open, settled up front
The roadmap and Decision 0157-2's Consequences leave these for this spec, before 4.1 and 4.2
start. Each is settled with the owner one at a time, with its options, a recommendation and a
premortem (Decision 0103).

1. ~~Where 4.1 and 4.2 meet~~: settled, point 5 above.
2. ~~The physics engine's boundary~~: settled, point 6 above.
2a. ~~Which physics engine~~: settled, point 7 above.
2b. ~~How deterministic physics must be~~: settled, point 8 above.
2c. ~~How the hips hold the body up~~: settled, point 10 above.
3. ~~Terrain as collision shapes~~: settled, point 13 above.

## 4.1 Movement physics
The capsule walks as before, and falls, jumps the trench and is knocked back, in the
dungeon's spaces roughed out in fills (Decision 0157-1). It owns the capsule's motion
(Decision 0184-1): position, velocity, whether it is on the ground, and facing.

### Settled at its start (owner, 2026-12-31)
1. **Today's movement, extended** (choice A). On the ground, walking is as now, but speeding
   up and slowing down by point 8, and a knock-back adds a velocity that the ground's friction
   slows. In the
   air, gravity acts on the vertical speed, the horizontal one carries on, a wall still stops
   and slides it, a ceiling stops a rise, and landing is checked along the tick's whole path
   (#50). A drop deeper than a step is a fall, no longer refused (Decision 0016-2's one rule
   that changes). Spawning needs only free space, and the body falls to the ground (#57).
   Footing, sliding and touch's contacts stay. *Risks:* a fast fall passing through a thin
   floor (guard: landing checked at every terrain spacing along the path); a knock-back into a
   wall that shudders (guard: the part into the wall removed by the slide rule); slopes or
   overhangs needed after all (guard: box fills only until #156; a swept capsule against the
   distance field (#88) is the alternative then).
2. **A jump's push is set before take-off, and committed in the air** (owner, 2026-12-31,
   choice C2). A new `Command::Jump` (Space), carried out once, only from the ground. Holding
   it sets the push, from a hop to the full push over about 0.25 s; releasing launches. The
   take-off speed is the push over the mass (point 8): about 0.5 m high, 3.1 m/s, for the
   character unloaded. No steering in the air; the horizontal speed carries on.
   Standing, the hold shows as a crouch (4.2's pose); moving, there is no separate crouch: the
   walk carries on, the last stride lowers, and release launches at once. A jump just after an
   edge still counts for a tick or two. *Risks:* jumps feeling late (guard: a tap hops within a tick or two; the full hold stays
   short); fiddly to judge (guard: a full hold always clears the trench, with a margin).
3. **The jump's elements can be toggled while playing, to judge the feel** (owner,
   2026-12-31). Development keys, sent through the session as a development command so the
   simulation still decides: F5 cycles the style (push set before take-off, point 2; release
   cuts the rise; a fixed jump), F6 toggles steering in the air (off, or a share of the walking
   speed, from content). The default is point 2 without steering. All but the style the owner
   chooses go once chosen, so this is marked throwaway until that choice. *Risks:* the trial
   never ends (warning sign: three styles still in the code at 4.3; guard: 4.3's start asks
   for the choice); styles leak into creatures (guard: the toggle is the session's, for the
   character only).
4. **Knock-back is a push in the simulation's API, and four development keys** (owner,
   2026-12-31). `World::push(id, impulse)` takes an impulse in N·s (new `Mass` and `Impulse`
   types in `quantities`), the call 4.3's hits and 4.4's blows will make (Decision 0157-2's one
   balance); in 4.1 it changes the capsule's velocity by impulse over mass. In the client, I,
   J, K and M hit the character from the front, its left, its right and behind, at a strength
   from content, marked throwaway until 4.3's hits. A hazard in the dungeon waits for a spec
   that settles one. *Risks:* the keys linger (guard: the throwaway marker, removed by 4.3);
   pushes need a part in 4.3 (guard: the call gains a part; it still names the creature).
5. **The dungeon is a linear chain of box-filled rooms, a bespoke test area** (owner,
   2026-12-31, choice A; its design is for later). Entry (today's room, its chalk stretch
   kept), trench (0.9 m wide, 1.2 m deep, across the room, steps out at one end), store (two
   plinths for 4.4's weapons), guard room (open floor for slice 5), exit (blocked by a chalk
   wall, #105), joined by corridors 2 m wide and 2.5 m high: about 50 m by 10 m. Each space
   names a starting point in content, and `--start <space>` starts the character there, so
   any space can be tested without walking the rest (owner: a hub's one advantage). *Risks:*
   the trench wrong for the jump (guard: a test that a full jump at walking speed clears it
   and the weakest hop doesn't); sight's cost over some 30 regions (guard: measured in 4.1,
   #107 if needed).
6. **Reseeding on reload is deferred to slice 5** (owner, 2026-12-31: not a concern for this
   playtest). #158 stays captured; it is settled when the guard's mind or the hits first draw
   randomness, so no stream is built before a rule reads it. The simulation stays
   deterministic meanwhile (Decision 0184-4).
7. **Facing turns towards the intended move at a set rate** (owner, 2026-12-31: "the body
   should be felt to have weight"). A turn rate from content (a full turn a second to start);
   standing still or knocked back, facing stays (Decision 0184-1). 4.2's gait steps round to
   follow it. Facing something while moving another way waits for slice 5's fight. *Risks:*
   sluggish turns (guard: the rate is content, tuned in play); striding one way while moving
   another after a sharp turn (guard: 4.2 steps round within the turn).
8. **Handling comes from the body's mass and strength** (owner, 2026-12-31: weight felt,
   and body shape and load affecting handling). The legs push with a capped strength, and
   push over mass gives everything: walking reaches its speed over a fraction of a second
   (80 kg and 500 N: 1.5 m/s in about a quarter of a second) and slows the same way; the turn
   rate follows the mass and how it is spread; a jump's take-off speed is its push over the
   mass. Load (4.4) adds mass, so a loaded body starts, turns and jumps more sluggishly with no
   rule of its own. In 4.1 the capsule's mass and leg strength are content; from 4.2 the
   anatomy gives them, and content stops authoring them (as for size, Decision 0184-1); from
   4.3 a hurt leg's strength is lower. F7 toggles weighted and instant walking to compare,
   marked throwaway until the owner chooses. *Risks:* heavy feeling miserable (guard: masses
   and strength tuned in play, F7 to compare); numbers drifting from human (guard: start from
   80 kg and about 500 N, and a test that walking reaches speed within a set time).

## Open, settled at the start of each step
- **4.1:** settled above.
- **4.2:** the parts, joints, limits and masses in content; the intended pose; the body's
  extent (#57).
- **4.3:** the engine's dependency; balance and its states; contacts and touch by part (#141);
  hands put out before walking into a wall, by sight or first contact (owner, 2026-12-31;
  #140, #141).
- **4.4:** objects, the grip, the swing, and what hardness decides.
