//! vodka-amd: what this fork starts with when its launcher says nothing.
//!
//! A launcher that builds this fork from source keeps the folders, the output
//! size and the title's arguments in a file of its own, and an update of that
//! launcher can put its first version back. VODKA then shared larp's `data` and
//! `cache` folders, so its saves went into another build's. Each value here is
//! given only where the environment has none, so a launcher's own choice wins:
//!
//! * `LARP_CACHE_DIR` and `LARP_DATA_DIR`: `%LOCALAPPDATA%\vodka-amd\cache` and
//!   `data`, unless a portable install has them beside the executable;
//! * `LARP_FSR_PATH`: `fsr` beside the executable, when the loader is there;
//! * `LARP_RESOLUTION`: 1920x1080 (set it empty for the title's own size);
//! * the title's argument `-skipToIIS`, past the opening videos
//!   (`LARP_SKIP_INTRO=0` plays them).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

const FOLDER: &str = "vodka-amd";
const RESOLUTION: &str = "1920x1080";
/// The title compares its first argument alone with this one.
const SKIP_INTRO: &str = "-skipToIIS";

/// The variables to set, given what `var` reads now.
fn missing(
    var: impl Fn(&str) -> Option<OsString>,
    exe_dir: Option<&Path>,
    portable: impl Fn(&Path) -> bool,
) -> Vec<(&'static str, OsString)> {
    let given = |name: &str| var(name).filter(|v| !v.is_empty());
    let mut out = Vec::new();
    for (name, sub) in [("LARP_CACHE_DIR", "cache"), ("LARP_DATA_DIR", "data")] {
        let beside = exe_dir.is_some_and(|dir| portable(&dir.join(sub)));
        if given(name).is_none()
            && !beside
            && let Some(local) = given("LOCALAPPDATA")
        {
            out.push((name, PathBuf::from(local).join(FOLDER).join(sub).into()));
        }
    }
    if given("LARP_FSR_PATH").is_none()
        && let Some(fsr) = exe_dir.map(|dir| dir.join("fsr"))
        && fsr.join("amd_fidelityfx_loader_dx12.dll").is_file()
    {
        out.push(("LARP_FSR_PATH", fsr.into()));
    }
    // Set but empty asks for the title's own size.
    if var("LARP_RESOLUTION").is_none() {
        out.push(("LARP_RESOLUTION", RESOLUTION.into()));
    }
    out
}

/// Sets what the environment lacks and returns it, for the log. Call it first
/// in `main`, while this is the only thread.
pub fn apply() -> Vec<(&'static str, OsString)> {
    let exe = std::env::current_exe().ok();
    let portable = |dir: &Path| dir.is_dir() && larp_core::ensure_outside_repo(dir).is_ok();
    let set = missing(|name| std::env::var_os(name), exe.as_deref().and_then(Path::parent), portable);
    for (name, value) in &set {
        // SAFETY: called at the start of `main`, before any other thread.
        unsafe { std::env::set_var(name, value) };
    }
    set
}

/// The title's arguments: `args` as given, or the intro skip when there are
/// none and `skip` (`LARP_SKIP_INTRO`) is not an off word.
pub fn title_args(args: Vec<String>, skip: Option<&str>) -> Vec<String> {
    let off = skip.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"));
    if args.is_empty() && !off { vec![SKIP_INTRO.to_owned()] } else { args }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(vars: &[(&str, &str)], portable: bool) -> Vec<(&'static str, OsString)> {
        let var = |name: &str| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| OsString::from(v));
        missing(var, Some(Path::new("/no/such/folder")), |_| portable)
    }

    #[test]
    fn an_empty_environment_gets_folders_of_its_own_and_1080p() {
        let local = Path::new("/local").join(FOLDER);
        assert_eq!(
            with(&[("LOCALAPPDATA", "/local")], false),
            [
                ("LARP_CACHE_DIR", local.join("cache").into()),
                ("LARP_DATA_DIR", local.join("data").into()),
                ("LARP_RESOLUTION", RESOLUTION.into()),
            ]
        );
    }

    #[test]
    fn what_the_launcher_gives_is_kept() {
        let given = [
            ("LOCALAPPDATA", "/local"),
            ("LARP_CACHE_DIR", "/c"),
            ("LARP_DATA_DIR", "/d"),
            ("LARP_FSR_PATH", "/f"),
            ("LARP_RESOLUTION", "3840x2160"),
        ];
        assert_eq!(with(&given, false), []);
        // Empty: the title's own size.
        let own = [("LARP_CACHE_DIR", "/c"), ("LARP_DATA_DIR", "/d"), ("LARP_RESOLUTION", "")];
        assert_eq!(with(&own, false), []);
    }

    #[test]
    fn a_portable_install_keeps_its_folders() {
        let names: Vec<_> = with(&[("LOCALAPPDATA", "/local")], true).into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["LARP_RESOLUTION"]);
    }

    #[test]
    fn the_intro_is_skipped_unless_asked_or_other_arguments_are_given() {
        assert_eq!(title_args(vec![], None), [SKIP_INTRO]);
        assert_eq!(title_args(vec![], Some("1")), [SKIP_INTRO]);
        assert!(title_args(vec![], Some(" OFF ")).is_empty());
        assert_eq!(title_args(vec!["-x".to_owned()], None), ["-x"]);
        assert_eq!(title_args(vec![SKIP_INTRO.to_owned()], None), [SKIP_INTRO]);
    }
}
