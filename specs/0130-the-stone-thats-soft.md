---
status: draft
---

# Spec 0130: The stone that's soft

Roadmap slice 3b. In spec 0006's room, a stretch of one wall is a soft material that
looks like stone, a little paler than the rock around it (Decision 0130-8; it looked just
like the rock until then). Sight takes it for stone. Touch confirms what sight could tell and
corrects what it couldn't, and the character remembers what it felt (Decision 0018-1). Truth, appearance, knowledge and belief stay four separate things: the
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
| **3b.2 Touch** | Walking into a wall feels it; what stands out is cued, and a probe says how a patch felt | Touch from collision, with a body radius, and acuity as a count of bands (0018-2, 0130-3); patches in `perception`, each feature known by its sense; the probe (0130-1) and the cue |
| **3b.3 Touch teaches** | 3b.3a: surfaces look and feel rough, fine or slick; the body slides along walls; the ping reads an untouched surface's look. 3b.3b: the probe tells the character's doubt about stone-looking walls. 3b.3c: every surface drawn as it looks, the chalk paler and smoother; the ping names what the senses agree on ("stone") and tells where touch differs (Decisions 0130-10 to 0130-12). 3b.3d, Shift+Q naming a kind, is deferred to #149 | 3b.3a: texture axes and apparent values (0130-4), sight's acuity, sliding, patches by region (#146). 3b.3b: kinds from a background, expectation, surprise, the working guess and readings in `perception` (0130-5); 3b.3c: hardness drawn in the bumps |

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
   pointer ships in 3b.3, brought forward to 3b.2 as the probe (Decision 0130-3). *Risk:* players miss that they learned anything beyond that patch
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

