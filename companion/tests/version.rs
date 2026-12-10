use std::fs;
use std::path::{Path, PathBuf};

// Constants
const VERSION: &str = env!("CARGO_PKG_VERSION");
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const UNRELEASED: &str = "Unreleased";
const INSTALLER: &str = "installer/StreamXtras.iss";
const RELEASE_WORKFLOW: &str = ".github/workflows/release.yml";
const BUILD_SCRIPT: &str = "companion/build.rs";
const DEBIAN_CONTROL: &str = "installer/linux/control";
const RPM_SPEC: &str = "installer/linux/streamxtras.spec";
const LINUX_COPYRIGHT: &str = "installer/linux/copyright";
const MACOS_INFO: &str = "installer/macos/Info.plist";
const PACKAGE_JSON: &str = "package.json";
const PACKAGE_LOCK: &str = "package-lock.json";
const RELEASE_1_2_0: &str =
    "## [1.2.0] - 2026-12-01\n\n### English\n\n- New\n\n### Deutsch\n\n- Neu\n";

// Helpers
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path))
        .unwrap_or_else(|error| panic!("reading {path} failed: {error}"))
        .replace("\r\n", "\n")
}

fn changelog_versions(changelog: &str) -> Vec<String> {
    changelog
        .lines()
        .filter_map(|line| line.strip_prefix("## ["))
        .filter_map(|line| line.split_once(']'))
        .map(|(version, _)| version.to_string())
        .collect()
}

fn changelog_section<'a>(changelog: &'a str, version: &str) -> Option<&'a str> {
    let heading = format!("\n## [{version}]");
    let start = changelog.find(&heading)? + heading.len();
    let rest = &changelog[start..];
    Some(rest.find("\n## [").map_or(rest, |end| &rest[..end]))
}

fn is_bilingual(section: &str) -> bool {
    let (Some(english), Some(german)) = (
        section.find("\n### English\n"),
        section.find("\n### Deutsch\n"),
    ) else {
        return false;
    };
    english < german
        && section[english..german].contains("\n- ")
        && section[german..].contains("\n- ")
}

fn assert_unreleased_is_valid(changelog: &str) {
    let position = changelog_versions(changelog)
        .iter()
        .position(|version| version == UNRELEASED);
    assert!(
        matches!(position, None | Some(0)),
        "[{UNRELEASED}] must be the first section of CHANGELOG.md"
    );
    let section = changelog_section(changelog, UNRELEASED).unwrap_or_default();
    assert!(
        section.trim().is_empty() || is_bilingual(section),
        "the [{UNRELEASED}] entries in CHANGELOG.md need English and Deutsch"
    );
}

fn assert_newest_release_is(changelog: &str, version: &str) {
    let newest = changelog_versions(changelog)
        .into_iter()
        .find(|name| name != UNRELEASED);
    assert!(
        newest.as_deref() == Some(version),
        "the newest version section of CHANGELOG.md must be [{version}], not {newest:?}"
    );
    let section = changelog_section(changelog, version).unwrap_or_default();
    let date = section
        .lines()
        .next()
        .and_then(|heading| heading.strip_prefix(" - "));
    assert!(
        date.is_some_and(is_date),
        "the heading of [{version}] in CHANGELOG.md must be '## [{version}] - YYYY-MM-DD'"
    );
    assert!(
        is_bilingual(section),
        "the [{version}] section of CHANGELOG.md needs English and Deutsch"
    );
}

fn is_date(text: &str) -> bool {
    let number = |part: &str, digits: usize| {
        (part.len() == digits && part.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| part.parse::<u32>().ok())
            .flatten()
    };
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts.as_slice() else {
        return false;
    };
    matches!(
        (number(year, 4), number(month, 2), number(day, 2)),
        (Some(_), Some(1..=12), Some(1..=31))
    )
}

fn assert_package_versions_are(package: &str, lock: &str, version: &str) {
    let parse = |path: &str, text: &str| -> serde_json::Value {
        serde_json::from_str(text).unwrap_or_else(|error| panic!("{path} is not valid: {error}"))
    };
    let package = parse(PACKAGE_JSON, package);
    let lock = parse(PACKAGE_LOCK, lock);
    for (place, found) in [
        (PACKAGE_JSON, &package["version"]),
        (PACKAGE_LOCK, &lock["version"]),
        (
            "the root package in package-lock.json",
            &lock["packages"][""]["version"],
        ),
    ] {
        assert!(
            found.as_str() == Some(version),
            "{place} must have the version {version} of companion/Cargo.toml, not {found}"
        );
    }
}

fn is_semantic_version(text: &str) -> bool {
    let (core, suffix) = match text.split_once('-') {
        Some((core, suffix)) => (core, Some(suffix)),
        None => (text, None),
    };
    let parts: Vec<_> = core.split('.').collect();
    let core_is_valid = parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()));
    let suffix_is_valid = suffix.is_none_or(|suffix| {
        !suffix.is_empty()
            && suffix
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.')
    });
    core_is_valid && suffix_is_valid
}

