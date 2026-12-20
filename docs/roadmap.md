# Roadmap after terrain

Agreed 2026-12-18; the reasons are in Decision 0009. This revises the order of handover §10
from Step E onward. Steps A–D stand as written. Each slice ends in something the owner can
run, and gets its own spec when it starts.

The slices grow one small dungeon room. Its walls and floor are built from terrain fills.

| # | Slice | What the player sees | New pieces |
|---|---|---|---|
| 1 | **E½: draw the terrain** | A small `Terrain`'s top surfaces as coloured tiles in the Bevy spike | A throwaway adapter, clearly marked as not the observation API |
| 1½ | **The showcase** | Stills of the spike at a scenario's moments, on each PR, each release and a Pages site (spec 0005) | A capture flag in the spike, `scenarios/`, CI capture on a software renderer |
| 2 | **A character in the room** | A character standing, then walking, in a room built from fills | Entities, continuous movement over surfaces, a fixed-step clock, a displacement type |
| 3 | **The stone that's soft** | Two patches that both look like stone; touching one shows it's soft, and the character remembers it and doubts the rest | Appearance separate from material, the `api`/`play`/`perception` split, a touch ability, character knowledge and belief |
| 4 | **Something in the dark** | A creature perceived from silhouette to shape to identity, by distance and what the character knows | Creatures, level of perceived detail, recognition |
| 5 | **Then choose** | — | Combat, locks and objects, blocked views with out-of-date memory, or excavation and deposition (Step E) |

## Slices 2 and 3 in steps
The intent of slices 2 and 3 together (agreed 2026-12-19): a character in the world who can
move, touch, and discern something new about a terrain they didn't know. Each step is one
PR ending in something to see. Slice 3's two parts (Decision 0020-1) are 3a, the split,
and 3b, the soft stone, which comes in three steps.

