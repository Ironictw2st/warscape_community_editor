//! The gate of the edits the Weather tool makes to Three Kingdoms' environments outside the Inspector, over every `.environment` and
//! `.environment_group` of the mounted game:
//! - a mix of a file with itself, and one at either end, changes nothing; half way between a file and the next, every number both have is
//!   the middle one as far as the text's decimals go, and everything else is the nearer file's;
//! - the sun, the wind and the focus each change their own element only, and undo brings the file back;
//! - renaming a definition changes its name in every file that has it (counted in the raw text) and nothing else, and every definition a
//!   file names is defined.
//!
//!   WCE_GAME_KEY=three_kingdoms cargo run --release -p wce_weather --example environment_edit_check -- <game folder>
//!
//! Exit code 1 on any failure.

use std::collections::BTreeMap;
use std::path::PathBuf;

use wce_editor_core::document::Document;
use wce_formats::env_value::{ValueKind, parse_value};
use wce_formats::xml_doc::XmlDoc;
use wce_weather::definitions;
use wce_weather::environment_sections::Setting;
use wce_weather::three_kingdoms::{is_environment, mixed};
use wce_weather::xml_file_document::{Source, XmlFileDocument};

/// The attributes that differ between two files of the same elements: (element's name, attribute, first's text, second's).
fn differences(a: &XmlDoc, b: &XmlDoc) -> Option<Vec<(String, String, String, String)>> {
    let mut out = vec![];
    if a.elements().len() != b.elements().len() {
        return None;
    }

    for (i, (x, y)) in a.elements().iter().zip(b.elements()).enumerate() {
        if x.name != y.name || x.attrs.len() != y.attrs.len() {
            return None;
        }

        for attr in &x.attrs {
            let (v, w) = (a.get(i, &attr.name)?, b.get(i, &attr.name)?);
            if v != w {
                out.push((a.path_of(i), attr.name.clone(), v, w));
            }
        }
    }

    Some(out)
}

/// The elements of a file by path and place among those of that path (two files name them alike whatever blocks either lacks).
fn places(xml: &XmlDoc) -> BTreeMap<(String, usize), usize> {
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    let mut out = BTreeMap::new();
    for i in 0..xml.elements().len() {
        let path = xml.path_of(i);
        let n = count.entry(path.clone()).or_default();
        out.insert((path, *n), i);
        *n += 1;
    }

    out
}

/// What is wrong with the middle of two files.
fn half_way(a: &XmlDoc, b: &XmlDoc) -> Result<usize, String> {
    let mix = mixed(a, b, 0.5)?;
    let mix = XmlDoc::parse(mix.save()).map_err(|e| e.to_string())?;
    let in_a = places(a);
    let mut numbers = 0;
    for (place, i) in places(b) {
        for attr in &b.elements()[i].attrs {
            let near = b.get(i, &attr.name).unwrap_or_default();
            let got = mix.get(i, &attr.name).unwrap_or_default();
            let far = in_a.get(&place).and_then(|&j| a.get(j, &attr.name));
            let number = |t: &str| Some(parse_value(t)).filter(|v| matches!(v.kind, ValueKind::Int | ValueKind::Float)).map(|v| v.f[0]);
            let (Some(x), Some(y), Some(z)) = (far.as_deref().and_then(number), number(&near), number(&got)) else {
                if got != near {
                    return Err(format!("{}@{}: '{near}' became '{got}'", place.0, attr.name));
                }

                continue;
            };

            // The settings that stay the nearer file's, and those that turn the short way round.
            let kept = place.0.contains("_cloud_plane_mesh")
                || matches!(attr.name.as_str(), "is_3d" | "serialise_version" | "battle_size")
                || (place.0.contains("ssao") && (attr.name.starts_with("number_of_") || attr.name == "blur_radius"));
            let turn = matches!(attr.name.as_str(), "sun_direction_azimuth" | "wind_dir_degrees");
            let (x, y, z) = (f64::from(x), f64::from(y), f64::from(z));
            let off = if kept {
                (z - y).abs()
            } else if turn {
                // As far from the one as from the other, and on the short side.
                let d = |p: f64, q: f64| ((p - q + 180.0).rem_euclid(360.0) - 180.0).abs();
                (d(z, x) - d(z, y)).abs() + (d(z, x) - 90.0).max(0.0)
            } else {
                (z - (x + y) * 0.5).abs()
            };
            if off > 1e-4_f64.max((x.abs() + y.abs()) * 1e-6) {
                return Err(format!("{}@{}: {x} and {y} gave {z}", place.0, attr.name));
            }

            numbers += usize::from(!kept && x != y);
        }
    }

    Ok(numbers)
}

