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
| `motion::TurnRate` | `Copy`, `Debug`, `PartialEq`, `PartialOrd`: turns per second, finite and above zero. `from_turns_per_second`, `turns_per_second` |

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
Being settled one question at a time, from the open list below.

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
   as hard bounds; the refinement can be turned off per body. *Risks:* in Decision 0184-11's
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
   owner's canvas. *Risks:* a lean or reach leaving the circle (guard: a test that the walk's
   and lean's poses stay inside it); the radius jumping with the sliders (guard: tested
   against the dungeon's 2 m doors across their ranges).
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
   body on the character's presence belief, its shape with the belief and its pose as a
   fixed-size update each tick; the client draws the parts in place of the capsule marker.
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
   character's strongest start), smoothed over a few ticks. As the look passes from the neck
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
13. **Anatomy in a headless crate of its own** (owner, 2027-01-01, choice A; Decision 0184-15):
   `crates/anatomy` holds the plan, the body, the solver and the values a body gives, on
   `quantities` and `form` alone; the plain shape and pose data sits in `form`, so `view`
   and `api` carry a body without the solver; `game-sim` keeps a body per creature and reads
   everything from it. *Risks:* in Decision 0184-15's premortem.

## Open, settled at the start of each step
- **4.1:** settled above.
- **4.2:** the parts, joints, limits and masses in content; the intended pose; the body's
  extent (#57); leaning into turns and with speed, from facing's turn rate (owner,
  2026-12-31); the head following the camera's look within the neck's range, and the gait
  stepping sideways and back for point 9's strafing (owner, 2027-01-01); a jump's charge
  shown on the legs, as a crouch (owner, 2027-01-01); and what the parts then give in
  place of today's content values and stand-in shares (owner, 2027-01-01): height and
  radius, mass and its spread, the legs' strength, the turn rate, the step height (the knee,
  `KNEE_SHARE`), the legs and the tuck (`LEG_SHARE`, `TUCK_SHARE`), the mantle's reach
  (`MANTLE_REACH_SHARE`), and the walking and running speeds.
- **4.3:** the engine's dependency; balance and its states; contacts and touch by part (#141);
  hands put out before walking into a wall, by sight or first contact (owner, 2026-12-31;
  #140, #141); a low catch of a ledge as a stumble that regathers footing by the legs, not a
  mantle, which is the arms' (owner, 2027-01-01; #201); the carried body shrinking to the
  trunk once the parts collide, so a body presses against walls with its parts and turns
  sideways through gaps, soft flesh giving further (#190) (owner, 2027-01-01).
- **4.4:** objects, the grip, the swing, and what hardness decides.
