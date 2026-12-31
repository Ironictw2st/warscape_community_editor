//! A whole Three Kingdoms environment file (`<environment_file>`) worked on at once, by the Inspector's settings (`SECTIONS_3K`): the mix
//! of two files, and a file with parts taken out for the preview. Both make a file, so what is saved and what the viewport shows are the
//! same thing, read by the same reader.

use wce_formats::env_value::{EnvValue, ValueKind, format_value, parse_value};
use wce_formats::xml_doc::XmlDoc;

use crate::environment_sections::{Field, Kind, elements_named, field_attrs, number};
use crate::environment_sections_3k::SECTIONS_3K;

/// Whether a file is a Three Kingdoms environment: its settings are `SECTIONS_3K`'s, not Attila's.
pub fn is_environment(xml: &XmlDoc) -> bool {
    xml.roots().first().is_some_and(|&r| xml.elements()[r].name == "environment_file")
}

/// Whether a mix takes a setting between the two files. Not the counts and sizes (whole numbers), the fog's kind (0 or 1) and the cloud
/// layers, which stay the nearer file's as in a mix of the other games' files.
fn mixes(f: &Field) -> bool {
    matches!(f.kind, Kind::Number | Kind::Trio(_) | Kind::ColourAttrs(_))
        && (f.elem, f.attr) != ("fog", "is_3d")
        && !f.elem.split('/').next().is_some_and(|block| block.ends_with("_cloud_plane_mesh"))
}

/// The number of an attribute, as the file writes it.
fn number_at(xml: &XmlDoc, elem: usize, attr: &str) -> Option<EnvValue> {
    xml.get(elem, attr).map(|text| parse_value(&text)).filter(|v| matches!(v.kind, ValueKind::Int | ValueKind::Float))
}

/// The mix of two files (`t` 0: `a`, 1: `b`): the nearer one with every number that both have mixed, the sun's azimuth and the wind's
/// direction along the shorter arc. What only one of them has (another version of a block) is the nearer file's.
///
/// # Errors
///
/// Not two Three Kingdoms environments.
pub fn mixed(a: &XmlDoc, b: &XmlDoc, t: f32) -> Result<XmlDoc, String> {
    if !is_environment(a) || !is_environment(b) {
        return Err("only two Three Kingdoms environments mix".to_owned());
    }

    let near_a = t < 0.5;
    let mut out = if near_a { a.clone() } else { b.clone() };
    let t = f64::from(t);
    for f in SECTIONS_3K.iter().flat_map(|s| s.fields).filter(|f| mixes(f)) {
        let first = |xml: &XmlDoc| elements_named(xml, f.elem).first().copied();
        let (Some(in_a), Some(in_b)) = (first(a), first(b)) else { continue };
        let elem = if near_a { in_a } else { in_b };
        for attr in field_attrs(f) {
            let (Some(x), Some(y)) = (number_at(a, in_a, &attr), number_at(b, in_b, &attr)) else { continue };
            let have = if near_a { &x } else { &y };
            let (x, y) = (f64::from(x.f[0]), f64::from(y.f[0]));
            let arc = matches!(f.attr, "sun_direction_azimuth" | "wind_dir_degrees");
            let span = if arc { (y - x + 180.0).rem_euclid(360.0) - 180.0 } else { y - x };

            // From the nearer file's value: at its end the mix is that value to the last bit.
            let want = if near_a { x + span * t } else { y - span * (1.0 - t) } as f32;
            if want != have.f[0]
                && let Some(at) = out.find_attr(elem, &attr)
            {
                let text = format_value(&number(want, have.kind == ValueKind::Int, have.style));
                out.set_attr_raw(elem, at, text.into_bytes());
            }
        }
    }

    Ok(out)
}

/// The parts of a file a preview leaves out (`without`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Without {
    pub fog: bool,

    /// The clouds' shadow on the ground.
    pub clouds: bool,

    /// The colour look-up tables: `default` changes no colour.
    pub grading: bool,
}

/// The file without some of its parts, for the preview.
pub fn without(xml: &XmlDoc, parts: Without) -> XmlDoc {
    let mut out = xml.clone();
    for (on, elem, attr, value) in [
        (parts.fog, "fog", "enabled", "false"),
        (parts.clouds, "lighting", "cloud_shadow_uv_scale", "0"),
        (parts.grading, "post_processing", "lut_texture_file", "default"),
        (parts.grading, "post_processing", "lut_texture_file_2", "default"),
    ] {
        if on
            && let Some(&elem) = elements_named(xml, elem).first()
            && let Some(at) = xml.find_attr(elem, attr)
        {
            out.set_attr_raw(elem, at, value.into());
        }
    }

    out
}

