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
| 7. A non-graphic setting draws every body in at least a base layer; otherwise clothing is items worn, and a body can be drawn unclothed and anatomically whole (owner, 2027-01-01; #222) | When the drawn body gains a mesh |
| 8. No part of a body passes through another, in any pose (owner, 2027-01-01) | 4.2 (intended pose), 4.3 (actual pose) |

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
   it sets the push, from a hop (0.4 of the full push) to the full push over eight ticks, about
   0.25 s; releasing launches. The full push is the legs' strength for half a second (500 N:
   250 N·s), and the take-off speed is the push over the mass (point 8): 3.1 m/s, about 0.5 m
   high, for the character unloaded. Released within two ticks of leaving the ground, it still
   counts. No steering in the air; the horizontal speed carries on.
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
   kept), trench (0.75 m wide, 1.25 m deep, across the room, steps out at one end; 0.9 m at
   first, narrowed when its test showed a full walking jump clears 0.9 m by only 6 cm; 1 m
   since point 11, as a hop held on now climbs out), store (two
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

### Settled in play (owner, 2027-01-01)
9. **The body faces the camera, in first and third person alike** (owner, 2027-01-01: parity
   between the views; strafing natural in first person). Facing turns towards the camera's
   look at the turn rate; the body moves any way, slower sideways and backwards; the head
   follows the look within the neck's range (4.2). No free look: a free camera is a debug and
   cutscene tool (#197). Supersedes point 7's "towards the intended move" for a creature told
   where to look (`World::look`, `Command::Face`, sent by the client each frame from its
   camera); one never told, as the simulation's tests and later the NPCs, still faces its move.
   Speed follows the angle from facing: whole ahead, `SIDEWAYS_SHARE` (0.7) across,
   `BACKWARD_SHARE` (0.5) back, by the cosine between, in `world::tuning`.
   *Risks:* weight lost as the camera leads (guard: the turn rate, tuned); slow sideways and
   back moves (guard: their speeds, tuned); 4.2's gait must step sideways and back.
10. **The step height is the knee's, and a jump clears it with a margin** (owner, 2027-01-01:
   "step height should be determined by our anatomy, jump height ideally at least that";
   above it is mantling, #201). Until 4.2's anatomy, the capsule's step height is a share of
   its height (`KNEE_SHARE`, 0.28: 0.504 m for 1.8 m), no longer authored. A jump tucks the
   legs up over its rise, fully at its peak (`TUCK_SHARE` 0.35 of legs `LEG_SHARE` 0.5 of the
   height, times the jump's share of the full push), and stretches them once down, where there
   is headroom. A full jump's feet rise by the push over the mass plus the tuck
   (`Physique::jump_clearance`): 0.81 m for the character. `CLEARANCE_MARGIN` (1.25) times its
   step height is the baseline character's target, tested on the repository's content (about
   395 N for 80 kg at 1.8 m is the least that meets it); it is not every body's floor, and a
   weaker or hurt body loads and moves less freely (owner, 2027-01-01: "just the minimum to feel
   OK", to tune; at first content refused weaker bodies). Skill will scale the push and tuck (#200). The numbers
   are in `game_sim::world::tuning`, with the jump's. *Risks:* shares wrong for other bodies
   (guard: throwaway until 4.2); a wanted body refused (guard: mantling, #201, not a looser
   margin); jumps too easy (guard: the tuck grows with the charge, the trench test).
11. **A stub mantle, until 4.4's grip** (owner, 2027-01-01: "stub a mantling entrypoint with
   more fixed values"; the dungeon being easy is fine, it is terrain to practise on). A body in
   the air that meets a ledge it is moving towards, the ledge's top above its feet and within
   `MANTLE_REACH_SHARE` (0.6) of its height above them, catches it where there is room to stand
   on top, and climbs on over `MANTLE_TIME` (0.8 s): up, then over, with no control
   meanwhile. Walking into a ledge, or meaning no move, catches nothing. `Motion::mantling`
   says it is climbing. The one entry point is `mantle::catch`, marked THROWAWAY until 4.4 (the
   real mantle, #201). The trench widens to 1 m, so a full jump still clears it in flight while
   a short hop held on catches the far edge. *Risks:* everything under reach climbable (fine
   for a practice area; the reach is a constant); lost control in a mistimed catch (guard: only
   while moving towards the ledge); 4.4 fitted around the stub (guard: one entry point).
12. **R resets the character** (owner, 2027-01-01: "a reset key would come in handy"; the
   reset key only, no automatic return from a fall out of the world). A development command,
   `Develop::Reset`, puts the character back where the session began, at rest, facing north,
   its trial kept (`World::reset_creature`; `WorldError::NoRoom` if its body wouldn't fit).
   THROWAWAY with the development commands. *Risks:* pressed by accident (guard: away from
   WASD and Space); kept as a cheat (guard: the throwaway marker).
13. **Play starts in the trial the owner chose, and pushes are 200 N·s** (owner, 2027-01-01:
   "I find myself setting the jump to release cuts and air steering on, set those as the
   default for now"; "raise the push to 200"). The character's `trial` in `room.json5` (`jump`:
   `set_before_take_off`, `release_cuts_the_rise` or `fixed`; `air_steering` and `weighted`,
   on or off) is the trial the session starts it in, through `host::Development::trial`;
   F5 to F7 still change it. The simulation's own default stays point 2's, for its tests.
   `push` is 200 N·s, 2.5 m/s for 80 kg; still small against weighted legs, so 4.3's balance
   wants a harder knock (owner). THROWAWAY with the trial.
14. **Shift runs** (owner, 2027-01-01: "movement does feel quite slow"; "build the run").
   Held, either Shift sends `Command::Run(true)` (`World::run`): the legs bring the body to its
   `running_speed` from content (3 m/s, a jog, for the character; no slower than its walk)
   by the same strength over mass, and `SIDEWAYS_SHARE` and `BACKWARD_SHARE` slow it the same
   way. A walking jump carries the run's speed. *Risks:* the trench trivial from a run (fine:
   a practice area); one speed for every ground (guard: a gait and footing from 4.2 on).

### PRs
Stacked, each one step reviewable in a sitting, red tests first on each `feature/` branch:
1. **Quantities:** mass, force, impulse, velocity and turn rate (R1).
2. **Motion:** velocity, gravity, falls and landing, handling from mass and strength, pushes,
   facing, spawning into free space (R2 to R8).
3. **Jump and the trial:** the jump, its styles and steering in the air, and the development
   commands through the session (R9, R10).
4. **The dungeon:** its fills and starting points, and `--start` (R11).
5. **The client's keys:** Space, I, J, K, M, F5, F6, F7 (R12).

### Public API the tests assume

##### `quantities`
| Item | Shape |
|---|---|
| `motion::Mass` | `Copy`, `Debug`, `PartialEq`, `PartialOrd`. `from_kilograms(f64) -> Result<Mass, MassError>`: finite and above zero; `kilograms(self) -> f64` |
| `motion::Force` | As `Mass`, in newtons, finite and not negative: `from_newtons`, `newtons` |
| `motion::Impulse` | `Copy`, `Debug`, `PartialEq`: a vector in newton-seconds. `from_newton_seconds(x, y, z) -> Result<Impulse, ImpulseError>`: finite; `along(Direction, f64 newton-seconds)`; `x`, `y`, `z` in N·s |
| `motion::Velocity` | `Copy`, `Debug`, `PartialEq`: a vector in metres per second. `from_metres_per_second(x, y, z)`: finite; `ZERO`; `x`, `y`, `z`; `speed(self) -> Speed`; `horizontal(self) -> Velocity`; `displacement_in(self, SimDuration) -> WorldDisplacement`; `plus(self, Velocity) -> Velocity`; `Impulse::over(self, Mass) -> Velocity`, the change of velocity a push gives a mass |
| `motion::TurnRate` | `Copy`, `Debug`, `PartialEq`, `PartialOrd`: turns per second, finite and above zero. `from_turns_per_second`, `turns_per_second`; from PR 4, `const fn from_degrees_per_second(NonZeroU32)`, for constants |

##### `game_sim`
| Item | Shape |
|---|---|
| `world::Capsule` | `Copy`, `Debug`, `PartialEq`; public fields `height`, `radius`, `mass: Mass` (Decision 0184-1). Its size moves here from `Physique`. `step_height(&self) -> WorldDistance`: its knee height, a share of its height (point 10) |
| `Physique` | Public fields `capsule: Capsule`, `walking_speed: Speed`, `strength: Force` (the legs' push), `turn_rate: TurnRate`, `senses` |
| `world::Motion` | `Copy`, `Debug`, `PartialEq`; public fields `position: WorldPosition`, `velocity: Velocity`, `on_ground: bool`, `facing: Direction` (horizontal), `mantling: bool` (point 11) |
| `World::motion_of(&self, EntityId) -> Option<Motion>` | Where the creature's capsule is and how it moves; `None` for an unknown id. `position_of` stays, as `motion_of`'s position |
| `World::push(&mut self, EntityId, Impulse) -> Result<(), WorldError>` | A push on the creature: its velocity changes by the impulse over its mass at once; `UnknownEntity` for an unknown id |
| `World::begin_jump(&mut self, EntityId)`, `World::jump(&mut self, EntityId)` | Each `-> Result<(), WorldError>`: the press and the release of a jump (point 2). A release with no press, or off the ground past the grace ticks, does nothing |
| `World::spawn_creature` | Now needs only free space at `at` for the capsule; the creature falls from there. `SpawnError::NoRoom` if the capsule overlaps solid; `NoGround` goes |
| `world::Trial`, `World::set_trial(&mut self, EntityId, Trial)`, `World::trial_of(&self, EntityId) -> Option<Trial>` | **THROWAWAY until the owner chooses (point 3):** `Trial { jump: JumpStyle, air_steering: f64, weighted: bool }`, `JumpStyle::{SetBeforeTakeOff, ReleaseCutsRise, Fixed}`; the default is `SetBeforeTakeOff`, no steering, weighted |
| `world::GRAVITY` | 9.81 m/s² downward, the one place it is named |
| `World::run(&mut self, EntityId, bool) -> Result<(), WorldError>`, `Physique::running_speed: Speed` | Point 14: run at the running speed, or walk again |
| `World::look(&mut self, EntityId, Direction) -> Result<(), WorldError>` | Point 9: the creature faces the look's horizontal part from the next step, and walks any way at a share of its speed by the angle; `UnknownEntity` for an unknown id |
| `World::reset_creature(&mut self, EntityId, WorldPosition) -> Result<(), WorldError>` | **THROWAWAY (point 12):** back at rest at the place, as if freshly spawned, body and trial kept; `UnknownEntity`, or `NoRoom` (new) if its body wouldn't fit |
| `Physique::jump_clearance(&self) -> WorldDistance` | How high a full jump lifts its feet: the push over the mass, plus the tuck (point 10) |
| `world::tuning` | The tuning constants, public: `KNEE_SHARE`, `LEG_SHARE`, `TUCK_SHARE`, `CLEARANCE_MARGIN`, `PUSH_TIME`, `FULL_HOLD`, `HOP`, `GRACE`, `CUT`, `MANTLE_REACH_SHARE`, `MANTLE_TIME`, `SIDEWAYS_SHARE`, `BACKWARD_SHARE` |

##### `api` and `host`
| Item | Shape |
|---|---|
| `Command::BeginJump`, `Command::Jump` | The jump's press and release |
| `Command::Develop(Develop)` | **THROWAWAY until 4.3's hits and the owner's choices:** `Develop::Push(Side)`, `Side::{Front, Left, Right, Behind}` (not `From`, which would hide Rust's own trait), a push on the character from that side of its facing; `Develop::CycleJumpStyle`, `ToggleAirSteering`, `ToggleWeighted` |
| `host::Development`, `PlaySession::developing_with(Development)` | **THROWAWAY, as above:** the push's size (N·s, default 40) and the share steering in the air gives when on (default 0.3); `game` sets them from content |
| `PlaySession::command` | Maps each to the world's calls for the character |

##### `game` and the content
`room.json5` becomes the dungeon: its fills (point 5) and `spaces: { entry: [x, y, z], … }`,
a starting point per space. The `character` loses `spawn` and gains `start` (a space, default
`entry`), `mass` (kg), `strength` (N), `turn_rate` (turns a second), `air_steering` (a share of
the walking speed, for the trial) and `push` (N·s, the development keys' strength); its
`height` and `radius` make its capsule; it no longer authors `step_height` (point 10). Each
is checked (`each_invalid_value_is_refused_with_its_file` gains them, and a body too weak to
clear its step height). `--start <space>` overrides
`start`; an unknown space is refused at launch, naming it.

### Requirements and acceptance criteria
Test names in brackets. Unless a test says otherwise, the body is the character's: 80 kg,
500 N, 1.5 m/s, a turn a second.

##### R1: Quantities (`quantities/tests/motion.rs`)
- Mass, force, impulse, velocity and turn rate refuse values that aren't finite, and mass and
  turn rate those not above zero, force those below it. [`each_motion_quantity_refuses_what_it_cannot_be`]
- An impulse over a mass is the change of velocity, in each axis: 40 N·s over 80 kg is
  0.5 m/s. [`an_impulse_over_a_mass_is_a_change_of_velocity`]
- A velocity over a duration is a displacement; its speed is its length; its horizontal part
  drops `z`. [`a_velocity_moves_by_its_speed_over_time`]

##### R2: At rest a body stays put (`game-sim/tests/motion.rs`)
- Spawned in free space above ground, a body falls, lands, and then neither moves nor turns
  over 10 s: on the ground, zero velocity. [`a_body_at_rest_stays_put`]
- Spawning overlapping solid is refused. [`spawning_inside_solid_is_refused`]

##### R3: Handling comes from mass and strength (`game-sim/tests/motion.rs`)
- Walking from standing reaches the walking speed in the time mass × speed / strength gives
  (within a tick), not at once; stopping slows to standing the same way.
  [`walking_speeds_up_by_its_strength_over_its_mass`, `stopping_slows_by_the_same_push`]
- A body twice as heavy, as strong, takes twice as long. [`a_heavier_body_is_slower_to_start`]
- Steps are still climbed and descended within the step height, walls still slid along.
  (Slice 2's and 3b's walking tests, with time to reach speed.)

##### R4: Falls (`game-sim/tests/motion.rs`)
- Walking off a drop deeper than the step height falls, no longer refused; it lands on the
  surface below, its feet on it, on the ground. [`walking_off_a_ledge_falls_and_lands`]
- A fall's speed grows by gravity: dropped from rest, after 0.5 s it has fallen
  ½ g t² within a centimetre. [`a_fall_speeds_up_by_gravity`]
- A fall from 10 m onto a floor one terrain spacing thick lands on it, never through.
  [`a_long_fall_never_passes_through_a_thin_floor`]
- Its contacts are as on the ground once landed: the solid underfoot.
  [`a_landed_body_feels_the_ground_underfoot`]

##### R4a: In the air the whole body collides (`game-sim/tests/motion.rs`; found in play, 2027-01-01)
- A body in the air meets solid from just above its feet, not from its step height: meeting a
  step below its top, it stops at the step's side and never sinks into it.
  [`a_body_in_the_air_is_stopped_by_a_step_it_meets_below_its_top`]
- Falling into a trench, it lands clear of both sides and walks along it; solid behind it
  doesn't stop it moving away. [`a_body_falling_into_a_trench_lands_clear_of_its_sides_and_walks_along_it`]
- Steering into a wall in the air, it slides along the wall as on the ground.
  [`a_body_steering_into_a_wall_in_the_air_slides_along_it`]
- Only solid lying ahead of a move stops it in the air, at any level, so in a corner the wall
  it slides along never lets it into the other, even dropping past a lip beside it.
  [`a_body_in_the_air_stays_clear_of_both_walls_of_a_corner`,
  `a_body_falling_past_a_lip_beside_a_wall_stays_clear_of_the_wall`,
  `a_jump_at_the_top_of_the_trench_stairs_stays_out_of_the_north_wall`]
- A body dropping off an edge, its rim over the floor it left, is pushed clear of the edge's
  side as it falls, and walks on once down. [`a_body_dropping_off_an_edge_is_pushed_clear_of_it`]

##### R4b: Stepping down beside a lip (`game-sim/tests/motion.rs`, `game/tests/content.rs`; found in play, 2027-01-01)
- A body whose rim reached over a lip as a step, stepping down to where that lip is a wall
  beside it, brushes clear of it, up to its radius, and goes on along it; walking straight at a
  wall still stops still. [`stepping_down_beside_a_lip_brushes_clear_of_it`,
  `walking_down_the_trench_stairs_beside_its_side_goes_on_down`]

##### R5: Pushes (`game-sim/tests/motion.rs`)
- A push changes the velocity by the impulse over the mass at once, and the legs slow it back
  to what the creature intends by their strength. [`a_push_moves_a_body_and_its_legs_stop_it`]
- A heavier body is moved less by the same push. [`a_heavier_body_is_pushed_less`]
- A push into a wall slides along it or stops against it, its position never trembling.
  [`a_body_pushed_into_a_wall_stops_still`]
- A push off the ground carries on through the air. [`a_push_in_the_air_carries_on`]
- An unknown id is refused. [`pushing_an_unknown_creature_is_refused`]

##### R5a: A reset (`game-sim/tests/motion.rs`, `host/tests/session.rs`; point 12)
- A reset puts a body at rest where asked, facing north, meaning no move; into solid, or of
  no creature, it is refused. [`a_reset_puts_a_body_at_rest_where_asked`,
  `a_reset_into_solid_or_of_no_one_is_refused`]
- `Develop::Reset` returns the character to where the session began.
- A session developing with a trial starts the character in it, and the dungeon's content
  starts it in the owner's (point 13). [`a_session_developing_with_a_trial_starts_the_character_in_it`,
  `the_character_starts_with_its_trial`]
  [`a_development_reset_returns_the_character_to_where_it_began`]

##### R6: Facing (`game-sim/tests/motion.rs`)
- Facing turns towards an intended move at the turn rate, not at once: reversing takes half a
  second at a turn a second. [`facing_turns_towards_the_move_at_its_rate`]
- Stopping, or a push, leaves facing as it was. [`facing_stays_when_stopped_or_pushed`]

##### R6a: Facing the look (`game-sim/tests/motion.rs`, `host/tests/session.rs`; point 9)
- A body told where to look turns that way at its rate, not to its move.
  [`a_body_told_where_to_look_turns_that_way_not_to_its_move`]
- It walks at its walking speed ahead, `SIDEWAYS_SHARE` of it sideways and `BACKWARD_SHARE`
  back. [`a_body_walks_slower_sideways_and_backwards_than_ahead`]
- A body never told where to look walks at full speed any way, facing its move.
  [`a_body_never_told_where_to_look_walks_at_full_speed_any_way`]
- An unknown id is refused. [`looking_for_an_unknown_creature_is_refused`]
- `Command::Face` turns the character to look, and it walks sideways slower.
  [`face_turns_the_character_to_look_and_walk_sideways_slower`]

##### R6b: Running (`game-sim/tests/motion.rs`, `host/tests/session.rs`; point 14)
- Told to run, a body speeds up by strength over mass to its running speed; sideways it runs
  at `SIDEWAYS_SHARE` of it; let go, it walks again. [`running_reaches_its_running_speed_by_the_same_strength`,
  `running_sideways_is_slower_by_the_walks_share`, `letting_go_of_the_run_walks_again`]
- An unknown id is refused. [`running_for_an_unknown_creature_is_refused`]
- `Command::Run` walks the character further in a second. [`running_walks_the_character_further`]
- Either Shift runs (`bevy-client/src/keys.tests.rs`). [`either_shift_runs`]
- Content refuses a run slower than the walk (`each_invalid_value_is_refused_with_its_file`).

##### R7: The jump (`game-sim/tests/jump.rs`)
- A full hold from the ground lifts the feet the height push² / (2 g m²) gives plus the tuck,
  within a centimetre, and lands again. [`a_full_jump_lifts_the_feet_by_its_rise_and_its_tuck`]
- A tap rises less; a longer hold, up to the full time, more.
  [`a_longer_hold_jumps_higher_up_to_the_full_push`]
- A heavier body jumps lower with the same strength. [`a_heavier_body_jumps_lower`]
- A walking jump carries its horizontal speed and clears the 1 m trench; the weakest hop,
  let go at the release, doesn't.
  [`a_walking_jump_clears_the_trench_and_a_hop_does_not`]
- In the air, a jump does nothing; released just past an edge, within two ticks, it still
  counts.
  [`a_jump_needs_the_ground_or_a_moment_after`]
- A ceiling stops the head's rise; the legs still tuck beneath it. [`a_ceiling_stops_a_jump`]
- With no steering, the intended move in the air changes nothing.
  [`a_jump_is_committed_in_the_air`]

##### R7a: The step height and the tuck (`game-sim/tests/jump.rs`; point 10)
- The step height is `KNEE_SHARE` of the height. [`the_step_height_is_the_knee_height`]
- The clearance is the full rise and the tuck, lower for a heavier body, and the character's
  clears its step with the margin. [`the_clearance_is_the_full_rise_and_the_tuck`]
- A full walking jump lands on a ledge above the step height, within the margin; a hop
  doesn't reach it. [`a_full_jump_lands_on_a_ledge_above_its_step_height`,
  `a_hop_does_not_reach_a_ledge_above_its_step_height`]
- The repository's character clears its step with the margin, and a body too weak to jump its
  step still loads. [`the_character_clears_its_step_with_the_margin`,
  `a_body_too_weak_to_jump_its_step_loads`]

##### R7b: The mantle stub (`game-sim/tests/jump.rs`; point 11, THROWAWAY until 4.4)
- A jump at a ledge too high to clear, within reach, catches it and stands on it after
  `MANTLE_TIME`. [`a_jump_at_a_ledge_too_high_to_clear_catches_it_and_climbs_on`]
- While climbing it only rises, taking no control. [`a_mantle_takes_no_control`]
- A ledge out of reach isn't caught; nor is one met meaning no move, or walked into.
  [`a_ledge_out_of_reach_is_not_caught`, `a_ledge_is_caught_only_while_moving_towards_it`,
  `walking_into_a_ledge_does_not_mantle`]
- A hop held towards the trench's far side catches its edge and climbs out; a full jump clears
  it in flight. [`a_hop_held_towards_the_far_side_catches_its_edge_and_climbs_out`]

##### R8: Spawning and touch keep working (`game-sim/tests/touch.rs`, `world.rs`)
- 3b's touch tests pass with spawning into free space.

##### R9: The trial's styles (`game-sim/tests/jump.rs`) (THROWAWAY until the owner chooses)
- Release cuts the rise: the full speed at the press; a release while rising cuts the upward
  speed, so the jump is lower. [`the_release_style_cuts_the_rise`]
- Fixed: the press launches the full jump. [`the_fixed_style_jumps_at_the_press`]
- Steering in the air moves by the intended move at its share of the walking speed.
  [`steering_in_the_air_follows_the_move_at_its_share`]
- Unweighted, walking starts and stops at once, as before. [`unweighted_walking_is_instant`]

##### R10: Commands (`host/tests/session.rs`)
- Jump commands reach the world: a press and release launch the character.
  [`jump_commands_make_the_character_jump`]
- A development push from the front moves the character backwards from its facing; each side
  pushes its way. [`development_pushes_come_from_each_side_of_the_facing`]
- The development toggles change the character's trial. [`development_toggles_change_the_trial`]

##### R11: The dungeon (`game/tests/content.rs`, `walk.rs`, `sundered-sight/tests/launch.rs`)
- The repository's dungeon loads, with its five spaces and their starting points.
  [`the_dungeon_loads_with_its_spaces`]
- The character starts at its `start` space, or the one `--start` names; an unknown space is
  refused, naming it. [`the_character_starts_in_its_space`, `an_unknown_start_is_refused`]
- `--start <space>` is read from the command line, at most once, and not passed on.
  [`a_starting_space_is_read_from_the_command_line`,
  `a_missing_or_repeated_starting_space_is_an_error`]
- In the dungeon, a full walking jump clears the trench and the weakest hop, let go at the
  release, falls in, and the steps lead out. [`the_trench_is_cleared_by_a_full_jump`, `the_trench_steps_lead_out`]
- New content values are checked. (`each_invalid_value_is_refused_with_its_file`)

##### R12: The keys (`bevy-client/src/keys.tests.rs`)
- Space down is `BeginJump`, Space up `Jump`; I, J, K and M are development pushes from the
  front, left, right and behind; F5, F6 and F7 the trial's toggles; R the reset (point 12).
  [`the_jump_and_development_keys_map_to_commands`]

##### R13: The development line (`host/tests/session.rs`) (THROWAWAY until the owner chooses the jump)
- The session shows the trial as a line of text (`Update::Development`) from the first updates,
  again only when it changes: the jump's style, and air steering and weighted walking on or
  off, with their keys. The charge isn't shown; 4.2's legs show it (owner, 2027-01-01).
  [`the_session_shows_the_trial_as_a_development_line`]
- It shows the character's speed to a tenth of a metre a second, sent again when that changes
  (owner, 2027-01-01). [`the_development_line_shows_the_characters_speed`]
- Above the trial, it names the build played and where the character's feet are, to a
  centimetre (owner, 2027-01-01: to report where play goes wrong). A release's zip holds
  `BUILD.txt` beside `content/`, the version and branch (`ci/release/package.py`); the game
  reads it (`game::build_beside`), and run from the repository the build is `local`.
  [`the_development_line_shows_the_build_and_the_characters_position`,
  `the_development_line_follows_the_character`, `the_build_is_read_from_beside_the_content`,
  `test_a_build_file_names_the_version_and_branch_for_the_game_to_show`]
- Below that, which way the character faces and the last look and move the session was
  told, as compass degrees (0 north, 90 east; `none` before any); and the client shows the
  keys held, bottom left (owner, 2027-01-01: feedback to give when play goes wrong).
  [`the_development_line_shows_the_facing_the_look_and_the_move`,
  `held_keys_are_named_plainly_in_order`]

### Done when
The headless crates' and the client's tests pass, clippy is clean, and in
`cargo run -p sundered-sight` the character walks from the entry, jumps the trench (or falls in
and climbs out by the steps), is knocked back by I, J, K and M, and F5 to F7 change how it
feels.

**Done** (owner, 2027-01-01, after three rounds of play): points 1–8 as first settled, and
points 9–14 from play (facing the camera, the knee-high step and tuck, the stub mantle, the
reset, the starting trial and harder pushes, the run), with the fixes play found (R4a, R4b),
in PRs #191–#211. Carried on: the head and strafing steps, and the charge on the legs (4.2);
low catches as stumbles, and hands before a wall (4.3); the mantle proper (#201, 4.4);
skill in jumping (#200); the free camera (#197).

## 4.2 Anatomy
A jointed figure that stands and walks in place of the capsule. Anatomy reads the capsule's
motion and makes an intended pose from it, never moving the capsule (Decision 0184-1); the
parts give the capsule its size and mass, and the client is told the pose.

### Settled at its start (owner, 2027-01-01)
Settled one question at a time, from the open list below, with mocks on a canvas shared with
the owner.

1. **A biped of 22 parts on 21 joints** (owner, 2027-01-01, choice C; Decision 0184-9): the
   pelvis, abdomen, lower and upper chest; a neck and the head; each side a collarbone, upper
   arm, forearm and hand; each leg a thigh, shin, foot and toes. The parts are the physical
   skeleton, each a mass, a size and a collision shape; the list is content. Mocks of A (16),
   B (13) and C are on a canvas shared with the owner. *Risks:* in Decision 0184-9's
   premortem.
2. **One body plan, with each body's proportions** (owner, 2027-01-01, choice C; Decision
   0184-10): the plan holds the parts, joints, limits and default shares from a human
   measurement table; a body gives its height, mass and ranged sliders for its frame and its
   flesh (some 24; Decision 0184-10 lists them), muscle and fat apart. Male and female presets are
   numbers in content, never read as labels. A drawn rig of many more bones is the client's,
   over the parts. *Risks:* in Decision 0184-10's premortem.
3. **The pose is a whole-body solve, started each tick from an exact one** (owner,
   2027-01-01; Decision 0184-11): one seam, targets in and pose out; a closed-form start
   (legs to planned feet, spine and neck by shares, arms clear of the hips, key poses), then
   a fixed number of rounds towards balance, hands and look, with planted feet and limits
   as hard bounds; the refinement can be turned off per body. As built in PR 5: balance is
   its goal until 4.4 brings the hands (the start already holds the head on the look). Each
   round leans the trunk (the pelvis its share, point 10's machinery) to bring the balance
   point, the centre of mass carried down along gravity and the legs' acceleration, over the
   capsule's axis as the rest pose's balance stands over its ankles, with 3 cm of slack so
   the legs' swing rocks nothing, and never past the 10° the capsule holds (point 5). The
   gait steps once a tick and every round solves the legs to the same feet; a last pass
   holds every joint but the thighs' and shins' (which carry the planted feet) to its range,
   a foot tilting about its ankle, which stays put. *Risks:* in Decision 0184-11's
   premortem.
4. **Surface elements give the physical body its outer shape** (owner, 2027-01-01, choice B;
   Decision 0184-12): eighteen rigid elements fixed on parts (chest, upper back, belly, seat,
   shoulder, upper arm, forearm, thigh front and back, calf), flesh on both sides of every
   joint that bends far, sized by ranged sliders, colliding and adding mass. They collide
   with everything but their own part, so a joint bends only until flesh meets (no calf
   through thigh in a crouch). The client is told the shape once and the pose each tick, its
   rig within a tolerance of the physical surface. Soft elements wait for #190, worn layers
   for #222, bones, organs and joints as targets for #223. *Risks:* in Decision 0184-12's
   premortem.
5. **The capsule is round, round the whole standing figure, until 4.3** (owner, 2027-01-01,
   choice A; #57): the standing height, and a radius round the standing footprint with the
   arm swing and the shoulders (about 0.24 m for the character), worked out once per body.
   Pressing against walls and turning sideways through gaps come with 4.3's parts colliding
   for themselves. A rounded footprint that turns with the facing (C) was set aside: it
   reworks 4.1's collision for what 4.3 replaces. Mocks of both and of 4.3's are on the
   owner's canvas. Two settled in PR 4 (owner, 2027-01-01): **the legs may stride out of
   it** (choice A): the trunk, arms and head stay inside in every gait, and the whole body
   standing, crouched and tucked, while a striding foot reaches past it until 4.3's parts
   collide, a toe passing up to about 0.3 m into a wall mid-stride and the closing step
   bringing it back. A capsule round the running stride (about 1.2 m across) and strides
   short enough to stay inside (a shuffle) were set aside. And **it holds the lean** (choice
   A): its radius is worked out with the body leaned its most (10°, point 10) each way as
   well as with the arms swung, about 7 cm wider than round the upright figure. Capping the
   sideways lean, or leaning about the chest with the hips thrown out, were set aside. One
   settled in PR 6, on the real biped (owner, 2027-01-01): **the arms may reach out of it
   too**: it holds the trunk, head and collarbones, leaned, about 0.28 m round for the
   character, where holding the 0.79 m arms swung 30° and leaned took 0.6 m (hanging arms
   0.41 m, swung 15° 0.47 m, both set aside). *Risks:* a lean or reach leaving the circle
   (guard: R21's test); toes, hands and elbows seen in walls, and
   the character stopping short of walls (warning signs in play; 4.3 answers both); the
   radius jumping with the sliders (guard: tested against the dungeon's 2 m doors across
   their ranges).
6. **Every movement value comes from the parts** (owner, 2027-01-01, choice A; Decision
   0184-13): the step height from the knee, the legs from the hip, the tuck from the tuck
   pose within the flesh's limits, the mantle's reach from the upper chest, mass and its
   spread from the parts, strength from the legs' muscle times its quality, speeds from leg
   length (the Froude number), and the turn rate from strength against the body's resistance
   to turning. Muscle quality is a slider of its own, so strength isn't read off looks alone.
   Constants in `tuning.rs` keep today's character at today's values. *Risks:* in Decision
   0184-13's premortem.
7. **The character knows its own body by a body sense** (owner, 2027-01-01, choice A;
   Decision 0184-14): proprioception joins the senses, exact for now; perception carries the
   body on the character's presence belief, its shape with the belief and its pose as an
   update of its own each frame, made each tick into a pose the simulation reuses; the client draws the parts in place of the capsule marker.
   Third person stays drawn from belief, not a sight cone (#85). How other senses show is
   #226. *Risks:* in Decision 0184-14's premortem.
8. **The head follows the look, neck first, then the upper spine** (owner, 2027-01-01,
   choice A): the camera's look (4.1 point 9) is shared out over the two neck joints up to
   their limits, then a small share of twist in the upper spine, from content; past that the
   head waits at its limit while the body turns round. The head turns at a rate of its own,
   quicker than the body's, so it never snaps. Sight will look out of the head (#84), and
   first person sits at the eyes. The eyes take the look first once they are parts, with
   #84's gaze (owner: "eventually C"). *Risks:* a twisted torso while strafing (guard: the
   spine's share small); first person inside the chest or skull at the pitch limits (guard:
   the camera at the eyes, the neck's pitch limits from content).
9. **The gait plans steps in any direction** (owner, 2027-01-01, choice A): each foot's next
   placement planned from the velocity relative to the facing, one planner for forward,
   sideways, back and every diagonal (Decision 0184-7). Sideways is a side-step, the leading
   foot out and the other closing, never crossing; backwards, shorter strides landing toes
   first; on diagonals the hips turn part of the way towards the move, within the spine's
   twist, and further at running speed sideways, into a crossover run. *Risks:* a crab-like
   side-step (guard: its key poses, the hips' rise and sway); feet crossing (guard: a
   hip-width apart, the no-overlap test); a hitch as direction changes (guard: Decision
   0184-7 point 3, the next placement replaced).
10. **The body leans from its acceleration, the whole body following** (owner, 2027-01-01,
   choice A: "much like the (eyes)=>head=>upper spine turn would result in the full body
   following"). The lean is the angle balance asks for, the arctangent of the acceleration
   the legs produce over gravity, times a share from content (0.3 to start: about 10° at the
   character's strongest start, and no more than 10°, which the capsule holds), smoothed over a few ticks. As the look passes from the neck
   to the spine, the lean passes through the chain, the ankles, hips and spine each taking a
   share within their limits, the neck keeping the head on the look, the arms swinging with
   the trunk. A running key pose adds a running body's steady lean forward. The pose's
   balance goal (Decision 0184-11) counts the acceleration, so it keeps the lean. A push
   leans nothing: it is 4.3's balance to answer. *Risks:* a lurch at every start and stop
   (guard: the share and smoothing, tuned in play); a lean carrying parts out of the capsule
   (guard: point 5's test).
11. **A jump's charge shows as a crouch that deepens with it** (owner, 2027-01-01, choice A;
   4.1 point 2). Standing, the hips lower as the charge builds, to its share of the body's
   deepest crouch, which its flesh sets (calf against thigh back, thigh front against belly,
   Decision 0184-12): knees and hips bend, ankles flex, the trunk leans forward, the arms draw
   back, most of the depth in the first ticks so a hop still dips. On release the legs
   extend over the take-off and tuck by point 6's tuck pose. Moving, the last stride lowers
   instead (4.1 point 2), as the next planned placement. It is pose only: the capsule keeps
   its height (Decision 0184-1). The "charge is shown on the body's legs" clause of the
   development line's THROWAWAY markers goes with it. *Risks:* a shallow crouch on a strong
   heavy body (true of the body; 4.3's powered legs tie push to crouch); arms leaving the
   capsule (guard: point 5's test covers the crouch).
12. **The plan's default shares come from de Leva (1996)** (owner, 2027-01-01, choice A):
   each segment's length, mass and centre of mass as shares of height and mass, with its
   male and female values as the two presets (Decision 0184-10 point 4), its upper, middle
   and lower trunk matching the chest, abdomen and pelvis. The parts it lacks (the neck, the
   collarbones, the toes, the chest's two halves) are splits of its segments, written in
   content with their source, and summing back to them. The table is the realistic default,
   every slider at 1; a slider's range in content may reach well past human (owner: "our
   scales able to sit outside"), human presets keeping to the realistic band and fantasy
   bodies going beyond it, held by the tests across the ranges (speeds within bounds, no
   overlapping parts, clearing the body's own step). *Risks:* every preset athletic, as
   its subjects were (guard: the build, muscle and fat sliders); splits that look wrong in
   play (guard: a test that they sum back); lengths misread between joint centres and
   segment ends (guard: a test that the character stands 1.8 m with its hips near 0.93 m).
   Joint ranges come from the standard clinical tables of normal ranges of motion, noted in
   content beside de Leva's shares (owner, 2027-01-01: no other source).
13. **Anatomy in a headless crate of its own** (owner, 2027-01-01, choice A; Decision 0184-15):
   `crates/anatomy` holds the plan, the body, the solver and the values a body gives, on
   `quantities` and `form` alone; the plain shape and pose data sits in `form`, so `view`
   and `api` carry a body without the solver; `game-sim` keeps a body per creature and reads
   everything from it. *Risks:* in Decision 0184-15's premortem.


### Who writes what
As for the slice (above): the agent writes this section, the red tests and the code, and
walks the owner through each step with the code shown.

### PRs
Stacked on this spec's PR, each one step reviewable in a sitting, red tests first on each
`feature/` branch. The owner merges them bottom-up, each into `main` once its base has merged.
1. **Angles and turns** in `quantities`: `Angle`, `Rotation`, `Acceleration` (R14).
2. **A body's shape and pose** as plain data in `form` (R15).
3. **`anatomy`: the plan and a body** from its height, mass and sliders; parts, elements,
   masses, flesh limits, and the values a body gives; the crate registered as headless
   (R16 to R18).
4. **`anatomy`: the exact start**: standing, the gait in any direction, the look, the lean,
   the crouch and the tuck (R19, R21).
5. **`anatomy`: the refinement** (R20, R21).
6. **The simulation keeps a body,** every creature's, and content gives it: de Leva's plan,
   its presets, and the character's sliders in place of its authored values; `body-file`, the
   plan's content format, and 4.1's tests moved onto the biped from content (R22, R23, R27).
7. **The body sense,** perception and the pose update (R24, R25).
8. **The client draws the figure** in place of the capsule marker (R26).

### Public API the tests assume

##### `quantities`
| Item | Shape |
|---|---|
| `spatial::Angle` | `Copy`, `Debug`, `PartialEq`, `PartialOrd`: radians, finite. `from_radians(f64)`, `from_degrees(f64) -> Result<Angle, AngleError>`; `radians`, `degrees`; `ZERO`; `scaled_by(f64)`, `plus`, `less` |
| `spatial::Rotation` | `Copy`, `Debug`, `PartialEq`: a unit quaternion, kept unit by its constructors. `IDENTITY`; `about(Direction, Angle)`; `then(self, Rotation) -> Rotation` (this, then that); `inverse`; `apply(self, WorldDisplacement) -> WorldDisplacement`; `angle_to(self, Rotation) -> Angle`; `towards(self, Rotation, f64) -> Rotation`, a share of the way (for frames between ticks), the share held to 0 to 1. Its trigonometry through `libm` (Decision 0184-4) |
| `spatial::WorldDisplacement` | Gains `ZERO`, no displacement |
| `motion::Acceleration` | `Copy`, `Debug`, `PartialEq`: a vector in m/s². `between(Velocity, Velocity, SimDuration) -> Result<Acceleration, AccelerationError>`, `NoTime` for no time; `x`, `y`, `z`; `horizontal`; `ZERO` |

##### `form`: a body's shape and pose (Decision 0184-15 point 3)
| Item | Shape |
|---|---|
| `PartId` | `Copy`, `Debug`, `Eq`, `Ord`: a part's place in its body, parents before children. `new(usize)`, `index` |
| `Shape` | Plain data: `RoundCone { length, start_radius, end_radius }` (along the part, from its joint), `RoundBox { half_extents: [WorldDistance; 3], rounding }`, `Ellipsoid { radii: [WorldDistance; 3] }` |
| `Element` | Plain data: `at: WorldDisplacement` and `turn: Rotation` in its part's frame, `shape: Shape` (an ellipsoid) |
| `BodyPart` | Plain data: `parent: Option<PartId>`, `joint: WorldDisplacement` (where it hangs from its parent, in the parent's frame), `along: Direction` (the way its core runs from the joint), `core: Shape`, `elements: Vec<Element>` |
| `BodyShape` | `Clone`, `Debug`, `PartialEq`. `new(Vec<BodyPart>) -> Result<BodyShape, BodyShapeError>` (`Empty`, `RootNotFirst`, `TwoRoots(PartId)`, `ParentNotBefore(PartId)`): one root, first; every parent before its child; any number of parts, so a dragon's tail and wings or an octopus's arms are chains of parts (#186). `parts(&self) -> &[BodyPart]`; `place(&self, &Pose) -> Result<Placements, BodyShapeError>`: where each part is, from its feet, in the body's frame; `PoseDoesNotFit { turns, parts }` for a pose of another body. `seeing_from(self, PartId, WorldDisplacement) -> Result<BodyShape, BodyShapeError>` (`NoSuchPart`) and `eyes(&self) -> Option<(PartId, WorldDisplacement)>`: where its eyes are, on which part, for first person and later sight (#84); `anatomy` puts them on the head |
| `Pose` | `Clone`, `Debug`, `PartialEq`: the root's placement and a turn per part but the root, as many as its body has. `new(root: Placement, turns: Vec<Rotation>)`; `root`, `turn(PartId) -> Option<Rotation>`, `towards_into(&self, &Pose, f64, &mut Pose) -> Result<(), PoseError>`, a share of the way, written into a pose kept for it; from PR 4, `set(&mut self, Placement, &[Rotation]) -> Result<(), PoseError>`, rewritten in place; `PoseError::Mismatch` for poses of different bodies. Made each tick into a pose the solver keeps and reuses, so the simulation allocates nothing for it per tick; an update to the client carries a copy, one small allocation per moving body per frame (Decision 0184-14 point 2) |
| `Placement` | Plain data: `at: WorldDisplacement`, `turn: Rotation` |
| `Placements` | Each part's `Placement`, by `PartId`: `get(PartId) -> Option<Placement>`; `iter` |

##### `anatomy` (Decision 0184-15)
| Item | Shape |
|---|---|
| `Plan` | `Plan::new(Vec<PlanPart>, Vec<SliderRange>) -> Result<Plan, PlanError>`: parts in order, parents first; their mass shares, elements' included, summing to the whole body. `PlanError::{Empty, RootNotFirst, UnknownParent(Role), ParentAfterChild(Role), RoleTwice(Role), MassDoesntAddUp { total }, NoFleshAt(Role), NotADirection(Role)}`, the last for an `along` or `bends_about` of no length: a joint marked as limited by flesh needs an element on its part and on its parent |
| `PlanPart` | Plain data, what content fills: `role: Role`, `parent: Option<Role>`; `joint`, where it hangs from its parent, and `along`, the way it runs at rest, and `bends_about`, its joint's axis, each `[f64; 3]` in shares of the height or as a direction; `core: CoreKind` (`RoundCone`, `RoundBox`) with `length`, `width`, `depth` as shares of the height; `mass`, a share of the body's, and `muscle` and `fat`, shares of its own; `limits: JointLimits { flex, side, twist }`, each a pair of degrees; `limited: Limited` (`Flesh`, `ItsOwn`); `sliders: Vec<SliderUse>`; `elements: Vec<PlanElement>` |
| `PlanElement` | Plain data: `kind: ElementKind`, `at` and `radii` (`[f64; 3]`, shares of the height, in its part's rest frame), `mass`, `muscle`, `fat`, `sliders` |
| `Role`, `Side`, `ElementKind` | The biped's parts by role (`Pelvis`, `Abdomen`, `LowerChest`, `UpperChest`, `Neck`, `Head`, and by `Side`: `Collarbone`, `UpperArm`, `Forearm`, `Hand`, `Thigh`, `Shin`, `Foot`, `Toes`), and its elements by kind (`Chest(Side)`, `UpperBack`, `Belly`, `Seat(Side)`, `Shoulder(Side)`, `UpperArm(Side)`, `Forearm(Side)`, `ThighFront(Side)`, `ThighBack(Side)`, `Calf(Side)`): the vocabulary the gait and the values read. Other plans add roles of their own (#186) |
| `SliderUse`, `Dimension`, `SliderRange` | Plain data: a slider scaling one `Dimension` of a part or element (`Length`, `Width`, `Depth`, `Spread`, the joint's sideways offset, `Size`, `Muscle`, `Fat`) by `weight`; a slider's `low` and `high` |
| `Slider` | The sliders, one enum (Decisions 0184-10, 0184-12, 0184-13): `ShoulderWidth`, `HipWidth`, `WaistWidth`, `WaistHeight`, `LegLength`, `KneeHeight`, `ArmLength`, `ChestDepth`, `ChestSize`, `ChestSpread`, `ChestHeight`, `ChestProjection`, `BellySize`, `BellyHeight`, `SeatSize`, `SeatWidth`, `SeatProjection`, `UpperBack`, `ArmMuscle`, `ArmFat`, `LegMuscle`, `LegFat`, `MuscleQuality` |
| `Build` | `Build::new(WorldDistance, Mass)`, every slider at 1; `with(self, Slider, f64) -> Build` |
| `Body` | `Plan::build(&self, &Build) -> Result<Body, BuildError>`; `BuildError::OutOfRange { slider, value, low, high }`, a slider without a range held at 1; `BuildError::Unworkable`, for a build whose rest pose can't be placed or measured. `shape(&self) -> &Arc<BodyShape>`; `part(Role) -> Option<PartId>`; `mass`, `mass_of(PartId) -> Option<Mass>` (its elements' included, summing to the body's); `range_of(PartId) -> Option<JointRange>` (`flex`, `side`, `twist`, each a pair of `Angle`s, narrowed where flesh meets); `rest(&self) -> Pose`, standing with the soles at 0; `flexed(&self, &Pose, PartId, Angle) -> Pose`, one joint bent about its axis; `extent(&self, &Pose) -> Result<Extent, BodyShapeError>` (`lowest`, `highest`, `radius` from the upright through the feet); `overlaps(&self, &Pose) -> Result<Vec<(Piece, Piece)>, BodyShapeError>`, the shapes that overlap, neighbours' cores excepted (`Piece { part, element: Option<ElementKind> }`); from PR 4, `extent_of(&self, &Pose, &[PartId]) -> Result<Extent, BodyShapeError>`, how far those parts reach (the trunk and arms, which stay in the capsule while the legs stride out, point 5); from PR 5, `out_of_range(&self, &Pose) -> Result<Vec<PartId>, BodyShapeError>`, the joints turned past their range, and `centre_of_mass(&self, &Pose) -> Result<WorldDisplacement, BodyShapeError>`, from the feet |
| The values a body gives (Decision 0184-13) | On `Body`: `height`, `capsule_radius` (round the trunk, head and collarbones standing, leaned its most each way or upright, point 5), `step_height` (the knee's height), `leg_length` (the hip's), `tuck` (how far the tuck pose lifts the feet: knees bent to their range's most, thighs raised by half as much, so a knee that bends further lifts the feet further), `mantle_reach` (the upper chest's height), `strength: Force`, `walking_speed`, `running_speed: Speed`, `turn_rate: TurnRate`. The constants behind them in `anatomy::tuning` |
| `Moving` | Plain data, the solver's input, filled by `game-sim` (Decision 0184-15 point 2): `at: WorldPosition`, where the capsule's feet are; `velocity`; `acceleration` (from the legs only, never a push); `facing`; `look: Option<Direction>`; `on_ground`; `running`; `charge: Option<f64>` (the jump's, 0 to 1); `rising: Option<f64>` (the tuck's share in the air) |
| `Ground` | A trait `game-sim` implements from its terrain: `ground_under(&self, WorldPosition) -> Option<WorldCoordinate>`, the ground's top under a planned foot, asked from the capsule's height so a foot finds the ground a step up or down (in `game-sim`, the highest surface no more than a step above it) |
| `Poser` | One creature's pose over time: `Poser::new(&Body)`; from PR 6, `pose(&self) -> &Pose`, the last tick's, or the rest pose before the first; `next(&mut self, &Body, &Moving, &impl Ground, SimDuration) -> &Pose`, the intended pose this tick, in the world's axes from the capsule's feet, written into a pose it keeps (no allocation per tick); carried from tick to tick: its gait's feet, the smoothed lean, the head's turn towards the look and the pelvis's height (which rises at a rate), each tick's pose made afresh from them. `planted(&self) -> [Option<WorldPosition>; 2]`: where each foot's ankle is planted, left then right. From PR 5: `refining(bool)`, the whole-body rounds on or off (Decision 0184-11 point 4), on by default |
| `tuning` | The constants behind the values and the pose, public: among them `HEAD_TURN_RATE: TurnRate` (the head's own rate, point 8), `LEAN_SHARE` (0.3, point 10), `LEAN_MOST` (10°), the gait's cadence, stride and step lift, and the refinement's `REFINING_ROUNDS` (4), `BALANCE_GAIN` and `BALANCE_SLACK`; `TURN` set, in PR 6, so the character turns about once a second. `Role::is_trunk`, what the capsule holds |

##### `game_sim`
| Item | Shape |
|---|---|
| `World::spawn_creature(&mut self, WorldPosition, Body, senses) -> Result<EntityId, SpawnError>` | Every creature has a body (owner, 2027-01-01: each form its own body): its `Physique` made from it (Decision 0184-13), never authored, and its pose made each step. `SpawnError::NoRoom` as before |
| `World::body_of(&self, EntityId) -> Option<&Body>`, `World::pose_of(&self, EntityId) -> Option<&Pose>` | The creature's body and its intended pose after the last step; `None` for an unknown id. The actual pose equals it until 4.3 (Decision 0157-2 point 3). The pose leans from the velocity the legs alone would have given it, never pushed, carried beside the capsule's own (a push leans nothing). Posing costs about a quarter more a step in an unoptimised build (0.12 ms) |
| `Capsule` | Made from the body: `height`, `radius`, `mass`, and `step_height` back as a field; `KNEE_SHARE` goes |
| `Physique` | Made only from a body, `Physique::of(&Body, senses)`, read by `World::physique_of(EntityId)`; gains `legs`, `tuck` and `mantle_reach`. `LEG_SHARE`, `TUCK_SHARE` and `MANTLE_REACH_SHARE` go |
| `World::charge_of(&self, EntityId) -> Option<f64>` | How far a held jump is charged, 0 to 1, for the pose |

##### `sense_kind`, `observation`, `senses`, `view`, `api`, `host`
| Item | Shape |
|---|---|
| `SenseKind::Body` | The body sense (Decision 0184-14), last in `ALL`; every creature feels its own body, needing no ability of its own |
| `Noticed::Body { shape: Arc<BodyShape>, pose: Pose, position: PerceivedPosition }` | What the body sense makes out: its observer's own body, exactly |
| `senses::BodySense` | `BodySense::new(EntityId)`: notices its observer's body each tick, and nobody else's. Sight no longer reports its own observer (spec 0006 3a.2's THROWAWAY ends; owner: revisit if play shows the figure needs sight of itself) |
| `BeliefContent::Presence` | Gains `own_body: Option<Arc<BodyShape>>`: the character's own body, felt by its body sense; `None` for any other presence. From PR 7, `Perception::own_pose(&self) -> Option<(BeliefId, &Pose)>`, the latest pose felt, beside the belief, never in it; the body sense runs first of the character's senses, so its own body is its first belief |
| `Update::Pose { id: BeliefId, pose: Pose }` | Sent each frame the pose differs from the last shown, the first with the character's first updates; the host's frames between ticks turn each joint a share of the way (`Pose::towards_into`, into a pose it keeps: a frame allocates only the update's copy). `api` depends on `form` for it (Decision 0184-15). The Bevy client ignores it until PR 8, its capsule marker standing in; content names the sense `body`, the client's words "feels itself" and "felt itself" |

##### `game` and the content
`content/base/body.json5` holds the biped's plan: its parts, joints, limits, elements and
sliders, de Leva's shares with the splits noted, and the two presets (`male`, `female`). The
character in `room.json5` loses `radius`, `strength`, `turn_rate`, `walking_speed` and
`running_speed`, and gives `body: { preset, height, mass, sliders }`, its height and mass
moving in, sliders named in snake case (`leg_muscle`); `ContentParts` gives `body: Body`,
`senses` and `body_plan: BodyPlan` in place of `physique`;
each is checked, a slider out of its range refused naming it and the file.
`each_invalid_value_is_refused_with_its_file` gains them.

##### `body-file`
A small crate of the plan's content format (Decision 0109-1: content is read outside the
simulation): `body_file::plan(&str) -> Result<BodyPlan, BodyFileError>`, from JSON5, used by
`game` to read `content/base/body.json5`; a `BodyPlan` holds the `Plan` and its presets by
name, `BodyPlan::build(&self, preset, WorldDistance, Mass, &[(Slider, f64)]) -> Result<Body,
BodyFileError>`, the preset's sliders under the ones given. `body_file::biped(WorldDistance,
Mass, &[(Slider, f64)]) -> Result<Body, BodyFileError>` is the repository's own biped from
that file, the male preset, for the headless crates' tests as a dev-dependency only
(`ci/crate_boundaries.py`'s `DEV_ONLY_FOR`), and `repository_plan()` the file's plan; a
`BodyPlan` gives `plan()` and `has_preset(&str)`; `slider_named(&str) -> Option<Slider>` names
sliders as content does. As built in PR 6, the file gives `parts` in order, parents first, each
with its `role`, `parent`, `core` (`cone` or `box`), `joint`, `along`, `bends_about`, `length`,
`width`, `depth`, `mass`, `muscle`, `fat`, `limits` (`flex`, `side`, `twist` in degrees),
`limited_by_flesh`, `sliders` (`{ slider: dimension }` or `[dimension, weight]`) and
`elements`; a part or element marked `mirrored` is written for the right side and made for
both, the left reflected (places across the middle, axes as turns, side and twist limits the
other way). `sliders` gives each range, `presets` each preset's sliders. The sliders no
dimension yet moves (`chest_spread`, `chest_height`, `chest_projection`, `belly_height`,
`seat_width`, `seat_projection`: elements have no place to slide) have no range, so stay at 1.
Every test body is the real biped from content, not an approximation (owner, 2027-01-01);
`anatomy`'s rule tests alone build small plans in code, to test one rule apart from the
human's numbers.

##### `bevy-client`
The character's presence with `own_body` is drawn as one simple shape per part and element,
placed by its latest pose, in place of the marker capsule; the camera follows it, and first
person sits at its shape's eyes. Other presences keep their marker until a sense gives their
bodies. Crate-private, tested beside it: `figure::pieces(WorldPosition, &BodyShape, &Pose) ->
Vec<Piece>`, one per core and element, each a `PieceShape` with its place and turn in Bevy's
axes; `figure::eyes(WorldPosition, &BodyShape, &Pose) -> Option<Vec3>`. Cloud sessions can't
compile the client, so its red is seen in CI. As built in PR 8: a core's piece stands at its
part's joint and its mesh runs along the part (a frustum for a cone, a box, a stretched sphere
for an element); `draw` holds the latest pose each figure was sent (`Posed`), and
`pose_figures`, after it, places the figure's pieces and its `Eyes`, so a figure drawn this
frame is placed by the pose that came with it. Only the character's figure is `Character`, which
the camera follows; every presence is `Standing`, which a change moves.
`OrbitCamera::eye_and_aim` takes the figure's eyes, first person sitting there when it has them.

### Requirements and acceptance criteria
##### R14: Angles and turns (`quantities/tests/rotation.rs`)
- An angle refuses what isn't finite; degrees and radians agree. [`an_angle_is_finite`, `degrees_and_radians_agree`]
- A turn about an axis turns a displacement as the right hand does; a turn then its inverse
  is none; turns compose in order and keep lengths however often composed; the angle between
  two turns is measured either way; turning a share of the way lands between, at the ends on
  each. [`a_turn_turns_by_the_right_hand`, `a_turn_then_its_inverse_is_none`, `turns_compose_in_order`, `a_turn_keeps_lengths_however_often_it_is_composed`, `angle_to_measures_the_turn_between`, `a_share_of_the_way_lies_between`]
- An acceleration is the change of velocity over the time, and needs some time.
  [`acceleration_is_the_change_over_the_time`, `acceleration_needs_time`]

##### R15: A body's shape and pose (`form/tests/body.rs`)
- A shape with its parents out of order, or two roots, is refused; one of many parts, such as
  a long chain, is not. [`a_body_shape_needs_its_parents_first`, `a_body_shape_has_one_root`, `a_long_chain_is_a_body_shape`]
- At rest every part hangs where its joint puts it; a turn at one joint moves that part and
  those below it, nothing else; the root carries the whole body; a pose of another body
  doesn't fit. [`at_rest_parts_hang_from_their_joints`, `a_turn_moves_only_what_hangs_below`, `the_root_carries_the_whole_body`, `a_pose_must_fit_its_shape`]
- A pose a share of the way to another turns each joint that share, and poses of different
  bodies don't mix. [`a_pose_between_two_turns_each_joint_between`, `poses_of_different_bodies_dont_mix`]
- A shape's eyes sit on one of its parts. [`the_eyes_sit_on_their_part`]

##### R16: A plan and a body (`anatomy/tests/body.rs`)
- A plan needs its parents first, the shares of the whole body, and flesh on both sides of a
  joint it marks as limited by flesh. [`a_plan_needs_its_parents_first`, `a_plan_weighs_all_of_a_body`, `a_joint_limited_by_flesh_needs_flesh_on_both_sides`]
- A body's parts' masses sum to its mass. [`the_parts_weigh_what_the_body_does`]
- At rest it stands its height, from the soles to the top of the head.
  [`at_rest_a_body_stands_its_height`]
- Left and right mirror each other. [`left_and_right_mirror`]
- A slider outside its range is refused, naming it; one without a range stays at 1.
  [`a_slider_out_of_its_range_is_refused`]
- Fat adds mass but no strength; muscle quality adds strength but no mass or size.
  [`fat_weighs_but_doesnt_push`, `muscle_quality_pushes_but_doesnt_weigh`]
- An element near zero all but vanishes. [`an_element_near_zero_all_but_vanishes`]
- A body sees from its head. [`a_body_sees_from_its_head`]

##### R17: Flesh limits (`anatomy/tests/flesh.rs`; Decision 0184-12 point 5)
- A knee bends until calf meets thigh back, and less on a more muscular leg.
  [`a_knee_bends_until_calf_meets_thigh`, `more_leg_muscle_bends_the_knee_less`]
- At every joint's limit nothing touches; short of its plan's limit only where flesh meets.
  [`every_joint_is_limited_by_flesh_or_its_own_limit`]
- Nothing overlaps at rest, across the sliders' ends. [`nothing_overlaps_at_rest`]

##### R18: The values a body gives (`anatomy/tests/movement.rs`; Decision 0184-13)
- The step height is the knee's height, the legs the hip's, the mantle's reach the upper
  chest's. [`the_step_is_the_knee`, `the_legs_are_the_hip`, `the_mantle_reach_is_the_upper_chest`]
- Walking is √(¼·g·L) and running √(g·L) for leg length L.
  [`walking_and_running_come_from_the_legs`]
- Strength follows the legs' muscle times its quality, the arms' no part of it: more arm
  muscle, at the same body mass, is no stronger (it takes its mass from the legs).
  [`strength_follows_muscle_and_its_quality`]
- The turn rate falls as the body's resistance to turning grows. [`a_body_harder_to_turn_turns_slower`]
- A fleshier leg tucks less. [`a_fleshier_leg_tucks_less`]
- The capsule's radius holds the standing trunk, head and collarbones (point 5), wider for
  broader shoulders.
  [`the_capsule_holds_the_standing_figure`]

##### R19: The exact start (`anatomy/tests/pose.rs`)
- Standing still, the pose doesn't change from tick to tick, feet flat, hips over them (want 1).
  [`standing_still_holds_still`]
- Walking, a planted foot doesn't move until it lifts, and every placement lies within 98%
  of the leg's reach. [`a_planted_foot_stays_put`, `every_step_is_within_reach`]
- Stopping ends on a closing step, both feet planted. [`stopping_closes_the_feet`]
- Sideways the feet never cross; backwards the strides are shorter than forwards at the same
  speed. [`sideways_the_feet_never_cross`, `backwards_strides_are_shorter`]
- The head takes the look up to the neck's limits, then the upper spine a share; it turns no
  faster than its rate. [`the_head_follows_the_look_within_the_neck`, `the_head_turns_at_its_rate`]
- Speeding up leans the body forward by the share of arctan(a/g), into a turn towards its
  centre (the exact start's lean, measured with the refinement off; the refinement leans
  further for balance, R20), and not at all at a steady speed. [`speeding_up_leans_forward`, `a_turn_leans_in`, `a_steady_walk_doesnt_lean`]
- A held jump's crouch deepens with the charge, to the flesh-limited depth at full, and in
  the air the feet lift by the tuck. [`the_crouch_deepens_with_the_charge`, `the_tuck_lifts_the_feet`]
- Over a step (`anatomy/tests/steps.rs`, the owner's playtest of the figure): a planted foot
  stands on the highest ground under it, heel to toe, never with its toes in a riser; a step
  up and down the dungeon's 0.5 m steps plants it so. How a swinging foot clears a step, and
  the pelvis after one, are R22's: this small biped's knee, held to 60° by its flesh, can't
  fold enough to lift a foot onto a step at all.
  [`a_planted_foot_stands_on_the_highest_ground_under_it`]

##### R20: The refinement (`anatomy/tests/refine.rs`; Decision 0184-11)
- It is on by default, can be turned off, and leaves a body balanced at rest as the start
  made it. [`the_refinement_is_on_by_default`, `the_refinement_can_be_turned_off`, `standing_still_needs_no_refining`]
- Planted feet stay exactly where the start put them, the gait's plan unchanged, and every
  joint within its range. [`the_refinement_keeps_planted_feet`, `the_refinement_keeps_every_joint_in_range`]
- Speeding up, the refined pose's balance point lies nearer the planted feet than the
  start's. [`the_refinement_balances_better`]
- The same input gives the same pose. [`the_same_input_gives_the_same_pose`]

##### R21: Nothing passes through (`anatomy/tests/overlap.rs`; want 8)
- Through a walk, a run, a strafe each way, the crouch and the tuck, nothing overlaps; the
  trunk, head and collarbones stay inside the capsule in every pose, the arms and legs
  reaching past it until 4.3 (point 5). [`nothing_overlaps_in_any_gait`, `every_pose_stays_in_the_capsule`]

##### R22: The simulation keeps a body (`game-sim/tests/body.rs`)
- A creature's capsule and movement values are its body's, and a different body moves
  differently. [`a_creature_moves_as_its_body_gives`, `a_different_body_moves_differently`]
- Each step gives it a pose. [`each_step_poses_a_creature`]
- A push leans nothing in the pose that step. [`a_push_leans_nothing`]
- A held jump's charge is readable, and shows in the pose. [`a_held_jump_charges`]
- A reset keeps the body. [`a_reset_keeps_the_body`]
- A foot over a drop deeper than a step doesn't reach down for the ground below: walking
  along a 2 m ledge's edge, the pelvis stands within 1 cm of where the same walk clear of the
  edge puts it, tick by tick (the owner's playtest: the legs snapped between the ledge and the
  floor). The ground
  a foot stands on lies within a step of the capsule's feet, above or below; a foot with
  none keeps to the capsule's height until 4.3's balance can tip the body over the edge.
  [`a_foot_over_a_drop_keeps_to_the_ledge`]
- Over the dungeon's 0.5 m step, up and down, on the biped from content (the owner's
  playtest: a foot cut through the step's edge, and the body sank into the step for a second
  after stepping up): every ankle stays above the ground under it by its height, less 2 cm
  where the back foot's reach still holds the hip down until 4.3's push-off; and 0.3 s after
  the capsule climbs the step, the pelvis stands no lower above its feet than walking on the
  level, less 1 cm. [`a_foot_clears_the_step`, `after_a_step_up_the_pelvis_is_soon_back`]

##### R23: The content (`game/tests/content.rs`)
- The character stands 1.8 m, its hips near 0.93 m, its capsule about 0.28 m round (the trunk leaned, point 5), and it
  derives 1.5 m/s walking, 3.0 m/s running, about 500 N and about a turn a second, within 5%.
  [`the_character_moves_as_it_did`]
- Its step is at least the dungeon's 0.5 m, and a full jump clears it by the margin (4.1
  point 10); a weaker one still loads. [`the_character_still_takes_the_steps`, `the_character_clears_its_step_with_the_margin`, `a_body_too_weak_to_jump_its_step_loads`]
- The male preset's parts weigh de Leva's segments. [`the_splits_sum_back`]
- Both presets build, the female's pelvis carrying more of its mass; a slider out of range, an
  unknown slider or preset, and no mass are refused with the file.
  [`both_presets_build`, `each_invalid_value_is_refused_with_its_file`]
- `a_run_as_fast_as_the_walk_loads` goes: speeds are no longer authored.

##### R24: The body sense (`senses/tests/body_sense.rs`, `sight.rs`; `sense-kind`'s unit test)
- It feels its observer's own body, shape and pose exactly, each tick, and nobody else's; an
  unknown creature feels nothing; it is one of the senses.
  [`the_body_sense_feels_its_own_body`, `the_body_sense_feels_no_one_else`, `an_unknown_creature_feels_nothing`, `the_body_sense_is_one_of_the_senses`, `every_sense_is_listed_once`]
- Sight no longer reports its own observer; its tests count and number the others.
  [`sight_doesnt_see_its_observer`, in place of `a_creature_sees_itself_where_it_stands`; `terrain_at_another_spacing_is_not_seen` sees nothing at all]

##### R25: Perception and updates (`host/tests/session.rs`)
- The character's presence belief carries its own body's shape, with its first pose; another
  creature's, seen, carries none. [`the_character_knows_its_own_body`]
- A pose update comes each frame the pose changes, one for the walking character, none while
  it stands still; half a tick on, every joint is turned half way between the ticks' poses.
  [`the_pose_is_sent_as_it_changes`, `frames_pose_between_ticks`]
- Walking changes one belief; its pose comes apart. (`later_updates_change_the_same_belief`,
  pose updates set aside)

##### R26: The figure drawn (`bevy-client/src/figure.tests.rs`)
- A body is drawn as one shape per part and per element, each where the pose places it, from
  the feet, in Bevy's axes; a turn at a joint moves what hangs below it.
  [`the_figure_has_a_shape_per_part_and_element`, `pieces_follow_the_pose`]
- First person sits at the shape's eyes, and a shape without eyes has none.
  [`first_person_sits_at_the_eyes`, `a_figure_without_eyes_has_no_first_person`]
- The figure in place of the marker, and the camera following it, are seen in play.

##### R27: The dungeon plays as before (`game/tests/walk.rs`, `sundered-sight/tests/launch.rs`)
- The room's walk, the trench's jump and fall, and the steps pass as in 4.1, with the
  body's values. (4.1's R11 tests, unchanged.)
- 4.1's R2 to R10 tests pass on the biped from content, a heavier body as strong by its
  `MuscleQuality`, their expectations read from its physique rather than authored numbers.
  Slice 2's and 3b's rules (`world.rs`, `touch.rs`) walk unweighted, at once, as they were
  written (THROWAWAY with the trial), and their gap tests take the body's own width, a
  broad-shouldered biped's to block. (4.1's tests, their bodies moved.)
- `senses`' and `host`'s tests spawn the biped too; their rules are unchanged, so they move
  with PR 6's green phase.

### Done when
The headless crates' and the client's tests pass, clippy is clean, and in
`cargo run -p sundered-sight` a jointed figure stands still without trembling, walks, runs,
strafes and backs up with planted feet, leans into starts and turns, looks round with its
head, crouches as a jump charges and tucks in the air, in place of the capsule.

## 4.3 Powered limbs
It jumps with its own legs; a hit to the leg makes it stumble and catch itself, a harder one
ragdolls it, and it gets up. The limbs become physical bodies on powered joints that track the
intended pose (Decisions 0157-2, 0184-5), balance chooses how the body recovers (Decision
0184-6), and the parts touch the terrain and each other.

### Settled at its start (owner, 2027-01-02)
Settled one question at a time, from the open list below.

1. **Physics is a trait written from the simulation's side, each engine in a crate of its
   own** (owner, 2027-01-02, choice B2; Decision 0184-17): `physics` holds the trait and its
   plain data and no engine; `physics-rapier` implements it (Decision 0184-3), and an engine of
   our own (#187) would be another crate beside it. `game-sim` depends on `physics` alone; the
   engine is chosen where the session is built. The trait is written in this section before
   any Rapier code, and a scripted engine implements it for `game-sim`'s tests. *Risks:* in
   Decision 0184-17's premortem (chiefly the trait coming out Rapier-shaped; guarded by writing
   it first).
2. **The world holds the engine, as a `Box<dyn Physics>`** (owner, 2027-01-02, choice A):
   `World` is built with an engine (the scripted one in `game-sim`'s tests, `physics-rapier`
   where the session is built) and steps it inside its own step, so all truth stays in one
   object for determinism and reseeding (#158). One indirect call per trait method per tick,
   unmeasurable beside the step; nothing allocated after setup. The trait stays object-safe.
   Rejected: `World<P: Physics>` (the parameter spreads to everything holding a world) and the
   host holding it (truth split across two objects that must travel together). *Risks:* the
   trait bending to stay object-safe (warning sign: `where Self: Sized`; then plain-data types
   in its place); code reaching through the box for Rapier's state (warning sign: a downcast or
   `as_any`; guard: debug views as facts through the trait).
3. **The core, then the extras last** (owner, 2027-01-02, choice A). The core is the roadmap's
   sentence: the parts physical on powered joints (the actual pose), the terrain as collision
   shapes, balance with the ankle, hip and step rungs (Decision 0184-6 point 8), ragdolling
   past the body's stability and getting up, and jumping with its own legs; with it, contacts
   and touch by part (#141) and the carried body shrinking to the trunk, which the core needs
   to press its parts on walls. The extras, last: hands put out before a wall (#140) and a low
   catch of a ledge as a stumble (#201). They can move to a later step without blocking the
   core. *Risks:* the physical phase taking far longer than planned, as Decision 0184-5's mocks
   warned (guard: wants 1 to 3 first); the extras never cut (guard: the PR list names where
   they move out); the hands clashing with 4.4's grip (guard: they use the intended pose's
   reach, which 4.4 builds on).
4. **Brought in from the open issues** (owner, 2027-01-02, all five):
   - **Tumbling off an edge** (#238): a foot stepping into air tips the body over, limp until it
     regains control of the fall; the step rung failing, in the core. It ends 4.2's keeping a
     foot to the ledge.
   - **The scramble** (#238, #201): onto a step at the top of the step height, a knee or a leg
     onto the ledge and the arms pushing down; an extra, after the low ledge catch. The arms
     push and bear weight; they don't hold on, which is the grip's.
   - **A jump from mid-stride carries on from the stride** (#238): the push-off and the tuck
     start from where the legs are; in the core's jump.
   - **Foot friction from the surface's `slipperiness`** (#213, the grip alone): no wetness,
     footwear or skill, which wait for #213 proper.
   - **#239 fixed,** red test first, as the capsule's collision changes.

   Closed by 4.3: #51, #53; #57 closed or trimmed to what 4.2 left. Left out: bracing and wall
   jumps (#214, the brace rung after 4.3), the rest of #238 (the alive pass, after 4.3), the
   ground felt underfoot (#60, asked within touch by part), the posing tool (#227, raised if
   get-up poses are tuned by relaunching). *Risks:* the scramble growing into half a mantle
   (warning sign: the arms having to hold on; guard: an extra, past the cut); friction muddling
   the balance tuning (warning sign: wants 1 red on one material; then friction clamped to a
   range until #213); tumbling on ordinary step-downs (guard: the step rung's one rule, tested
   on the trench's steps).
5. **The ledge grab and the mantle stay 4.4's, and the stub reaches** (owner, 2027-01-02,
   choice A): `mantle::catch` keeps deciding the catch and carrying the hips up (4.1's point
   11, THROWAWAY until 4.4); in 4.3 its intended pose puts the hands on the ledge's edge and
   the legs scrabbling, and the physical arms follow, stopped at the ledge's surface by
   contacts by part. 4.4 builds one grip for hands on ledges and on hilts, and the mantle
   proper (#201) with it. *Risks:* hands hovering off or into the ledge (guard: aimed at its
   edge, stopped by contact); the stub lasting (guard: its THROWAWAY marker, named in 4.4's
   spec).
6. **Physics steps at least twice per tick, inside one call** (owner, 2027-01-02: "at least
   double, so if the sim is 30Hz we need physics at at least 60Hz"). Each tick `game-sim`
   gives the hips, the joints' targets (each with a target velocity, so the motors move
   smoothly between ticks) and any impulses, calls the engine's step once for the tick's span,
   and reads the pose and contacts; the rules (balance, the rung, the targets) run once a tick
   (Decision 0016-1). Each engine steps at least twice per tick (60 Hz or finer) inside that
   call, at a rate it owns and no trait type names. `physics-rapier` starts at four (120 Hz),
   since Decision 0184-5's mocks saw a stiff ankle oscillate at 60 Hz, tuned against wants 1 to
   3 and never below two. About 0.24 ms a tick for two figures and 2.4 ms for twenty at four
   (Decision 0184-4's spike, times four). *Risks:* balance at 30 Hz too slow to catch a stumble
   (warning sign: a foot placed late in want 3's tests; then the balance view carries when in
   the tick a contact changed, and only then the balance rule at the physics rate); limbs
   jerking at 30 Hz (guard: target velocities); the inner rate leaking into the trait (warning
   sign: a `substeps` field; guard: each engine owns it).
7. **`physics-rapier` runs Rapier's f64 build** (owner, 2027-01-02, choice A; Decision 0184-3
   point 3): `rapier3d-f64`, the width of `quantities`, so the boundary is a plain copy with no
   local frame. 10 to 15% over f32 in Decision 0184-4's spike (0.060 against 0.054 ms a tick
   for two figures). Rejected: f32 in a local frame around the active area (conversion and
   frame shifts, a second place for determinism to slip). *Risks:* too slow with many bodies
   in contact, or mesh rebuilds hitching (warning sign: the dungeon measurement; then f32 with
   a local frame, in `physics-rapier` alone).

## Open, settled at the start of each step
- **4.1:** settled above.
- **4.2:** settled above.
- **4.3:** the engine's dependency; balance and its states; contacts and touch by part (#141);
  hands put out before walking into a wall, by sight or first contact (owner, 2026-12-31;
  #140, #141); a low catch of a ledge as a stumble that regathers footing by the legs, not a
  mantle, which is the arms' (owner, 2027-01-01; #201); the carried body shrinking to the
  trunk once the parts collide, so a body presses against walls with its parts and turns
  sideways through gaps, soft flesh giving further (#190) (owner, 2027-01-01).
- **4.4:** objects, the grip, the swing, and what hardness decides.