fn contains_version_literal(line: &str) -> bool {
    line.split(|character: char| !character.is_ascii_digit() && character != '.')
        .any(|word| word.split('.').filter(|part| !part.is_empty()).count() == 3)
}

fn assert_workflow_contains(expected: &[&str]) {
    let workflow = read(RELEASE_WORKFLOW);
    for text in expected {
        assert!(workflow.contains(text), "{RELEASE_WORKFLOW} lacks {text}");
    }
}

// Tests
#[test]
fn version_is_semantic() {
    assert!(
        is_semantic_version(VERSION),
        "{VERSION} is not a semantic version"
    );
}

#[test]
fn lockfile_matches_the_cargo_version() {
    let entry = format!("name = \"streamxtras\"\nversion = \"{VERSION}\"");
    assert!(
        read("companion/Cargo.lock").contains(&entry),
        "Cargo.lock has another version of streamxtras"
    );
}

#[test]
fn changelog_keeps_unreleased_on_top() {
    assert_unreleased_is_valid(&read("CHANGELOG.md"));
}

#[test]
fn newest_changelog_section_matches_the_version() {
    assert_newest_release_is(&read("CHANGELOG.md"), VERSION);
}

#[test]
fn package_files_match_the_cargo_version() {
    assert_package_versions_are(&read(PACKAGE_JSON), &read(PACKAGE_LOCK), VERSION);
}

#[test]
fn executable_takes_the_package_version() {
    let build_script = read(BUILD_SCRIPT);
    assert!(
        build_script.contains("env::var(\"CARGO_PKG_VERSION\")"),
        "{BUILD_SCRIPT} must read CARGO_PKG_VERSION"
    );
    for key in ["FileVersion", "ProductVersion"] {
        assert!(
            build_script.contains(&format!("(\"{key}\", version.as_str())")),
            "{BUILD_SCRIPT} must use the package version for {key}"
        );
    }
}

#[test]
fn installer_takes_the_version_from_the_release_workflow() {
    let installer = read(INSTALLER);
    assert!(
        installer.contains("#ifndef AppVersion\n  #error"),
        "{INSTALLER} must fail without /DAppVersion"
    );
    assert!(
        installer.contains("AppVersion={#AppVersion}"),
        "{INSTALLER} must use AppVersion"
    );
    for line in installer.lines() {
        assert!(
            !line.trim_start().starts_with("#define AppVersion"),
            "{INSTALLER} defines its own version: {line}"
        );
        assert!(
            line.starts_with("MinVersion=") || !contains_version_literal(line),
            "{INSTALLER} hard-codes a version: {line}"
        );
    }
    assert_workflow_contains(&[
        "uses: TripleT3005/TripleT3005/actions/release-version@main",
        "manifest-path: companion/Cargo.toml",
        "VERSION: ${{ needs.version.outputs.version }}",
        "uses: TripleT3005/TripleT3005/actions/inno-setup@main",
        "script: installer/StreamXtras.iss",
        "version: ${{ env.VERSION }}",
        "companion/target/release/streamxtras.exe",
        "uses: TripleT3005/TripleT3005/actions/publish-release@main",
    ]);
}

#[test]
fn packages_take_the_version_from_the_release_workflow() {
    for path in [DEBIAN_CONTROL, RPM_SPEC] {
        let text = read(path);
        assert!(
            text.contains("\nVersion: APP_VERSION\n"),
            "{path} must take the version from the release workflow"
        );
        for line in text.lines() {
            assert!(
                !contains_version_literal(line),
                "{path} hard-codes a version: {line}"
            );
        }
    }
    let info = read(MACOS_INFO);
    assert_eq!(
        info.matches("<string>APP_VERSION</string>").count(),
        2,
        "{MACOS_INFO} must take both versions from the release workflow"
    );
    assert_workflow_contains(&[
        "uses: TripleT3005/TripleT3005/actions/linux-packages@main",
        "control: installer/linux/control",
        "spec: installer/linux/streamxtras.spec",
        "uses: TripleT3005/TripleT3005/actions/macos-app@main",
        "version: ${{ env.VERSION }}",
    ]);
}

#[test]
fn packages_take_the_repository_address_from_the_manifest() {
    assert!(
        REPOSITORY.starts_with("https://github.com/"),
        "companion/Cargo.toml needs the GitHub repository address"
    );
    assert!(
        read(INSTALLER).contains("#ifndef AppUrl\n  #error"),
        "{INSTALLER} must fail without /DAppUrl"
    );
    for path in [INSTALLER, DEBIAN_CONTROL, RPM_SPEC, LINUX_COPYRIGHT] {
        assert!(
            !read(path).contains(REPOSITORY),
            "{path} hard-codes the repository address"
        );
    }
    for path in [DEBIAN_CONTROL, RPM_SPEC, LINUX_COPYRIGHT] {
        assert!(read(path).contains("APP_URL"), "{path} lacks APP_URL");
    }
    assert_workflow_contains(&[
        "echo \"REPOSITORY_URL=$address\" >> \"$GITHUB_ENV\"",
        r#"sed "s|APP_URL|$REPOSITORY_URL|" installer/linux/copyright"#,
        "replacements: APP_URL=${{ env.REPOSITORY_URL }}",
        "defines: AppUrl=${{ env.REPOSITORY_URL }}",
    ]);
}

