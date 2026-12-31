//! The Inspector's sections for Three Kingdoms' environment files: `<environment_file serialise_version='12'>` with lowercase blocks
//! (`lighting`, `post_processing`, `fog`, `tone_mapping`, `sunsky`, ...), each colour a child element with `r`, `g`, `b` (and `a`)
//! attributes. Every element and attribute of the release's 56 `.environment` files (52 of them in `weather/`) is listed here
//! (docs/formats/environment_three_kingdoms.md). What a setting does is read from its name and Attila's counterpart: 3K's engine is not
//! traced yet.

use std::ops::RangeInclusive;

use crate::environment_sections::{Field, Kind, Section};

const fn f(elem: &'static str, attr: &'static str, label: &'static str, kind: Kind, tip: &'static str) -> Field {
    Field { elem, attr, label, kind, tip }
}

/// A colour child element (`<sun_colour r='' g='' b=''/>`): `attr` is empty, the channels are the attributes.
const RGB: Kind = Kind::ColourAttrs(&["r", "g", "b"]);
const RGBA: Kind = Kind::ColourAttrs(&["r", "g", "b", "a"]);
const RGB_SHORT: Kind = Kind::Trio(["_r", "_g", "_b"]);
const RGB_LONG: Kind = Kind::Trio(["_red", "_green", "_blue"]);
const N: Kind = Kind::Number;
const B: Kind = Kind::Bool;
const I: Kind = Kind::Int;
const T: Kind = Kind::Text;

const DOF_TIP: &str = "Distance in focus. The blur itself goes by dof_focal_depth_near, _far, _near_max and _far_max: Pick focus (Weather \
                       scene) writes this one and those four from the width and the falloffs, an edit here only this one.";

/// A colour of a block, by its child element.
const fn colour(path: &'static str, label: &'static str, tip: &'static str) -> Field {
    f(path, "", label, RGB, tip)
}

/// The sections of a cloud layer (`near_cloud_plane_mesh` or `far_cloud_plane_mesh`).
macro_rules! cloud_layer {
    ($title:literal, $e:literal) => {
        Section {
            title: $title,
            each_element: false,
            fields: &[
                f($e, "cloudset", "cloudset", T, "The set of cloud sprites this layer draws from."),
                f($e, "seed", "seed", I, "Seed of the layer's random cloud placement."),
                f($e, "cloud_density", "cloud_density", N, "How many clouds the layer holds."),
                f($e, "cloud_velocity", "cloud_velocity", N, "How fast the layer drifts across the sky."),
                f($e, "cloud_rotation", "cloud_rotation", N, "How much the clouds are turned."),
                f($e, "height_scale", "height_scale", N, "Scales the height of the cloud layer."),
                f($e, "cloud_height_variation", "cloud_height_variation", N, "How much the height of the clouds varies."),
                f($e, "flatten_factor", "flatten_factor", N, "How flat the layer is."),
                f($e, "grid_size", "grid_size", I, "Resolution of the layer's mesh, in cells along a side."),
                f($e, "horizon_alpha_start", "horizon_alpha_start", N, "Where the clouds start to fade out towards the horizon."),
                f($e, "horizon_alpha_end", "horizon_alpha_end", N, "Where the clouds have faded out completely at the horizon."),
                colour(concat!($e, "/sun_reflected_colour"), "sun_reflected_colour", "Colour of the sunlight the clouds reflect."),
                colour(concat!($e, "/sun_transmitted_colour"), "sun_transmitted_colour", "Colour of the sunlight that shines through the clouds."),
                f($e, "sun_transmit_falloff", "sun_transmit_falloff", N, "How fast the light shining through fades away from the sun."),
                colour(concat!($e, "/cloud_shadow_colour"), "cloud_shadow_colour", "Colour of the shaded side of the clouds."),
                f($e, "cloud_shadow_falloff", "cloud_shadow_falloff", N, "How fast the shading of the clouds fades."),
                f($e, "cloud_shadow_gradient", "cloud_shadow_gradient", N, "How the shading of the clouds grades from light to dark."),
            ],
        }
    };
}

