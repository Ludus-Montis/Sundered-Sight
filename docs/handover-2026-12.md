# Sundered-Sight — Development Handover

**Purpose:** Continue development of a Rust-based, simulation-driven RPG, with multiple interchangeable frontends.

**Audience:** Incoming development agent.

**Current development environment:** Windows 11, VS Code, Rust stable (`x86_64-pc-windows-msvc`).

**Repository:** `Sundered-Sight` (working repository name; final game title not settled).

---

# 1. Project vision

The project is based on the attached Abhelm pitch, but is intended to be a completely separate implementation and repository.

The central premise:

**The player does not see the world as it actually is. They see the world as their character understands it.**

The game is a single-player, simulation-driven RPG in which characters develop through observation, practice, study and teaching.

Core design pillars:

1. Knowledge is earned and can be lost.
2. Skills and abilities develop through behaviour rather than conventional skill trees.
3. The world continues to simulate independently of the player.
4. Knowledge gates information and effectiveness, never the freedom to attempt an action.
5. Presentation communicates the character's beliefs and understanding, not simulation truth.
6. NPCs have independent lives, knowledge and needs.
7. Character death does not necessarily mean world destruction.

Longer-term possibilities include planet-scale worlds, complex crafting, combat, magic, multiple planes of existence, conceptual perception, manifestation and temporal manipulation.

The intention is to develop playable vertical slices rather than spend extended periods building infrastructure without a playable result.

# 2. Current project status

## Environment

- Windows 11.
- VS Code.
- Rust 1.100.1, stable MSVC toolchain.
- Microsoft C++ Build Tools installed.
- Bevy 0.20.1 successfully launches.
- Fyrox spike/project-manager stub also exists.
- Fyrox performance improved after closing Firefox.
- Both Bevy and Fyrox remain engine candidates.

There was a Bevy linking issue, ultimately resolved by freeing disk space and correctly configuring the MSVC environment.

There is a non-blocking Vulkan loader warning concerning a missing Rockstar Social Club Vulkan layer JSON file. The Bevy application runs successfully. Do not spend time investigating unless it becomes consequential.

## Existing Bevy prototype

Implemented:

- Empty Bevy application.
- 2D camera.
- Coloured sprite rendering.
- Hand-authored 16 × 10 map.
- Terrain classifications: grass, tree, water, rock and boundary.
- Elevated rock cells.
- Gold player marker.
- Grid-to-screen coordinate conversion.
- Keyboard movement with terrain and elevation restrictions.
- Configurable movement repeat using Bevy timers.

The player currently moves discretely between grid cells. This is prototype behaviour, not the intended final movement model.

## Existing source organisation

The Bevy spike has been reorganised towards:

```text
bevy-spike/
├── Cargo.toml
├── src/
│   ├── main.rs
│   └── world/
│       ├── mod.rs
│       ├── map.rs
│       ├── map_tests.rs
│       ├── movement.rs
│       ├── movement_tests.rs
│       ├── position.rs
│       └── position_tests.rs
└── .vscode/
    ├── settings.json
    └── tasks.json
```

Actual files should be inspected before assuming every listed test module exists.

Map tests have been extracted from `map.rs` into `map_tests.rs` using:

```rust
#[cfg(test)]
#[path = "map_tests.rs"]
mod tests;
```

The user supplied the map test implementation and confirmed that it passes.

Coverage includes:
- Map dimensions and cell count.
- All six existing terrain character mappings.
- Valid cell lookup.
- Negative and out-of-bounds lookup.
- Forest clearing consistency.

Existing movement behaviour also has unit tests covering basic traversability and elevation restrictions.

# 3. Development methodology — mandatory TDD

The user explicitly requires Test-Driven Development.

Do not default to implementing functionality first and writing tests afterwards.

Standard workflow:

1. Agree behaviour specification.
2. Define acceptance criteria.
3. Write tests only.
4. Run tests and establish that they fail for the expected reason.
5. Implement the minimum code necessary.
6. Run tests and confirm success.
7. Refactor.
8. Run formatting, compilation and linting.
9. Playtest where applicable.
10. Commit the working milestone.

