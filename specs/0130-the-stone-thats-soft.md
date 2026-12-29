---
status: draft
---

# Spec 0130: The stone that's soft

Roadmap slice 3b. In spec 0006's room, a stretch of one wall is a soft material that
looks just like the rock around it. Sight shows the two alike. Touch tells them apart, and
the character remembers what it felt and doubts every other wall that looks the same
(Decision 0018-1). Truth, appearance, knowledge and belief stay four separate things: the
simulation holds materials, senses report features, and perception holds what the
character knows and believes. No material ever reaches the frontend.

**Unlocks:** slice 4, something in the dark, whose sight bands the same features by acuity
and light.

## Who writes what
The agent drafts this spec. Who writes each step's tests and code is the owner's call at
the start of that step.

## How this spec grows
As spec 0006 did: only choices that shape later steps are settled up front, and each step
adds its own settled choices, the public API its tests assume and its acceptance criteria
when it starts.

## Steps
| Step | What the player sees | New pieces |
|---|---|---|
| **3b.1 What things look like** | The room drawn by appearance: rock and the soft material look alike | Content as data (JSON5, Decision 0109-1); materials with a true hardness and a shared appearance (Decisions 0021-3, 0094-1, 0094-3); chalk in the north wall; colour as sRGB, seen as OKLab (0094-2); terrain sensing apart from sight, and samples as a distance and a palette entry (0110-1) |
| **3b.2 Touch** | A key touches the wall the character faces, and shows what it felt | Touch as a sense with a fixed acuity per entity (0018-2), reporting hardness in bands; facing from the last walk (0020-2) |
| **3b.3 Touch teaches** | The touched patch shown as soft; other stone-looking patches still look like stone, and a pointer tells the character's doubt about them | Knowledge (concepts) and beliefs (candidate sets per remembered place, with a working guess) in `perception`, updated from touch (0018-1); a pointer that reads a belief back (0130-1) |

## Settled
1. **A new spec for slice 3b** (owner, 2026-12-28), numbered after #130. Spec 0006 covers
   3a and is green.
2. **The soft material is a 2 m stretch of the north wall** (owner, 2026-12-28): from
   x 2 to 4 m, its full height and thickness, straight ahead of where the character starts
   facing north. Its label is `chalk`. The label is for developers only (Decision 0021-3).
   *Risks:* the seam with the rock beside it shows anyway (warning sign: a line at x 2 or
   4 m in a still); it is the first wall you meet (accepted: placement is content and can
   move).
3. **Surfaces show what the character takes them to be; the pointer shows the doubt**
   (owner, 2026-12-29; Decision 0130-1). Only the touched patch changes its look, and the
   pointer ships in 3b.3. *Risk:* players miss that they learned anything beyond that patch
   (warning sign: playtesters don't touch a second wall).

## 3b.1 What things look like
The room is drawn by what sight makes out of it, not by what it is. Content loads from
JSON5 files. Materials name a shared appearance, and rock and chalk share one. Sight turns
each terrain sample into a distance and an entry in its region's palette of features, the
first feature being colour. The client colours each face from that palette:
content → world → region watcher → sight's features → palette → perception → update →
mesh → colour. The stand-in `Look`, the client's `looks.rs` and the room in code go.

**Done** (2026-12-29): #131 (this spec and its Decisions), #132 (content as data), #133
(content packs) and #135 (sight by appearance). Nothing is marked `THROWAWAY until 3b.1`,
and the chalk stretch can't be told from rock (the showcase's `at-the-north-wall` still).

### Settled at its start (owner, 2026-12-28)
1. **Who writes what:** as in 3a.5 and 3a.6. The agent writes this section, the Decisions,
   the red tests and the tooling; the owner writes the code unless they ask the agent to.
2. **Three stacked PRs:** (1) docs: this spec and Decisions 0094-1 to 0094-3, 0109-1 and
   0110-1; (2) **content as data**: the game looks the same, and chalk is in the wall in
   truth; (3) **sight by appearance**: the room drawn from features. *Risks:* PR 2's
   packaging change stalls on CI (warning sign: the release job red on PR 2; then PR 3 goes
   on, as it doesn't touch packaging); PR 3 is still too big (warning sign: its diff past
   about 1,500 lines; then split the watcher off first).
