//! Validate OKF frontmatter and reserved-file shape for content documents.
//!
//! Usage:
//!
//! ```text
//! rust-script scripts/okf-validate.rs [--root <path>]
//! ```
//!
//! Checks every direct `*.md` child of `adr/`, `chats/`, `notes/`, and
//! `reports/`:
//!
//! - required frontmatter keys: `type`, `title`, `description`, `tags`,
//!   `generated` (`by` and `at`);
//! - `generated.at` is RFC 3339 with an explicit numeric offset (no `Z`);
//! - `tags` is 1-5 lowercase kebab-case values;
//! - `type` and `status` are in the values allowed by `AGENTS.md`;
//! - the first body line is an `##` heading.
//!
//! Reserved files (`index.md`, `log.md`) are checked separately: no
//! frontmatter and a leading `#` heading. `templates/` is skipped because it
//! contains placeholders.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const CONTENT_DIRS: [&str; 4] = ["adr", "chats", "notes", "reports"];
/// Directory contract: a content file must declare the type its directory names.
const DIR_TYPES: [(&str, &str); 4] = [
    ("adr", "ADR"),
    ("chats", "Chat"),
    ("notes", "Note"),
    ("reports", "Report"),
];
/// Reserved files at the repository root that still need a shape check.
const ROOT_FILES: [&str; 5] = ["README.md", "AGENTS.md", "todo.md", "index.md", "log.md"];
const TYPES: [&str; 7] = [
    "Note",
    "Chat",
    "Reference",
    "ADR",
    "Report",
    "Playbook",
    "Todo",
];
const STATUSES: [&str; 5] = ["draft", "review", "proposed", "approved", "deprecated"];

#[derive(Debug)]
struct Failure {
    file: String,
    message: String,
}