Use Red → Green → Refactor.

When using an IDE AI assistant, explicitly instruct it whether it may write tests or production code. During the RED phase, it must not silently implement functionality.

Tests should verify externally observable behaviour and domain rules, not implementation details.

Testing hierarchy:

- Unit tests: domain rules and individual behaviour.
- Integration tests: interacting simulation subsystems.
- Contract tests: verify that frontends cannot obtain hidden simulation truth.
- Presentation tests: Bevy/Fyrox system and scene behaviour.
- End-to-end tests: complete gameplay scenarios.

Use pure Rust tests wherever possible. Bevy should not be necessary for testing basic simulation rules.

## Standard validation commands

```powershell
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
```

VS Code is configured to use rust-analyzer, format Rust files on save and run compiler checks. A `Validate` VS Code task has been proposed to run the checks sequentially.

GitHub Actions should eventually enforce the same validation pipeline.

# 4. Architectural direction

The most important architectural decision:

**The simulation must be independent of every presentation engine.**

Bevy is an initial frontend candidate, not the foundation of the game.

The user wants multiple frontends partly for personal development flexibility and partly to support different presentation styles and tilesets.

Potential clients:
- Bevy.
- Fyrox.
- Godot.
- Terminal/ASCII.
- Other future implementations.

All should consume the same player-facing interface and receive observations and percepts, never raw simulation truth.

## Intended high-level flow

```text
Frontend implementations
    |
    +--- Bevy
    +--- Fyrox
    +--- Future clients
    |
    v
API / Frontend contract
    |
    v
Play session
    |
    +--- Simulation
    |
    +--- Perception
    |
    v
Simulation truth
```

More precisely:

- `api` defines the frontend-facing contract.
- `play` coordinates a player's session and implements the player-facing operations.
- `sim` owns world truth and simulation rules.
- `perception` transforms simulation observations and knowledge into character-facing information.
- The application composition root connects these pieces to a chosen frontend.

The Bevy client must not depend on `sim`.

The game application may depend on both the client and play layer to wire them together.

## Proposed Cargo crates

The other Abhelm implementation used the following concepts. Retain the useful architectural ideas without copying its implementation wholesale.

| Crate | Responsibility | Direction |
|---|---|---|
| `api` | Commands, percepts, events and frontend contract | Essential |
| `content` | Content loading and validation | Defer independent crate |
| `perception` | Observations, beliefs and knowledge | Essential domain boundary |
| `play` | Player session and orchestration | Essential |
| `quantities` | Strongly typed units and durations | Introduce incrementally |
| `scenario` | Scenario definitions and loading | Design still open |
| `sim` | Headless deterministic simulation and world truth | Essential |
| `storage` | Simulation-owned storage facade | Initially internal to sim |
| `traits` | Trait IDs, levels and registry | Retain as domain concept |

Do not create all these crates immediately.

Start with `game-sim`, then introduce boundaries as their responsibilities become clear.

`content` should eventually distinguish raw content from validated content. The simulation should receive checked definitions. The user has not yet committed to the precise loading architecture.

`scenario` should support loading a reproducible world for both the actual game and integration tests. The game executable should act as the composition root. Do not make scenario loading responsible for the actual game view.

The storage library must remain behind a simulation-owned facade. The simulation should never expose implementation-specific ECS or storage types.

# 5. Spatial model

A major design correction has been made.

The original grid-based movement model was an initial learning prototype, not the target game architecture.

The user wants:

**Continuous entity positioning over discretised, volumetric terrain.**

Entities can occupy arbitrary physical positions, including positions between terrain cells.

The intended spatial model includes:
- Continuous X.
- Continuous Y.
- Continuous physical elevation Z.

Physical elevation is not a conceptual plane.

A proposed starting type:

```rust
pub struct WorldPosition {
    pub x: WorldDistance,
    pub y: WorldDistance,
    pub z: WorldDistance,
}
```

And:

```rust
pub struct WorldBounds {
    pub min: WorldPosition,
    pub max: WorldPosition,
}
```

`WorldDistance` is a candidate strongly typed quantity.