pub static SECTIONS_3K: &[Section] = &[
    Section {
        title: "Environment",
        each_element: false,
        fields: &[
            f(
                "environment_file",
                "environment_prefab",
                "environment_prefab",
                T,
                "The prefab (.bmd) with the sky and its scene objects, like prefabs\\3k_sky_blue_1.bmd.",
            ),
            f(
                "environment_file",
                "post_processes",
                "post_processes",
                T,
                "Material of a full-screen effect over the battle (battle_rain / battle_snow), or empty.",
            ),
            f("environment_file", "time_of_day", "time_of_day", N, "Hour of the day (12 in every release file)."),
            f(
                "terrain_environment_data",
                "battle_size",
                "battle_size",
                I,
                "Size of the battle this environment is meant for (32 or 64 in the release files).",
            ),
            f("audio", "environment", "audio environment", T, "The audio environment the battle uses (empty or `empire`)."),
        ],
    },
    Section {
        title: "Sun",
        each_element: false,
        fields: &[
            f("lighting", "sun_direction_azimuth", "azimuth (\u{b0})", N, "Where the sun is, in degrees turned around the vertical axis."),
            f(
                "lighting",
                "sun_direction_elevation",
                "elevation (\u{b0})",
                N,
                "Height of the sun above the horizon in degrees: 0 on the horizon, 90 straight overhead.",
            ),
            colour("lighting/sun_colour", "sun_colour", "Colour of the direct sunlight."),
            f(
                "lighting",
                "sun_colour_scale",
                "sun_colour_scale",
                N,
                "Brightness of the sunlight (10 000 to 102 000 in the release files: physical units, not Attila's 1 to 5).",
            ),
            f("lighting", "dynamic_light_scale", "dynamic_light_scale", N, "Scale of the dynamic lights (torches, fires, effects)."),
            f("sun_mesh", "sun_texture", "sun_texture", T, "Texture of the visible sun (or moon) disc."),
            f("sun_mesh", "sun_scale", "sun_scale", N, "Size of the visible sun disc."),
            f("sun_mesh", "sun_flare", "sun_flare", N, "Strength of the sun's lens flare."),
            f("sun_mesh", "sun_brightness_factor", "sun_brightness_factor", N, "Brightness of the visible sun disc."),
        ],
    },
    Section {
        title: "Ambient light",
        each_element: false,
        fields: &[
            f(
                "lighting",
                "use_custom_ambient_cube_colours",
                "custom ambient cube",
                B,
                "Off in every release file but one (ui_vfx); the six ambient cube colours below are the ambient light either way.",
            ),
            f(
                "lighting",
                "auto_gen_cubemap_set",
                "auto_gen_cubemap_set",
                B,
                "Whether the engine makes the environment's cube maps itself (on in every release file).",
            ),
            f("lighting", "ambient_scale", "ambient_scale", N, "Overall strength of the ambient light."),
            f("lighting", "ambient_fudge_factor", "ambient_fudge_factor", N, "A further multiplier of the ambient light."),
            f("lighting", "ambient_cube_hdr_scaler", "ambient_cube_hdr_scaler", N, "Multiplier of the ambient cube colours."),
            colour("lighting/ambient_cube_top", "top", "Ambient light reaching surfaces that face up."),
            colour("lighting/ambient_cube_bottom", "bottom", "Ambient light reaching surfaces that face down."),
            colour("lighting/ambient_cube_left", "left", "Ambient light reaching surfaces that face left."),
            colour("lighting/ambient_cube_right", "right", "Ambient light reaching surfaces that face right."),
            colour("lighting/ambient_cube_front", "front", "Ambient light reaching surfaces that face front."),
            colour("lighting/ambient_cube_back", "back", "Ambient light reaching surfaces that face back."),
        ],
    },
    Section {
        title: "Sky",
        each_element: false,
        fields: &[
            f(
                "lighting",
                "sky_colour_scale",
                "sky light scale",
                N,
                "Brightness of the sky's light (lighting block; the sunsky block has its own sky_colour_scale).",
            ),
            f(
                "sunsky",
                "render_skydome",
                "render_skydome",
                B,
                "Whether the generated sky dome is drawn (off in every release file: the prefab's sky is).",
            ),
            colour("sunsky/sky_colour", "sky_colour", "Colour of the sky overhead."),
            f("sunsky", "sky_colour_scale", "sky_colour_scale", N, "Brightness of sky_colour."),
            colour("sunsky/horizon_colour", "horizon_colour", "Colour of the sky at the horizon on the sun's side."),
            f("sunsky", "horizon_colour_scale", "horizon_colour_scale", N, "Brightness of horizon_colour."),
            colour("sunsky/horizon_opposite_colour", "horizon_opposite_colour", "Colour of the sky at the horizon away from the sun."),
            f("sunsky", "horizon_opposite_colour_scale", "horizon_opposite_colour_scale", N, "Brightness of horizon_opposite_colour."),
            f("sunsky", "horizon_decay", "horizon_decay", N, "How fast the horizon colours give way to the sky colour going up."),
            colour("sunsky/circumsolar_colour", "circumsolar_colour", "Colour of the glow around the sun."),
            f("sunsky", "circumsolar_colour_scale", "circumsolar_colour_scale", N, "Brightness of the glow around the sun."),
            f("sunsky", "circumsolar_decay", "circumsolar_decay", N, "How fast the glow fades away from the sun."),
            colour("sunsky/backscatter_colour", "backscatter_colour", "Colour of the glow opposite the sun."),
            f("sunsky", "backscatter_colour_scale", "backscatter_colour_scale", N, "Brightness of the glow opposite the sun."),
            f("sunsky", "backscatter_decay", "backscatter_decay", N, "How fast that glow fades."),
        ],
    },
    Section {
        title: "Cloud shadows",
        each_element: false,
        fields: &[
            f("lighting", "cloud_shadow_texture", "cloud_shadow_texture", T, "Texture of the clouds' shadows on the ground."),
            f("lighting", "cloud_shadow_uv_scale", "cloud_shadow_uv_scale", N, "Size of the shadow texture on the ground."),
            f("lighting", "cloud_shadow_scroll_speed", "cloud_shadow_scroll_speed", N, "How fast the shadows drift."),
            f("lighting", "cloud_shadow_lerp", "cloud_shadow_lerp", N, "How dark the shadows are: 0 none."),
        ],
    },
    Section {
        title: "Water",
        each_element: false,
        fields: &[
            colour("lighting/deep_water_colour", "deep_water_colour", "Colour of deep water."),
            colour("lighting/shallow_water_colour", "shallow_water_colour", "Colour of shallow water."),
            f("lighting", "sea_bed_light_scatter", "sea_bed_light_scatter", RGB_LONG, "How much light the sea bed scatters, per channel."),
            f(
                "lighting",
                "refraction_light_scatter",
                "refraction_light_scatter",
                N,
                "How much light scatters in the refraction through the water.",
            ),
        ],
    },
    Section {
        title: "Fog",
        each_element: false,
        fields: &[
            f("fog", "enabled", "enabled", B, "Whether the fog is drawn."),
            colour("fog/colour", "colour", "Colour of the fog."),
            f("fog", "density", "density", N, "How thick the fog is with distance."),
            f("fog", "haziness", "haziness", N, "How hazy the air is."),
            f("fog", "clear_distance", "clear_distance", N, "Distance from the camera within which there is no fog."),
            f("fog", "clear_distance_fade_out", "clear_distance_fade_out", N, "Distance over which the fog fades in past clear_distance."),
            f("fog", "height_bottom", "height_bottom", N, "Height where the height fog is thickest."),
            f("fog", "height_top", "height_top", N, "Height above which there is no height fog."),
            f("fog", "height_density", "height_density", N, "How thick the height fog is."),
            f("fog", "height_fog_clear_distance", "height_fog_clear_distance", N, "Distance within which there is no height fog."),
            f(
                "fog",
                "terrain_relative_height_fog",
                "terrain_relative_height_fog",
                B,
                "On: the fog's heights follow the ground instead of the sea level.",
            ),
            f("fog", "is_3d", "is_3d", N, "1: the volumetric fog; 0: the flat one."),
            f("fog", "noise", "noise", N, "How patchy the fog is."),
            f("fog", "shadow_strength", "shadow_strength", N, "How much the sun's shadows darken the fog."),
            f("fog", "blur_strength", "blur_strength", N, "How much the fog blurs what is behind it."),
            f("fog", "blur_offset", "blur_offset", N, "Where that blur starts."),
        ],
    },
    Section {
        title: "Legacy fog",
        each_element: false,
        fields: &[
            f("legacy_fog/volume_fog_colour", "", "volume_fog_colour", RGBA, "Colour of the older fog model (red, green, blue, alpha)."),
            f(
                "legacy_fog",
                "fog_distance_start",
                "fog_distance_start",
                N,
                "The older fog model's start distance (0 in every release file).",
            ),
            f("legacy_fog", "fog_distance_strength", "fog_distance_strength", N, "The older fog model's strength."),
            f("legacy_fog", "fog_distance_scale", "fog_distance_scale", N, "The older fog model's distance scale."),
            f("legacy_fog", "fog_height_top", "fog_height_top", N, "The older fog model's top height."),
            f("legacy_fog", "fog_height_strength", "fog_height_strength", N, "The older fog model's height strength."),
            f("legacy_fog", "fog_clear_distance", "fog_clear_distance", N, "The older fog model's clear distance."),
            f("legacy_fog", "fog_colour_blend", "fog_colour_blend", N, "The older fog model's colour blend."),
            f("legacy_fog", "fog_precipitation_intensity", "fog_precipitation_intensity", N, "How much the rain or snow thickens the fog."),
            f(
                "legacy_fog",
                "fog_precipitation_distance_modifier",
                "fog_precipitation_distance_modifier",
                N,
                "How much the rain or snow shortens the fog's distances.",
            ),
            f(
                "legacy_fog",
                "terrain_relative_height_fog",
                "terrain_relative_height_fog",
                B,
                "The older fog model's heights follow the ground.",
            ),
        ],
    },
    Section {
        title: "Tone mapping and bloom",
        each_element: false,
        fields: &[
            f("tone_mapping", "enabled", "enabled", B, "Whether the tone mapping is applied (only version 1 of the block has it)."),
            f("tone_mapping", "brightness", "brightness", N, "Brightness of the image."),
            f("tone_mapping", "burn", "burn", N, "How much the brightest parts burn out."),
            f("tone_mapping", "auto_exposure", "auto_exposure", B, "On: the exposure follows the scene's brightness."),
            f("tone_mapping", "target_exposure", "target_exposure", N, "The exposure the tone mapping aims at (in stops)."),
            f("tone_mapping", "adaptation_speed_up", "adaptation_speed_up", N, "How fast the exposure rises when the scene darkens."),
            f("tone_mapping", "adaptation_speed_down", "adaptation_speed_down", N, "How fast the exposure falls when the scene brightens."),
            f("tone_mapping", "max_relative_correction", "max_relative_correction", N, "The most the auto exposure corrects."),
            f("tone_mapping", "sensitivity", "sensitivity", N, "Sensitivity of the auto exposure."),
            f("bloom", "bloom_threshold", "bloom_threshold", N, "Brightness above which light blooms."),
            f("bloom", "bloom_strength", "bloom_strength", N, "Strength of the bloom."),
        ],
    },
    Section {
        title: "Colour grading",
        each_element: false,
        fields: &[
            f(
                "post_processing",
                "lut_texture_file",
                "lut_texture_file",
                T,
                "The colour look-up table (a name under the game's lut/ folder, like blue1).",
            ),
            f(
                "post_processing",
                "lut_texture_file_2",
                "lut_texture_file_2",
                T,
                "The second look-up table (another one than the first in 10 of the release's 52 weather files).",
            ),
            colour("post_processing/overlay", "overlay", "Colour multiplied over the image (white: none)."),
            f("post_processing", "brightness", "brightness", RGB_SHORT, "Brightness per channel (1: unchanged)."),
            f("post_processing", "contrast", "contrast", RGB_SHORT, "Contrast per channel (1: unchanged)."),
            f("post_processing", "saturation", "saturation", RGB_SHORT, "Saturation per channel (1: unchanged)."),
            f("post_processing", "hue", "hue", N, "Hue shift."),
            f("post_processing", "sharpening_strength", "sharpening_strength", N, "Strength of the sharpening filter."),
            f(
                "post_processing",
                "sharpening_strength_TAA",
                "sharpening_strength_TAA",
                N,
                "Strength of the sharpening with temporal anti-aliasing.",
            ),
        ],
    },
    Section {
        title: "Depth of field",
        each_element: false,
        fields: &[
            f("depth_of_field", "dof_focal_depth", "dof_focal_depth", N, DOF_TIP),
            f(
                "depth_of_field",
                "dof_focal_width",
                "dof_focal_width",
                N,
                "Width of the band in focus (3.4e30 in four release files: everything in focus).",
            ),
            f("depth_of_field", "dof_focal_depth_near", "dof_focal_depth_near", N, "Near end of the focus."),
            f("depth_of_field", "dof_focal_depth_far", "dof_focal_depth_far", N, "Far end of the focus."),
            f("depth_of_field", "dof_focal_depth_near_max", "dof_focal_depth_near_max", N, "Near distance of the strongest blur."),
            f("depth_of_field", "dof_focal_depth_far_max", "dof_focal_depth_far_max", N, "Far distance of the strongest blur."),
            f("depth_of_field", "dof_focal_falloff_near", "dof_focal_falloff_near", N, "How fast the near blur grows."),
            f("depth_of_field", "dof_focal_falloff_far", "dof_focal_falloff_far", N, "How fast the far blur grows."),
            f("depth_of_field", "dof_kernel_size_foreground", "dof_kernel_size_foreground", N, "Blur size in front of the focus."),
            f(
                "depth_of_field",
                "dof_kernel_size_foreground_coc",
                "dof_kernel_size_foreground_coc",
                N,
                "Circle of confusion size in front of the focus.",
            ),
            f("depth_of_field", "dof_kernel_size_background", "dof_kernel_size_background", N, "Blur size behind the focus."),
            f("depth_of_field", "dof_bokeh_sprite_radius", "dof_bokeh_sprite_radius", N, "Size of the bokeh sprites."),
            f("depth_of_field", "dof_bokeh_threshold", "dof_bokeh_threshold", N, "Brightness above which a pixel becomes a bokeh sprite."),
            f("depth_of_field", "dof_bokeh_hotspot_kernel_size", "dof_bokeh_hotspot_kernel_size", N, "Size of the bokeh hot spots."),
            f("depth_of_field", "dof_bokeh_intensity", "dof_bokeh_intensity", N, "Brightness of the bokeh sprites."),
            f("depth_of_field/tilt_shift_angles", "x", "tilt_shift_angle x", N, "Tilt-shift angle of the focal plane about x."),
            f("depth_of_field/tilt_shift_angles", "y", "tilt_shift_angle y", N, "Tilt-shift angle of the focal plane about y."),
        ],
    },
    Section {
        title: "Ambient occlusion",
        each_element: false,
        fields: &[
            f("ssao", "strength", "strength", N, "Strength of the screen-space ambient occlusion."),
            f("ssao", "minimum_strength", "minimum_strength", N, "The least occlusion applied."),
            f("ssao", "radius", "radius", N, "Radius of the occlusion."),
            f("ssao", "attenuation", "attenuation", N, "How the occlusion fades with distance."),
            f("ssao", "contrast", "contrast", N, "Contrast of the occlusion."),
            f("ssao", "angle_bias", "angle_bias", N, "Angle under which surfaces don't occlude."),
            f("ssao", "number_of_steps", "number_of_steps", I, "Samples along each direction."),
            f("ssao", "number_of_directions", "number_of_directions", I, "Directions sampled."),
            f("ssao", "blur_radius", "blur_radius", I, "Radius of the occlusion's blur."),
            f("ssao", "blur_sharpness", "blur_sharpness", N, "How sharp the blur keeps edges."),
        ],
    },
    Section {
        title: "Weather",
        each_element: false,
        fields: &[
            f(
                "weather",
                "definition_name",
                "definition_name",
                Kind::Definition,
                "The weather definition (wind, rain, snow) this environment uses.",
            ),
            f("weather", "wind_dir_random", "wind_dir_random", B, "On: the wind blows from a random direction each battle."),
            f("weather", "wind_dir_degrees", "wind_dir_degrees", N, "Wind direction in degrees, used when wind_dir_random is off."),
            f("weather", "wind_dir_variation_degrees", "wind_dir_variation_degrees", N, "How much the wind's direction varies."),
            f("weather", "snowing_intensity", "snowing_intensity", N, "How hard it snows (0 to 1)."),
            f("weather", "creep_intensity", "creep_intensity", N, "Strength of the snow or frost creeping over surfaces."),
        ],
    },
    cloud_layer!("Near clouds", "near_cloud_plane_mesh"),
    cloud_layer!("Far clouds", "far_cloud_plane_mesh"),
    Section {
        title: "Legacy HDR",
        each_element: false,
        fields: &[
            f(
                "legacy_hdr",
                "absolute_black_point",
                "absolute_black_point",
                N,
                "The older tone mapping's black point (in one release file only).",
            ),
            f("legacy_hdr", "max_black_point", "max_black_point", N, "The older tone mapping's highest black point."),
            f("legacy_hdr", "min_white_point", "min_white_point", N, "The older tone mapping's lowest white point."),
            f("legacy_hdr", "absolute_white_point", "absolute_white_point", N, "The older tone mapping's white point."),
            f("legacy_hdr", "exposure_sensitivity", "exposure_sensitivity", N, "The older tone mapping's exposure sensitivity."),
            f("legacy_hdr", "auto_exposure_speed_up", "auto_exposure_speed_up", N, "The older tone mapping's exposure speed up."),
            f("legacy_hdr", "auto_exposure_speed_down", "auto_exposure_speed_down", N, "The older tone mapping's exposure speed down."),
            f("legacy_hdr", "low_tones_bias", "low_tones_bias", RGB_LONG, "The older tone mapping's low tones bias, per channel."),
            f("legacy_hdr", "high_tones_bias", "high_tones_bias", RGB_LONG, "The older tone mapping's high tones bias, per channel."),
            f("legacy_hdr", "lock_rgb_relative_tones", "lock_rgb_relative_tones", B, "The older tone mapping's channels locked together."),
            f(
                "legacy_hdr",
                "bloom_point_above_white_point",
                "bloom_point_above_white_point",
                N,
                "The older bloom's threshold above the white point.",
            ),
            f("legacy_hdr", "bloom_strength", "bloom_strength", N, "The older bloom's strength."),
            f("legacy_hdr", "whiteout_start", "whiteout_start", N, "The older tone mapping's whiteout start."),
            f("legacy_hdr", "whiteout_end", "whiteout_end", N, "The older tone mapping's whiteout end."),
        ],
    },
];