| Step | What the player sees | New pieces |
|---|---|---|
| **2.1 The character stands** | The character standing on the room's floor; the forest clearing is gone | Simulation time, `World`, entities, spawning onto the ground (spec 0004, #16) |
| **2.2 The character walks** | WASD walks it over the floor and up the steps; walls and drops stop it | Displacement, direction, intents, movement that follows the ground (spec 0004, #37) |
| **3a The split** | The same game, now drawn in 3D from updates the client gets through `api::Session`: an isometric view where steps, walls and slopes show their shape | The crates of Decision 0020-1 and the session of 0020-2; spec 0003's adapter goes; perception believes what it sees; terrain regions carry a sampled volume, which `bevy-client` meshes as a continuous top surface (a heightfield) under a fixed orthographic camera (Decision 0047) |
| **3b.1 What things look like** | The room drawn by appearance: rock and the soft material look alike | Materials as data with true hardness and a shared appearance (Decision 0021-3); the soft material in one wall; sight reporting appearance through the one observation path (0021-1) |
| **3b.2 Touch** | A key touches the wall the character faces, and shows what it felt | Touch as a sense with a fixed acuity per entity (0018-2), reporting hardness; facing from the last walk (0020-2) |
| **3b.3 Touch teaches** | The touched patch shown as soft; every other stone-looking patch shown as uncertain | Knowledge (concepts) and beliefs (candidate sets per remembered place) in `perception`, updated from touch (0018-1) |

Until slice 4 (Decisions 0023-1, 0023-2), the character sees the whole room and sight
reports appearance only, so rock and the soft material look the same (Decision 0018-1).

## Open, to settle in each slice's spec
- **Showcase (1½):** stills first; timed inputs and a clip of slice 2's walk come when it
  lands (spec 0004's showcase moments).
- **Slice 2:** settled in spec 0004, with Decisions 0016-1 (simulation time) and
  0016-2 (entities and movement that follows the ground).
- **Slice 3:** what touching teaches and how abilities shape it are settled (Decisions
  0018-1 and 0018-2). The split into crates and the session API are settled too
  (Decisions 0020-1 and 0020-2), and the slice comes in two parts: **3a**, the split, with
  slice 2's gameplay unchanged; **3b**, the stone that's soft. Every sense reports through one
  observation API, and materials become data (Decisions 0021-1 and 0021-3). The soft
  material's label ("chalk") is only a content label; what the character calls it is
  knowledge.
- **Slice 4:** settled in Decisions 0023-1 and 0023-2, taking Abhelm's perception design
  as inspiration: sight makes out elements by apparent size against acuity and light;
  recognition by best overlap, where ties give candidate sets; ambient light and a carried
  torch; motion as the first sign of life; a wandering creature with a minimal mind; a
  known kind and a lookalike.

## Deferred
Still deferred, as before: surface normals, surface cover, a limit on `fill` size,
`Display`/`Error` for errors, `Eq`/`Ord` for spatial values, property tests, fixed point,
trimming Bevy's features, a Fyrox CI job, a local hook rejecting merge commits. Physics
(§7), NPC lives, planes and manifestation (§8) wait until a slice needs them.

Tracked as issues, to pick up when a slice needs them: content and scenario loading (#25);
forgetting, the journal and written records (#26); character death without world
destruction (#27); physics and environmental simulation (#28); NPCs with independent lives
(#29); conceptual planes and manifestation (#30). The Fyrox presentation stays deferred.
From the owner's later design notes: mental state and sanity, with hallucinations (#31);
bodily and mental resources (#32); naming unknown kinds and asking locals (#33); senses
beyond sight and touch (#34); concepts as the world's basis, from Abbrew (#35); and
synesthetics and the Fade (#36).

## Proposals, not yet agreed
Ideas raised in discussion that the owner hasn't settled. Each needs agreeing before it
moves to "Captured for later" or into a spec.
- **Ground, cover and objects.** Three places for what lies on a floor, by one rule of
  thumb: what is the ground itself is terrain material (a stone or wooden floor is a fill,
  and `Surface.material` reports whatever is on top); a thin skin that changes how the
  ground looks or feels but not its shape is surface cover (grass, moss, snow, dust; see
  "surface cover" under Deferred); anything that could be lifted, moved or broken is an
  object (loose boards, a rug, a crate), and standing on it is movement over the object,
  not the terrain. Cover and objects hide what is under them: a character sees the grass
  or the boards, and finding the soil or the dirt floor beneath takes touch, lifting or
  digging. Raised by the owner's review question in `terrain/surface.rs` (2026-12-20).

## Captured for later
Ideas agreed in discussion, to pick up when a slice needs them. Each becomes a Decision then.
- **Turn mode** sits on top of real time with pause: the caller steps until the player must
  decide. The whole world waits; no entity pauses on its own (Decision 0016-1).
- **Falling, jumping and momentum** extend movement that follows the ground with a second
  state, in the air, with a vertical speed and gravity. Landing is checked along each
  tick's whole path. Only the "drops are refused" rule changes (Decision 0016-2). Sliding
  along walls and collisions between entities come with them or before.
- **A physics engine (Rapier)** works behind the simulation's own motion types, inside one
  adapter, in a local frame around the active area. It needs collision shapes extracted
  from the density terrain. Its character controller could replace the inside of
  movement while the acceptance tests stay.
- **Procedural animation is presentation.** Feet placed on slopes, leaning into turns, a
  limp: the frontend animates from perceived motion the API gives it (direction, speed,
  ground contact and slope, states such as "limping"), in its own maths types.
- **Animation that changes outcomes belongs in the simulation.** Where a body's pose
  decides what happens, such as an active ragdoll whose limb positions decide where a
  hit lands, that pose is simulation truth, not animation. It needs its own Decision on
  how bodies are modelled, likely when combat arrives, and the frontend then shows the
  perceived pose. The sim keeps a coarse body (a few shapes per limb, in the physics
  adapter); cloth, secondary motion and IK polish stay in the frontend and never feed
  back. A hit decided by the renderer would break determinism (frame rate, Bevy vs
  Fyrox giving different fights) and need truth the frontend must not see.
- **Learning names.** Touch can't name the soft stuff; study, teaching or written records
  can attach a name ("chalk") to the unnamed concept slice 3 creates (Decision 0018-1).
- **Learning to see the difference.** With practice, a character notices a visual cue
  (chalk is paler) and tells the two apart by sight: knowledge gating what sight reports,
  built on the ability model (Decisions 0018-1, 0018-2).
- **Abilities that change.** Modifiers (gloves, numbness, injury) and growth through
  practice slot in behind the one "effective ability" function (Decision 0018-2).
- **Bodies drive movement; spawning needs only free space.** A creature's form and anatomy
  (as in Abhelm) set its effective movement abilities, such as step height and speed, and
  `Physique` becomes what movement reads from them (Decision 0018-2). Spawning then checks
  only that the body fits in empty space, and falling settles it, so spec 0004's
  step-height reach rule goes. Arrives with slice 4's first creature or with falling,
  whichever comes first.
- **Full terrain meshes.** Step 3a's client meshes only the top surface of each region
  (a heightfield), so overhangs and caves don't show. Because regions already carry a
  sampled volume, full surface extraction (surface nets or marching cubes) replaces only
  the client's mesher: the API, perception and the rest of the client stay. Wanted with
  the first slice that has caves or overhangs, such as excavation (Step E).
- **Entities inside solid space.** Teleporting, and later deposition or collapse, can
  leave a body inside terrain or an object. Every placement goes through the same
  free-space check as spawning. When the world changes around a body, a rule decides
  between pushing it out and leaving it embedded, a state with consequences (stuck,
  crushed, suffocating). The frontend never draws the inside of terrain: it shows what the
  character perceives there (darkness, solid on every side), and others see an embedded
  creature only if their sight reaches it. Wanted with the first teleport, or with
  deposition (Step E).
- **Feeling the ground underfoot.** Walking over soft ground could reveal it without a
  deliberate touch; left out of slice 3 so that touch stays a choice.
- **Minds at their own pace.** NPC minds choose their own intents from their own beliefs,
  thinking at their own cadence, after a reaction time, and only on cues sustained long
  enough to mean something (Decision 0021-2). Arrives with the first NPC mind.
- **Traces are simulation truth.** An action is an event that characters present may
  observe, and it can also leave something behind that lasts: tracks in mud, a scent, a
  carving, something out of place. Traces are features in the world, not frontend
  decoration, so a character who wasn't there can still find, follow and misread them.
  Perception decides what a character notices; the frontend draws only that. Each kind
  of trace lasts on its own timescale and conditions act on it: rain washes tracks out of
  mud while a carving in stone lasts, wind moves a scent. Traces also act on each other:
  new tracks over old ones blur them rather than lying on top, so one person's trail on
  a quiet path is easy to follow and the same trail across a busy town square is not.
  The sim keeps only what causes things (where, made by what, direction, strength,
  when), in a bounded store where traces fade and merge; the frontend adds the visual
  detail and nothing flows back. New kinds of trace and new conditions must slot in as
  rules, not special cases. Open question: a trace may need no new type, only a record
  of where, when and made by what, with true properties read through the same
  sense-to-evidence path as materials (Decision 0018-2); fading, conditions and blurring
  would then be rules over its properties and its medium's (a carving lasts because
  stone does). Wanted when a slice needs following or reading signs.