The choice of f64 versus fixed-point representation remains open because deterministic simulation and temporal replay are requirements.

Do not assume Bevy `Transform` is authoritative world position.

The renderer receives world positions and projects them into its presentation coordinate system.

# 6. Terrain architecture

The user has explicitly selected:

- Full volumetric terrain modification.
- Hybrid physical destruction: terrain can change in volumes, while individually important debris becomes independently simulated objects.

The terrain is not simply a 2D grid with one elevation value.

It needs to support:
- Multiple material layers.
- Vertical structure.
- Tunnels and caves.
- Overhangs.
- Excavation and deposition.
- Craters.
- Unsupported structures and collapse.
- Surface cover removal.
- Material exposure.
- Water, lava and other fluids eventually.

Distinguish:

1. Solid materials: soil, sand, rock, ice, metal.
2. Surface cover: grass, moss, snow, ash.
3. Vegetation and structures: trees, bushes, buildings.
4. Empty space: implicit unoccupied volume.
5. Fluids and gases: separate environmental simulation responsibilities.

Surface cover must not be conflated with underlying solid material.

For example, destroying grass must not automatically destroy the soil beneath it.

## Terrain representation

Sparse chunked voxel terrain is the preferred initial implementation candidate.

However, this is not a permanent architectural commitment.

Continuous implicit terrain, e.g. SDF, remains a possible alternative.

**Terrain implementation details must be hidden behind a simulation-owned terrain interface.**

The simulation should request:
- Material sampling at a physical position.
- Surface queries.
- Collision/intersection information.
- Region information.
- Excavation.
- Deposition.
- Terrain modification.

Callers should not access voxel indices or chunk storage directly.

A concrete `Terrain` type with private storage is sufficient initially. Do not build an elaborate generic trait framework before a second backend exists.

The frontend should receive observed terrain features, not voxel storage.

A tile renderer can project continuous or volumetric terrain observations into a tilemap. A 3D renderer can construct geometry. A terminal frontend can describe it textually.

This deliberate loss of detail in a tile renderer is a presentation decision, not a restriction on simulation truth.

# 7. Physics and environmental simulation

Do not make Bevy or Fyrox the authoritative physical simulation.

Separate:
- Mechanical behaviour: position, velocity, gravity, impulses, collisions.
- Material/environmental behaviour: fire, heat, fracture, melting, corrosion, fluid interaction.

Rapier is a potential implementation dependency behind the simulation boundary.

Neither engine's built-in physics capabilities should dictate game rules.

Examples such as explosions should produce game simulation events which affect:
- Terrain volumes.
- Material states.
- Debris entities.
- Creatures.
- Fire and environmental conditions.

The simulation must own these outcomes.

Physics libraries can assist with rigid-body behaviour and collision, but do not provide the game's material and environmental rules.

Simulation time must also be independent of frontend/frame time.

# 8. Conceptual cosmology and manifestation

This is an important part of the setting, but must not be prematurely implemented.

The user clarified that planes are extraplanar/conceptual, e.g. Plane of Fire, celestial plane, Pandemonium.

Everything exists as concepts. Concentrations and affinities of concepts can produce planes. Planes can intersect, and strong local affinities can weaken boundaries, potentially creating portals.

For example, a volcano may have a strong fire affinity, making travel to the Plane of Fire easier.

**A plane is not physical elevation or another coordinate in WorldPosition.**

Conceptual space is a distinct domain.

The user also intends to explore manifestation:

- Soul: conceptual existence or essence.
- Mind: mental presence, potentially containing its own conceptual domain.
- Body: physical manifestation.
- Connections: relationships allowing the mind/soul to control or influence the body.

Ghosts, disembodied souls, possession, constructed bodies and partial manifestation remain design questions.

A critical principle to preserve:

**Existence, manifestation, perception and understanding are not the same thing.**

Something may exist without physical manifestation, manifest without being perceptible, or be perceived without being understood.

These ideas should eventually integrate with perception and knowledge, but are not immediate implementation tasks.

# 9. Knowledge and perception

The character's understanding is the progression system.

Differentiate:

- Current observation.
- Knowledge.
- Beliefs, which may be wrong.
- Memory.
- Written records.
- Skills and proficiencies.

Learning happens through observation, practice, study and teaching.

Knowledge decay is possible; written records can preserve information.

The renderer should not see simulation truth.

A character might physically observe something without identifying it. They may also hold an incorrect belief about it.

Perception will eventually include physical, conceptual and mental senses.

# 10. Current immediate next steps

The user has requested that development continue with proper TDD and architecture.

Do the following in order.

## Step A — Repository and workspace setup

First inspect the actual repository, manifests and Git status.

The repository currently lives under:

`F:\Code\Sundered-Sight`

There are existing Bevy and Fyrox spike projects.

The user wants to retain both in the same workspace if possible.

Suggested root manifest, adjusting paths to the actual project layout:

```toml
[workspace]
members = [
    "crates/game-sim",
    "engines/bevy-spike",
    "engines/fyrox-spike",
]

default-members = [
    "crates/game-sim",
    "engines/bevy-spike",
]

resolver = "3"
```

Before adding Fyrox, inspect its Cargo.toml for an independent `[workspace]` declaration. Do not force it into two workspaces.

The default-members list avoids building the Fyrox stack during ordinary root-level commands. It remains explicitly buildable/testable.

Preserve both engine spikes. Do not make either one a dependency of game-sim.

## Step B — Create `game-sim`

Create:

```text
crates/
└── game-sim/
    ├── Cargo.toml
    └── src/
        └── lib.rs
```

Initially, keep dependencies minimal.

The engine projects should continue compiling independently.

## Step C — Establish continuous spatial types using TDD

This is the first genuine simulation-domain implementation.

Before writing production code, agree acceptance criteria and tests for:

- Continuous world positions.
- Negative coordinates.
- Fractional coordinates.
- World distance newtypes.
- Position equality.
- Spatial bounds.
- Containment queries.
- Distance calculations.

Decide f64 versus fixed point through an explicit design discussion, rather than silently assuming.

## Step D — Introduce the terrain interface

Write tests before implementation.

Initial terrain acceptance criteria:

- Sample a solid material location.
- Sample empty space.
- Store multiple materials vertically.
- Allow multiple solid surfaces at the same X/Y.
- Resolve fractional positions consistently.
- Support negative world coordinates.
- Keep storage details private.
- Query exposed surfaces.

## Step E — Implement first terrain backend

Start with sparse voxels behind the private terrain abstraction.

Then test:
- Excavation removes only the requested volume.
- Unaffected material remains.
- Depositing material fills valid empty space.
- Material previously underneath becomes exposed.
- Terrain modifications work across chunk boundaries when chunking is introduced.

Do not build complete fluid simulation, structural collapse or explosions yet.

## Step F — Frontend integration later

Only once the simulation and terrain contracts are sufficiently stable:

- Create API and play boundaries.
- Introduce perception of terrain.
- Adapt Bevy to render observations.
- Implement equivalent Fyrox presentation.
- Compare the two engines based on the same prototype brief.

# 11. Working principles for the incoming agent

1. Follow strict TDD.
2. Do not implement speculative future features.
3. Keep Bevy and Fyrox outside simulation crates.
4. Never expose simulation truth through the frontend API.
5. Do not equate grid cells with entity positions.
6. Do not equate physical elevation with conceptual planes.
7. Keep terrain representation behind an abstraction.
8. Prefer independently testable Rust domain logic.
9. Preserve both existing engine spikes.
10. Deliver small playable slices and avoid extended infrastructure-only development.

# 12. Immediate deliverable

The next meaningful deliverable should be:

**A workspace containing the existing Bevy and Fyrox experiments plus a new engine-independent game-sim crate, with the first continuous spatial primitives implemented through TDD.**

The existing tilemap remains useful as a presentation spike, but it must no longer dictate the simulation's spatial architecture.

Do not begin with a full voxel engine. Establish spatial primitives, define terrain behaviour, write tests, and implement the smallest working terrain backend.

The objective is to establish the foundation for the eventual game without prematurely committing to every future system.