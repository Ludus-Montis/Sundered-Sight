---
status: green
---

# Spec 0003: Draw the terrain

Roadmap slice 1, "E½". The Bevy spike draws a small `Terrain`'s top surfaces as coloured
tiles: the first time the owner can see the simulation's terrain. Built on spec 0002 and
its settled point 7.

**Unlocks:** slice 2, a character walking in the room built here.

## Who writes what
The owner asked the agent to write this throwaway slice: the spec, the tests and the code.

## What the player sees
Run `cargo run -p bevy-spike`. Beside the existing forest clearing, a small dungeon room,
10 m by 8 m, drawn from above as one tile per square metre:
- a soil floor, darkest, at 0 m;
- rock walls 1 m thick around it, lightest, with tops at 2 m;
- two rock steps in one corner, at 0.5 m and 1 m;
- a raised soil bed at 0.25 m.

Soil is brown and rock grey; within each, a higher top is drawn lighter.

## The adapter is throwaway
`engines/bevy-spike/src/terrain_view/` reads simulation truth (`Terrain::surfaces_at`)
directly. That is **not** the observation API: frontends must later get observations
through an API layer, never truth (`CLAUDE.md`). The API replaces this adapter in the
soft-stone slice (Decision 0006) or Step F, whichever comes first. It uses only
`game-sim`'s public API, and `game-sim` is unchanged.

## Requirements and acceptance criteria
The spike is a binary, so its tests sit beside their files (`x.tests.rs`). Test names in
brackets.

### R1: Each column of a grid becomes at most one tile, from its highest surface
(`terrain_view/tiles.tests.rs`)
- Empty terrain gives no tiles. [`empty_terrain_gives_no_tiles`]
- Flat ground under the whole grid gives one tile per column, each showing the ground's
  top. [`flat_ground_gives_a_tile_for_every_column`]
- Columns with no surface give no tile; the rest keep their column and row.
  [`columns_without_a_surface_give_no_tile`]
- Where surfaces stack (a slab over ground), the tile shows the highest.
  [`a_tile_shows_the_highest_surface`]
- Columns are sampled at their centres, from the grid's corner.
  [`columns_are_sampled_at_their_centres`]

### R2: A tile's colour is set by its material, and its shade by its elevation
(`terrain_view/colour.tests.rs`)
- Soil and rock at the same elevation have different colours.
  [`soil_and_rock_are_drawn_differently`]
- Of two tops of the same material, the higher is lighter in every channel.
  [`a_higher_top_is_drawn_lighter`]
- Tops beyond the shading range are shaded as its nearer end.
  [`tops_beyond_the_range_are_shaded_as_its_ends`]

### R3: The room holds a floor, walls and steps, in soil and rock
(`terrain_view/room.tests.rs`)
- Every column of the room's grid has a tile. [`every_column_of_the_room_has_a_tile`]
- Its floor, a wall, both steps and the soil bed have the tops listed above.
  [`the_room_has_its_floor_walls_and_steps`]

Rendering itself (sprites, positions on screen) has no tests.

## Out of scope
- An observation API, perception or belief: slice 3.
- Camera controls, lighting, meshes, or any drawing beyond flat tiles.
- Entities or movement in the room: slice 2. The forest clearing's player is untouched.
- Changes to `game-sim`.

## Done when
CI's `bevy` job passes (clippy `-D warnings` and tests), with this spec's status set to
`green`, and the room shows in the spike.