fn main() -> ExitCode {
    match run() {
        Ok(0) => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("okf-validate: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<usize, String> {
    let mut root = PathBuf::from(".");
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => {
                let value = args.next().ok_or("--root requires a path")?;
                root = PathBuf::from(value);
            }
            "--help" | "-h" => {
                println!("Usage: okf-validate.rs [--root <path>]");
                return Ok(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    let mut checked = 0usize;
    let mut failures = Vec::new();
    for dir in CONTENT_DIRS {
        let path = root.join(dir);
        if !path.is_dir() {
            continue;
        }
        let mut entries = fs::read_dir(&path)
            .map_err(|e| format!("read {}: {e}", path.display()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let file = entry.path();
            if file.extension().and_then(|ext| ext.to_str()) != Some("md") {
                continue;
            }
            let name = file
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            let text =
                fs::read_to_string(&file).map_err(|e| format!("read {}: {e}", file.display()))?;
            if name == "index.md" || name == "log.md" {
                checked += 1;
                if let Err(message) = validate_reserved(&text) {
                    failures.push(Failure {
                        file: display(&file),
                        message,
                    });
                }
                if let Some(found) = find_local_path(&text) {
                    failures.push(Failure {
                        file: display(&file),
                        message: format!(
                            "local absolute path leaked: `{found}`; fix: replace /home/<user>/ with ~/ or inline code"
                        ),
                    });
                }
                continue;
            }
            checked += 1;
            if let Err(message) = validate_concept(&text) {
                failures.push(Failure {
                    file: display(&file),
                    message: message.clone(),
                });
                continue;
            }
            for message in validate_file_rules(&root, &file, name, &text) {
                failures.push(Failure {
                    file: display(&file),
                    message,
                });
            }
        }
    }

    // Root operational files: shape + no local absolute paths.
    for name in ROOT_FILES {
        let file = root.join(name);
        if !file.is_file() {
            continue;
        }
        checked += 1;
        let text =
            fs::read_to_string(&file).map_err(|e| format!("read {}: {e}", file.display()))?;
        // README/AGENTS/todo carry Playbook/Todo frontmatter; index/log must not.
        let messages = if name == "index.md" || name == "log.md" {
            validate_reserved(&text)
                .err()
                .into_iter()
                .collect::<Vec<_>>()
        } else if normalize_text(&text).starts_with("---\n") {
            validate_concept(&text)
                .err()
                .into_iter()
                .collect::<Vec<_>>()
        } else {
            validate_reserved(&text)
                .err()
                .into_iter()
                .collect::<Vec<_>>()
        };
        for message in messages {
            failures.push(Failure {
                file: display(&file),
                message,
            });
        }
        if let Some(found) = find_local_path(&text) {
            failures.push(Failure {
                file: display(&file),
                message: format!(
                    "local absolute path leaked: `{found}`; fix: replace /home/<user>/ with ~/ or inline code"
                ),
            });
        }
        for message in validate_markdown_links(&root, &file, &text) {
            failures.push(Failure {
                file: display(&file),
                message,
            });
        }
    }

    for failure in &failures {
        eprintln!("{}: {}", failure.file, failure.message);
    }
    if failures.is_empty() {
        println!("okf-validate: {checked} files OK");
    } else {
        eprintln!(
            "okf-validate: {} error(s) in {checked} files",
            failures.len()
        );
    }
    Ok(failures.len())
}

fn display(path: &Path) -> String {
    path.display().to_string()
}

/// Rules that need the path, not only the text: directory/type agreement,
/// filename convention, local absolute paths, and repo-relative links.
fn validate_file_rules(root: &Path, file: &Path, name: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let dir = file
        .parent()
        .and_then(|parent| parent.file_name())
        .and_then(|value| value.to_str())
        .unwrap_or_default();

    // Directory and declared type must agree.
    if let Some((_, expected)) = DIR_TYPES.iter().find(|(d, _)| *d == dir) {
        let normalized = normalize_text(text);
        let (frontmatter, _) = match split_frontmatter(&normalized) {
            Ok(value) => value,
            Err(message) => {
                out.push(message);
                return out;
            }
        };
        let fields = top_level_fields(frontmatter);
        let kind = fields.get("type").copied().unwrap_or_default();
        if kind != *expected && kind != "Reference" {
            out.push(format!(
                "type `{kind}` does not match directory `{dir}` (expected `{expected}`); fix: set type to {expected} or move the file"
            ));
        }
    }

    // Filename convention.
    let stem = name.trim_end_matches(".md");
    let valid_name = if dir == "adr" {
        is_valid_adr_stem(stem)
    } else {
        has_date_prefix(stem)
    };
    if !valid_name {
        out.push(format!(
            "filename does not follow the convention; fix: rename to YYYY-MM-DD-kebab.md (or ADR-XXX-kebab.md), found `{name}`"
        ));
    }

    // Local absolute paths must not be committed.
    if let Some(found) = find_local_path(text) {
        out.push(format!(
            "local absolute path leaked: `{found}`; fix: replace /home/<user>/ with ~/ or inline code"
        ));
    }

    out.extend(validate_markdown_links(root, file, text));
    out
}

/// Repo-relative Markdown links must resolve inside the repository root.
fn validate_markdown_links(root: &Path, file: &Path, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let root_canon = root.canonicalize().ok();
    for raw_target in markdown_links(text) {
        let target = raw_target
            .strip_prefix('<')
            .and_then(|s| s.strip_suffix('>'))
            .unwrap_or(&raw_target);
        if target.starts_with("http://")
            || target.starts_with("https://")
            || target.starts_with('#')
            || target.starts_with("mailto:")
        {
            continue;
        }
        if target.contains("://") || target.starts_with('/') || target.starts_with('~') {
            out.push(format!(
                "link escapes the repository: `{target}`; fix: link an existing repo file or rewrite as inline code"
            ));
            continue;
        }
        let path_part = target
            .split('#')
            .next()
            .unwrap_or("")
            .split('?')
            .next()
            .unwrap_or("");
        if path_part.is_empty() {
            continue;
        }
        let resolved = file.parent().unwrap_or(root).join(path_part);
        if !resolved.exists() {
            out.push(format!(
                "relative link does not resolve: `{target}`; fix: link an existing repo file or rewrite as inline code"
            ));
            continue;
        }
        if let (Some(ref rc), Ok(tc)) = (&root_canon, resolved.canonicalize()) {
            if !tc.starts_with(rc) {
                out.push(format!(
                    "link escapes the repository: `{target}`; fix: link an existing repo file or rewrite as inline code"
                ));
            }
        }
    }
    out
}

fn is_valid_adr_stem(stem: &str) -> bool {
    let mut parts = stem.splitn(3, '-');
    let prefix = parts.next().unwrap_or("");
    let num = parts.next().unwrap_or("");
    let slug = parts.next().unwrap_or("");
    prefix == "ADR" && !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) && is_kebab(slug)
}

fn has_date_prefix(stem: &str) -> bool {
    let bytes = stem.as_bytes();
    if bytes.len() < 11 {
        return false;
    }
    let date = &stem[..10];
    let digits = date.bytes().enumerate().all(|(i, b)| {
        if i == 4 || i == 7 {
            b == b'-'
        } else {
            b.is_ascii_digit()
        }
    });
    digits && stem.as_bytes().get(10) == Some(&b'-')
}

/// First local absolute path that names a real user home.
fn find_local_path(text: &str) -> Option<String> {
    for line in text.lines() {
        for marker in ["C:\\Users\\", "C:/Users/", "/home/", "/Users/"] {
            let mut from = 0;
            while let Some(pos) = line[from..].find(marker) {
                let start = from + pos;
                let rest = &line[start + marker.len()..];
                let user: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                    .collect();
                let allowed = ["USER", "user", "example", "<user>"];
                if !user.is_empty() && !allowed.contains(&user.as_str()) && !user.starts_with('<') {
                    return Some(format!("{marker}{user}"));
                }
                from = start + marker.len();
            }
        }
    }
    None
}

/// Markdown link targets in a body (code spans and fenced blocks excluded).
fn markdown_links(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_fence = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let mut offset = 0usize;
        while let Some(rel_open) = line[offset..].find("](") {
            let open = offset + rel_open;
            let after = &line[open + 2..];
            let Some(close) = after.find(')') else { break };
            let target = after[..close].split_whitespace().next().unwrap_or("");
            // Skip inline code spans using cumulative backtick parity from the start of the line.
            let backticks = line[..open].chars().filter(|c| *c == '`').count();
            if backticks % 2 == 0 && !target.is_empty() {
                out.push(target.to_string());
            }
            offset = open + 2 + close + 1;
        }
    }
    out
}

fn normalize_text(text: &str) -> std::borrow::Cow<'_, str> {
    let stripped = text.strip_prefix('\u{feff}').unwrap_or(text);
    if stripped.contains("\r\n") {
        std::borrow::Cow::Owned(stripped.replace("\r\n", "\n"))
    } else {
        std::borrow::Cow::Borrowed(stripped)
    }
}

fn validate_reserved(text: &str) -> Result<(), String> {
    let normalized = normalize_text(text);
    if normalized.starts_with("---\n") {
        return Err("reserved file must not have frontmatter".into());
    }
    let first = normalized
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("");
    if !first.starts_with("# ") {
        return Err(format!(
            "reserved file must start with an H1, found: {first:.40}"
        ));
    }
    Ok(())
}

fn validate_concept(text: &str) -> Result<(), String> {
    let normalized = normalize_text(text);
    let (frontmatter, body) = split_frontmatter(&normalized)?;
    let fields = top_level_fields(frontmatter);

    for key in ["type", "title", "description"] {
        if fields.get(key).is_none_or(|value| value.is_empty()) {
            return Err(format!("missing or empty `{key}`"));
        }
    }
    let kind = fields.get("type").copied().unwrap_or_default();
    if !TYPES.contains(&kind) {
        return Err(format!("unsupported type: {kind}"));
    }
    if let Some(status) = fields.get("status") {
        if !STATUSES.contains(status) {
            return Err(format!("unsupported status: {status}"));
        }
    }

    let tags = tag_values(frontmatter);
    if tags.is_empty() || tags.len() > 5 {
        return Err(format!(
            "tags must contain 1-5 values, found {}",
            tags.len()
        ));
    }
    for tag in &tags {
        if !is_kebab(tag) {
            return Err(format!("tag is not lowercase kebab-case: {tag}"));
        }
    }

    let generated = generated_values(frontmatter)?;
    if generated.0.is_empty() {
        return Err("generated.by is missing or empty".into());
    }
    if !is_rfc3339_with_offset(&generated.1) {
        return Err(format!(
            "generated.at must be RFC 3339 with an explicit offset: {}",
            generated.1
        ));
    }

    let first = body
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("");
    if !first.starts_with("## ") {
        return Err(format!("first body line must be an H2, found: {first:.40}"));
    }
    Ok(())
}

fn split_frontmatter(text: &str) -> Result<(&str, &str), String> {
    let rest = text
        .strip_prefix("---\n")
        .ok_or("frontmatter must start with ---")?;
    let end = rest
        .find("\n---\n")
        .ok_or("frontmatter is not closed with ---")?;
    Ok((&rest[..end], &rest[end + 5..]))
}

fn top_level_fields(frontmatter: &str) -> std::collections::BTreeMap<&str, &str> {
    let mut fields = std::collections::BTreeMap::new();
    for line in frontmatter.lines() {
        if line.starts_with(' ') || line.starts_with('\t') {
            continue;
        }
        if let Some((key, value)) = line.split_once(':') {
            fields.insert(key.trim(), unquote(value.trim()));
        }
    }
    fields
}

fn tag_values(frontmatter: &str) -> Vec<&str> {
    let mut tags = Vec::new();
    let mut inside = false;
    for line in frontmatter.lines() {
        if line.trim() == "tags:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if let Some(item) = line.trim().strip_prefix("- ") {
            tags.push(unquote(item.trim()));
            continue;
        }
        if !line.starts_with(' ') {
            break;
        }
    }
    tags
}

fn generated_values(frontmatter: &str) -> Result<(&str, &str), String> {
    let mut inside = false;
    let mut by = "";
    let mut at = "";
    for line in frontmatter.lines() {
        if line.trim() == "generated:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if !line.starts_with(' ') {
            break;
        }
        let Some((key, value)) = line.trim().split_once(':') else {
            continue;
        };
        match key.trim() {
            "by" => by = unquote(value.trim()),
            "at" => at = unquote(value.trim()),
            _ => {}
        }
    }
    if !inside {
        return Err("missing generated block".into());
    }
    Ok((by, at))
}

