//! Install the bundled macOS flight-model snapshot without a network request.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

// Setup uses the data CSV as its readiness marker, so publish it last.
const SNAPSHOT: [&str; 4] = [
    "version",
    "version_tag",
    "fm/fm_names_db.csv",
    "fm/fm_data_db.csv",
];

fn bundled_fm_root(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    if macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension()? == "app"
    {
        Some(macos.join("fm"))
    } else {
        None
    }
}

/// Seed the default writable FM root before setup runs. An explicit `--fm-dir`
/// belongs to the caller and is never seeded from the app bundle.
#[cfg(target_os = "macos")]
pub fn seed_macos_fm() -> io::Result<bool> {
    if crate::FM_ROOT_OVERRIDE.get().is_some() {
        return Ok(false);
    }
    let Some(source) = bundled_fm_root(&std::env::current_exe()?) else {
        return Ok(false);
    };
    seed_snapshot(&source, &crate::fm_root_dir())
}

fn seed_snapshot(source: &Path, dest: &Path) -> io::Result<bool> {
    if dest.join(SNAPSHOT[3]).is_file() {
        return Ok(false);
    }

    // Read the complete bundle before writing anything. A later launch can
    // resume an interrupted seed if its published files match this snapshot.
    let mut missing = Vec::new();
    for relative in SNAPSHOT {
        let bytes = fs::read(source.join(relative))?;
        let path = dest.join(relative);
        match fs::read(&path) {
            Ok(existing) if existing == bytes => (),
            Ok(_) => return Ok(false), // Do not mix snapshots or clobber user data.
            Err(e) if e.kind() == io::ErrorKind::NotFound => missing.push((path, bytes)),
            Err(e) => return Err(e),
        }
    }

    for (path, bytes) in &missing {
        let parent = path.parent().expect("snapshot file has a parent");
        fs::create_dir_all(parent)?;
        let mut staging = tempfile::NamedTempFile::new_in(parent)?;
        staging.write_all(bytes)?;
        staging.persist_noclobber(path)?;
    }
    Ok(!missing.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bundle_fixture(root: &Path) {
        fs::create_dir_all(root.join("fm")).unwrap();
        for (path, text) in SNAPSHOT.into_iter().zip([
            "2.55.1.88",
            "v2.55.1.88",
            "Name;FmName;Type;English\nplane_variant;plane;fighter;Test Plane\n",
            "FM header\nplane;10;11;20;2000;500;700;0.8;300;0;0;;0;1;;0;0;\n",
        ]) {
            fs::write(root.join(path), text).unwrap();
        }
    }

    #[test]
    fn finds_bundled_fm_next_to_macos_executable() {
        let exe = Path::new("War Thunder BYOH.app/Contents/MacOS/warthunder-byoh");
        assert_eq!(bundled_fm_root(exe), Some(exe.parent().unwrap().join("fm")));
        assert_eq!(
            bundled_fm_root(Path::new("target/debug/warthunder-byoh")),
            None
        );
    }

    #[test]
    fn seeds_offline_and_preserves_existing_configs_and_updates() {
        let bundle = tempfile::tempdir().unwrap();
        bundle_fixture(bundle.path());
        let dest = tempfile::tempdir().unwrap();
        let config = dest.path().join("indicators.json");
        fs::write(&config, "[]").unwrap();
        assert!(seed_snapshot(bundle.path(), dest.path()).unwrap());
        for path in SNAPSHOT {
            assert_eq!(
                fs::read(bundle.path().join(path)).unwrap(),
                fs::read(dest.path().join(path)).unwrap()
            );
        }
        assert_eq!(fs::read_to_string(&config).unwrap(), "[]");
        let db = crate::load_fm_db(Some(&dest.path().join("fm")));
        assert_eq!(db["plane_variant"].crit_ias_kmh, Some(700.0));
        assert_eq!(
            crate::read_fm_version_tag(dest.path()).as_deref(),
            Some("v2.55.1.88")
        );

        fs::write(dest.path().join("version_tag"), "v2.56.0.0").unwrap();
        fs::write(dest.path().join(SNAPSHOT[3]), "new data").unwrap();
        assert!(!seed_snapshot(bundle.path(), dest.path()).unwrap());
        assert_eq!(
            crate::read_fm_version_tag(dest.path()).as_deref(),
            Some("v2.56.0.0")
        );
        assert_eq!(
            fs::read_to_string(dest.path().join(SNAPSHOT[3])).unwrap(),
            "new data"
        );
    }

    #[test]
    fn missing_bundle_file_does_not_publish_a_partial_snapshot() {
        let bundle = tempfile::tempdir().unwrap();
        bundle_fixture(bundle.path());
        fs::remove_file(bundle.path().join(SNAPSHOT[3])).unwrap();
        let dest = tempfile::tempdir().unwrap();
        assert!(seed_snapshot(bundle.path(), dest.path()).is_err());
        assert_eq!(fs::read_dir(dest.path()).unwrap().count(), 0);
    }

    #[test]
    fn resumes_matching_partial_seed_but_does_not_mix_versions() {
        let bundle = tempfile::tempdir().unwrap();
        bundle_fixture(bundle.path());
        let dest = tempfile::tempdir().unwrap();
        let tag = dest.path().join("version_tag");
        fs::write(&tag, "v2.56.0.0").unwrap();
        assert!(!seed_snapshot(bundle.path(), dest.path()).unwrap());
        assert!(!dest.path().join(SNAPSHOT[3]).exists());
        assert_eq!(fs::read_to_string(&tag).unwrap(), "v2.56.0.0");

        fs::copy(bundle.path().join("version_tag"), &tag).unwrap();
        assert!(seed_snapshot(bundle.path(), dest.path()).unwrap());
        assert!(dest.path().join(SNAPSHOT[3]).is_file());
    }
}
