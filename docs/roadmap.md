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
| 3 | **The stone that's soft** | Two patches that both look like stone; touching one shows it's soft, and the character remembers it and doubts the rest | Appearance separate from material, the `api`/`host`/`perception` split, a touch ability, character knowledge and belief |
| 4 | **A body that moves** | In a grown room (a long run, a crawl-height tunnel, a trench, ledges, a tall wall): running, jumping, falling, crouching, crawling, mantling and climbing, by a body made of parts | A physics engine behind the movement seam (#28, #51), anatomy as data, postures (#74), senses on body parts (#141), reaching (#140) |
| 5 | **Combat** | A second creature, and blows that land on body parts | A minimal mind, hits by part, what hardness and edges do (#89) |
| 6 | **Something in the dark** | A creature perceived from silhouette to shape to identity, by distance and what the character knows | Light, level of perceived detail, recognition |
| 7 | **Then choose** | — | A larger world (a building tool, #156; generated terrain), locks and objects, blocked views with out-of-date memory, quests (#128), or excavation and deposition (Step E) |

## Slices 2 and 3 in steps
The intent of slices 2 and 3 together (agreed 2026-12-19): a character in the world who can
move, touch, and discern something new about a terrain they didn't know. Each step is one
PR ending in something to see. Slice 3's two parts (Decision 0020-1) are 3a, the split,
which comes in six steps (spec 0006), and 3b, the soft stone, which comes in three (spec 0130).

| Step | What the player sees | New pieces |
|---|---|---|
| **2.1 The character stands** | The character standing on the room's floor; the forest clearing is gone | Simulation time, `World`, entities, spawning onto the ground (spec 0004, #16) |
| **2.2 The character walks** | WASD walks it over the floor and up the steps; walls and drops stop it | Displacement, direction, intents, movement that follows the ground (spec 0004, #37) |
| **3a The split** | The same game, now drawn in 3D from updates the client gets through `api::Session`: a 3D view, under a simple third-person camera, where steps, walls and slopes show their shape | The crates of Decision 0020-1 and the session of 0020-2; spec 0003's adapter goes; perception believes what it sees; terrain regions carry a sampled volume, which `surface` meshes whole by Dual Contouring and `bevy-client` draws under a simple third-person orbit camera (Decisions 0117-1, 0117-2) |
| **3b.1 What things look like** | The room drawn by appearance: rock and the soft material look alike | Materials as data with true hardness and a shared appearance (Decision 0021-3); the soft material in one wall; sight reporting appearance through the one observation path (0021-1); terrain sensing split from sight, and a sample's features from its solidity (#110) |
| **3b.2 Touch** | Walking into a wall feels it; what stands out is cued, and a probe says how a felt patch felt | Touch from collision, with a body radius, and acuity as a band width (0018-2, 0130-3); felt patches in `perception`; the probe (0130-1) and the cue |
| **3b.3 Touch teaches** | 3b.3a: surfaces look and feel rough, fine or slick; the body slides along walls; the ping reads an untouched surface's look. 3b.3b: the touched patch shown as soft; other stone-looking patches still look like stone, and the probe tells the character's doubt about them | 3b.3a: texture axes and apparent values, sight's acuity, sliding, patches by region (Decision 0130-4, #146). 3b.3b: kinds from a background, expectation, surprise, the working guess and readings in `perception`; hardness drawn in the bumps (Decision 0130-5) |

Until slice 6 (Decisions 0023-1, 0023-2), the character sees the whole room and sight
reports appearance only, so rock and the soft material look the same (Decision 0018-1).

## Open, to settle in each slice's spec
- **Showcase (1½):** stills first (spec 0005); timed inputs and a clip of slice 2's walk
  (spec 0004's showcase moments) are spec 0007.
- **Slice 2:** settled in spec 0004, with Decisions 0016-1 (simulation time) and
  0016-2 (entities and movement that follows the ground).
- **Slice 3:** what touching teaches and how abilities shape it are settled (Decisions
  0018-1 and 0018-2). The split into crates and the session API are settled too
  (Decisions 0020-1 and 0020-2), and the slice comes in two parts: **3a**, the split, with
  slice 2's gameplay unchanged; **3b**, the stone that's soft. Every sense reports through one
  observation API, and materials become data (Decisions 0021-1 and 0021-3). The soft
  material's label ("chalk") is only a content label; what the character calls it is
  knowledge.
- **Slice 4:** a body that moves, in steps above; its physics engine and anatomy's shape
  are settled in its spec.
- **Slice 6 (was 4):** settled in Decisions 0023-1 and 0023-2, which stand, taking Abhelm's
  perception design as inspiration: sight makes out elements by apparent size against acuity and light;
  recognition by best overlap, where ties give candidate sets; ambient light and a carried
  torch; motion as the first sign of life; a wandering creature with a minimal mind; a
  known kind and a lookalike.

## Slice 4 in steps
Reshaped after 3b (owner, 2026-12-30): bodies, movement and combat come before the dark,
because they give the most gameplay. The room grows by content fills alone, so no building
tool is needed yet (#156). Anatomy starts simple and gains detail only as a move needs it;
the body's pose is the simulation's truth, and the client draws it.

| Step | What the player sees | New pieces |
|---|---|---|
| **4.1 Physics** | The capsule walks as before, and falls and jumps: across the trench, off a ledge | A physics engine settled in slice 4's spec, deterministic and behind the movement seam (#28); how a reload or return reseeds the world, so it doesn't play out the same (#158) |
| **4.2 A mannequin** | A figure of simple shapes (torso, head, arms, legs) in place of the capsule | Anatomy as data: parts, sizes and joints in content; the body's extent from its parts; senses on parts (#141) |
| **4.3 Postures** | Running, crouching, and crawling through the tunnel | Postures arrange the parts (#74); pace by posture |
| **4.4 Hands** | Reaching for a wall on purpose, mantling a ledge, climbing the wall | Reaching (#140); hands at the ends of the arms; mantle and climb |

Real models come later, skinned over the same skeleton: they change only how the body is
drawn.

## Deferred
Work put off until a slice needs it is tracked as issues labelled [`deferred`][deferred],
including physics (#28), NPC lives (#29), and planes and manifestation (#30). Earlier
issues from the handover and the owner's design notes are #25–#36. The Fyrox
presentation stays deferred.

## Captured for later
Ideas agreed in discussion, to pick up when a slice needs them, are issues labelled
[`captured`][captured]; each becomes a Decision then. Ideas raised but not yet agreed are
issues labelled [`proposal`][proposal]. New future work goes in as an issue with one of
these labels, not in this file.

[deferred]: https://github.com/Ludus-Montis/Sundered-Sight/issues?q=is%3Aissue+is%3Aopen+label%3Adeferred
[captured]: https://github.com/Ludus-Montis/Sundered-Sight/issues?q=is%3Aissue+is%3Aopen+label%3Acaptured
[proposal]: https://github.com/Ludus-Montis/Sundered-Sight/issues?q=is%3Aissue+is%3Aopen+label%3Aproposal