#[test]
fn changelog_sections_are_parsed() {
    let text = "# Changelog\n\n## [Unreleased]\n\n## [0.2.0] - 2026-12-01\n\n### English\n\n- new\n\n### Deutsch\n\n- neu\n\n## [0.1.0] - 2026-11-30\n";
    assert_eq!(changelog_versions(text), ["Unreleased", "0.2.0", "0.1.0"]);
    assert!(is_bilingual(changelog_section(text, "0.2.0").unwrap()));
    assert!(!is_bilingual(changelog_section(text, "0.1.0").unwrap()));
}

#[test]
fn unreleased_section_is_validated() {
    assert_unreleased_is_valid("# Changelog\n\n## [Unreleased]\n\n## [1.0.0]\n");
    assert_unreleased_is_valid(
        "# Changelog\n\n## [Unreleased]\n\n### English\n\n- new\n\n### Deutsch\n\n- neu\n\n## [1.0.0]\n",
    );
}

#[test]
#[should_panic(expected = "must be the first section")]
fn unreleased_below_a_version_is_rejected() {
    assert_unreleased_is_valid("# Changelog\n\n## [1.0.0]\n\n## [Unreleased]\n");
}

#[test]
#[should_panic(expected = "need English and Deutsch")]
fn unreleased_entries_in_one_language_are_rejected() {
    assert_unreleased_is_valid(
        "# Changelog\n\n## [Unreleased]\n\n### English\n\n- new\n\n## [1.0.0]\n",
    );
}

#[test]
fn newest_release_section_is_validated() {
    assert_newest_release_is(
        &format!("# Changelog\n\n## [Unreleased]\n\n{RELEASE_1_2_0}\n## [1.1.0] - 2026-11-30\n"),
        "1.2.0",
    );
    assert_newest_release_is(&format!("# Changelog\n\n{RELEASE_1_2_0}"), "1.2.0");
}

#[test]
#[should_panic(expected = "must be [1.2.1], not Some(\"1.2.0\")")]
fn version_without_changelog_section_is_rejected() {
    assert_newest_release_is(
        &format!("# Changelog\n\n## [Unreleased]\n\n{RELEASE_1_2_0}"),
        "1.2.1",
    );
}

#[test]
#[should_panic(expected = "must be [1.2.0], not None")]
fn changelog_without_version_sections_is_rejected() {
    assert_newest_release_is("# Changelog\n\n## [Unreleased]\n", "1.2.0");
}

#[test]
#[should_panic(expected = "must be '## [1.2.0] - YYYY-MM-DD'")]
fn version_heading_without_date_is_rejected() {
    assert_newest_release_is(
        &format!(
            "# Changelog\n\n{}",
            RELEASE_1_2_0.replace(" - 2026-12-01", "")
        ),
        "1.2.0",
    );
}

#[test]
#[should_panic(expected = "[1.2.0] section of CHANGELOG.md needs English and Deutsch")]
fn version_section_in_one_language_is_rejected() {
    assert_newest_release_is(
        "# Changelog\n\n## [1.2.0] - 2026-12-01\n\n### English\n\n- New\n",
        "1.2.0",
    );
}

#[test]
fn package_versions_are_validated() {
    assert_package_versions_are(
        r#"{ "version": "1.2.0" }"#,
        r#"{ "version": "1.2.0", "packages": { "": { "version": "1.2.0" } } }"#,
        "1.2.0",
    );
}

#[test]
#[should_panic(expected = "package.json must have the version 1.2.1")]
fn outdated_package_json_is_rejected() {
    assert_package_versions_are(
        r#"{ "version": "1.2.0" }"#,
        r#"{ "version": "1.2.1", "packages": { "": { "version": "1.2.1" } } }"#,
        "1.2.1",
    );
}

#[test]
#[should_panic(expected = "the root package in package-lock.json must have the version 1.2.1")]
fn outdated_lockfile_root_package_is_rejected() {
    assert_package_versions_are(
        r#"{ "version": "1.2.1" }"#,
        r#"{ "version": "1.2.1", "packages": { "": { "version": "1.2.0" } } }"#,
        "1.2.1",
    );
}

#[test]
fn version_helpers_detect_versions() {
    assert!(is_semantic_version("1.4.2"));
    assert!(is_semantic_version("1.5.0-beta.1"));
    assert!(!is_semantic_version("1.4"));
    assert!(!is_semantic_version("1.4.x"));
    assert!(contains_version_literal("Version: 1.4.2"));
    assert!(!contains_version_literal("MinVersion=10.0"));
    assert!(!contains_version_literal("on 127.0.0.1 and"));
    assert!(is_date("2026-12-07"));
    assert!(!is_date("2026-13-01"));
    assert!(!is_date("2026-12-7"));
    assert!(!is_date("07.12.2026"));
    assert!(!is_date("2026-12-07 (beta)"));
}