fn unquote(value: &str) -> &str {
    value.trim_matches('"').trim_matches('\'')
}

fn is_kebab(tag: &str) -> bool {
    if tag.is_empty() || tag.starts_with('-') || tag.ends_with('-') {
        return false;
    }
    let mut previous_dash = false;
    for byte in tag.bytes() {
        match byte {
            b'a'..=b'z' | b'0'..=b'9' => previous_dash = false,
            b'-' if !previous_dash => previous_dash = true,
            _ => return false,
        }
    }
    true
}

fn is_rfc3339_with_offset(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 25 {
        return false;
    }
    let date_ok = bytes.get(4) == Some(&b'-')
        && bytes.get(7) == Some(&b'-')
        && bytes.get(10) == Some(&b'T')
        && bytes.get(13) == Some(&b':')
        && bytes.get(16) == Some(&b':');
    if !date_ok {
        return false;
    }
    let digits = |range: std::ops::Range<usize>| {
        bytes
            .get(range)
            .is_some_and(|slice| slice.iter().all(u8::is_ascii_digit))
    };
    if !(digits(0..4)
        && digits(5..7)
        && digits(8..10)
        && digits(11..13)
        && digits(14..16)
        && digits(17..19))
    {
        return false;
    }
    let number_u8 = |range: std::ops::Range<usize>| -> Option<u8> {
        std::str::from_utf8(bytes.get(range)?)
            .ok()?
            .parse::<u8>()
            .ok()
    };
    let year = match bytes
        .get(0..4)
        .and_then(|slice| std::str::from_utf8(slice).ok())
    {
        Some(text) => match text.parse::<u16>() {
            Ok(year) => year,
            Err(_) => return false,
        },
        None => return false,
    };
    let (month, day) = match (number_u8(5..7), number_u8(8..10)) {
        (Some(month), Some(day)) => (month, day),
        _ => return false,
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    if day < 1 || day > days_in_month {
        return false;
    }
    if number_u8(11..13).map_or(true, |hour| hour > 23)
        || number_u8(14..16).map_or(true, |minute| minute > 59)
        || number_u8(17..19).map_or(true, |second| second > 59)
    {
        return false;
    }
    let middle = &bytes[19..bytes.len() - 6];
    let frac_ok = middle.is_empty()
        || (middle.len() >= 2 && middle[0] == b'.' && middle[1..].iter().all(u8::is_ascii_digit));
    if !frac_ok {
        return false;
    }
    let offset = &bytes[bytes.len() - 6..];
    (offset[0] == b'+' || offset[0] == b'-')
        && offset[3] == b':'
        && offset[1].is_ascii_digit()
        && offset[2].is_ascii_digit()
        && offset[4].is_ascii_digit()
        && offset[5].is_ascii_digit()
        && number_u8(bytes.len() - 5..bytes.len() - 3).is_some_and(|hour| hour <= 23)
        && number_u8(bytes.len() - 2..bytes.len()).is_some_and(|minute| minute <= 59)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc3339_rejects_garbage_and_accepts_fractional() {
        assert!(is_rfc3339_with_offset("2026-12-17T01:23:45+09:00"));
        assert!(is_rfc3339_with_offset("2026-12-17T01:23:45.123456-05:00"));
        assert!(!is_rfc3339_with_offset("2026-12-17T01:23:45GARBAGE+09:00"));
        assert!(!is_rfc3339_with_offset("2026-12-17T01:23:45.+09:00"));
        assert!(!is_rfc3339_with_offset("2026-12-17T01:23:45Z"));
        assert!(!is_rfc3339_with_offset("2026-12-17T01:23:45+25:00"));
    }

    #[test]
    fn adr_stem_requires_numeric_id() {
        assert!(is_valid_adr_stem("ADR-001-combini-e-receipt"));
        assert!(!is_valid_adr_stem("ADR-foo-bar"));
        assert!(!is_valid_adr_stem("ADR--bar"));
        assert!(!is_valid_adr_stem("ADR-001-BadCase"));
    }

    #[test]
    fn proposed_status_is_accepted() {
        let doc = "---
type: ADR
title: \"T\"
description: \"D\"
tags:
  - adr
generated:
  by: test
  at: \"2026-12-29T14:55:00+09:00\"
status: proposed
---

## Body
";
        assert!(validate_concept(doc).is_ok());
    }

    #[test]
    fn markdown_links_respects_cumulative_backticks() {
        let line = "See [ok](a.md) and `[ignored](b.md)` then [also-ok](c.md).";
        assert_eq!(markdown_links(line), vec!["a.md", "c.md"]);
        let line2 = "Code `prefix [x](a.md) and [y](b.md)` end";
        assert!(markdown_links(line2).is_empty());
    }

    #[test]
    fn repo_relative_link_escape_and_fragment_check() {
        let tmp = std::env::temp_dir().join(format!("okf-validate-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let root = tmp.join("repo");
        let notes = root.join("notes");
        let outside = tmp.join("outside.md");
        fs::create_dir_all(&notes).unwrap();
        fs::write(
            &outside,
            "# outside
",
        )
        .unwrap();
        fs::write(
            root.join("README.md"),
            "# readme
",
        )
        .unwrap();

        let doc = notes.join("2026-12-17-sample.md");
        let text = r#"---
type: Note
title: "T"
description: "D"
tags:
  - okf
generated:
  by: test
  at: "2026-12-17T01:00:00+09:00"
---

## Body

[ok](../README.md#sec) [esc](../../outside.md)
"#;
        fs::write(&doc, text).unwrap();

        let errs = validate_file_rules(&root, &doc, "2026-12-17-sample.md", text);
        let _ = fs::remove_dir_all(&tmp);
        assert_eq!(errs.len(), 1, "expected only escape error, got: {errs:?}");
        assert!(
            errs[0].contains("link escapes the repository"),
            "got: {:?}",
            errs
        );
    }

    #[test]
    fn concept_and_reserved_handle_bom_and_crlf() {
        let concept = "\u{feff}---\r\ntype: Note\r\ntitle: \"T\"\r\ndescription: \"D\"\r\ntags:\r\n  - okf\r\ngenerated:\r\n  by: test\r\n  at: \"2026-12-19T02:00:00+09:00\"\r\n---\r\n\r\n## Heading\r\n";
        assert!(validate_concept(concept).is_ok());

        let reserved = "\u{feff}# Index\r\n\r\nBody\r\n";
        assert!(validate_reserved(reserved).is_ok());

        let bad_reserved = "\u{feff}---\r\ntype: Note\r\n---\r\n# Index\r\n";
        assert!(validate_reserved(bad_reserved).is_err());
    }

    #[test]
    fn find_local_path_detects_unix_and_windows_homes() {
        assert_eq!(
            find_local_path("see /home/alice/project"),
            Some("/home/alice".to_string())
        );
        assert_eq!(
            find_local_path(r"see C:\Users\alice\project"),
            Some(r"C:\Users\alice".to_string())
        );
        assert_eq!(
            find_local_path("see C:/Users/alice/project"),
            Some("C:/Users/alice".to_string())
        );
        assert_eq!(find_local_path("see /home/USER/project"), None);
        assert_eq!(find_local_path(r"see C:\Users\<user>\project"), None);
    }
}