### Settled at its start (owner, 2026-12-29)
Decision 0130-3 holds these with their premortem.
1. **Touch comes from collision.** The body touches the ground underfoot on every tick, and
   the solid that refuses a move. No touch command; reaching on purpose is #140. *Risk:*
   players learn by accident and never touch on purpose (warning sign: the chalk found only
   by bumping; then #140 comes forward).
2. **The body has a radius,** 0.25 m for the character, matching its drawn capsule. A move is
   refused where the upright cylinder between step height and head would overlap solid; the
   first solid point it would overlap is the contact. *Risk:* gaps narrower than the body now
   block (warning sign: stuck at a doorway walked through before).
3. **An acuity is a count of bands** splitting the hardness scale evenly, in content: 4 for
   the character, each 2.5 wide, so soil (0.5) and chalk (1) feel alike, in band 0 [0, 2.5),
   and rock (6) in band 2 [5, 7.5). What is felt is bands *i* to *j* of *n*, in lowest terms;
   within a quarter of a band of an edge between two bands, both are reported as one. One
   acuity per creature (#141). *Risk:* a count picked to dodge one material's edge (then a
   content check, as #139).
4. **Touch reports every property it can reach,** hardness alone for now (#142); texture is
   the first question of 3b.3.
5. **Every contact, every tick, and by which part** (underfoot or body); perception keeps
   only what is new: a contact farther than 0.5 m from every patch the same part felt, or
   felt differently from the nearest of them. *Risk:* the
   floor floods the beliefs (warning sign: hundreds of patches after one lap).
6. **Patches are beliefs, each feature known by the sense that made it out; one that
   stands out is cued** (owner, 2026-12-29: sense-neutral, with provenance for the probe). A patch stands out when it feels
   different from the nearest patch the same part felt, or, while that part has felt
   nothing, from the nearest of any part; the very first patch stands out. The client shows a fading cue
   there for about a second.
7. **The probe comes forward from 3b.3, as a ping** (owner, 2026-12-29). Pressing Q once
   reads whatever belief is drawn under the mouse cursor: on the terrain, the patch held
   nearest within 0.5 m ("felt soft", "felt firm" or "felt hard" by the middle of its
   hardness bands, below 0.3 of the scale, below 0.55, else; or "not touched"); on a
   creature, its presence ("a creature" until slice 4 makes out more). The reading is pinned
   to the point pinged and fades over 2 s; a new ping replaces it. *Risks:* the client's
   lookup outgrows itself in 3b.3 (then perception sends readings); a missed ping is pinged
   again and again (warning sign: Q spammed; then a longer fade).
8. **Two PRs:** this section and Decision 0130-3, then `feature/touch` with the red tests and
   the code. The probe and cue split into their own PR if the feature diff passes about 1,500
   lines.

### Public API the tests assume

##### `game_sim`
| Item | Shape |
|---|---|
| `world::Acuity` | `Copy`, `Debug`, `PartialEq`, `Eq`. `new(bands: NonZeroU16) -> Acuity`; `bands(self) -> NonZeroU16`: how many bands a sense tells apart in a property, any sense |
| `world::SenseAbility` | `Copy`, `Debug`, `PartialEq`, `Eq`; public field `acuity: Acuity`. One creature's sense (Decision 0018-2): range and the rest join as a rule reads them; with anatomy it moves onto the part that senses (#141) |
| `Physique` | Gains public fields `radius: WorldDistance` and `touch: SenseAbility` |
| `world::Contact` | `Copy`, `Debug`, `PartialEq`; public fields `at: WorldPosition`, `material: MaterialId` (plain data) |
| `world::Contacts` | `Copy`, `Debug`, `PartialEq`, `Default`; public fields `underfoot: Option<Contact>`, `pressed: Option<Contact>` (plain data) |
| `World::contacts_of(&self, EntityId) -> Option<Contacts>` | What the body met on the last step, or at spawn: the solid just below its feet, and the first solid point of a refused move. `None` for an unknown id |
| `World::touch_of(&self, EntityId) -> Option<SenseAbility>` | The creature's effective touch: the one place every rule asks (Decision 0018-2) |

##### `form`
| Item | Shape |
|---|---|
| `Bands` | `Copy`, `Debug`, `Eq`, `Hash`. Where a sense placed a property: bands `from` up to `to` of `of` even bands of its range, in lowest terms; for any sense and any banded property (owner, 2026-12-29). `new(from: u16, to: u16, of: NonZeroU16) -> Option<Bands>`: `None` unless from < to ≤ of; `from(self)`, `to(self)`, `middle(self) -> f64` as fractions of the range, 0 to 1 |
| `Feature::Hardness(Bands)` | How hard something is, as the bands of the hardness scale a sense placed it in |

##### `observation`
| Item | Shape |
|---|---|
| `SenseKind::Touch` | Touching |
| `ContactPart` | `Copy`, `Debug`, `Eq`, `Ord`: `Underfoot` or `Body`, which part of the body made a contact |
| `Noticed::Contact { part: ContactPart, position: PerceivedPosition, features: Vec<Feature> }` | Which part met something, where, exactly (`precision` zero), and what it felt there |

##### `senses`
| Item | Shape |
|---|---|
| `Touch::new(observer: EntityId) -> Touch` | A `Sense` of kind `Touch`: one `Contact` per contact the observer's body has, with one feature per property touch reaches, at the observer's acuity. A material the table doesn't hold gives a contact with no features |

##### `view` and `perception`
| Item | Shape |
|---|---|
| `SenseKind` | Moves to `form` beside `Feature`, so `view` can name it; `observation` re-exports it |
| `KnownFeature` | `Copy`, `Debug`, `Eq`; public fields `feature: Feature`, `by: SenseKind`: a feature held and the sense that made it out |
| `BeliefContent::Patch { location: BeliefLocation, features: Vec<KnownFeature>, stood_out: bool }` | A patch of a surface: where (within 0.5 m), what was made out there and by which sense, and whether it stood out; from touch in 3b.2, any sense later |
| `Perception::believe` | A touch contact becomes a new patch only when farther than 0.5 m from every patch the same part felt, or felt differently from the nearest of them; otherwise nothing changes. The part stays in perception |

##### `host`
The character's actor runs `Touch` after `Sight` each tick; patches reach the frontend as
`Update::Add`.

##### `game` and the content
The `character` in `room.json5` gains `radius` (metres) and `touch: { acuity }` (a whole count of bands, at least 1), each
checked (`each_invalid_value_is_refused_with_its_file` gains both).

##### `bevy-client`
| Item | Shape |
|---|---|
| `Pinged` | `Copy`, `Debug`, `Eq`: what a ping hit, by the kind of belief drawn there: `Surface` (a place's terrain) or `Creature` (a presence) |
| `reading(pinged: Pinged, at: WorldPosition, patches: &Patches) -> &'static str` | What a ping at `at` says: a surface's nearest patch, worded as `patch_reading`, or "not touched"; a creature, "a creature" |
| `patch_reading(features: &[KnownFeature]) -> &'static str` | By the sense and the middle of the hardness bands (below 0.3, below 0.55, else): "felt soft", "felt firm" or "felt hard" when touch made it out; "felt nothing" with no hardness |
| `Patches` | `Default`. The patches the client holds, by belief id: `apply(&mut self, &Update)` follows `Add`, `Change` and `Remove`, ignoring other beliefs; `nearest(&self, WorldPosition) -> Option<&[KnownFeature]>` gives what is held of the nearest patch within 0.5 m |

### Requirements and acceptance criteria
Test names in brackets.

##### R1: A creature touches with its acuity (`game-sim/tests/touch.rs`)
- A creature's effective touch is the acuity it was spawned with; an unknown id has none.
  [`a_creature_touches_with_its_acuity`]

##### R2: The body has a radius (`game-sim/tests/world.rs`)
- Walking at a wall stops the body's surface at the wall: its centre never comes nearer than
  its radius. [`the_body_stops_at_a_wall_by_its_radius`]
- A gap at least as wide as the body is walked through; a narrower one isn't.
  [`a_gap_as_wide_as_the_body_is_walked_through`, `a_gap_narrower_than_the_body_blocks`]
- Steps are still climbed and drops still refused as before. (Slice 2's walking tests,
  their distances to walls shortened by the radius.)

##### R3: The body's contacts are state (`game-sim/tests/touch.rs`)
- A creature standing has the solid below its feet underfoot, and nothing pressed.
  [`standing_feels_the_ground_underfoot`]
- A move refused by solid presses the body against it: the contact is a point of that solid,
  within the body's radius of where it stands, and the material there.
  [`walking_into_a_wall_presses_against_it`]
- A move that goes through, or a stop, presses nothing; a move refused only for lack of
  ground (a drop) presses nothing. [`moving_freely_presses_nothing`,
  `a_drop_presses_nothing`]

##### R4: Touch bands hardness by acuity (`senses/tests/touch.rs`)
- A contact reports `Touch`, where it was, and the hardness band at the observer's acuity:
  4 bands feel 1.0 as band 0 and 6.0 as band 2. [`touch_reports_the_band_it_felt`]
- Within a quarter of a band of an edge, both bands are reported as one: 4 bands feel 4.5
  and 5.5 both as bands 1 to 3; 4.3 is clear of the edge. [`near_an_edge_both_bands_are_felt`]
- A fine touch tells apart what a coarse one confuses: 10 bands feel 0.5 and 1.5
  differently, 4 bands alike (Decision 0018-2); 1,000 bands tell 6.02 from 6.07.
  [`a_fine_touch_tells_apart_what_a_coarse_one_confuses`]
- The top band ends at 10, the bottom starts at 0. [`the_top_band_ends_at_ten`]
- Touch reports one contact per contact the body has, the ground underfoot first (part
  `Underfoot`), then what it presses against (part `Body`). [`touch_reports_every_contact`]
- Touch for an observer the world doesn't hold is refused.
  [`touch_of_an_unknown_observer_is_refused`]
- Touch reports only touch's features: no colour. [`touch_reports_no_colour`]
- A material the table doesn't hold is a contact with nothing felt.
  [`an_unknown_material_is_felt_as_nothing`]

##### R5: Bands (`form/tests/bands.rs`)
- Bands are some of a count, in lowest terms: band 0 of 4 is bands 0 to 2 of 8; their
  bounds and middle are fractions of the range; bands past the count, empty or reversed are
  refused. [`bands_are_some_of_a_count`, `equal_bands_are_equal_in_any_count`,
  `bands_past_their_count_or_empty_are_refused`, `the_middle_is_halfway`]

##### R6: Perception keeps patches (`perception/tests/touch.rs`)
- Each feature of a patch is known by touch, the sense that made it out.
- A first contact becomes a patch, standing out. [`a_first_contact_is_a_patch_that_stands_out`]
- The same contact again, or one within 0.5 m felt the same, changes nothing.
  [`a_contact_near_a_patch_felt_the_same_changes_nothing`]
- A contact farther than 0.5 m from every patch is a new patch; it stands out only if it
  feels different from the nearest. [`a_contact_farther_off_is_a_new_patch`,
  `a_new_patch_stands_out_when_it_feels_different`]
- A contact within 0.5 m felt differently is a new patch that stands out.
  [`a_nearby_contact_felt_differently_stands_out`]
- A patch is compared with the nearest patch felt by the same part.
  [`a_patch_is_compared_with_its_own_part`]
- A part's first contact is compared with the nearest patch of any part: a first wall
  felt like the floor doesn't stand out, one felt harder does.
  [`a_parts_first_contact_is_compared_with_any`]

##### R7: The session sends patches (`host/tests/touch.rs`)
- The first updates include the patch underfoot. [`the_ground_underfoot_is_felt_at_once`]
- Standing still adds no more patches. [`standing_still_adds_nothing`]
- Walking into a wall adds a patch on the wall. [`walking_into_a_wall_is_felt`]

##### R8: In the room (`apps/game/tests/play.rs`)
- Walking north from the start into the chalk adds a patch there that doesn't stand out: to
  the character's touch it feels like the soil underfoot, both in band 0 of 4, and it is the
  body's first contact, so it is judged against the floor. Walking into the rock adds one
  that does. 3b.3's expectation of stone is what makes the chalk the
  surprise. [`the_chalk_feels_like_the_floor_and_the_rock_stands_out`]

##### R9: The client words and finds what a ping hits (`bevy-client/tests/patches.rs`)
- The wording follows the sense and the middle of the hardness bands.
  [`the_reading_follows_the_band_and_the_sense`]
- The nearest patch within 0.5 m is found; none beyond. [`the_nearest_patch_is_found`]
- Patches follow `Add`, `Change` and `Remove`. [`patches_follow_updates`]
- A ping reads a surface by its nearest patch, or "not touched", and a creature as one.
  [`a_ping_reads_what_it_hit`]

### Done when
The tests of every headless crate and the client pass, clippy is clean, and in
`cargo run -p sundered-sight` walking into the north wall cues the rock beside the chalk, and
pressing Q over a patch says how it felt.

## 3b.3 Touch teaches

### Settled at its start (owner, 2026-12-29)
Decisions 0130-4, 0130-5 and 0130-6 hold these with their premortems.
1. **Texture is three axes,** roughness, coarseness and slipperiness, each 0 to 1 in content
   and banded by a sense's acuity as hardness is (0130-4 point 1). *Risk:* roughness and
   coarseness confused in play (then merge them; content is data).
2. **True on materials, apparent on appearances** (0130-4 point 2). A material holds its
   hardness and three texture values, which touch reads; an appearance holds its colour, an
   apparent hardness and three apparent texture values, which sight reads. *Risk:* authoring
   cost (guard: content refuses a missing value).
3. **Sight has an acuity,** 4 for the character, as touch has (0130-4 point 3).
4. **Wetness waits for weather** (0130-4 point 4); the spike's findings are in 0130-5's notes.
5. **The body slides along what it meets** (0130-4 point 5). *Risk:* jitter in corners
   (guard: a refused slide stays put).
6. **Kinds, backgrounds, expectation, surprise, the working guess and readings** are 0130-5's
   points 1 to 9. *Risk:* looks matching too many kinds or none (then the reading says so).
7. **Hardness is drawn through the bumps' shape,** crisp for hard and rounded for soft; a dent
   is #150 (0130-5 point 10).
8. **Settled is not speculative** (Decision 0130-6): what these points name is in scope.
9. **Three PRs, as 3b.2 split in two** (owner): this section and its Decisions; then
   **3b.3a, look and feel** (`feature/look-and-feel`): points 1 to 5, #146, the cue's fix and
   a stand-in reading for untouched surfaces; then **3b.3b, touch teaches**
   (`feature/touch-teaches`): points 6 and 7. Each is red tests first, then the code step by
   step for the owner's review. 3b.3b's API and requirements are added at its start.
   3b.3b split again at its start, into 3b.3b, 3b.3c and 3b.3d (3b.3b settled point 1).

### 3b.3a Look and feel
Materials and appearances gain texture, and appearances an apparent hardness. Touch feels
all four properties; sight sees their apparent values, at its own acuity. The body slides
along a wall instead of stopping dead, so a hand run along it feels patch after patch.
Perception finds nearby patches by region (#146), and the client reads each patch's size from
its belief. The cue is drawn so it shows, and the ping on an untouched surface reads its look.

#### Settled for 3b.3a
1. **The content's values,** as suggested while settling, each moved clear of a band's edge
   at acuity 4 (more than a quarter of a band, 0.0625, from 0.25, 0.5 and 0.75):

   | | Hardness | Roughness | Coarseness | Slipperiness |
   |---|---|---|---|---|
   | appearance `earth` | 1.0 | 0.6 | 0.65 | 0.15 |
   | appearance `grey_stone` | 6.0 | 0.6 | 0.35 | 0.15 |
   | material `soil` | 0.5 | 0.6 | 0.65 | 0.15 |
   | material `rock` | 6.0 | 0.6 | 0.35 | 0.15 |
   | material `chalk` | 1.0 | 0.4 | 0.1 | 0.35 |

   Chalk looks like rock and feels soft, smoother, finer and a little slicker.
2. **The probe reads every axis,** by the middle of its bands: hardness as "soft", "firm" or
   "hard" (below 0.3, below 0.55, else, as in 3b.2); roughness "smooth" or "rough",
   coarseness "fine" or "coarse", slipperiness "grippy" or "slick", by whether the middle is
   below or above 0.5, and left out when it is exactly 0.5 (bands blurred across the middle).
   A touched patch reads "felt soft, smooth, fine, grippy"; an untouched surface reads its
   look, "looks hard, rough, fine, grippy". THROWAWAY until 3b.3b, when perception sends
   readings.
3. **One acuity per sense,** for every property it reads (0130-3 point 3).
4. **#146's fallback stays nearby** (owner, 2026-12-29): a part's first contact is compared with the
   nearest patch of any part in the contact's region and its neighbours, and with none beyond.
   The ground underfoot is always felt first, under the body, so in play the fallback always
   finds it. *Risk:* a creature spawned in the air (warning sign: a first wall contact with
   nothing nearby; accepted, it stands out, as a first patch does).
   Both of `judge`'s searches look only nearby, the same part's nearest too: a part whose
   patches all lie beyond the neighbouring regions has met nothing near, and is compared with
   any part's nearest patch nearby (`patches.tests.rs`).
5. **3b.2's R8 changes:** with texture, the chalk no longer feels like the soil (finer and
   smoother), so both the chalk and the rock stand out against the floor. 3b.3b's expectation
   makes the chalk stand out for the right reason.

#### Public API the tests assume

##### `game_sim`
| Item | Shape |
|---|---|
| `materials::Fraction` | `Copy`, `Debug`, `PartialEq`, `PartialOrd`. A value from 0 to 1, both allowed: `new(f64) -> Result<Fraction, FractionError>`, refusing NaN, infinities and values outside; `value(self) -> f64` |
| `materials::FractionError` | `NotFinite` or `OutOfRange`, with `Display` and `Error` |
| `materials::Substance` | `Copy`, `Debug`, `PartialEq`; public fields `hardness: Hardness` and `roughness`, `coarseness`, `slipperiness`, each a `Fraction`: what a thing is made like, named for no sense, since other senses will make out these properties too (owner, 2026-12-29; plain data, each type holds its range). Only what a material always is; what the surroundings change, such as wetness, stays out |
| `Material`, `MaterialEntry` | `hardness` becomes public field `substance: Substance` |
| `Appearance` | Gains public field `substance: Substance`, apparent: it can differ from the material's own |
| `Hardness::fraction` | Returns a `Fraction`, so every property is banded from one type (owner) |
| `Physique` | Gains public field `sight: SenseAbility` |
| `World::sight_of(&self, EntityId) -> Option<SenseAbility>` | The creature's effective sight, as `touch_of` |
| Walking | A move whose body would overlap solid slides: its heading with the part into the wall taken out, at the speed that part leaves. The contact stays pressed. Head-on, or where the slide is refused too, the body stays |

##### `form`
| Item | Shape |
|---|---|
| `Feature::Roughness(Bands)`, `Feature::Coarseness(Bands)`, `Feature::Slipperiness(Bands)` | Each a texture axis, as the bands a sense placed it in, 0 smooth, fine or grippy to 1 rough, coarse or slick |

##### `senses`
| Item | Shape |
|---|---|
| `Touch` | Each contact's features are hardness, roughness, coarseness and slipperiness, in that order, at the observer's touch acuity |
| `Sight` | Each palette entry is the appearance's colour, apparent hardness, roughness, coarseness and slipperiness, in that order, the last four at the observer's sight acuity; nothing made out is still the empty entry |

##### `perception`
`Patches` keeps each patch under the terrain region it lies in (`form::RegionIndex`) and
searches only the contact's region and its neighbours (#146). Behaviour is unchanged
otherwise.

##### `game` and the content
- `materials.json5`: each appearance and each material gives
  `substance: { hardness, roughness, coarseness, slipperiness }`, a material's in place of its
  `hardness`. Values as settled point 1.
- `room.json5`: the `character` gains `sight: { acuity }`, 4, read as touch's is (the
  reader's `SenseFile` becomes `SenseAbilityFile`, after what it holds).
- `each_invalid_value_is_refused_with_its_file` gains a texture value outside 0 to 1, an
  appearance's hardness outside 0 to 10, and a sight acuity of 0; a missing value is refused
  as a missing field is today, a parse error naming it (`each_missing_value_is_refused_by_name`).

##### `bevy-client`
| Item | Shape |
|---|---|
| `worded(features: &[KnownFeature]) -> String` | One wording for whatever is known (owner, 2026-12-29): "felt …" by touch, "looks …" by sight, each axis worded as settled point 2; "nothing made out" with none. THROWAWAY until 3b.3b |
| `reading(pinged: Pinged, at: WorldPosition, patches: &Patches, look: &[Feature]) -> String` | A surface: its nearest patch, else `look` as known by sight, each `worded`; a creature: "a creature" |
| `Patches::nearest` | Looks as far as each patch's own `location.precision`, not a constant of its own (#146) |
| `Looks` | A region's palette and the palette entry of each triangle of its mesh, in the mesh's order: `of(volume: &SampledVolume) -> Looks` and `at(&self, triangle: usize) -> &[Feature]`, empty past the end. The ping reads the triangle it hit |
| The cue | Casts and takes no shadow, so it shows as a glow: half buried in the solid it marks, its shadow was the black disc seen on the floor. Unlit, as before. Checked by eye |

#### Requirements and acceptance criteria
Test names in brackets.

##### R10: Fractions (`game-sim/tests/materials.rs`)
- 0 and 1 are fractions, and what is given comes back; NaN, infinities and values outside are
  refused. [`a_fraction_lies_from_nought_to_one`, `a_value_outside_is_not_a_fraction`]
- A material holds its substance and an appearance its apparent substance, as given.
  [`materials_and_appearances_hold_their_substance`]

##### R11: Sight has an acuity (`game-sim/tests/world.rs`)
- A creature's effective sight is the acuity it was spawned with; an unknown id has none.
  [`a_creature_sees_with_its_acuity`]

##### R12: The body slides along a wall (`game-sim/tests/world.rs`, `touch.rs`)
- Walking at a wall at 45° slides along it: the body moves along the wall at about cos 45° of
  walking speed, and never nearer than its radius. [`walking_at_an_angle_slides_along_a_wall`]
- Walking straight at a wall stops at it. [`walking_straight_at_a_wall_stops`]
- While sliding, the body stays pressed against the wall: each tick's contacts have a pressed
  point on it. [`a_sliding_body_stays_pressed`]
- In a corner, where the slide is refused too, the body stays.
  [`in_a_corner_the_body_stays`]
- In the room, walking north-west from the start meets the west wall and slides north along
  it: spec 0006's `a_wall_stops_the_character_without_sliding` (`apps/game/tests/walk.rs`)
  becomes `a_wall_slides_the_character_along_it`.
- The replayed walk sets off diagonally at walking speed, then slides along its wall at
  cos 45° of the pace: spec 0006's `the_rooms_walk_is_seen_going_diagonally_and_stopping_at_walls`
  (`apps/sundered-sight/tests/walk.rs`) becomes
  `the_rooms_walk_is_seen_going_diagonally_and_sliding_along_walls`.
- Slice 2's walking tests still pass: steps climbed, drops refused.
- Every test `Physique` gains a sight acuity, and every test material and appearance its
  texture; tests that check colour or hardness alone (`host`'s, 3b.2's R4) look at that
  feature only.

##### R13: Touch feels texture (`senses/tests/touch.rs`)
- A contact reports hardness, roughness, coarseness and slipperiness, each banded at the
  observer's touch acuity. [`touch_reports_texture`]
- Near an edge, a texture axis is blurred as hardness is. [`texture_near_an_edge_is_blurred`]
- 3b.2's R4 tests keep checking hardness, now the first of four features.

##### R14: Sight sees the apparent values (`senses/tests/sight_of_terrain.rs`)
- A region's palette entry is the appearance's colour, apparent hardness and texture, banded
  at the observer's sight acuity. [`sight_reports_the_apparent_values`]
- Rock and chalk still share one entry, with grey stone's apparent values, not chalk's true
  ones. [`rock_and_chalk_are_seen_alike`, changed]
- Sight never reports a material's true value where it differs from its appearance's: chalk
  looks hard. [`chalk_looks_hard`]
- `sight_reports_only_colour` becomes `sight_reports_only_what_appears`: colour, and the four
  banded properties, never solidity or identity.

##### R15: Patches by region (`perception/tests/touch.rs`)
- 3b.2's R6 tests pass unchanged.
- A patch in a neighbouring region is found as near: a contact 0.3 m across a region's edge
  from a patch felt the same changes nothing. [`a_patch_across_a_region_edge_is_near`]

##### R16: In the room (`apps/game/tests/play.rs`, `content.rs`)
- `the_chalk_feels_like_the_floor_and_the_rock_stands_out` becomes
  `the_chalk_and_the_rock_both_stand_out_against_the_floor` (settled point 5).
- Walking into the north wall at an angle, starting at the chalk, slides along it and adds
  patches on the wall as it goes, the chalk's felt soft and the rock's hard.
  [`sliding_along_the_north_wall_feels_it`]
- The content loads with the settled values: chalk's appearance is grey stone's, with
  apparent hardness 6. [`the_content_gives_texture`]

##### R17: The client words every axis (`bevy-client/tests/patches.rs`, `terrain_mesh.rs`)
- Each axis is worded by the middle of its bands, and left out at exactly 0.5.
  [`the_reading_words_every_axis`]
- A ping on a touched surface reads what was felt; on an untouched one, its look.
  [`a_ping_reads_what_it_hit`, changed]
- The nearest patch is looked for as far as its own precision.
  [`a_patch_is_found_as_far_as_its_size`]
- A region's looks give each triangle's palette entry, and nothing past the end.
  [`looks_follow_the_mesh`]

#### Done when
The tests of every headless crate and the client pass, clippy is clean, and in
`cargo run -p sundered-sight` walking diagonally into the north wall slides along it, the cue
glows where the chalk and the rock stand out, and Q reads "felt soft, smooth, fine, grippy" on
the chalk and "looks hard, rough, fine, grippy" on stone not yet touched.

### 3b.3b Touch teaches
Its public API and requirements are added at its start, from settled points 6 and 7, and
these (owner, 2026-12-29), which 3b.3b's own settled point 1 splits among 3b.3b, 3b.3c and
3b.3d:

1. **A reading says how each feature is known:** which senses made it out, and whether they
   agree. A feature two senses agree on is confirmed: looks rough and felt rough. Where they
   disagree, as chalk's hardness does, that is the surprise of 0130-5 point 6. Confirmation is
   perception's, in its readings, never the client's.
2. **Contiguity shapes the working guess, nearby.** An untouched surface of the same look,
   joined without a break to a felt patch and within a short reach of it (a couple of metres),
   takes what was felt there as its working guess: "the soft stuff, by what was felt nearby;
   could be stone". The other candidates stay, and every touch overrides. "Joined" is traced on
   the samples (neighbouring solid samples with the same palette entry), in perception, from
   the place beliefs it holds, only within the felt patch's region and its neighbours, and only
   when a patch is formed. A guess changes only when a patch is felt, never by distance alone.
   *Risks:* rock beside the chalk is guessed soft up to the reach past the seam (accepted: the
   eyes can't see the seam either); tracing stalls a surprise (warning sign: a hitch on a
   new patch).
3. **The player names a kind with Shift+Q** (#149, brought forward). Shift+Q on a surface
   names the kind it is believed to be: an unnamed kind gets the name, and from then on readings
   and the pointer use it ("Chalk"; elsewhere "looks like Chalk"). A name is a label only; it
   conveys nothing of what a kind can do (#149). The first prompt is minimal, a line of text
   typed and confirmed; a fuller knowledge view is #154. *Risks:* 3b.3b outgrows one sitting
   (warning sign: past about 1,500 lines; then naming splits off as 3b.3c); text entry grows a
   UI before it is designed (then capture it, and keep the line).
4. **The pattern draws the working guess:** a surface is drawn by its guess's substance,
   through the shader's texture axes and the bumps' shape (0130-5 point 10), so a touched patch
   and its contiguous stretch look as they were felt.

#### Settled at 3b.3b's start (owner, 2026-12-30)
1. **3b.3 splits again, in three** (owner): 3b.3 as settled came to about 3,000 lines, and the
   surface-axes shader isn't on main (#147 closed as a spike).
   - **3b.3b, touch teaches** (`feature/touch-teaches`): settled points 1 and 2 above, and
     0130-5 points 1 to 9: kinds, the background, expectation, surprise, learning, the
     working guess with contiguity, and readings, which the probe lays out.
   - **3b.3c, the pattern draws the guess** (`feature/draw-the-guess`): point 4 above and
     0130-5 point 10, with the shader.
   - **3b.3d, naming** (`feature/naming-kinds`): point 3 above.

   Each adds its API and requirements at its start. *Risk:* 3b.3b changes only what the probe
   says (accepted: its reading is the step's showcase).
2. **Kinds are a content table** (owner). `kinds.json5`, any pack may have one, holds kinds
   by label: each gives `name`, the character's word for it, which the player reads; an
   optional `kind_of`, a broader kind's label; and the properties it describes, each a range
   `[from, to]` in that property's own content scale (hardness 0 to 10, texture 0 to 1). One
   description serves every sense; `by_sense: { sight: {…}, touch: {…} }` gives a sense's
   ranges where they differ. A property a kind doesn't describe, colour included, matches
   anything. Labels are namespaced by pack and developer-only, as materials' are. *Risks:*
   two sources for a word once languages arrive (#148; then the word moves to languages);
   kinds without colour match any hard-looking thing (then a colour range, settled first).
3. **A debug background** (owner). `backgrounds.json5` holds elements by category, each with
   `teaches: [kind labels]`; the character gives `background: { upbringing: "debug" }` in
   `room.json5`, a core category naming one element and an optional one a list
   (`profession: ["mason"]`). A character with no `background` knows no kind. The one element is `upbringing: debug`, teaching rock, stone and earth,
   THROWAWAY until #148. An unknown category, element or kind is refused; that every core
   category is given waits for #148. *Risk:* the debug element ships as real content (guard:
   its marker).
4. **A feature fits a range when its bands overlap it,** edges not counting (owner): bands
   from *a* to *b* fit a range from *f* to *t*, both as fractions of the scale, when
   *a* < *t* and *b* > *f*. One rule for matching looks, for surprise and for agreement
   between senses. *Risk:* a coarse sense never surprises (accepted: it is honest).
5. **Readings are beliefs of their own** (owner). A patch carries its reading; each distinct
   look gets a `Look` belief, formed when first seen and changed when what it may be changes;
   each felt patch's contiguous stretch is a `Stretch` belief, its surface samples and their
   reading. Place beliefs keep their shared volume, unchanged. The client reads a surface as
   the patch that reaches it, else the stretch holding the solid sample nearest the point hit,
   else the look whose features equal the hit's palette entry; it weighs nothing. *Risks:* the
   client's order grows into knowledge rules (guard: #153); stretches pile up (warning sign:
   hundreds after a walk; then merge a region's stretches that share a guess).
6. **Confirmation is the senses a feature lists** (owner): `KnownFeature { feature, by }`, `by`
   the senses that made it out. Senses whose bands fit each other share one entry, which keeps
   the narrower bands (the first sense's on a tie), and two or more senses confirm it. Senses
   that disagree give one entry each for that property: chalk's hardness is
   two entries, by sight and by touch. *Risk:* keeping the narrower bands hides the coarser
   report (then keep both; #154 may want them).
7. **A kind in a reading is `KnownKind { id, name, apart }`** (owner): `name` is `None` for a
   kind touch taught, until 3b.3d; `apart` is what set a learned kind apart when it was
   learned, the features felt that the expected kind didn't allow, and is empty for a kind
   from the background. The client words an unnamed kind from `apart` ("the soft, smooth
   stuff"). *Risk:* a refined kind's wording changes between pings (accepted: that is
   learning).
8. **Contiguity, in detail** (owner): the reach is 2 m from the patch; "joined" is the six face
   neighbours with the same palette entry; a stretch holds surface samples only, solid samples
   with an open face neighbour, about 200 a stretch. Every new patch on a surface with a
   look forms its stretch, and a later stretch takes its samples from earlier ones, so a
   sample is in one stretch at most and the last patch felt near it guesses. *Risk:* a wall's
   outside corner breaks a stretch (warning sign: chalk reading "stone" round a corner; then
   26 neighbours).
9. **The rules between those,** drafted for review:
   - **Matching a look:** a kind is a candidate for a look when every banded feature of the
     look fits the kind's ranges for sight. Of the candidates, a kind broader than another
     candidate is dropped, so stone is the candidate and rock its broader kind.
   - **The look's guess** is fixed when it is first matched: its one candidate, or none when
     it has several or none. A kind learned later joins its others and never becomes its
     guess (0130-5 point 8).
   - **A reading's broader kind** is the nearest kind broader than every candidate, its
     guess included; none where they share none.
   - **Expectation and surprise:** a contact's look is the palette entry of the believed
     place's solid sample nearest the contact, within one sample spacing. Where that look has
     a guess, the new patch stands out when a felt feature doesn't fit the guess's ranges for
     touch; that is a surprise. Where it has none, or the place isn't believed, 3b.2's rule
     stays (0130-5 point 6).
   - **Learning:** a surprise teaches an unnamed kind whose sight ranges are the look's bands
     and whose touch ranges are the bands felt, unless a kind among the look's others already
     fits what was felt, which is then the patch's kind and nothing is added. The new kind
     goes under the guess's broader kind, or, where it has none, an unnamed broader kind is
     formed over both (0130-5 point 7).
   - **A patch's reading:** its features are what was felt and the look there, folded as
     point 6 says, in property order (colour, hardness, roughness, coarseness, slipperiness)
     and within a property by sense, sight before touch; its guess, by touch, is the kind among the look's candidates and others
     whose ranges for touch fit what was felt, the guess first, then the others in the order
     they were learned; none if none fits.
   - **A stretch's reading:** the look's, with the guess of the patch that formed it, by
     touch and nearby; the look's guess, if it differs, joins its others.

10. **What is learned reaches what was believed before** (owner, 2026-12-30): when a kind is
    learned, every look, patch and stretch is read again from what it rests on (its look,
    and what was felt), so a rock patch felt before the chalk could be the soft stuff too.
    Whether a patch stood out stays as it was. The same holds when 3b.3d names a kind: the
    name reaches every reading of it, wherever it was met. *Risk:* a burst of changed
    readings on each surprise (accepted: surprises are rare; 0130-5's premortem).

11. **The probe words the most specific kind** (owner, 2026-12-30): the guess and what else
    it could be, never the broader kind, which waits for a view of what is known (#154);
    perception still sends it. A guess "feels like" its kind where touch says so here, and
    "looks like" it by sight or by what was felt nearby; how it is known in more detail
    waits for wording to be addressed (#153). What each sense made out is left out after a
    guess, the belief leading, and waits for that view too; with no guess it is all there is
    to say, so it stays (owner, 2026-12-31). *Risk:* the player can't tell a guess by sight
    from one by what was felt nearby (then word "nearby" again).
12. **The ping asserts the guess** (owner, 2026-12-31; Decision 0130-7): never "could be";
    an unnamed kind under a named broader kind is worded by it ("feels like soft, smooth
    rock"), and with no kind to group it under the ping describes ("feels soft and smooth",
    "looks hard, rough, fine and grippy"), never "stuff". How much of a look to word is to be
    revisited (owner, 2026-12-31; #153): every axis is worded for now. *Risk:* no doubt shows
    anywhere until #154 (0130-7's premortem).

#### Public API the tests assume

##### `form`
| Item | Shape |
|---|---|
| `Property` | `Copy`, `Debug`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`: `Hardness`, `Roughness`, `Coarseness`, `Slipperiness`, the banded properties a range can describe |
| `Bands::fits(self, from: f64, to: f64) -> bool` | Settled point 4, the range as fractions of the scale |

##### `view`
| Item | Shape |
|---|---|
| `KnownFeature` | `by: SenseKind` becomes `by: Vec<SenseKind>`, the senses that made it out (settled point 6); no longer `Copy` |
| `KindId` | As `BeliefId`: perception's own number for a kind, stable while it is held |
| `KnownKind` | Public fields `id: KindId`, `name: Option<String>`, `apart: Vec<Feature>` (settled point 7) |
| `Guess` | Public fields `kind: KnownKind`, `by: SenseKind`, `nearby: bool`: what it is taken to be, the sense that says so, and whether by what was felt nearby |
| `Reading` | Public fields `broader: Option<KnownKind>`, `guess: Option<Guess>`, `others: Vec<KnownKind>`, `features: Vec<KnownFeature>` |
| `BeliefContent::Patch` | `features` becomes `reading: Reading`; `stood_out` is the surprise where the look has a guess |
| `BeliefContent::Look` | Public fields `features: Vec<Feature>`, the look as sight made it out, and `reading: Reading` |
| `BeliefContent::Stretch` | Public fields `samples: Arc<[WorldPosition]>`, its surface samples, shared as a place's volume is, since every belief is cloned each frame; and `reading: Reading` |

##### `perception`
| Item | Shape |
|---|---|
| `Range` | `Copy`, `Debug`, `PartialEq`: `new(from: f64, to: f64) -> Option<Range>`, fractions of the scale with 0 ≤ `from` < `to` ≤ 1; `from(self)`, `to(self)` |
| `TaughtKind` | Plain data, public fields `label: String`, `name: String`, `kind_of: Option<String>`, `ranges: Vec<(Property, Range)>` for every sense, `by_sense: Vec<(SenseKind, Property, Range)>` |
| `Knowledge::new(kinds: Vec<TaughtKind>) -> Result<Knowledge, KnowledgeError>` | What a character knows at the start. Labels serve only to link `kind_of`, and are not kept. `Default` knows no kind |
| `KnowledgeError` | `DuplicateLabel(String)`, `UnknownBroader { kind, broader }`, `Cycle(String)`, with `Display` and `Error` |
| `Perception::knowing(knowledge: Knowledge) -> Perception` | A character who knows those kinds and believes nothing yet; `new()` knows no kind |
| `Perception::believe` | A place's palette entries not yet matched form `Look` beliefs; a contact forms a patch as settled point 9 says, learns from a surprise, and forms its stretch |

##### `host`
`PlaySession::new(world, character, knowledge: Knowledge)`: its character perceives knowing
`knowledge`. `Look` and `Stretch` beliefs are sent as patches are: never moved, changed when
their reading changes.

##### `game` and the content
- `kinds.json5` and `backgrounds.json5`, as settled points 2 and 3; `room.json5`'s character
  gains `background`. Content:

  | Kind | Name | Kind of | Ranges |
  |---|---|---|---|
  | `rock` | rock | | hardness 2.5 to 10 |
  | `stone` | stone | `rock` | hardness 5 to 10, roughness 0.25 to 1 (0.5 to 1 until Decision 0130-8) |
  | `earth` | earth | | hardness 0 to 2.5, coarseness 0.5 to 1 |

  Rock describes hardness, or it would fit every look and leave earth's with two candidates.
  Grey stone looks like stone and earth like earth; rock feels like stone and soil like earth;
  chalk feels like neither, outside stone's hardness and roughness.
- `ContentParts` gains `knowledge: Knowledge`, the kinds the character's background teaches,
  each once however many elements teach it.
- Refused, naming the file: a kind's range outside its scale or not rising, an unknown
  property, a `kind_of` naming no kind, a background naming an unknown category, element or
  kind, and a missing `name` or `teaches`.

##### `bevy-client`
| Item | Shape |
|---|---|
| `worded(reading: &Reading) -> String` | Replaces 3b.3a's (settled points 11 and 12): a named guess "{how} {name}", `how` "feels like" by touch here, else "looks like"; an unnamed guess under a named broader kind "{how} {words of apart, by commas} {broader}"; an unnamed guess under none, its apart words, "{feels or looks} {words}"; no guess, what was made out, "{verb} {words}" for each run of features made out by the same senses, the verb "looks", "feels" or "looks and feels", runs joined by commas; words joined by commas and a last "and"; colour unworded; others never worded; nothing at all, "nothing made out" |
| `reading(pinged, at, known: &Known, look: &[Feature]) -> String` | A surface by settled point 5's order; a creature as before |
| `Known` | Replaces `Patches`: the patches, looks and stretches sent, by belief id; `apply(&Update)`. Not THROWAWAY; #153 watches it |

#### Requirements and acceptance criteria
Test names in brackets.

##### R18: Ranges and knowledge (`form/tests/bands.rs`, `perception/tests/knowledge.rs`)
- Bands fit a range they overlap, not one they only touch at an edge.
  [`bands_fit_a_range_they_overlap`]
- A range lies within 0 to 1 and rises. [`a_range_rises_within_the_scale`]
- Knowledge refuses a label twice, a broader kind it doesn't hold, and a kind that is its own
  broader kind, however far round. [`knowledge_refuses_what_cannot_be_known`]

##### R19: Content teaches kinds (`apps/game/tests/content.rs`)
- The content loads rock, stone under rock, and earth, from the debug upbringing.
  [`the_background_teaches_kinds`]
- A kind taught by two elements is known once. [`a_kind_taught_twice_is_known_once`]
- A room with no background knows no kind. [`a_room_without_a_background_knows_nothing`]
- `each_invalid_value_is_refused_with_its_file` gains settled point 3's refusals and the
  game's: a range outside its scale or falling, an unknown property, an unknown `kind_of`,
  category, element or kind.

##### R20: A look is matched once (`perception/tests/kinds.rs`)
- A place first seen forms one `Look` belief for each look in it, nothing made out excepted,
  and a second place with the same look forms none. [`each_look_is_matched_once`]
- A look whose features fit stone reads: broader rock, guess stone by sight, no others, its
  features by sight. [`a_look_reads_as_the_kind_it_fits`]
- A look that fits no kind has no guess and no broader kind.
  [`a_look_that_fits_nothing_has_no_guess`]
- A look that fits two kinds neither broader than the other has no guess, and both as
  others; one broader than the other is dropped. [`a_look_that_fits_two_kinds_has_no_guess`]

##### R21: Surprise (`perception/tests/kinds.rs`)
- Touching a look whose guess fits what is felt stands out against nothing: a patch of rock
  beside soil doesn't stand out. [`what_feels_as_expected_does_not_stand_out`]
- Felt outside the guess's ranges, it stands out. [`what_feels_unexpected_stands_out`]
- Where the look has no guess, or no place is believed there, 3b.2's rule stands: R6's tests
  pass. [`without_a_guess_patches_stand_out_as_before`]

##### R22: A surprise teaches a kind (`perception/tests/kinds.rs`)
- After a surprise on stone's look, the look reads guess stone, others an unnamed kind apart
  by soft and smooth, broader rock; the `Look` belief changes, once.
  [`a_surprise_teaches_an_unnamed_kind`]
- Where the guess has no broader kind, an unnamed one is formed over both.
  [`a_surprise_without_a_broader_kind_forms_one`]
- A second surprise felt the same adds no kind. [`a_kind_already_learned_is_not_learned_again`]
- A patch felt before a kind is learned could be that kind too, and still stood out as it
  did (settled point 10). [`an_older_patch_learns_what_it_could_be`]

##### R23: A patch's reading (`perception/tests/kinds.rs`)
- A patch of chalk reads: guess the learned kind by touch, broader rock, others stone;
  hardness two entries, looks hard and feels soft; a property both senses place alike one
  entry by both. [`a_patch_reads_what_was_felt_and_seen`]
- A patch of rock reads guess stone by touch, its features confirmed where the bands fit.
  [`a_patch_felt_as_expected_is_confirmed`]
- Senses that agree keep the narrower bands. [`agreeing_senses_keep_the_narrower_bands`]

##### R24: Contiguity (`perception/tests/contiguity.rs`)
- A patch forms a stretch of the surface samples with its look, joined to it and within 2 m;
  its reading's guess is the patch's, by touch and nearby, with the look's guess among the
  others. [`a_patch_guesses_the_surface_joined_to_it`]
- A sample of another look, one cut off by a sample of another look or by open air, and one
  past 2 m are left out. [`a_stretch_stops_at_a_break_and_at_its_reach`]
- A stretch crosses into the next region, holding a sample both regions carry once.
  [`a_stretch_reaches_into_the_next_region`]
- A later patch takes its stretch's samples from an earlier stretch, which changes.
  [`the_last_patch_felt_guesses`]
- A stretch formed before a kind is learned could be that kind too (settled point 10).
  [`an_older_stretch_learns_what_it_could_be`]
- Nothing changes a stretch but a new patch: walking away changes no reading.
  [`a_guess_changes_only_when_a_patch_is_felt`]

##### R25: The session sends readings (`host/tests/touch.rs`)
- Looks and stretches are added, and changed when their reading changes, as patches are.
  [`the_session_sends_looks_and_stretches`]
- Every test session is made knowing nothing, unless it tests what is known.

##### R26: In the room (`apps/game/tests/play.rs`)
- `the_chalk_and_the_rock_both_stand_out_against_the_floor` becomes
  `only_the_chalk_stands_out`: walking into the rock and the floor surprises nothing.
- After touching the chalk, the grey stone look reads stone by sight, could be the learned
  kind; the chalk's patch reads the learned kind by touch; rock 1 m past the seam reads the
  learned kind by what was felt nearby; rock 4 m off reads stone.
  [`touching_the_chalk_leaves_the_stone_in_doubt`]

##### R27: The client lays readings out (`bevy-client/tests/patches.rs`)
- Each part of a reading is worded as the API says, and left out when empty.
  [`a_reading_is_worded_in_parts`]
- Each axis is worded by the middle of its bands, as in 3b.3a.
  [`each_axis_is_worded_by_its_middle`]
- What is known follows updates. [`what_is_known_follows_updates`]
- A ping reads the patch that reaches it, else its stretch, else its look.
  [`a_ping_reads_what_it_hit`, changed]

#### Done when
The tests of every headless crate and the client pass, clippy is clean, and in
`cargo run -p sundered-sight`, after walking into the chalk, Q reads on the chalk "feels like
soft, smooth rock", on the rock beside it "looks like soft, smooth rock", and on the far walls
"looks like stone".

### 3b.3c The pattern draws the guess
3b.3b's point 4 of 2026-12-29 and 0130-5 point 10: a surface is drawn by its guess's substance,
through the shader's texture axes and the bumps' shape. The shader is taken from the closed
spike's branch `chore/surface-axes-spike` (`4bd20dd`: `surface_axes.wesl`, with the exact noise
gradient, the cubic fade and the pcg3d hash), never merged; once it is on main, that branch is
deleted (owner). Colour stays what sight reports (0130-1 point 1): only the pattern changes.

This session builds no Bevy: the shader and its material are compiled by CI's `bevy` job and
checked by eye by the owner, in the room and in an example made for it.

#### Settled at 3b.3c's start (owner, 2026-12-31)
1. **Perception sends what a surface is taken to be like:** `Reading.substance`, one banded
   feature per property. A look's is the look as sight made it out, so untouched stone is
   drawn as it looks; a patch's is what was felt there; a stretch's is what was felt at the
   patch that formed it, which is its guess (3b.3b settled point 2). The client maps each
   band's middle to a shader input and decides nothing. *Risk:* `substance` and `features`
   say the same for a look (accepted: one is what was made out, the other what the thing is
   taken to be, and they part where the guess is by touch).
2. **Each face's four values ride in the mesh's two UV channels:** `UV_0` is roughness and
   coarseness, `UV_1` slipperiness and hardness, carried to the fragment shader by Bevy's
   own vertex shader. The terrain has no textures, so they are free. *Risk:* a texture that
   needs UVs (revisit: #163).
3. **Drawn values are refreshed in place:** the client keeps each quad's centre beside its
   palette entry, and when a reading changes it rewrites only the UV buffers of the regions
   it touches: a patch's region and those within its reach, the regions of a stretch's
   samples before and after, and every region holding a look, but only when the look's
   substance changes (owner, 2026-12-31): read again when a kind is learned, it is drawn as
   before; magic swapping a substance one day would change it. A place's mesh is built only when
   the place changes. `Known` indexes stretch samples by region. *Risk:* a refresh misses a
   region (warning sign: a guessed stretch drawn hard up to a region's edge).
4. **Hardness shapes the relief:** soft is the spike's smooth noise with its peaks flattened,
   slumped; hard is ridged noise, folded about its middle, with sharp creases; hardness
   between blends them, and roughness sets the strength as before. Both have exact gradients.
   A kept example, `surface_pattern`, draws soft, firm and hard by smooth and rough with the
   terrain's own material, to tune by eye. *Risks:* ridges shimmer at a distance (guard: fade
   them by `fwidth`, as the spike fades grain); soft and smooth shows little (then a loss of
   sheen, or #150); rounded relief reads as wet (then tune against wetness later).
5. **Drafted for review:**
   - A property `substance` lacks is drawn at the middle of its scale, 0.5.
   - The shader is embedded in the binary (`embedded_asset!`), since the client has no assets
     folder and releases package none.
   - The pattern is anchored in world space, as the terrain's meshes are, so it runs on
     across region edges; the spike's wetness and porosity stay out (0130-4 point 4).
   - The example takes the spike's place; the spike's own example isn't brought over.

#### Public API the tests assume

##### `view`
| Item | Shape |
|---|---|
| `Reading` | Gains public field `substance: Vec<Feature>`: what it is taken to be like, one banded feature per property, as settled point 1 says |

##### `perception`
Each reading's `substance` is as settled point 1 says, and is read again with the rest when a
kind is learned (3b.3b settled point 10).

##### `bevy-client`
| Item | Shape |
|---|---|
| `terrain_mesh(volume)` | Also carries `UV_0` and `UV_1`, each face's look as sight made it out, by settled point 2 |
| `Looks` | Also holds each quad's centre: `centre(&self, quad: usize) -> Option<WorldPosition>` |
| `Known::apply(&mut self, update: &Update) -> Touched` | As before, and says what the change touches |
| `Touched` | `Nothing`, `Regions(BTreeSet<RegionIndex>)` (a patch's or a stretch's, settled point 3) or `Look(Vec<Feature>)` (every region holding that look: one new, gone, or whose substance changed) |
| `Known::substance_at(&self, at: WorldPosition, look: &[Feature]) -> &[Feature]` | The substance of the reading `at` would read, in the ping's order; `look` itself with nothing held |
| `pattern(looks: &Looks, known: &Known) -> Pattern` | Each quad's four values from the substance at its centre, as the two UV buffers, four vertices a quad: `Pattern { uv_0: Vec<[f32; 2]>, uv_1: Vec<[f32; 2]> }` |
| `TerrainPattern` | The terrain's material extension (`ExtendedMaterial<StandardMaterial, TerrainPattern>`), its fragment shader the spike's with hardness added; public fields `bump_frequency` and `grain_contrast`, for the example to tune |
| Example `surface_pattern` | Soft, firm and hard by smooth and rough, each a patch of terrain drawn with `TerrainPattern`. Kept, compiled by CI |

#### Requirements and acceptance criteria
Test names in brackets.

##### R28: Readings say what a surface is taken to be like (`perception/tests/kinds.rs`, `contiguity.rs`)
- A look's substance is its banded features as sight made them out, without its colour.
  [`a_looks_substance_is_as_it_looks`]
- A patch's is what was felt; a stretch's, what was felt at its patch.
  [`a_patch_and_its_stretch_are_taken_to_be_as_felt`]
- Learning a kind changes no substance. [`learning_a_kind_changes_no_substance`]

##### R29: The mesh carries each face's look (`bevy-client/tests/terrain_mesh.rs`)
- Every vertex of a face carries, in `UV_0` and `UV_1`, the middles of its look's roughness,
  coarseness, slipperiness and hardness bands; a property the look lacks is 0.5.
  [`a_mesh_carries_each_faces_look`]
- A region's looks give each quad's centre. [`looks_give_each_quads_centre`]

##### R30: Faces are drawn by their guess (`bevy-client/tests/pattern.rs`)
- A quad is drawn by the substance of the patch reaching its centre, else of a stretch with a
  sample within a spacing, else of its look. [`each_face_is_drawn_by_what_it_is_taken_to_be`]
- A patch's change touches its region and those within its reach; a stretch's, the regions of
  its samples before and after; a look's, every region holding it; a presence's or a place's,
  nothing. [`a_change_says_what_it_touches`]
- A look read again but taken to be the same touches nothing; one whose substance changes
  touches every region holding it. [`a_look_touches_faces_only_when_its_substance_changes`]

##### R31: The pattern, by eye (owner; CI compiles it)
- In `surface_pattern`: soft reads rounded and slumped, hard crisp, firm between; rough shows
  more relief than smooth; coarse speckles; slick shines. No shimmer when the camera backs off.
- In the room: the chalk you touched, and the rock guessed from it nearby, are drawn smoother
  and softer than the stone around them; their colour is unchanged; the stone past the stretch
  is drawn as before.

#### Done when
The tests of every headless crate and the client pass, clippy is clean, CI's `bevy` job builds
the client and the example, and the owner has seen R31 in `cargo run -p sundered-sight` and in
`cargo run -p bevy-client --example surface_pattern`. The spike's branch is then deleted, once
its shader is on main.

### After the owner's play of 3b.3c (2026-12-31)
Decision 0130-8 gives chalk its own look, `white_stone` (`#ecebe4`, apparent texture as chalk
is, apparent hardness 6), and takes the reach out of contiguity: a stretch is all of its look
joined to its patch within the patch's region and its neighbours, and one left with no
samples is removed. The ping words a look's lightness ("looks like white stone"). Stone's
roughness widens to 0.25 to 1, so the chalk, smooth as it looks, fits stone at first sight;
touched, only its hardness sets it apart: "feels like soft rock". These
change 3b.3a settled point 1's values for chalk's appearance, 3b.3b settled points 2 and 8,
R14's `rock_and_chalk_are_seen_alike` for the room (the senses' own fixtures keep testing
that a shared appearance is seen alike), R24's reach and R26's expectations: the soft guess
lies within the chalk.

### After the frame drops of 3b.3c (2026-12-31)
Tracing stretches cost up to 69 ms a tick in a dev build. Decision 0130-9 drops them: a look is
taken to be what it was last felt as, everywhere it is seen (by touch, felt elsewhere), and like
what was felt there; a new patch on it is judged against that guess. `BeliefContent::Stretch`
goes and `Guess::nearby` becomes `Guess::elsewhere`. The requirements change so:

- **R24** becomes *A touch teaches the whole look* (`perception/tests/touched_looks.rs`, which
  replaces `contiguity.rs`):
  - A patch taken to be a kind makes it the look's guess, by touch, felt elsewhere; the kind
    the look was taken for before is among its others; the look's features stay as seen.
    [`a_touch_takes_the_whole_look_as_felt`]
  - A patch felt as the look expected does so too. [`a_touch_that_confirms_takes_the_look_as_felt`]
  - Other looks keep their guess by sight. [`other_looks_keep_their_guess_by_sight`]
  - The last patch felt on a look decides it. [`the_look_is_taken_as_last_felt`]
  - A new patch is judged against the look's guess as it stands: the chalk touched again
    surprises nothing. [`a_look_expects_what_it_was_felt_as`]
  - Nothing changes a look but a new patch. [`a_guess_changes_only_when_a_patch_is_felt`]
- **R22:** a surprise's look reads the learned kind, by touch, felt elsewhere, and could be the
  kind it was taken for. [`a_surprise_teaches_an_unnamed_kind`,
  `a_surprise_without_a_broader_kind_forms_one`]; a second touch of the same stuff doesn't stand
  out. [`a_kind_already_learned_is_not_learned_again`]
- **R25:** the session sends looks, changed when their reading changes.
  [`the_session_sends_looks_and_their_changes`]
- **R26:** after touching the chalk, the white stone look reads the learned kind, by touch, felt
  elsewhere, and could be stone; the grey stone look still reads stone.
  [`touching_the_chalk_teaches_its_look_and_no_more`]
- **R27:** a ping reads the patch that reaches it, else its look. [`a_ping_reads_what_it_hit`]
- **R28:** a look's substance is as it looks until a patch on it is felt, then as that patch
  was felt; a patch's is what was felt there. [`a_looks_substance_is_as_it_looks`,
  `a_look_is_taken_to_be_as_last_felt`]
- **R30:** a quad is drawn by the patch reaching its centre, else its look; a patch's change
  touches its region and those within its reach, a look's every region holding it.
  [`each_face_is_drawn_by_what_it_is_taken_to_be`, `a_change_says_what_it_touches`]

### After the owner's second play of 3b.3c (2026-12-31)
Decision 0130-10: every surface is drawn as it looks, and a touch never redraws; a look's guess
stays sight's, and what touch found on it is told beside it, on a line of its own:
"looks like white stone" then "felt soft and smooth". `Reading` becomes `{ broader, guess,
felt, others, features }`, `guess` and `felt` each an `Option<KnownKind>`; `Guess` and
`Reading.substance` go. 3b.3c's step is now *the pattern draws the look*. The requirements
change so:

- **R22:** after a surprise, the look still reads stone by sight, and felt the learned kind;
  a second touch of the same stuff learns nothing new and doesn't stand out.
  [`a_surprise_teaches_an_unnamed_kind`, `a_surprise_without_a_broader_kind_forms_one`,
  `a_kind_already_learned_is_not_learned_again`]
- **R23:** a patch reads its look's guess, and felt the kind what was felt fits.
  [`a_patch_reads_what_was_felt_and_seen`, `a_patch_felt_as_expected_is_confirmed`]
- **R24** becomes *A touch tells the whole look* (`perception/tests/touched_looks.rs`): a patch
  taken to be a kind makes it what its look was felt as, its guess staying sight's
  [`a_touch_tells_the_whole_look`, `a_touch_that_confirms_tells_the_look`]; other looks are
  felt as nothing [`other_looks_are_felt_as_nothing`]; the last patch decides
  [`the_look_is_felt_as_last_felt`]; expectation and stability as before
  [`a_look_expects_what_it_was_felt_as`, `a_guess_changes_only_when_a_patch_is_felt`].
- **R25:** the floor's look is sent felt as ground; after the wall, the rock's look felt as the
  kind it taught. [`the_session_sends_looks_and_their_changes`]
- **R26:** after touching the chalk, the white stone look reads stone by sight and felt the
  learned kind; the chalk's patch the same; the grey look felt as nothing.
  [`touching_the_chalk_teaches_its_look_and_no_more`]
- **R27:** the ping words what is seen, then on a new line what was felt: a named kind "felt
  like stone", an unnamed one by what set it apart, "felt soft and smooth".
  [`a_reading_is_worded_in_parts`, `a_ping_reads_what_it_hit`]
- **R19:** a look's guess is the kind itself. [`the_background_teaches_kinds`]
- **R28** goes: nothing reads a substance.
- **R29:** the mesh carries each face's look in its UVs, as before; quads' centres go
  [`looks_give_each_quads_centre` is dropped].
- **R30** becomes *Faces are drawn by their look*: each quad's values are the middles of its
  look's bands, 0.5 where it has none, which R29's test already checks
  [`a_mesh_carries_each_faces_look`]; `bevy-client/tests/pattern.rs`, `Touched` and the
  pattern's public API go.
- **R31:** in the room, the chalk is drawn smoother and paler than the rock by its look alone,
  and nothing is redrawn when it is touched.

### After choosing what the ping tells (2026-12-31)
Decision 0130-11: what a belief is first made out by decides it, and a later sense is told only
when it differs. `Reading` becomes `{ broader, guess, found, others, features }`, `guess` and
`found` each an `Option<Guess>` (`Guess { kind, by }`). The requirements change so:

- **R22 to R26:** what the last note calls `felt` is `found`, by touch; each guess carries its
  sense, sight for a look and the patches on it.
- **R23** adds: a patch with no look to read it against is guessed by its own sense, as the one
  known kind whose ranges for that sense fit what it made out; in the room, touch where nothing
  was seen. [`a_patch_with_no_look_is_guessed_by_its_own_sense`]
- **R27:** the ping's first line is the guess, by its sense ("looks like stone", "feels like
  stone"); a second line, in the past, only for a `found` of another kind ("felt soft and
  smooth", "looked like stone"); nothing for one that agrees.
  [`a_reading_is_worded_in_parts`, `a_later_sense_is_told_only_when_it_differs`]

### After the owner's third look at the ping (2026-12-31)
Decision 0130-12: where no later sense disputes the guess, the ping is the kind's name alone:
"stone", "earth", "white stone". Where one found another kind, both are told, each with its
verb: "looks like white stone", then "felt soft and smooth". R27 changes so
[`a_reading_is_worded_in_parts`, `a_later_sense_is_told_only_when_it_differs`,
`a_looks_lightness_is_worded`]. Naming, 3b.3d, is deferred to #149: slice 3b ends with 3b.3c.

### After the owner's look at colour (2026-12-31)
Decision 0130-13: the ping names a look's colour from OKLab ("light grey stone", "white stone",
"brown earth"), its words in English adjective order ("soft, smooth white rock"). Perception
takes each sense from its observation, naming none itself (owner, the same day): a guess and
what was found carry the sense they came by. R27 changes so [`a_looks_colour_is_worded`, and the
expected strings of `a_reading_is_worded_in_parts` and `a_later_sense_is_told_only_when_it_differs`];
R23 adds [`each_reading_keeps_the_sense_that_made_it_out`].

### 3b.3d Naming
Deferred to #149 (Decision 0130-12).

3b.3b's point 3 of 2026-12-29 (#149): Shift+Q names the kind a surface is believed to be. Its API and
requirements are added at its start.

Also in scope, to be settled at its start (owner, 2026-12-30): **being told what something
is.** Being told or reading that a particular thing is a kind ("that cliff is chalk") is a
third way of knowing, beside sight and touch: its reading is the kind, "by what you were
told", shown as plain "Chalk", until touching it disagrees, which is a surprise as any other.
A name, however learned, reaches every reading of its kind (3b.3b settled point 10). First
question then: where being told comes from before there are people or texts to tell it.

## Throwaway, by step
- **3b.1 PR 2:** sight's mapping from appearance label to the stand-in `Look`, until PR 3.
- **3b.3a:** the client's `worded`, its wording of bands, and its taking a palette as known by sight, until 3b.3b's readings.
- **3b.3b:** the debug background element in `backgrounds.json5`, until #148.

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