/// Whether a file's depth of field blurs anything: one of its blur sizes is above 0 (four of the 52 weather files, with everything in
/// focus).
pub fn blurs(xml: &XmlDoc) -> bool {
    elements_named(xml, "depth_of_field").first().is_some_and(|&elem| {
        ["dof_kernel_size_foreground", "dof_kernel_size_background"]
            .iter()
            .any(|attr| number_at(xml, elem, attr).is_some_and(|v| v.f[0] > 0.0))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "<environment_file serialise_version='12' environment_prefab='a.bmd' time_of_day='12.000000'>\n\
        <lighting serialise_version='7' sun_direction_azimuth='350.000000' sun_colour_scale='80000.000000' cloud_shadow_uv_scale='2.000000'>\n\
        <sun_colour r='1.000000' g='0.500000' b='0.000000'/>\n</lighting>\n\
        <fog serialise_version='3' enabled='true' density='0.100000' is_3d='1.000000'>\n<colour r='0.000000' g='0.000000' b='0.000000'/>\n</fog>\n\
        <post_processing serialise_version='4' lut_texture_file='blue1' lut_texture_file_2='eve2' contrast_r='1.000000'/>\n\
        <near_cloud_plane_mesh cloud_density='1.000000'/>\n\
        <ssao serialise_version='1' number_of_steps='5'/>\n\
        </environment_file>\n";
    const B: &str = "<environment_file serialise_version='12' environment_prefab='b.bmd' time_of_day='12.000000'>\n\
        <lighting serialise_version='7' sun_direction_azimuth='10.000000' sun_colour_scale='40000.000000' cloud_shadow_uv_scale='4.000000'>\n\
        <sun_colour r='0.000000' g='0.500000' b='1.000000'/>\n</lighting>\n\
        <fog serialise_version='6' enabled='false' density='0.300000' is_3d='0.000000' blur_strength='10.000000'>\n<colour r='1.000000' g='0.000000' b='0.000000'/>\n</fog>\n\
        <post_processing serialise_version='4' lut_texture_file='rain' lut_texture_file_2='rain' contrast_r='1.200000'/>\n\
        <near_cloud_plane_mesh cloud_density='9.000000'/>\n\
        <ssao serialise_version='1' number_of_steps='9'/>\n\
        </environment_file>\n";

    fn doc(text: &str) -> XmlDoc {
        XmlDoc::parse(text.as_bytes().to_vec()).expect("parses")
    }

    fn mix(a: &str, b: &str, t: f32) -> String {
        String::from_utf8(mixed(&doc(a), &doc(b), t).expect("mixed").save()).expect("text")
    }

    #[test]
    fn a_mix_takes_every_number_between_and_the_rest_from_the_nearer_file() {
        // With itself, and at either end: the file, byte for byte.
        assert_eq!(mix(A, A, 0.3), A);
        assert_eq!(mix(A, B, 0.0), A);
        assert_eq!(mix(A, B, 1.0), B);

        // The sun goes the short way round; the switch, the texts, the fog's kind, the count and the clouds are A's; the setting that A's
        // fog is too old for is left out.
        let quarter = A
            .replace("azimuth='350.000000'", "azimuth='355.000000'")
            .replace("colour_scale='80000.000000'", "colour_scale='70000.000000'")
            .replace("uv_scale='2.000000'", "uv_scale='2.500000'")
            .replace("<sun_colour r='1.000000' g='0.500000' b='0.000000'/>", "<sun_colour r='0.750000' g='0.500000' b='0.250000'/>")
            .replace("density='0.100000'", "density='0.150000'")
            .replace("<colour r='0.000000'", "<colour r='0.250000'")
            .replace("contrast_r='1.000000'", "contrast_r='1.050000'");
        assert_eq!(mix(A, B, 0.25), quarter);

        // From the middle on, B is the nearer.
        let half = mix(A, B, 0.5);
        assert!(half.contains("b.bmd") && half.contains("azimuth='0.000000'") && half.contains("blur_strength='10.000000'"), "{half}");

        assert!(mixed(&doc("<SCENE/>"), &doc(B), 0.5).is_err());
    }

    #[test]
    fn a_preview_leaves_parts_of_the_file_out() {
        let shown = |parts| String::from_utf8(without(&doc(A), parts).save()).expect("text");
        assert_eq!(shown(Without::default()), A);
        assert_eq!(shown(Without { fog: true, ..Default::default() }), A.replace("enabled='true'", "enabled='false'"));
        assert_eq!(shown(Without { clouds: true, ..Default::default() }), A.replace("uv_scale='2.000000'", "uv_scale='0'"));
        assert_eq!(
            shown(Without { grading: true, ..Default::default() }),
            A.replace("'blue1'", "'default'").replace("'eve2'", "'default'")
        );
    }
}