3. **#94: content properties apart from sensed features** (Decisions 0094-1, 0130-2).
   Content entries give values to property kinds defined in code. Each sense reports only
   what it can reach, at its own acuity: sight reads the appearance (colour now), touch the
   material, and a property may be reported by several senses, so chalk can look hard and
   feel soft. Sight never reports whether a thing is solid, and no sense reports what it
   is. Appearances are shared entries, and fidelity serves gameplay, not realism. *Risks:*
   visual properties creep onto materials; lookalikes split when banding changes.
4. **Colour** (Decision 0094-2): 8-bit sRGB as truth, written `"#rrggbb"`; seen as OKLab
   banded into integer steps, with both conversions in `form`. *Risk:* the banding step is
   guessed before acuity exists (accepted: one named constant, fine for now).
5. **Hardness** (Decision 0094-3): an authored scale from 0 to 10, compared and banded,
   never a force. Touch reads it in 3b.2. *Risk:* a rule needs forces (then a physical
   property beside it).
6. **Content is JSON5, read at start** (Decision 0109-1), in **packs** (Decision 0109-3):
   `content/base/` holds `pack.json5` (`name: "sundered_sight"`), `materials.json5` and
   `room.json5`. The content folder is found by `--content`, beside the executable, or in
   the working directory, and shipped in every zip. Labels are unique within a pack's
   section and namespaced by pack (`sundered_sight:chalk`), and numeric ids last one run
   (Decision 0109-2). *Risks:* a zip without its content; mistakes found only at launch
   (guard: `game`'s tests load the repository's content); manifest fields with no reader
   (guard: only `name`).