/// Elements whose attributes no section lists are shown under "Other attributes" when they are one of these (`serialise_version` and
/// the `component_common` children are not shown).
pub const SECTION_ELEMENTS_3K: [&str; 17] = [
    "environment_file",
    "lighting",
    "post_processing",
    "fog",
    "legacy_fog",
    "depth_of_field",
    "audio",
    "bloom",
    "tone_mapping",
    "weather",
    "sun_mesh",
    "sunsky",
    "near_cloud_plane_mesh",
    "far_cloud_plane_mesh",
    "ssao",
    "terrain_environment_data",
    "legacy_hdr",
];

/// The one block a file of the current versions can lack (`weather/default.environment` does), and what adds it: as the other files write
/// it, with the values most of them have.
pub const BLOOM_3K: (&str, &str) = (
    "bloom",
    "<bloom serialise_version='1' bloom_threshold='3.000000' bloom_strength='0.100000'>\
     <component_common serialise_version='1' accumulate='true'/></bloom>",
);

/// The attributes that not every version of their block has: element, attribute, and the versions (`serialise_version`) that have it, as
/// counted over the release's files (`environment_corpus` checks it). They have `environment_file` 10 to 12, `lighting` 5 to 7,
/// `post_processing` 3 and 4, `fog` 3 and 6, `tone_mapping` 1 and 4, `sun_mesh` 1 and 2; a version between two of them gets neither's.
pub const VERSIONED_ATTRS_3K: [(&str, &str, RangeInclusive<u32>); 17] = [
    ("environment_file", "time_of_day", 12..=u32::MAX),
    ("lighting", "dynamic_light_scale", 6..=u32::MAX),
    ("lighting", "ambient_fudge_factor", 7..=u32::MAX),
    ("post_processing", "sharpening_strength_TAA", 4..=u32::MAX),
    ("fog", "clear_distance_fade_out", 6..=u32::MAX),
    ("fog", "height_fog_clear_distance", 6..=u32::MAX),
    ("fog", "shadow_strength", 6..=u32::MAX),
    ("fog", "blur_strength", 6..=u32::MAX),
    ("fog", "blur_offset", 6..=u32::MAX),
    ("tone_mapping", "enabled", 0..=1),
    ("tone_mapping", "auto_exposure", 4..=u32::MAX),
    ("tone_mapping", "target_exposure", 4..=u32::MAX),
    ("tone_mapping", "adaptation_speed_up", 4..=u32::MAX),
    ("tone_mapping", "adaptation_speed_down", 4..=u32::MAX),
    ("tone_mapping", "max_relative_correction", 4..=u32::MAX),
    ("tone_mapping", "sensitivity", 4..=u32::MAX),
    ("sun_mesh", "sun_brightness_factor", 2..=u32::MAX),
];

/// Whether a block of a version (`None`: it says none) has an attribute.
pub fn version_has(elem: &str, attr: &str, version: Option<u32>) -> bool {
    VERSIONED_ATTRS_3K.iter().find(|(e, a, _)| *e == elem && *a == attr).is_none_or(|(_, _, v)| version.is_some_and(|n| v.contains(&n)))
}
