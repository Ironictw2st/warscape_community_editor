//! The environment corpus gate: every `.environment` file of the mounted game opens as the Weather tool opens it and saves unedited to the
//! same bytes, and (for Three Kingdoms' `environment_file`s) every attribute of a section's element is a setting of a section, every
//! setting is in some file, and a block of a version has a setting exactly when `version_has` says so.
//!
//!   WCE_GAME_KEY=three_kingdoms cargo run --release -p wce_weather --example environment_corpus -- <game folder>
//!
//! Exit code 1 on any failure.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use wce_formats::xml_doc::XmlDoc;
use wce_weather::environment_sections::{Field, Kind};
use wce_weather::environment_sections_3k::{SECTION_ELEMENTS_3K, SECTIONS_3K, version_has};
use wce_weather::xml_file_document::{Source, XmlFileDocument};

/// Whether `field` is the setting of attribute `attr` of element `elem`.
fn covers(field: &Field, d: &XmlDoc, elem: usize, attr: &str) -> bool {
    let e = &d.elements()[elem];
    let elem_ok = match field.elem.split_once('/') {
        Some((parent, name)) => name == e.name && e.parent.is_some_and(|p| d.elements()[p].name == parent),
        None => field.elem == e.name,
    };
    if !elem_ok {
        return false;
    }

    match field.kind {
        Kind::ColourAttrs(channels) => attr.strip_prefix(field.attr).is_some_and(|c| channels.contains(&c)),
        Kind::Trio(suffixes) => attr.strip_prefix(field.attr).is_some_and(|c| suffixes.contains(&c)),
        _ => field.attr == attr,
    }
}

/// Whether an element's attributes are settings: one of the section blocks, or under one (the Inspector does not list `component_common`).
fn in_section(d: &XmlDoc, elem: usize) -> bool {
    if d.elements()[elem].name == "component_common" {
        return false;
    }

    let mut cur = Some(elem);
    while let Some(i) = cur {
        if SECTION_ELEMENTS_3K.contains(&d.elements()[i].name.as_str()) {
            return true;
        }

        cur = d.elements()[i].parent;
    }

    false
}

fn main() {
    let Some(game) = std::env::args().nth(1) else {
        eprintln!("usage: environment_corpus <game folder>");
        std::process::exit(2);
    };

    let vfs = wce_vfs::Vfs::mount(&wce_vfs::Config::new(game, wce_vfs::GameProfile::from_env().clone())).expect("mount");
    let mut paths: Vec<&String> = vfs.files().keys().filter(|p| p.ends_with(".environment")).collect();
    paths.sort();

    let (mut identical, mut threek) = (0usize, 0usize);
    let mut failures: Vec<String> = vec![];
    let mut unlisted: BTreeMap<String, usize> = BTreeMap::new();
    let mut used: BTreeSet<(&str, &str)> = BTreeSet::new();

    // (block, attribute, version) -> (blocks that have it, blocks that don't)
    let mut versions: BTreeMap<(&str, &str, Option<u32>), (usize, usize)> = BTreeMap::new();
    for p in &paths {
        let bytes = match vfs.read(p) {
            Ok(b) => b,
            Err(e) => {
                failures.push(format!("{p}: {e}"));
                continue;
            }
        };

        let doc = match XmlFileDocument::new(Source::default(), bytes.clone(), PathBuf::new()) {
            Ok(d) => d,
            Err(e) => {
                failures.push(format!("{p}: does not open: {e}"));
                continue;
            }
        };

        let d = doc.xml();
        if d.save() == bytes {
            identical += 1;
        } else {
            failures.push(format!("{p}: saved unedited, the bytes differ"));
        }

        if d.roots().first().is_none_or(|&r| d.elements()[r].name != "environment_file") {
            continue;
        }

        threek += 1;
        for (i, e) in d.elements().iter().enumerate() {
            if !in_section(d, i) {
                continue;
            }

            let version = d.get(i, "serialise_version").and_then(|v| v.parse().ok());
            for f in SECTIONS_3K.iter().flat_map(|s| s.fields.iter()).filter(|f| f.elem == e.name) {
                let n = versions.entry((f.elem, f.attr, version)).or_default();
                if e.attrs.iter().any(|a| covers(f, d, i, &a.name)) {
                    n.0 += 1;
                } else {
                    n.1 += 1;
                }
            }

            for a in &e.attrs {
                if a.name == "serialise_version" {
                    continue;
                }

                match SECTIONS_3K.iter().flat_map(|s| s.fields.iter()).find(|f| covers(f, d, i, &a.name)) {
                    Some(f) => {
                        used.insert((f.elem, f.attr));
                    }
                    None => *unlisted.entry(format!("{}.{}", d.path_of(i), a.name)).or_default() += 1,
                }
            }
        }
    }

    println!("{} environment files, {identical} saved unedited byte for byte; {threek} Three Kingdoms environment_file", paths.len());
    for (k, n) in &unlisted {
        println!("UNLISTED {k} ({n} files)");
    }

    if threek > 0 {
        for f in SECTIONS_3K.iter().flat_map(|s| s.fields.iter()) {
            if !used.contains(&(f.elem, f.attr)) {
                println!("UNUSED {}.{} (in no file)", f.elem, f.attr);
            }
        }
    }

    let mut blocks: BTreeMap<&str, BTreeMap<Option<u32>, usize>> = BTreeMap::new();
    for (&(elem, _, version), &(with, without)) in &versions {
        blocks.entry(elem).or_default().insert(version, with + without);
    }

    for (elem, versions) in blocks.iter().filter(|(_, v)| v.len() > 1) {
        let list = versions.iter().map(|(v, n)| format!("{} ({n})", v.map_or("(none)".to_owned(), |v| v.to_string())));
        println!("{elem}: versions {}", list.collect::<Vec<_>>().join(", "));
    }

    for (&(elem, attr, version), &(with, without)) in &versions {
        let name = format!("{elem}.{attr} in version {}", version.map_or("(none)".to_owned(), |v| v.to_string()));
        if version_has(elem, attr, version) != (with > 0) {
            failures.push(format!("{name}: {with} blocks have it, {without} do not, against version_has"));
        } else if with > 0 && without > 0 {
            println!("{name}: {with} blocks have it, {without} do not");
        }
    }

    for f in &failures {
        println!("FAIL {f}");
    }

    if !failures.is_empty() || !unlisted.is_empty() {
        std::process::exit(1);
    }
}
