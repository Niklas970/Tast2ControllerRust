//! Managing profiles: create, copy, rename, export and import.

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

use crate::config::{Binding, Config, Profile};
use crate::input::mapper::Mapper;

#[derive(Serialize, Deserialize)]
struct File {
    #[serde(rename = "profile")]
    profiles: Vec<Profile>,
}

/// A name that `profile:<name>` bindings can refer to (the mapper reads `-` as `_`).
pub fn clean_name(name: &str) -> String {
    name.trim()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .to_lowercase()
}

fn taken(cfg: &Config, name: &str) -> bool {
    cfg.profiles
        .iter()
        .any(|p| p.name.eq_ignore_ascii_case(name))
}

/// `name`, or `name_2`, `name_3`, … if it is in use.
fn free_name(cfg: &Config, name: &str) -> String {
    let mut out = name.to_string();
    let mut n = 2;
    while taken(cfg, &out) {
        out = format!("{name}_{n}");
        n += 1;
    }
    out
}

/// Adds an empty profile; returns its index.
pub fn create(cfg: &mut Config, name: &str) -> Result<usize> {
    let name = clean_name(name);
    if name.is_empty() {
        bail!("the profile needs a name");
    }
    let name = free_name(cfg, &name);
    cfg.profiles.push(Profile {
        name,
        mouse: Default::default(),
        bind: Default::default(),
        normalize_diagonals: true,
    });
    Ok(cfg.profiles.len() - 1)
}

/// Adds a copy of profile `i`; returns the copy's index.
pub fn duplicate(cfg: &mut Config, i: usize) -> Result<usize> {
    let mut p = cfg.profiles.get(i).context("no such profile")?.clone();
    p.name = free_name(cfg, &p.name);
    cfg.profiles.push(p);
    Ok(cfg.profiles.len() - 1)
}

fn retarget(action: &mut String, old: &str, new: &str) {
    if let Some((head, target)) = action.split_once(':') {
        if head.eq_ignore_ascii_case("profile") && clean_name(target) == clean_name(old) {
            *action = format!("profile:{new}");
        }
    }
}

/// Renames profile `i`, including the bindings and the start profile that refer to it.
pub fn rename(cfg: &mut Config, i: usize, name: &str) -> Result<()> {
    let new = clean_name(name);
    if new.is_empty() {
        bail!("the profile needs a name");
    }
    let old = cfg.profiles.get(i).context("no such profile")?.name.clone();
    if !old.eq_ignore_ascii_case(&new) && taken(cfg, &new) {
        bail!("a profile named {new:?} already exists");
    }
    cfg.profiles[i].name = new.clone();
    for p in &mut cfg.profiles {
        for binding in p.bind.values_mut() {
            match binding {
                Binding::Simple(a) => retarget(a, &old, &new),
                Binding::Detailed(d) => {
                    retarget(&mut d.action, &old, &new);
                    if d.profile
                        .as_deref()
                        .is_some_and(|p| p.eq_ignore_ascii_case(&old))
                    {
                        d.profile = Some(new.clone());
                    }
                }
            }
        }
    }
    if cfg
        .input
        .start_profile
        .as_deref()
        .is_some_and(|p| p.eq_ignore_ascii_case(&old))
    {
        cfg.input.start_profile = Some(new);
    }
    Ok(())
}

/// Profile `i` as a shareable TOML file. It holds no pairing keys.
pub fn export(cfg: &Config, i: usize) -> Result<String> {
    let p = cfg.profiles.get(i).context("no such profile")?.clone();
    toml::to_string_pretty(&File { profiles: vec![p] }).context("serializing the profile")
}

/// Adds the profiles of an exported file; returns the index of the first one. Nothing changes
/// if the result would not be a valid config.
pub fn import(cfg: &mut Config, text: &str) -> Result<usize> {
    let file: File = toml::from_str(text).context("this is not a profile file")?;
    if file.profiles.is_empty() {
        bail!("the file holds no profile");
    }
    let before = cfg.profiles.clone();
    let first = cfg.profiles.len();
    let mut renamed = Vec::new();
    for mut p in file.profiles {
        let old = p.name.clone();
        p.name = free_name(cfg, &clean_name(&old));
        renamed.push((old, p.name.clone()));
        cfg.profiles.push(p);
    }
    // switches between the imported profiles follow their new names
    for p in &mut cfg.profiles[first..] {
        for binding in p.bind.values_mut() {
            for (old, new) in &renamed {
                if let Binding::Simple(a) = binding {
                    retarget(a, old, new);
                }
            }
        }
    }
    // a switch to a profile that did not come along is dropped
    let names: Vec<String> = cfg.profiles.iter().map(|p| clean_name(&p.name)).collect();
    for p in &mut cfg.profiles[first..] {
        p.bind.retain(|_, b| match b {
            Binding::Simple(a) => a
                .split_once(':')
                .is_none_or(|(_, t)| names.contains(&clean_name(t))),
            Binding::Detailed(_) => true,
        });
    }
    if let Err(e) = Mapper::new(cfg) {
        cfg.profiles = before;
        return Err(e);
    }
    Ok(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rename_follows_references() {
        let mut cfg = Config::default_config();
        cfg.input.start_profile = Some("menu".into());
        let i = cfg.profiles.iter().position(|p| p.name == "menu").unwrap();
        rename(&mut cfg, i, "Pause Menu").unwrap();
        assert_eq!(cfg.input.start_profile.as_deref(), Some("pause_menu"));
        Mapper::new(&cfg).unwrap();
    }

    #[test]
    fn export_import_adds_a_copy_without_keys() {
        let mut cfg = Config::default_config();
        cfg.console.rp_key = "secret".into();
        let text = export(&cfg, 0).unwrap();
        assert!(!text.contains("secret"));
        let n = cfg.profiles.len();
        let i = import(&mut cfg, &text).unwrap();
        assert_eq!(i, n);
        assert_eq!(cfg.profiles[i].name, "shooter_2");
        Mapper::new(&cfg).unwrap();
    }

    #[test]
    fn create_and_duplicate_get_free_names() {
        let mut cfg = Config::default_config();
        let a = create(&mut cfg, "Rennen").unwrap();
        let b = duplicate(&mut cfg, a).unwrap();
        assert_eq!(cfg.profiles[b].name, "rennen_2");
        assert!(create(&mut cfg, "  ").is_err());
    }
}
