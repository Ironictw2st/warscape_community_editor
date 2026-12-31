# Three Kingdoms' environments and weather pick

## Environment files

The release has 56 `.environment` files: 52 in `weather/`, 2 in `script/` (a cutscene's and a test scene's) and 2 in `ui/`. They are
XML like Attila's, with a root `<environment_file>` and lowercase blocks of their own (`wce_weather::environment_sections_3k`):
`tone_mapping` (brightness, burn, auto exposure and its targets), `bloom`, `post_processing` (colour grading look-up tables
`lut_texture_file` / `_2`), `fog` (3K's battle fog: density, haziness, heights, colour), `legacy_fog`, `sunsky`, the
`environment_prefab` (the sky), and `lighting` with the ambient cube and `ambient_fudge_factor`. A colour is a child element with `r`,
`g`, `b` (and `a`) attributes. The Inspector shows and edits them all; `environment_corpus` reads the 56 files and writes them back
unchanged.

### Versions

Every block has a `serialise_version`, and its attributes follow it. The release has more than one version of seven blocks; the others
have one version each, with the same attributes in every file:

| Block | Versions (files) | What differs |
|---|---|---|
| `environment_file` | 10 (1), 11 (1), 12 (54) | `time_of_day` from 12 |
| `lighting` | 5 (1), 6 (1), 7 (54) | `dynamic_light_scale` from 6, `ambient_fudge_factor` from 7 |
| `post_processing` | 3 (1), 4 (55) | `sharpening_strength_TAA` from 4 |
| `fog` | 3 (1), 6 (55) | the fade of the clear distances, `shadow_strength`, `blur_strength` and `blur_offset` in 6 |
| `tone_mapping` | 1 (2), 4 (54) | `enabled` in 1 only (one of its two files has it); the six settings of the auto exposure in 4 |
| `sun_mesh` | 1 (5), 2 (51) | `sun_brightness_factor` in 2 |
| `depth_of_field` | 2 (1), 3 (55) | nothing: the same attributes |

The Inspector offers an attribute that a block lacks only where the block's version has it (`version_has`, checked by
`environment_corpus`). ASSUMPTION: the game reads no attribute of another version (from the files; its reader is not traced).

### What the game does with them

From RenderDoc captures of the game (a battle under `evening_04`): the ambient light is the file's six colours (pow 2.2) whatever
`use_custom_ambient_cube_colours` says; the auto exposure is off whatever the file says; the fog's density is the file's squared, its
height density twice the square.

**Depth of field.** The blur's shaders take four distances: the ends of the sharp band (`dof_focal_depth_near`, `_far`) and where the
blur is full (`dof_focal_depth_near_max`, `_far_max`). The files hold them beside the distance, the width and the falloffs they come
from. The executable has the rule its own editor goes by (fn 0x1277320, on a change of a property): near and far are `dof_focal_depth`
minus and plus half of `dof_focal_width`; `near_max` is near minus `dof_focal_falloff_near`, `far_max` far plus
`dof_focal_falloff_far`, a falloff counted as 0.001 at least. 48 of the 52 weather files have the rule's values for zeros; the other
four have everything in focus (3.4e30) and are the only ones with blur sizes (`dof_kernel_size_*`) above 0: no weather file of the
release blurs anything. ASSUMPTION: a loaded file's four distances are taken as they are (they are read from it like the others, and
the four files' do not follow the rule), so an edit of the distance alone would not move the blur: the Weather tool's focus pick writes
all five.

The viewport draws a file, edited or not, with this game's renderer ([three_kingdoms_renderer.md](../re/three_kingdoms_renderer.md)).

### Edits outside the Inspector

- The sun's disc and Ctrl+L, the wind's arrow and the focus pick write `lighting`, `weather` and `depth_of_field` (`Setting`,
  `XmlFileDocument::set_setting`).
- **Mix** makes the new file out of the two files' texts (`three_kingdoms::mixed`), not out of what the viewport reads of them: the
  nearer file with every number both have mixed, the sun's azimuth and the wind's direction the short way round. The nearer file's own
  stay: its switches, texts and sky, whole numbers (counts and sizes), the fog's `is_3d`, the cloud layers, and what the other file
  lacks. The preview reads the mixed file.
- **Preview without** takes parts out of the file as it is read (`three_kingdoms::without`): `fog@enabled` off,
  `cloud_shadow_uv_scale` 0, both look-up tables `default` (which changes no colour by more than 1 in 255).

`environment_edit_check` checks these over the 56 files.

## The weather pick (asset variation database version 3)

A battle takes its environment from `warscape_asset_variation_db/warscape_asset_variation_db.bin`, version 3 of the format: the entry
`environment` of the namespace `battle` (41 variations), and of a map's own namespace for four maps. `variation_rules::matches` asks the
`battle` entry through rpfm_lib (`matches_in`); a version 1 database, which has no namespaces, is asked by the key alone.

The Tile tool's weather chips, the Unit tool's weather list and the Weather tool's battle conditions use it. The five seasons are
Attila's four and the harvest (`ha`). The Weather database window reads a version 3 database and does not edit it.

## Weather definitions

`weather/weather_definitions.xml` has 22 definitions with Attila's attributes and `audio` (`Battle_Weather_Rain_Heavy`,
`Campaign_Weather_Dry_Gusty` and so on; the reader, fn 0x12170b0, takes it when it is there). The Weather definitions panel shows the
column for a file whose definitions have it (`definitions::columns`). `wind_vegetation_multiplier` goes to 1.5 and is not cut to a
range when it is read. `<weather definition_name>` names a definition in the environment files and in the 50 `.environment_group` files
of the campaign's lighting (six environments in each); renaming a definition rewrites both.