7. **Terrain sensing apart from sight, samples as palette entries** (Decision 0110-1).
   `Feature` moves to `form`; `Look`, `tops()` and `Top` go. *Risks:* palette indices
   mixed across regions (warning sign: colours swap at a seam); the mesher slows (warning
   sign: `surface`'s benchmark rises).
8. **Ids follow label order.** A table issues ids to its entries in the order of their
   labels, so the same content always gives the same ids (tables are ordered maps, never
   hash maps).
9. **Missing is an error in truth, and loud in the client** (owner, 2026-12-29). A fill
   naming a material no pack defines stays a load error: the world never holds a material
   nobody wrote. What a sense makes out nothing of (`NOTHING`, PR 3) the client draws in a
   named, loud fallback colour, magenta as in Minecraft's missing texture, so it can't pass
   for content. A later visual property (texture, sheen) is optional on an appearance, and
   absent means nothing made out, never an invented default. *Risks:* magenta everywhere
   once slice 4 has darkness (then tell "not seen yet" from "seen, nothing made out");
   authors faking materials to get past a load error (then an explicit placeholder entry
   in a development pack).

### Public API the tests assume

#### PR 2: content as data

##### `game_sim` (new module `materials`, and changes)
| Item | Shape |
|---|---|
| `materials::SrgbColour` | `Copy`, `Debug`, `Eq`, `Ord`; public fields `red`, `green`, `blue: u8` (plain data) |
| `materials::Hardness` | `Copy`, `Debug`, `PartialEq`, `PartialOrd`. `from_scale(f64) -> Result<Hardness, HardnessError>`: `NotFinite`, or `OutOfRange` outside 0 to 10 (both ends allowed); `scale(self) -> f64` |
| `materials::Appearance` | `Copy`, `Debug`, `PartialEq`, `Eq`; public field `colour: SrgbColour` (plain data) |
| `materials::AppearanceId`, `materials::MaterialId` | `Copy`, `Debug`, `Eq`, `Ord`, `Hash`; opaque, issued only by a `Materials` table |
| `materials::Material` | `Copy`, `Debug`, `PartialEq`; public fields `hardness: Hardness`, `appearance: AppearanceId`. Replaces the `terrain::Material` enum |
| `materials::Materials::new(appearances: Vec<(String, Appearance)>, materials: Vec<(String, MaterialEntry)>) -> Result<Materials, MaterialsError>` | Builds the table, issuing ids in label order. `MaterialEntry` has public fields `hardness: Hardness`, `appearance: String` (an appearance's label) |
| `Materials::material(&self, MaterialId) -> Option<Material>` | The material's true properties |
| `Materials::appearance(&self, AppearanceId) -> Option<Appearance>` | The appearance's properties |
| `Materials::material_named(&self, &str) -> Option<MaterialId>`, `Materials::appearance_named(&self, &str) -> Option<AppearanceId>` | By label: for content's references, for tests, and for PR 2's stand-in mapping (R7) |
| `materials::MaterialsError` | `Debug`, `PartialEq`, `Display`, `Error`; `DuplicateLabel(String)`, `UnknownAppearance { material: String, appearance: String }` |
| `HardnessError` | `Debug`, `PartialEq`, `Display`, `Error`; `NotFinite`, `OutOfRange` |
| `Terrain::fill(&mut self, WorldBounds, MaterialId)`, `World::fill(…, MaterialId)` | As before, with an id |
| `Terrain::sample(&self, WorldPosition) -> Option<MaterialId>`; `TerrainSample::material: Option<MaterialId>` | As before, with an id |
| `World::new(Terrain, Materials) -> World`; `World::materials(&self) -> &Materials` | The world holds the table its terrain's ids name; senses read it |

A material id the world's table doesn't hold is never sensed as anything: its samples keep
their distance and nothing is made out of them.

##### `game`
| Item | Shape |
|---|---|
| `Content::load(dir: &Path) -> Result<Content, ContentError>` | Reads `materials.json5` and `room.json5` from `dir` and checks them |
| `Content::into_parts(self) -> ContentParts` | Public fields `world: World` (the room's terrain and the materials), `spawn_point: WorldPosition`, `physique: Physique` |
| `ContentError` | `Debug`, `Display`, `Error`. `Read { file: PathBuf, error: io::Error }`, `Parse { file: PathBuf, message: String }`, `Invalid { file: PathBuf, what: String }`. Its message names the file and why |
| `play(frontend, content: &Path)`, `session(content: &Path)` | As before, built from the content in that folder; `GameError::Content(ContentError)` is new |
| `content_dir(given: Option<PathBuf>, executable: Option<PathBuf>) -> PathBuf` | Where content is read from (Decision 0109-1, point 3): `given`; else `content/` beside `executable` if it exists; else `content/` |

`dungeon_room()`, `spawn_point()` and `physique()` go, with their `THROWAWAY until 3b.1`
markers.

##### `sundered_sight`
`Launch` gains `content: Option<PathBuf>`, from `--content <dir>`.

##### The content files
`content/base/pack.json5` is `{ name: "sundered_sight" }`. `content/base/materials.json5`:
```json5
{
  // Appearances: what sight can make out. Shared by every material that looks the same.
  appearances: {
    earth: { colour: "#9e6b3d" },
    grey_stone: { colour: "#c7c7bd" },
  },
  // Materials: what things are. Hardness on our 0–10 scale (Decision 0094-3).
  materials: {
    soil: { hardness: 0.5, appearance: "earth" },
    rock: { hardness: 6.0, appearance: "grey_stone" },
    chalk: { hardness: 1.0, appearance: "grey_stone" },
  },
}
```
`content/base/room.json5`: the terrain's `spacing` in metres, its `fills` in order (each
`{ min: [x, y, z], max: [x, y, z], material: "rock" }`; a later fill overwrites an earlier
one), and the `character`'s `spawn` (`[x, y, z]`), `height`, `step_height` and
`walking_speed`. They hold spec 0006's room, the character as `game` builds it now, and,
last, chalk from (2, 7, 0) to (4, 8, 2).

##### Release tooling
`ci/release/package.py` puts `content/` beside the binary in each zip, read from the same
commit. `ci/changed_areas.py` counts a change to `content/` as a change to the game, so its
PR builds the zips, while `build_key.py` leaves content out, so the binary is re-packaged,
never rebuilt.

#### PR 3: sight by appearance

##### `form` (changes)
| Item | Shape |
|---|---|
| `Feature` | Moved from `observation`, which re-exports it. `Clone`, `Debug`, `PartialEq`, `Eq`; first variant `Colour(PerceivedColour)` |
| `PerceivedColour` | `Copy`, `Debug`, `Eq`, `Ord`, `Hash`: OKLab, banded (Decision 0094-2). `from_srgb([u8; 3]) -> PerceivedColour`; `linear_rgb(self) -> [f32; 3]`; `oklab(self) -> [f64; 3]`, its band's centre (lightness, green to red, blue to yellow), for tests and slice 4's distances; `STEP: f64` |
| `SeenIndex` | `Copy`, `Debug`, `Eq`, `Ord`; `NOTHING`, entry 0: nothing made out |
| `Palette::new() -> Palette` | Only `NOTHING`, with no features |
| `Palette::entry_for(&mut self, &[Feature]) -> Result<SeenIndex, PaletteError>` | The entry holding exactly those features, added if new; an empty list is `NOTHING`. `PaletteError::Full` past `u16::MAX` entries. Linear in the palette's entries |
| `Palette::features(&self, SeenIndex) -> Option<&[Feature]>` | What an entry holds |
| `VolumeSample` | Public fields `distance: SurfaceDistance`, `seen: SeenIndex` |
| `SampledVolume::new(RegionIndex, Vec<VolumeSample>, Palette) -> Result<SampledVolume, VolumeError>` | `WrongCount` as before; `UnknownSeen` if a sample names an entry the palette lacks |
| `SampledVolume::palette(&self) -> &Palette` | Its palette |
| `Look`, `Top`, `SampledVolume::tops()` | Removed |

##### `surface`
`Surface::looks()` becomes `Surface::seen(&self) -> &[SeenIndex]`: one a quad, the solid
end of its edge's. `SurfaceParts::looks` becomes `seen`.

##### `mesh-cases`
Cases build their volumes with a palette, one entry per colour of a fill. Its checks
compare `SeenIndex`es where they compared looks.

##### `senses`
No new public items. Sight reports each region's volume with, for every sample, the
distance and the palette entry of its material's appearance's colour, or `NOTHING` in
open air. The region watcher is the crate's own.

##### `bevy-client`
`terrain_mesh` colours each quad from its region's palette: the entry's colour, converted
by `PerceivedColour::linear_rgb`; an entry with no colour takes the named fallback colour,
magenta (settled point 9).
`looks.rs` goes.

### Requirements and acceptance criteria
Test names in brackets.

#### PR 2: content as data

##### R1: Materials are a table of true properties (`game-sim/tests/materials.rs`)
- A hardness is on the scale from 0 to 10, both ends included, and refused off it or when
  not finite. [`a_hardness_is_on_the_scale`, `a_hardness_off_the_scale_is_refused`]
- Materials name their appearance by label; lookalikes share one appearance id.
  [`lookalike_materials_share_one_appearance`]
- Ids follow label order, so the same table built twice, or from entries listed in another
  order, gives the same ids. [`ids_follow_label_order`]
- A duplicate label, or a material naming an unknown appearance, is refused with the label.
  [`a_duplicate_label_is_refused`, `an_unknown_appearance_is_refused`]
- The world reports the table it was built with. [`the_world_reports_its_materials`]

##### R2: Terrain holds material ids (`game-sim/tests/terrain.rs`, `world.rs`)
spec 0002's and 0006's terrain tests take a material id from a table where they named
`Material::Soil` or `Material::Rock`. Their behaviour is unchanged.

##### R3: Content loads from JSON5 (`apps/game/tests/content.rs`)
- The repository's `content/` loads, and gives the room spec 0006 built: the same
  samples everywhere but the chalk stretch, the same spawn point and body.
  [`the_content_in_the_repository_loads`, `the_content_is_spec_0006s_room`]
- The north wall from x 2 to 4 m is chalk, and rock on either side; chalk is softer than
  rock and shares its appearance. [`chalk_is_in_the_north_wall`,
  `chalk_is_softer_and_looks_like_rock`]
- Comments, trailing commas and unquoted keys are read. [`json5_is_read`]
- A file that can't be read (its cause kept), a file that doesn't parse, and each kind of invalid value (an unknown
  material in a fill, an unknown appearance, a colour that isn't `"#rrggbb"`, a hardness
  off the scale, a fill with no volume) are refused, each error naming its file.
  [`a_file_that_cannot_be_read_is_refused`, `a_file_that_does_not_parse_is_refused`,
  `each_invalid_value_is_refused_with_its_file`]
- The content folder is the one given; else the one beside the executable, if it exists;
  else `content/`. [`content_is_found_in_order`]
- A label listed twice in a section is refused, naming it. [`a_label_listed_twice_is_refused`]

##### R3b: Content comes in packs (`apps/game/tests/content.rs`; Decision 0109-3)
- The repository's content is one pack, `sundered_sight`, and its materials are known by
  their full names (`sundered_sight:chalk`); a bare label finds nothing.
  [`materials_are_known_by_their_packs_name`]
- Within a pack a bare label means its own entry; another pack's is written in full, and a
  pack's materials reach the one table. [`a_pack_refers_to_another_by_full_name`]
- Two packs with one name are refused, naming both folders; so is a pack name that isn't
  lower-case words of letters and digits joined by single `_`, starting with a letter, and
  an entry whose own label contains `:` or breaks the same rule.
  [`two_packs_with_one_name_are_refused`, `an_invalid_pack_name_is_refused`,
  `a_label_with_a_namespace_is_refused`, `an_invalid_label_is_refused`]
- A folder without `pack.json5` is not a pack and is passed over; no pack at all is refused.
  [`a_folder_without_a_manifest_is_passed_over`, `no_pack_is_refused`]
- A pack's files for each kind are optional, but exactly one pack gives the room: none or two
  are refused. [`no_room_is_refused`, `two_rooms_are_refused`]

##### R4: The game plays from content (`apps/game/tests/play.rs`, `walk.rs`)
3a.5's tests build their session from the repository's content. The walk is unchanged.

##### R5: The binary takes a content folder (`apps/sundered-sight/tests/launch.rs`)
`--content <dir>` is read, with or without a frontend name.
[`a_content_folder_is_read_from_the_command_line`]

##### R6: Releases ship content (`ci/release/test_package.py`, `ci/test_changed_areas.py`)
- Every zip has `content/` beside the binary, with the commit's files.
  [`test_the_zip_holds_the_content`]
- A change to `content/` builds the game's zips; it doesn't change the build key.
  [`test_content_is_a_game_change`, `test_content_is_not_a_build_input`]

##### R7: Sight is unchanged on screen
Sight maps a material's appearance to the stand-in `Look` until PR 3: the game's own
earth appearance, `sundered_sight:earth`, looks `Earthy`, any other `Stony`
(`appearance_named`, marked `THROWAWAY until 3b.1 PR 3`). Chalk therefore already looks
like rock, and the showcase stills don't change. Checked through the game itself, from the
repository's content: [`the_floor_looks_earthy_and_the_walls_stony`]
(`apps/game/tests/play.rs`).

#### PR 3: sight by appearance

##### R8: Colours are seen as banded OKLab (`form/tests/colour.rs`)
- White is lightness 1 and black 0, both with no colour; the conversion matches known
  OKLab values within one step. [`white_and_black_are_light_and_dark_without_colour`,
  `known_colours_convert`]
- Every 8-bit colour in the repository's content comes back from `linear_rgb` within one
  8-bit step of what was written. [`colours_come_back_within_a_step`]
- Equal sRGB gives equal perceived colours; perceived colours order and compare exactly.
  [`equal_colours_are_seen_equal`]

##### R9: A palette lists what was made out, once each (`form/tests/palette.rs`)
- A new palette has only `NOTHING`, with no features. [`a_new_palette_has_only_nothing`]
- The same features give the same entry; different ones a new entry; none gives `NOTHING`.
  [`equal_features_share_one_entry`, `no_features_is_nothing`]

##### R10: A volume is distances and palette entries (`form/tests/volume.rs`)
- A volume needs exactly its 20³ samples, each naming an entry its palette holds.
  [`a_volume_needs_exactly_its_samples`, `a_sample_must_name_a_palette_entry`]
- Solidity is the distance's alone: a solid sample with nothing made out is still solid.
  [`solidity_comes_from_the_distance_alone`]
- The `tops()` tests go with `tops()`.

##### R11: Sight reports appearance (`senses/tests/sight_of_terrain.rs`)
- A region is seen as the terrain's distances, each solid sample with its appearance's
  colour and open air with nothing made out.
  [`a_region_is_seen_as_the_terrain_there`, `air_is_nothing_made_out`]
- Rock and chalk are seen alike: one palette entry, the same colour. Soil differs.
  [`rock_and_chalk_are_seen_alike`, `soil_is_seen_otherwise`]
- Sight never reports a hardness or a material: every feature sight reports is a colour.
  [`sight_reports_only_colour`]
- 3a.4's tests of when terrain is seen again are unchanged.
- Through the session and the whole game: the regions sent are solid and seen in their
  colour a sample below each of the room's surfaces, and air with nothing made out a sample
  above (`host/tests/terrain.rs`, replacing 3a.4's tops test)
  [`the_regions_sent_have_the_rooms_surfaces`]; the repository's soil is seen as earth, and
  its rock and chalk alike as grey stone (`apps/game/tests/play.rs`, replacing R7's)
  [`the_room_is_seen_by_its_contents_colours`].
- `observation` and `perception` keep their tests, their volumes now built with a palette.

##### R12: The mesh carries what was seen (`surface/tests/surface.rs`, `bevy-client/tests/terrain_mesh.rs`)
- M1's six checks pass with `SeenIndex` in place of looks: a face is drawn in the colour its
  region's palette gives, and `mesh-cases`' `wrong_looks` becomes `wrong_colours`, its cases
  filled with the content's colours (`EARTH`, `STONE`) and sampled into palettes
  [`every_face_is_drawn_in_the_colour_behind_it`].
- Two regions whose palettes list the same colours in different orders mesh with the
  right colour on each side of their seam. [`palettes_are_read_per_region`]
- The client colours a face from its region's palette, and a face whose entry has no
  colour with the magenta fallback (settled point 9). [`a_face_takes_its_palettes_colour`,
  `a_face_seen_as_nothing_takes_the_magenta_fallback`] (`terrain_mesh.tests.rs`)
- `surface`'s benchmark is run by hand and reported, with the gyroid's time a region
  compared with 3a.6's (Decision 0117-2).

##### R13: No material reaches the frontend (`ci/test_crate_boundaries.py`)
The boundaries are unchanged: `form`, `observation`, `view`, `api` and the client depend on
no crate that holds materials (`game-sim`), so no material or material id can reach an
update.

### Done when
The tests of every headless crate and the tooling pass, clippy is clean, `git grep -n
"THROWAWAY until 3b.1"` finds nothing, the game runs from `cargo run -p sundered-sight` with
the room drawn from content and features (the chalk stretch indistinguishable from rock),
and the release zips start from their own `content/`.

## 3b.2 Touch
Settled at its start.

## 3b.3 Touch teaches
Settled at its start.

## Throwaway, by step
- **3b.1 PR 2:** sight's mapping from appearance label to the stand-in `Look`, until PR 3.

## Showcase moments
- **Still (3b.1):** the room from the start view, the chalk stretch ahead looking like the
  rock beside it.

## Out of scope
- Texture as seen, light, darkness and coarser banding: slice 4.
- Illusions and things that look solid but aren't: #30, #31.
- A formatter for JSON5, hot-reloading content, and authoring tools: Decision 0109-1's
  premortem, #109, #111.
- Physical properties for a physics engine: #28, #51.

## Done when
Every step has merged, the character can touch the chalk and come to doubt the rest of the
stone, and this spec's status is `green`.
