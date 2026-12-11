//! Chapter 33 exercises: worked answers, checked by the tests at the bottom.

/// What a release changes, for Exercise 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Change {
    /// A bug fix that changes no public API.
    Fix,
    /// New public API that breaks nothing.
    Addition,
    /// A change that can break code using the crate.
    Breaking,
}

/// Exercise 1 (★★): the version after `current` for a release with `change`,
/// following Cargo's rules: from 1.0.0 on, breaking changes raise the major
/// number and additions the minor; before 1.0.0, the first non-zero number
/// counts as the major, so `0.y.z` moves to `0.(y+1).0` for a breaking change.
pub fn next_version(current: (u64, u64, u64), change: Change) -> (u64, u64, u64) {
    let (major, minor, patch) = current;
    match (major, change) {
        (0, Change::Breaking) => (0, minor + 1, 0),
        (0, _) => (0, minor, patch + 1),
        (_, Change::Breaking) => (major + 1, 0, 0),
        (_, Change::Addition) => (major, minor + 1, 0),
        (_, Change::Fix) => (major, minor, patch + 1),
    }
}

/// Exercise 2 (★): a file size for people: bytes below 1 KiB, otherwise one
/// decimal place in the largest unit that keeps the number at least 1.
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KiB", "MiB", "GiB", "TiB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut size = bytes as f64 / 1024.0;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    format!("{size:.1} {}", UNITS[unit])
}

/// Exercise 3 (★): the name of a release archive: `.zip` for Windows targets,
/// which Windows opens without extra tools, `.tar.gz` for the rest, which
/// keeps the executable's permission to run.
pub fn archive_name(name: &str, version: &str, target: &str) -> String {
    let extension = if target.contains("windows") {
        "zip"
    } else {
        "tar.gz"
    };
    format!("{name}-{version}-{target}.{extension}")
}

/// Exercise 4 (★★): the entries of a checksum file in the format `sha256sum`
/// writes: 64 hexadecimal digits, a space, a space or `*`, and the file name.
/// Blank lines are skipped; any other malformed line is an error giving its
/// number, counted from 1.
pub fn parse_checksums(text: &str) -> Result<Vec<(&str, &str)>, usize> {
    let mut entries = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let hash = line.get(..64).ok_or(number + 1)?;
        let rest = &line[64..];
        let name = rest
            .strip_prefix("  ")
            .or_else(|| rest.strip_prefix(" *"))
            .ok_or(number + 1)?;
        if !hash.chars().all(|c| c.is_ascii_hexdigit()) || name.is_empty() {
            return Err(number + 1);
        }
        entries.push((hash, name));
    }
    Ok(entries)
}

/// Exercise 5 (★★): the value of a layered setting, and where it came from:
/// the last layer that has a value wins, `None` meaning the default.
pub fn layered<T: Clone>(layers: &[Option<T>], default: T) -> (T, Option<usize>) {
    match layers.iter().rposition(Option::is_some) {
        Some(i) => (layers[i].clone().expect("rposition found a value"), Some(i)),
        None => (default, None),
    }
}

/// Exercise 6 (★★★): a version's notes from a changelog in the common
/// "Keep a Changelog" format, where each release starts with a heading such
/// as `## [1.0.0] - 2027-02-16`. The notes run to the next `## ` heading, and
/// are trimmed. `None` if the version has no section.
pub fn changelog_section<'a>(changelog: &'a str, version: &str) -> Option<&'a str> {
    let heading = format!("## [{version}]");
    let mut offset = 0;
    let mut start = None;
    for line in changelog.split_inclusive('\n') {
        let end = offset + line.len();
        if line.starts_with("## ") {
            if let Some(start) = start {
                return Some(changelog[start..offset].trim());
            }
            if line.starts_with(&heading) {
                start = Some(end);
            }
        }
        offset = end;
    }
    start.map(|start| changelog[start..].trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_follow_cargo() {
        assert_eq!(next_version((1, 4, 2), Change::Fix), (1, 4, 3));
        assert_eq!(next_version((1, 4, 2), Change::Addition), (1, 5, 0));
        assert_eq!(next_version((1, 4, 2), Change::Breaking), (2, 0, 0));
        assert_eq!(next_version((0, 23, 0), Change::Breaking), (0, 24, 0));
        assert_eq!(next_version((0, 23, 0), Change::Addition), (0, 23, 1));
    }

    #[test]
    fn sizes_are_readable() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(1023), "1023 B");
        assert_eq!(human_size(1536), "1.5 KiB");
        assert_eq!(human_size(14_300_000), "13.6 MiB");
        assert_eq!(human_size(u64::MAX), "16777216.0 TiB");
    }

    #[test]
    fn archives_suit_their_systems() {
        assert_eq!(
            archive_name("lumen", "1.0.0", "x86_64-pc-windows-msvc"),
            "lumen-1.0.0-x86_64-pc-windows-msvc.zip"
        );
        assert_eq!(
            archive_name("lumen", "1.0.0", "aarch64-apple-darwin"),
            "lumen-1.0.0-aarch64-apple-darwin.tar.gz"
        );
    }

    #[test]
    fn checksum_files_are_read_and_checked() {
        let hash = "a".repeat(64);
        let text = format!("{hash}  lumen.zip\n\n{hash} *lumen.tar.gz\n");
        assert_eq!(
            parse_checksums(&text),
            Ok(vec![
                (hash.as_str(), "lumen.zip"),
                (hash.as_str(), "lumen.tar.gz")
            ])
        );
        assert_eq!(parse_checksums("abc  lumen.zip"), Err(1));
        let bad = format!("{hash}  ok.zip\n{}  bad.zip", "g".repeat(64));
        assert_eq!(parse_checksums(&bad), Err(2));
        // A multi-byte character at the cut is an error, not a panic.
        assert_eq!(parse_checksums(&format!("{}é  x", "a".repeat(63))), Err(1));
    }

    #[test]
    fn the_last_layer_with_a_value_wins() {
        assert_eq!(layered(&[Some(6), None, Some(2), None], 4), (2, Some(2)));
        assert_eq!(layered::<u32>(&[None, None], 4), (4, None));
        assert_eq!(layered::<u32>(&[], 4), (4, None));
    }

    #[test]
    fn release_notes_come_from_the_changelog() {
        let changelog = "# Changelog\n\n## [Unreleased]\n\n## [1.0.0] - 2027-02-16\n\n\
                         ### Added\n- `lumen.toml`.\n\n## [0.23.0] - 2026-12-11\n\n- `--answer`.\n";
        assert_eq!(
            changelog_section(changelog, "1.0.0"),
            Some("### Added\n- `lumen.toml`.")
        );
        assert_eq!(
            changelog_section(changelog, "0.23.0"),
            Some("- `--answer`.")
        );
        assert_eq!(changelog_section(changelog, "1.0"), None);
        assert_eq!(changelog_section(changelog, "2.0.0"), None);
    }
}
