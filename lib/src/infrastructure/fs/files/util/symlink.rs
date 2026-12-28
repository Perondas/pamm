use anyhow::{Context, anyhow};
use log::warn;
use std::fmt::Debug;
use std::fs;
use std::fs::symlink_metadata;
use std::os::linux::fs::MetadataExt;
use std::path::Path;

/// Create a symlink at `link` pointing to `target`. If `link` already exists as a
/// symlink, it is removed and recreated. If it exists as a regular file we check whether it has the
/// same content, in which case it is replaced. An existing directory will always error
///
/// On Linux/macOS the symlink is created via [`std::os::unix::fs::symlink`].
/// On Windows we attempt [`std::os::windows::fs::symlink_dir`] if `target` is a
/// directory and [`std::os::windows::fs::symlink_file`] otherwise; both require
/// Developer Mode or admin privileges on Windows.
pub(crate) fn create_or_recreate_symlink(target: &Path, link: &Path) -> anyhow::Result<()> {
    log::trace!("Creating symlink: {:?} -> {:?}", link, target);
    if link.exists() || symlink_metadata(link).is_ok() {
        if symlink_metadata(link)?.file_type().is_symlink() {
            log::trace!("Removing existing symlink at {:?}", link);
            fs::remove_file(link)
                .context(anyhow!("Failed to remove existing symlink at {:?}", link))?;
        } else {
            if target.is_dir() {
                return Err(anyhow!(
                    "Directory at Path {:?} already exists and is not a symlink",
                    link
                ));
            }

            if !same_content(link, target)? {
                return Err(anyhow!(
                    "File at Path {:?} already exists and is not a symlink, and has different content than target {:?}",
                    link,
                    target
                ));
            }

            warn!(
                "File at Path {:?} already exists and is not a symlink, but has the same content as target. Replacing it with a symlink.",
                link
            );

            fs::remove_file(link)
                .context(anyhow!("Failed to remove existing file at {:?}", link))?;
        }
    }
    do_symlink(target, link).context(anyhow!(
        "Failed to create symlink from {:?} to {:?}",
        link,
        target
    ))
}

#[cfg(unix)]
fn do_symlink(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(windows)]
fn do_symlink(target: &Path, link: &Path) -> std::io::Result<()> {
    if target.is_dir() {
        std::os::windows::fs::symlink_dir(target, link)
    } else {
        std::os::windows::fs::symlink_file(target, link)
    }
}