/// What is wrong with the sun's, the wind's and the focus's edit of a file.
fn settings(bytes: &[u8]) -> Result<(), String> {
    let mut d = XmlFileDocument::new(Source::default(), bytes.to_vec(), PathBuf::new())?.for_game(true);
    let before = XmlDoc::parse(bytes.to_vec()).map_err(|e| e.to_string())?;
    for (setting, value, block, attr) in [
        (Setting::SunAzimuth, 123.5, "lighting", "sun_direction_azimuth"),
        (Setting::SunElevation, 12.5, "lighting", "sun_direction_elevation"),
        (Setting::WindDirection, 77.0, "weather", "wind_dir_degrees"),
        (Setting::FocusDistance, 40.0, "depth_of_field", "dof_focal_"),
    ] {
        let at = d.history().position();
        d.set_setting(setting, value)?;
        if d.setting(setting) != Some(value) || d.history().position() != at + 1 {
            return Err(format!("{setting:?}: not written in one step"));
        }

        let after = XmlDoc::parse(d.xml().save()).map_err(|e| e.to_string())?;
        let changed = differences(&before, &after).ok_or("elements or attributes came or went")?;
        if changed.is_empty() || changed.iter().any(|(p, a, _, _)| !p.contains(block) || !a.starts_with(attr)) {
            return Err(format!("{setting:?} changed {changed:?}"));
        }

        d.history_mut().undo();
        if d.xml().save() != bytes {
            return Err(format!("{setting:?}: undo did not bring the file back"));
        }
    }

    Ok(())
}

fn main() {
    let Some(game) = std::env::args().nth(1) else {
        eprintln!("usage: environment_edit_check <game folder>");
        std::process::exit(2);
    };

    let vfs = wce_vfs::Vfs::mount(&wce_vfs::Config::new(game, wce_vfs::GameProfile::from_env().clone())).expect("mount");
    let mut failures: Vec<String> = vec![];
    let mut files: Vec<(String, Vec<u8>, XmlDoc)> = vec![];
    for ext in [".environment", ".environment_group"] {
        for path in vfs.list("", ext) {
            match vfs.read(path).map_err(|e| e.to_string()).and_then(|b| Ok((XmlDoc::parse(b.clone()).map_err(|e| e.to_string())?, b))) {
                Ok((xml, bytes)) if xml.save() == bytes => files.push((path.to_owned(), bytes, xml)),
                Ok(_) => failures.push(format!("{path}: saved unedited, the bytes differ")),
                Err(e) => failures.push(format!("{path}: {e}")),
            }
        }
    }

    files.sort_by(|a, b| a.0.cmp(&b.0));
    let environments = files.iter().filter(|(_, _, x)| is_environment(x)).collect::<Vec<_>>();
    let groups = files.iter().filter(|(p, _, _)| p.ends_with(".environment_group")).count();
    println!("{} environments, {groups} environment groups", environments.len());
    if environments.len() < 2 {
        failures.push("no Three Kingdoms environments".to_owned());
    }

    let mut numbers = 0;
    for (k, (path, bytes, xml)) in environments.iter().enumerate() {
        let (other, other_bytes, other_xml) = environments[(k + 1) % environments.len()];
        for (what, a, b, t, want) in [
            ("with itself", xml, xml, 0.3, bytes),
            ("with itself", xml, xml, 0.7, bytes),
            ("at its own end", xml, other_xml, 0.0, bytes),
            ("at the other end", xml, other_xml, 1.0, other_bytes),
        ] {
            if mixed(a, b, t).map(|m| m.save()).as_ref() != Ok(want) {
                failures.push(format!("{path}: mixed {what}, the bytes differ"));
            }
        }

        match half_way(xml, other_xml) {
            Ok(n) => numbers += n,
            Err(e) => failures.push(format!("{path} mixed with {other}: {e}")),
        }

        if let Err(e) = settings(bytes) {
            failures.push(format!("{path}: {e}"));
        }
    }

    println!("mixed each with the next: {numbers} numbers half way");

    let defined = vfs.read(definitions::PATH).ok().and_then(|b| XmlDoc::parse(b).ok()).map(|x| definitions::names(&x)).unwrap_or_default();
    let mut users: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (path, bytes, xml) in &files {
        let raw = String::from_utf8_lossy(bytes);
        for name in definitions::named(xml) {
            // The release has two groups whose environments name none.
            if !name.is_empty() && !defined.contains(&name) {
                failures.push(format!("{path}: names '{name}', which is not defined"));
            }

            let mut renamed = XmlDoc::parse(bytes.clone()).expect("parsed above");
            let n = definitions::rename_references(&mut renamed, &name, "a new name");
            let (was, now) = (format!("definition_name='{name}'"), "definition_name='a new name'");
            if n != raw.matches(&was).count() || String::from_utf8_lossy(&renamed.save()) != raw.replace(&was, now) {
                failures.push(format!("{path}: '{name}' renamed in {n} places"));
            }

            let u = users.entry(name).or_default();
            u.0 += 1;
            u.1 += n;
        }
    }

    for (name, (files, places)) in &users {
        println!("'{name}': {files} files, {places} places");
    }

    for f in &failures {
        println!("FAIL {f}");
    }

    if !failures.is_empty() {
        std::process::exit(1);
    }
}