fn same_content(
    left: impl AsRef<Path> + Debug,
    right: impl AsRef<Path> + Debug,
) -> anyhow::Result<bool> {
    let link_meta =
        fs::metadata(left.as_ref()).context(anyhow!("Failed to read metadata for {:?}", left))?;

    let target_meta =
        fs::metadata(right.as_ref()).context(anyhow!("Failed to read metadata for {:?}", right))?;

    // Cheap check first
    if link_meta.st_size() != target_meta.st_size() {
        return Ok(false);
    }

    let link_hash = blake3::Hasher::new()
        .update(&fs::read(left.as_ref()).context(anyhow!("Failed to read file at {:?}", left))?)
        .finalize();
    let target_hash = blake3::Hasher::new()
        .update(&fs::read(right.as_ref()).context(anyhow!("Failed to read file at {:?}", right))?)
        .finalize();

    Ok(link_hash == target_hash)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::support::test::test_utils::TestTempDir;

    fn assert_symlink_to(link: &Path, target: &Path) {
        assert!(symlink_metadata(link).unwrap().file_type().is_symlink());
        assert_eq!(fs::read_link(link).unwrap(), target);
    }

    #[test]
    fn creates_symlink_when_link_missing() {
        let dir = TestTempDir::new("pamm_symlink_missing");
        let target = dir.path().join("target.txt");
        let link = dir.path().join("link.txt");
        fs::write(&target, "hello").unwrap();

        create_or_recreate_symlink(&target, &link).unwrap();

        assert_symlink_to(&link, &target);
    }

    #[test]
    fn recreates_existing_symlink() {
        let dir = TestTempDir::new("pamm_symlink_recreate");
        let old_target = dir.path().join("old.txt");
        let new_target = dir.path().join("new.txt");
        let link = dir.path().join("link.txt");
        fs::write(&old_target, "old").unwrap();
        fs::write(&new_target, "new").unwrap();
        std::os::unix::fs::symlink(&old_target, &link).unwrap();

        create_or_recreate_symlink(&new_target, &link).unwrap();

        assert_symlink_to(&link, &new_target);
    }

    #[test]
    fn recreates_dangling_symlink() {
        let dir = TestTempDir::new("pamm_symlink_dangling");
        let target = dir.path().join("target.txt");
        let link = dir.path().join("link.txt");
        fs::write(&target, "hello").unwrap();
        std::os::unix::fs::symlink(dir.path().join("does_not_exist"), &link).unwrap();

        create_or_recreate_symlink(&target, &link).unwrap();

        assert_symlink_to(&link, &target);
    }

    #[test]
    fn replaces_regular_file_with_same_content() {
        let dir = TestTempDir::new("pamm_symlink_same_content");
        let target = dir.path().join("target.txt");
        let link = dir.path().join("link.txt");
        fs::write(&target, "same content").unwrap();
        fs::write(&link, "same content").unwrap();

        create_or_recreate_symlink(&target, &link).unwrap();

        assert_symlink_to(&link, &target);
    }

    #[test]
    fn errors_on_regular_file_with_different_content_of_same_size() {
        let dir = TestTempDir::new("pamm_symlink_diff_content_same_size");
        let target = dir.path().join("target.txt");
        let link = dir.path().join("link.txt");
        fs::write(&target, "aaaa").unwrap();
        fs::write(&link, "bbbb").unwrap();

        let err = create_or_recreate_symlink(&target, &link).unwrap_err();

        assert!(err.to_string().contains("different content"), "{err:#}");
        assert_eq!(fs::read_to_string(&link).unwrap(), "bbbb");
    }

    #[test]
    fn errors_on_regular_file_with_different_size() {
        let dir = TestTempDir::new("pamm_symlink_diff_size");
        let target = dir.path().join("target.txt");
        let link = dir.path().join("link.txt");
        fs::write(&target, "short").unwrap();
        fs::write(&link, "much longer content").unwrap();

        let err = create_or_recreate_symlink(&target, &link).unwrap_err();

        assert!(err.to_string().contains("different content"), "{err:#}");
        assert_eq!(fs::read_to_string(&link).unwrap(), "much longer content");
    }

    #[test]
    fn errors_when_target_is_directory_and_link_exists() {
        let dir = TestTempDir::new("pamm_symlink_dir_target");
        let target = dir.path().join("target_dir");
        let link = dir.path().join("link_dir");
        fs::create_dir_all(&target).unwrap();
        fs::create_dir_all(&link).unwrap();

        let err = create_or_recreate_symlink(&target, &link).unwrap_err();

        assert!(err.to_string().contains("Directory"), "{err:#}");
        assert!(link.is_dir());
        assert!(!symlink_metadata(&link).unwrap().file_type().is_symlink());
    }

    #[test]
    fn errors_when_link_is_directory_and_target_is_file() {
        let dir = TestTempDir::new("pamm_symlink_dir_link");
        let target = dir.path().join("target.txt");
        let link = dir.path().join("link_dir");
        fs::write(&target, "hello").unwrap();
        fs::create_dir_all(&link).unwrap();

        assert!(create_or_recreate_symlink(&target, &link).is_err());
        assert!(link.is_dir());
    }

    #[test]
    fn same_content_compares_bytes() {
        let dir = TestTempDir::new("pamm_symlink_same_content_fn");
        let a = dir.path().join("a");
        let b = dir.path().join("b");
        let c = dir.path().join("c");
        fs::write(&a, "content").unwrap();
        fs::write(&b, "content").unwrap();
        fs::write(&c, "CONTENT").unwrap();

        assert!(same_content(&a, &b).unwrap());
        assert!(!same_content(&a, &c).unwrap());
    }

    #[test]
    fn same_content_errors_on_missing_file() {
        let dir = TestTempDir::new("pamm_symlink_same_content_missing");
        let a = dir.path().join("a");
        fs::write(&a, "content").unwrap();

        assert!(same_content(&a, dir.path().join("missing")).is_err());
    }
}
