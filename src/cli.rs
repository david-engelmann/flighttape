//! flighttape command line.
//!
//! Commands: convert, convert-dir, validate, play,
//! digest, verify, compare, rollup, slice, screen.
//!
//! Read failures, missing sources, entries in a
//! converted directory that are not files, and output
//! write failures are named errors with exit 1, never
//! tracebacks (FT-21), and the converter and validator
//! behind these commands never raise on malformed
//! input (FT-18, FT-19).

use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::compare::compare_tapes;
use crate::convert::{convert_file_with, ConvertOptions, Harness};
use crate::dumps::dumps_indent;
use crate::export_html::render_tape_html;
use crate::helptext::{sub_help, sub_usage, TOP_HELP, TOP_USAGE};
use crate::identity::tape_digest;
use crate::json::{parse, ParseError};
use crate::play::render_tape;
use crate::rollup::rollup_report;
use crate::screen::screen_tape;
use crate::slice::{check_selection, parse_bound, slice_tape, SliceErrorOrDigest};
use crate::validate::validate_tape;
use crate::value::{object, Text, Value};

fn out_line(text: &str) -> std::io::Result<()> {
    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(text.as_bytes())?;
    handle.write_all(b"\n")?;
    handle.flush()
}

fn out_raw(text: &str) -> std::io::Result<()> {
    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(text.as_bytes())?;
    handle.flush()
}

fn err_line(text: &str) {
    let stderr = std::io::stderr();
    let mut handle = stderr.lock();
    let _ = handle.write_all(text.as_bytes());
    let _ = handle.write_all(b"\n");
    let _ = handle.flush();
}

/// The loader's outcome: a tape, or FAILED with the
/// loader's own phrase for the failure. A file holding
/// the JSON value null loads as a null tape, which the
/// validator names, not a load failure.
enum Load {
    Tape(Value),
    Failed(&'static str),
}

fn load(path: &Path) -> Load {
    let data = match std::fs::read(path) {
        Ok(data) => data,
        Err(_) => return Load::Failed("cannot read the tape file"),
    };
    let text = match String::from_utf8(data) {
        Ok(text) => text,
        Err(_) => return Load::Failed("the file is not valid UTF-8"),
    };
    match parse(&text) {
        Ok(tape) => Load::Tape(tape),
        Err(ParseError::TooLarge) => Load::Failed("the file holds a number too large to read"),
        Err(ParseError::Invalid) => Load::Failed("the file is not valid JSON"),
    }
}

fn print_load_failure(path: &str, reason: &str) {
    if reason == "cannot read the tape file" {
        err_line(&format!("error, {}, {}", reason, path));
    } else {
        err_line(&format!("defect, {}, {}", reason, path));
    }
}

fn read_tape(path: &str) -> Load {
    match load(Path::new(path)) {
        Load::Failed(reason) => {
            print_load_failure(path, reason);
            Load::Failed(reason)
        }
        tape => tape,
    }
}

fn digest_of(tape: &Value) -> Option<String> {
    match tape_digest(tape) {
        Ok(digest) => Some(digest),
        Err(error) => {
            err_line(&format!("error, the tape cannot be digested, {}", error.0));
            None
        }
    }
}

fn report_defects(path: &str, tape: &Value) -> Vec<String> {
    let defects = validate_tape(tape);
    if !defects.is_empty() {
        err_line(&format!("error, {} is not a valid tape", path));
        for defect in &defects {
            err_line(&format!("defect, {}", defect));
        }
    }
    defects
}

fn digest_or_refuse(path: &str, tape: &Value) -> Option<String> {
    match tape_digest(tape) {
        Ok(digest) => Some(digest),
        Err(error) => {
            err_line(&format!("error, {} cannot be digested, {}", path, error.0));
            None
        }
    }
}

fn convert_one(source: &str, output: Option<&str>, opts: ConvertOptions) -> i32 {
    let source_path = Path::new(source);
    if !source_path.is_file() {
        err_line(&format!("error, no such source file, {}", source));
        return 1;
    }
    if let Some(output) = output {
        match paths_alias(Path::new(output), source_path) {
            None => {
                err_line(&format!(
                    "error, the output path cannot be resolved, {}",
                    output
                ));
                return 1;
            }
            Some(true) => {
                err_line("error, convert output never overwrites the source file");
                return 1;
            }
            Some(false) => {}
        }
    }
    let tape = match convert_file_with(source_path, opts) {
        Ok(tape) => tape,
        Err(_) => {
            err_line(&format!("error, cannot read the source file, {}", source));
            return 1;
        }
    };
    let defects = validate_tape(&tape);
    if !defects.is_empty() {
        for defect in &defects {
            err_line(&format!("defect, {}", defect));
        }
        return 1;
    }
    let text = dumps_indent(&tape);
    match output {
        Some(output) => {
            let body = format!("{}\n", text);
            if write_file_atomically(Path::new(output), &body).is_err() {
                err_line(&format!("error, cannot write the tape file, {}", output));
                return 1;
            }
        }
        None => {
            if out_line(&text).is_err() {
                err_line("error, cannot write the tape to stdout");
                return 1;
            }
        }
    }
    0
}

/// Join a directory and a name the way pathlib prints
/// the joined path.
pub(crate) fn path_display(dir: &str, name: &str) -> String {
    let trimmed = dir.trim_end_matches('/');
    if trimmed.is_empty() {
        if dir.starts_with('/') {
            return format!("/{}", name);
        }
        return name.to_string();
    }
    if trimmed == "." {
        return name.to_string();
    }
    let trimmed = trimmed.strip_prefix("./").unwrap_or(trimmed);
    format!("{}/{}", trimmed, name)
}

pub(crate) fn dir_entries(dir: &str, suffix: &str, sorted: bool) -> Vec<(String, PathBuf, bool)> {
    // (file name, full path, is_file) for entries whose
    // name ends with the suffix. Sorted by name when the
    // caller sorts (convert-dir does, as the Python's
    // sorted glob does); rollup passes false and keeps
    // directory read order, the Python glob's own order,
    // which its per-file stderr lines follow.
    let mut entries: Vec<(String, PathBuf, bool)> = Vec::new();
    if let Ok(read) = std::fs::read_dir(dir) {
        for entry in read.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(suffix) {
                let is_file = entry
                    .file_type()
                    .map(|kind| kind.is_file())
                    .unwrap_or(false);
                entries.push((name, entry.path(), is_file));
            }
        }
    }
    if sorted {
        entries.sort_by(|a, b| a.0.cmp(&b.0));
    }
    entries
}

fn convert_dir(source_dir: &str, output_dir: &str, opts: ConvertOptions) -> i32 {
    if !Path::new(source_dir).is_dir() {
        err_line(&format!("error, no such source directory, {}", source_dir));
        return 1;
    }
    let out = Path::new(output_dir);
    if std::fs::create_dir_all(out).is_err() {
        err_line(&format!(
            "error, cannot create the output directory, {}",
            output_dir
        ));
        return 1;
    }
    let mut converted: u64 = 0;
    let mut failed: u64 = 0;
    let mut total_events: u64 = 0;
    let mut files: Vec<Value> = Vec::new();
    let mut entries = dir_entries(source_dir, ".jsonl", true);
    let mut json_entries = dir_entries(source_dir, ".json", true);
    entries.append(&mut json_entries);
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, path, is_file) in entries {
        let display = path_display(source_dir, &name);
        if !is_file {
            err_line(&format!("error, not a file, skipped, {}", display));
            files.push(object(vec![
                ("file", Value::Str(Text::from_str(&name))),
                ("events", Value::Int("0".to_string())),
                ("defects", Value::Array(Vec::new())),
                ("error", Value::Str(Text::from_str("not a file"))),
            ]));
            failed += 1;
            continue;
        }
        let tape = match convert_file_with(&path, opts) {
            Ok(tape) => tape,
            Err(_) => {
                err_line(&format!("error, cannot read the source file, {}", display));
                files.push(object(vec![
                    ("file", Value::Str(Text::from_str(&name))),
                    ("events", Value::Int("0".to_string())),
                    ("defects", Value::Array(Vec::new())),
                    ("error", Value::Str(Text::from_str("cannot read"))),
                ]));
                failed += 1;
                continue;
            }
        };
        let defects = validate_tape(&tape);
        let events_count = tape
            .get("events")
            .and_then(|events| events.as_array())
            .map(|items| items.len() as u64)
            .unwrap_or(0);
        files.push(object(vec![
            ("file", Value::Str(Text::from_str(&name))),
            ("events", Value::Int(events_count.to_string())),
            (
                "defects",
                Value::Array(
                    defects
                        .iter()
                        .map(|defect| Value::Str(Text::from_str(defect)))
                        .collect(),
                ),
            ),
        ]));
        if !defects.is_empty() {
            failed += 1;
        } else {
            converted += 1;
            total_events += events_count;
            let stem = name
                .strip_suffix(".jsonl")
                .or_else(|| name.strip_suffix(".json"))
                .unwrap_or(&name);
            let target = out.join(format!("{}.tape.json", stem));
            let text = format!("{}\n", dumps_indent(&tape));
            if write_file_atomically(&target, &text).is_err() {
                err_line(&format!(
                    "error, cannot write the tape file for, {}",
                    display
                ));
                return 1;
            }
        }
    }
    let summary = object(vec![
        ("converted", Value::Int(converted.to_string())),
        ("failed", Value::Int(failed.to_string())),
        ("events", Value::Int(total_events.to_string())),
        ("files", Value::Array(files)),
    ]);
    let summary_text = format!("{}\n", dumps_indent(&summary));
    if write_file_atomically(&out.join("summary.json"), &summary_text).is_err() {
        err_line(&format!(
            "error, cannot write the summary file in, {}",
            output_dir
        ));
        return 1;
    }
    if out_line(&format!(
        "converted {}, failed {}, events {}",
        converted, failed, total_events
    ))
    .is_err()
    {
        err_line("error, cannot write convert-dir summary to stdout");
        return 1;
    }
    if failed > 0 {
        1
    } else {
        0
    }
}

fn export_html_command(path: &str, output: Option<&str>) -> i32 {
    let source_path = Path::new(path);
    let tape = match read_tape(path) {
        Load::Failed(_) => return 1,
        Load::Tape(tape) => tape,
    };
    let defects = report_defects(path, &tape);
    if !defects.is_empty() {
        return 1;
    }
    let html = match render_tape_html(&tape) {
        Ok(h) => h,
        Err(error) => {
            err_line(&format!("error, {} cannot be digested, {}", path, error.0));
            return 1;
        }
    };
    match output {
        Some(out) => {
            match paths_alias(Path::new(out), source_path) {
                None => {
                    err_line(&format!(
                        "error, the output path cannot be resolved, {}",
                        out
                    ));
                    return 1;
                }
                Some(true) => {
                    err_line("error, export-html output never overwrites the source tape");
                    return 1;
                }
                Some(false) => {}
            }
            if write_file_atomically(Path::new(out), &html).is_err() {
                err_line(&format!("error, cannot write the HTML file, {}", out));
                return 1;
            }
            0
        }
        None => {
            if out_raw(&html).is_err() {
                err_line("error, cannot write HTML viewer to stdout");
                return 1;
            }
            0
        }
    }
}

fn compare_has_diff(report: &Value) -> bool {
    let outcome_changed = report
        .get("outcome")
        .and_then(|o| o.get("changed"))
        .map(|v| v == &Value::Bool(true))
        .unwrap_or(false);
    if outcome_changed {
        return true;
    }
    let Some(events) = report.get("events") else {
        return false;
    };
    for key in ["changed", "added", "removed"] {
        if events
            .get(key)
            .and_then(|v| v.as_array())
            .map(|items| !items.is_empty())
            .unwrap_or(false)
        {
            return true;
        }
    }
    false
}

fn compare_command(first_path: &str, second_path: &str, check: bool) -> i32 {
    let mut sides: Vec<(&str, Load)> = Vec::new();
    let mut refused = false;
    for path in [first_path, second_path] {
        let tape = read_tape(path);
        if matches!(tape, Load::Failed(_)) {
            refused = true;
        }
        sides.push((path, tape));
    }
    let mut tapes: Vec<Value> = Vec::new();
    for (path, tape) in &sides {
        match tape {
            Load::Failed(_) => {}
            Load::Tape(tape) => {
                if !report_defects(path, tape).is_empty() {
                    refused = true;
                    continue;
                }
                if digest_or_refuse(path, tape).is_none() {
                    refused = true;
                    continue;
                }
                tapes.push(tape.clone());
            }
        }
    }
    if refused {
        return 1;
    }
    let report = compare_tapes(&tapes[0], &tapes[1]).expect("digest-checked sides");
    if out_line(&dumps_indent(&report)).is_err() {
        err_line("error, cannot write comparison report to stdout");
        return 1;
    }
    if check && compare_has_diff(&report) {
        1
    } else {
        0
    }
}

fn rollup_command(source_dir: &str) -> i32 {
    let root = Path::new(source_dir);
    if !root.is_dir() {
        err_line(&format!("error, no such source directory, {}", source_dir));
        return 1;
    }
    let mut records: Vec<Value> = Vec::new();
    for (name, path, is_file) in dir_entries(source_dir, ".json", false) {
        let display = path_display(source_dir, &name);
        if !is_file {
            err_line(&format!("error, not a file, skipped, {}", display));
            records.push(object(vec![
                ("file", Value::Str(Text::from_str(&name))),
                ("reason", Value::Str(Text::from_str("not a file"))),
            ]));
            continue;
        }
        match load(&path) {
            Load::Failed(reason) => {
                print_load_failure(&display, reason);
                records.push(object(vec![
                    ("file", Value::Str(Text::from_str(&name))),
                    ("reason", Value::Str(Text::from_str("unreadable"))),
                    ("error", Value::Str(Text::from_str(reason))),
                ]));
            }
            Load::Tape(tape) => {
                let defects = report_defects(&display, &tape);
                if !defects.is_empty() {
                    records.push(object(vec![
                        ("file", Value::Str(Text::from_str(&name))),
                        ("reason", Value::Str(Text::from_str("invalid"))),
                        (
                            "defects",
                            Value::Array(
                                defects
                                    .iter()
                                    .map(|defect| Value::Str(Text::from_str(defect)))
                                    .collect(),
                            ),
                        ),
                    ]));
                    continue;
                }
                match tape_digest(&tape) {
                    Err(error) => {
                        err_line(&format!(
                            "error, {} cannot be digested, {}",
                            display, error.0
                        ));
                        records.push(object(vec![
                            ("file", Value::Str(Text::from_str(&name))),
                            ("reason", Value::Str(Text::from_str("undigestible"))),
                            ("error", Value::Str(Text::from_str(&error.0))),
                        ]));
                    }
                    Ok(digest) => {
                        records.push(object(vec![
                            ("file", Value::Str(Text::from_str(&name))),
                            ("tape", tape),
                            ("digest", Value::Str(Text::from_str(&digest))),
                        ]));
                    }
                }
            }
        }
    }
    let report = rollup_report(records, source_dir);
    if out_line(&dumps_indent(&report)).is_err() {
        err_line("error, cannot write rollup report to stdout");
        return 1;
    }
    let excluded = report
        .get("excluded")
        .and_then(|excluded| excluded.as_array())
        .map(|items| items.len())
        .unwrap_or(0);
    if excluded > 0 {
        1
    } else {
        0
    }
}

fn slice_command(
    path: &str,
    output: Option<&str>,
    from_text: Option<&str>,
    to_text: Option<&str>,
    kinds: Option<Vec<String>>,
) -> i32 {
    if let Some(output) = output {
        match paths_alias(Path::new(output), Path::new(path)) {
            None => {
                err_line(&format!(
                    "error, the output path cannot be resolved, {}",
                    output
                ));
                return 1;
            }
            Some(true) => {
                err_line("error, slice output never overwrites the source tape");
                return 1;
            }
            Some(false) => {}
        }
    }
    let (from_bound, to_bound) = match (
        parse_bound(from_text, "--from"),
        parse_bound(to_text, "--to"),
    ) {
        (Ok(from_bound), Ok(to_bound)) => (from_bound, to_bound),
        (Err(error), _) | (_, Err(error)) => {
            err_line(&format!("error, {}", error.0));
            return 1;
        }
    };
    if let Err(error) = check_selection(from_bound.as_ref(), to_bound.as_ref(), kinds.as_deref()) {
        err_line(&format!("error, {}", error.0));
        return 1;
    }
    let from_seq = from_bound.map(|bound| bound.value);
    let to_seq = to_bound.map(|bound| bound.value);
    let tape = match read_tape(path) {
        Load::Failed(_) => return 1,
        Load::Tape(tape) => tape,
    };
    if !report_defects(path, &tape).is_empty() {
        return 1;
    }
    let result = match slice_tape(&tape, from_seq, to_seq, kinds) {
        Ok(result) => result,
        Err(SliceErrorOrDigest::Slice(error)) => {
            err_line(&format!("error, {}", error.0));
            return 1;
        }
        Err(SliceErrorOrDigest::Digest(error)) => {
            err_line(&format!("error, {} cannot be digested, {}", path, error.0));
            return 1;
        }
    };
    let defects = validate_tape(&result);
    if !defects.is_empty() {
        err_line("error, the slice is not a valid tape");
        for defect in &defects {
            err_line(&format!("defect, {}", defect));
        }
        return 1;
    }
    let text = format!("{}\n", dumps_indent(&result));
    match output {
        Some(output) => {
            if write_file_atomically(Path::new(output), &text).is_err() {
                err_line(&format!("error, cannot write the tape file, {}", output));
                return 1;
            }
        }
        None => {
            let stdout = std::io::stdout();
            let mut handle = stdout.lock();
            if handle.write_all(text.as_bytes()).is_err() || handle.flush().is_err() {
                err_line("error, cannot write the tape to stdout");
                return 1;
            }
        }
    }
    0
}

/// Resolve a path the way pathlib's resolve does for
/// the screen guard: absolute, with symlinks in the
/// existing prefix resolved and the rest lexical.
/// Whether two existing paths name the same file,
/// the os.path.samefile test: device and inode.
#[cfg(unix)]
fn same_file(first: &Path, second: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (std::fs::metadata(first), std::fs::metadata(second)) {
        (Ok(a), Ok(b)) => a.dev() == b.dev() && a.ino() == b.ino(),
        _ => false,
    }
}

#[cfg(not(unix))]
fn same_file(_first: &Path, _second: &Path) -> bool {
    false
}

/// Resolve a path the way the guard needs, or None
/// when resolution itself fails, as it does on a
/// symlink loop (the Python's resolve raises there
/// and the command names the path unresolvable).
fn resolve_lexical(path: &Path) -> Option<PathBuf> {
    if let Ok(canonical) = std::fs::canonicalize(path) {
        return Some(canonical);
    }
    if let Err(error) = std::fs::canonicalize(path) {
        if error.raw_os_error() == Some(libc_eloop()) {
            return None;
        }
    }
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("/"))
            .join(path)
    };
    // Canonicalize the longest existing ancestor and
    // re-attach the remainder, normalizing . and ...
    let mut existing = absolute.clone();
    let mut remainder: Vec<std::ffi::OsString> = Vec::new();
    loop {
        if let Ok(canonical) = std::fs::canonicalize(&existing) {
            let mut resolved = canonical;
            for part in remainder.iter().rev() {
                resolved.push(part);
            }
            return Some(normalize_lexical(&resolved));
        }
        if std::fs::symlink_metadata(&existing).is_ok() {
            if let Err(error) = std::fs::canonicalize(&existing) {
                if error.raw_os_error() == Some(libc_eloop()) {
                    return None;
                }
            }
        }
        match existing.file_name() {
            Some(name) => {
                remainder.push(name.to_os_string());
                existing = existing
                    .parent()
                    .map(|parent| parent.to_path_buf())
                    .unwrap_or_else(|| PathBuf::from("/"));
            }
            None => return Some(normalize_lexical(&absolute)),
        }
    }
}

/// The ELOOP errno without a libc dependency.
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
fn libc_eloop() -> i32 {
    62
}

#[cfg(not(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
)))]
fn libc_eloop() -> i32 {
    40
}

fn normalize_lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            part => out.push(part.as_os_str()),
        }
    }
    out
}

/// Absolutize a path lexically, the way os.path.abspath
/// does for tempfile's dir argument: join the current
/// directory when relative, then normalize, with no
/// link resolution (FT-75). A failed current directory
/// read fails the call, as it does in the oracle.
fn lexical_abspath(path: &Path) -> std::io::Result<PathBuf> {
    if path.as_os_str().is_empty() {
        return std::env::current_dir();
    }
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    Ok(normalize_lexical(&absolute))
}

/// One drawn temp suffix, exactly eight characters
/// (FT-74). The draw mixes the process id, the wall
/// clock, and the attempt counter through SHA-256 and
/// renders four bytes as hex, so successive attempts
/// and successive processes draw independently.
fn temp_suffix(attempt: u64, parent: &Path, name: &OsStr) -> String {
    use sha2::{Digest, Sha256};
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    let mut hasher = Sha256::new();
    hasher.update(std::process::id().to_le_bytes());
    hasher.update(nanos.to_le_bytes());
    hasher.update(attempt.to_le_bytes());
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        hasher.update(parent.as_os_str().as_bytes());
        hasher.update(name.as_bytes());
    }
    #[cfg(not(unix))]
    {
        hasher.update(parent.to_string_lossy().as_bytes());
        hasher.update(name.to_string_lossy().as_bytes());
    }
    let digest = hasher.finalize();
    digest[..4]
        .iter()
        .map(|byte| format!("{:02x}", byte))
        .collect()
}

/// Assemble a temp candidate from raw bytes end to end
/// (FT-77): the parent, the output name, a dot, and the
/// drawn suffix, with no lossy text conversion.
fn temp_candidate(parent: &Path, name: &OsStr, suffix: &str) -> PathBuf {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::ffi::OsStringExt;
        let mut bytes = parent.as_os_str().as_bytes().to_vec();
        if !bytes.is_empty() && bytes.last() != Some(&b'/') {
            bytes.push(b'/');
        }
        bytes.extend_from_slice(name.as_bytes());
        bytes.push(b'.');
        bytes.extend_from_slice(suffix.as_bytes());
        PathBuf::from(std::ffi::OsString::from_vec(bytes))
    }
    #[cfg(not(unix))]
    {
        parent.join(format!("{}.{}", name.to_string_lossy(), suffix))
    }
}

/// Whether two paths resolve to the same file or alias lexically.
/// Returns None if either path cannot be resolved (for example, a symlink loop).
pub(crate) fn paths_alias(first: &Path, second: &Path) -> Option<bool> {
    let resolved_first = resolve_lexical(first)?;
    let resolved_second = resolve_lexical(second)?;
    Some(
        resolved_first == resolved_second
            || (first.exists() && second.exists() && same_file(first, second)),
    )
}

/// Write a file atomically via a sibling exclusive temp file (mode 0600 on Unix)
/// renamed over the target output path.
pub(crate) fn write_file_atomically(out_path: &Path, text: &str) -> std::io::Result<()> {
    let spelled_parent = out_path.parent().unwrap_or_else(|| Path::new(""));
    let parent = lexical_abspath(spelled_parent)?;
    let name = out_path.file_name().unwrap_or_default();
    for attempt in 0..64 {
        let temp = temp_candidate(&parent, name, &temp_suffix(attempt, &parent, name));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = match options.open(&temp) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        let written = file.write_all(text.as_bytes());
        drop(file);
        if let Err(error) = written {
            let _ = std::fs::remove_file(&temp);
            return Err(error);
        }
        match std::fs::rename(&temp, out_path) {
            Ok(()) => return Ok(()),
            Err(error) => {
                let _ = std::fs::remove_file(&temp);
                return Err(error);
            }
        }
    }
    Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists))
}

#[cfg(all(test, unix))]
fn write_report_atomically(out_path: &Path, text: &str) -> std::io::Result<()> {
    write_file_atomically(out_path, text)
}

fn screen_command(path: &str, output: Option<&str>) -> i32 {
    let tape_path = Path::new(path);
    if let Some(output) = output {
        let out_path = Path::new(output);
        match paths_alias(out_path, tape_path) {
            None => {
                err_line(&format!(
                    "error, the output path cannot be resolved, {}",
                    output
                ));
                return 1;
            }
            Some(true) => {
                err_line("error, a screen report never overwrites the tape");
                return 1;
            }
            Some(false) => {}
        }
    }
    let tape = match read_tape(path) {
        Load::Failed(_) => return 1,
        Load::Tape(tape) => tape,
    };
    if !report_defects(path, &tape).is_empty() {
        return 1;
    }
    let report = match screen_tape(&tape) {
        Ok(report) => report,
        Err(error) => {
            err_line(&format!("error, {} cannot be digested, {}", path, error.0));
            return 1;
        }
    };
    let clean = report.get("clean") == Some(&Value::Bool(true));
    let text = format!("{}\n", dumps_indent(&report));
    match output {
        Some(output) => {
            // The report lands atomically (FT-47): a
            // sibling temp file renamed over the output.
            // FT-74 to FT-77 state the candidate law.
            let out_path = Path::new(output);
            if write_file_atomically(out_path, &text).is_err() {
                err_line(&format!("error, cannot write the report, {}", output));
                return 1;
            }
        }
        None => {
            let stdout = std::io::stdout();
            let mut handle = stdout.lock();
            if handle.write_all(text.as_bytes()).is_err() || handle.flush().is_err() {
                err_line("error, cannot write the report to stdout");
                return 1;
            }
        }
    }
    if clean {
        0
    } else {
        1
    }
}

fn print_top_help() -> i32 {
    if out_raw(TOP_HELP).is_err() {
        err_line("error, cannot write help to stdout");
        1
    } else {
        0
    }
}

fn print_sub_help(command: &str) -> i32 {
    if out_raw(sub_help(command)).is_err() {
        err_line("error, cannot write help to stdout");
        1
    } else {
        0
    }
}

/// A top-level usage error: the top usage block and a
/// bare `flighttape: error:` line. Argparse reports
/// unrecognized arguments and a missing or unknown
/// command this way.
fn top_error(message: &str) -> i32 {
    err_line(TOP_USAGE);
    err_line(&format!("flighttape: error: {}", message));
    2
}

/// A subcommand usage error: the subcommand's usage
/// block and a `flighttape <command>: error:` line.
/// Argparse reports missing arguments and an option
/// left without its value this way.
fn sub_error(command: &str, message: &str) -> i32 {
    err_line(sub_usage(command));
    err_line(&format!("flighttape {}: error: {}", command, message));
    2
}

/// Whether a token reads as a negative number, the
/// one dash-led shape argparse treats as a value or a
/// positional rather than an option: `-1`, `-1.5` and
/// `-.5` read as numbers, `-1.` does not.
fn is_negative_number(token: &str) -> bool {
    let rest = match token.strip_prefix('-') {
        Some(rest) if !rest.is_empty() && !rest.starts_with('-') => rest,
        _ => return false,
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|byte| byte.is_ascii_digit());
    match rest.split_once('.') {
        None => digits(rest),
        Some((whole, frac)) => (whole.is_empty() || digits(whole)) && digits(frac),
    }
}

/// Whether a token would be read as an option string
/// where a value is expected: dash-led, longer than
/// the bare dash, and not a negative number.
fn looks_like_option(token: &str) -> bool {
    token.starts_with('-') && token.len() > 1 && !is_negative_number(token)
}

/// An option of a subcommand.
#[derive(Clone, Copy)]
enum Opt {
    Output,
    From,
    To,
    Kind,
    Check,
    Harness,
    ClassifyTools,
}

/// The long options of a subcommand, help first. A
/// None value marks the help option, which takes no
/// value.
fn long_options(command: &str) -> Vec<(&'static str, Option<Opt>)> {
    let mut options = vec![("help", None)];
    match command {
        "convert" | "slice" | "screen" | "export-html" => {
            options.push(("output", Some(Opt::Output)))
        }
        "convert-dir" => options.push(("output-dir", Some(Opt::Output))),
        "compare" => options.push(("check", Some(Opt::Check))),
        _ => {}
    }
    if matches!(command, "convert" | "convert-dir") {
        options.push(("harness", Some(Opt::Harness)));
        options.push(("classify-tools", Some(Opt::ClassifyTools)));
    }
    if command == "slice" {
        options.push(("from", Some(Opt::From)));
        options.push(("to", Some(Opt::To)));
        options.push(("kind", Some(Opt::Kind)));
    }
    options
}

/// How argparse names an option in its errors.
fn opt_display(command: &str, opt: &Opt) -> &'static str {
    match opt {
        Opt::Output => {
            if command == "convert-dir" {
                "-o/--output-dir"
            } else {
                "-o/--output"
            }
        }
        Opt::From => "--from",
        Opt::To => "--to",
        Opt::Kind => "--kind",
        Opt::Check => "--check",
        Opt::Harness => "--harness",
        Opt::ClassifyTools => "--classify-tools",
    }
}

struct Parsed {
    positional: Vec<String>,
    output: Option<String>,
    from_seq: Option<String>,
    to_seq: Option<String>,
    kinds: Vec<String>,
    check: bool,
    harness: Option<String>,
    classify_tools: bool,
}

fn assign(parsed: &mut Parsed, opt: Opt, value: String) {
    match opt {
        Opt::Output => parsed.output = Some(value),
        Opt::From => parsed.from_seq = Some(value),
        Opt::To => parsed.to_seq = Some(value),
        Opt::Kind => parsed.kinds.push(value),
        Opt::Check => parsed.check = true,
        Opt::Harness => parsed.harness = Some(value),
        Opt::ClassifyTools => parsed.classify_tools = true,
    }
}

/// Parse one subcommand's arguments the way argparse
/// does for the shapes these commands declare: long
/// options answer to any unambiguous prefix, a value
/// is never taken from an option-shaped token, tokens
/// past the declared positional count and unknown
/// options collect as unrecognized, a missing required
/// argument is reported by the subcommand first, and
/// the unrecognized are reported by the top parser.
/// On a usage problem, prints the argparse-shaped
/// error and returns its exit code instead.
fn parse_args(command: &str, args: &[String]) -> Result<Parsed, i32> {
    let expected = match command {
        "mcp" => 0,
        "verify" | "compare" => 2,
        _ => 1,
    };
    let wants_output = matches!(
        command,
        "convert" | "convert-dir" | "slice" | "screen" | "export-html"
    );
    let options = long_options(command);
    let mut parsed = Parsed {
        positional: Vec::new(),
        output: None,
        from_seq: None,
        to_seq: None,
        kinds: Vec::new(),
        check: false,
        harness: None,
        classify_tools: false,
    };
    let mut unrecognized: Vec<String> = Vec::new();
    let mut after_separator = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].clone();
        if !after_separator {
            if arg == "--" {
                after_separator = true;
                index += 1;
                continue;
            }
            if arg.starts_with("--") && arg.len() > 2 {
                let body = &arg[2..];
                let (name, inline) = match body.find('=') {
                    Some(eq) => (&body[..eq], Some(body[eq + 1..].to_string())),
                    None => (body, None),
                };
                let resolved = match options.iter().find(|(known, _)| *known == name) {
                    Some((_, opt)) => Some(*opt),
                    None => {
                        let mut hits = options.iter().filter(|(known, _)| known.starts_with(name));
                        match (hits.next(), hits.next()) {
                            (Some((_, opt)), None) => Some(*opt),
                            _ => None,
                        }
                    }
                };
                match resolved {
                    None => unrecognized.push(arg.clone()),
                    Some(None) => {
                        if let Some(value) = inline {
                            return Err(sub_error(
                                command,
                                &format!(
                                    "argument -h/--help: ignored explicit argument '{}'",
                                    value
                                ),
                            ));
                        }
                        return Err(print_sub_help(command));
                    }
                    Some(Some(Opt::Check)) => {
                        if let Some(value) = inline {
                            return Err(sub_error(
                                command,
                                &format!("argument --check: ignored explicit argument '{}'", value),
                            ));
                        }
                        parsed.check = true;
                    }
                    Some(Some(Opt::ClassifyTools)) => {
                        if let Some(value) = inline {
                            return Err(sub_error(
                                command,
                                &format!(
                                    "argument --classify-tools: ignored explicit argument '{}'",
                                    value
                                ),
                            ));
                        }
                        parsed.classify_tools = true;
                    }
                    Some(Some(opt)) => {
                        let value = match inline {
                            Some(value) => value,
                            None => match args.get(index + 1) {
                                Some(next) if !looks_like_option(next) => {
                                    index += 1;
                                    next.clone()
                                }
                                _ => {
                                    return Err(sub_error(
                                        command,
                                        &format!(
                                            "argument {}: expected one argument",
                                            opt_display(command, &opt)
                                        ),
                                    ))
                                }
                            },
                        };
                        assign(&mut parsed, opt, value);
                    }
                }
                index += 1;
                continue;
            }
            if arg.starts_with('-') && arg.len() > 1 && !is_negative_number(&arg) {
                let second = arg[1..].chars().next().unwrap_or('-');
                if second == 'h' {
                    // A cluster opening with h: argparse
                    // settles the rest of the cluster
                    // before the help action fires. When
                    // the rest opens the output option,
                    // that option's value, or its
                    // absence, is settled first.
                    let rest: String = arg[1..].chars().skip(1).collect();
                    if rest.starts_with('o') && wants_output {
                        let tail = &rest[1..];
                        let value = if !tail.is_empty() {
                            Some(match tail.strip_prefix('=') {
                                Some(stripped) => stripped.to_string(),
                                None => tail.to_string(),
                            })
                        } else {
                            match args.get(index + 1) {
                                Some(next) if !looks_like_option(next) => Some(next.clone()),
                                _ => None,
                            }
                        };
                        match value {
                            Some(value) => {
                                parsed.output = Some(value);
                                return Err(print_sub_help(command));
                            }
                            None => {
                                return Err(sub_error(
                                    command,
                                    &format!(
                                        "argument {}: expected one argument",
                                        opt_display(command, &Opt::Output)
                                    ),
                                ))
                            }
                        }
                    }
                    return Err(print_sub_help(command));
                }
                if second == 'o' && wants_output {
                    let rest: String = arg[1..].chars().skip(1).collect();
                    let value = if !rest.is_empty() {
                        match rest.strip_prefix('=') {
                            Some(stripped) => stripped.to_string(),
                            None => rest,
                        }
                    } else {
                        match args.get(index + 1) {
                            Some(next) if !looks_like_option(next) => {
                                index += 1;
                                next.clone()
                            }
                            _ => {
                                return Err(sub_error(
                                    command,
                                    &format!(
                                        "argument {}: expected one argument",
                                        opt_display(command, &Opt::Output)
                                    ),
                                ))
                            }
                        }
                    };
                    parsed.output = Some(value);
                    index += 1;
                    continue;
                }
                unrecognized.push(arg.clone());
                index += 1;
                continue;
            }
        }
        if parsed.positional.len() < expected {
            parsed.positional.push(arg);
        } else {
            unrecognized.push(arg);
        }
        index += 1;
    }
    let names: &[&str] = match command {
        "convert" => &["source"],
        "convert-dir" => &["source_dir"],
        "verify" => &["tape", "expected"],
        "compare" => &["first", "second"],
        "rollup" => &["source_dir"],
        "completions" => &["shell"],
        "mcp" => &[],
        "mcp-config" => &["client"],
        _ => &["tape"],
    };
    let mut missing: Vec<String> = names[parsed.positional.len()..]
        .iter()
        .map(|name| name.to_string())
        .collect();
    if command == "convert-dir" && parsed.output.is_none() {
        missing.push("-o/--output-dir".to_string());
    }
    if !missing.is_empty() {
        return Err(sub_error(
            command,
            &format!(
                "the following arguments are required: {}",
                missing.join(", ")
            ),
        ));
    }
    if !unrecognized.is_empty() {
        return Err(top_error(&format!(
            "unrecognized arguments: {}",
            unrecognized.join(" ")
        )));
    }
    Ok(parsed)
}

/// Whether a token before the command word asks for
/// the top-level help: `-h`, a short cluster opening
/// with h, or a long token naming help exactly or by
/// unambiguous prefix, the top parser's only option.
fn is_top_help(arg: &str) -> bool {
    if let Some(body) = arg.strip_prefix("--") {
        let name = body.split('=').next().unwrap_or("");
        return !name.is_empty() && "help".starts_with(name);
    }
    if arg.starts_with('-') && arg.len() > 1 && !is_negative_number(arg) {
        return arg[1..].starts_with('h');
    }
    false
}

fn is_top_version(arg: &str) -> bool {
    if let Some(body) = arg.strip_prefix("--") {
        let name = body.split('=').next().unwrap_or("");
        return !name.is_empty() && "version".starts_with(name);
    }
    if arg.starts_with('-') && arg.len() > 1 && !is_negative_number(arg) {
        return arg[1..].starts_with('V');
    }
    false
}

fn completion_script(shell: &str) -> Option<&'static str> {
    match shell {
        "bash" => Some(include_str!("../completions/flighttape.bash")),
        "zsh" => Some(include_str!("../completions/_flighttape")),
        "fish" => Some(include_str!("../completions/flighttape.fish")),
        "powershell" => Some(include_str!("../completions/flighttape.ps1")),
        _ => None,
    }
}

fn mcp_config_snippet(client: &str) -> Option<&'static str> {
    match client {
        "claude-code" | "cursor" | "gemini" => Some(
            "{\n  \"mcpServers\": {\n    \"flighttape\": {\n      \"command\": \"flighttape\",\n      \"args\": [\"mcp\"]\n    }\n  }\n}\n",
        ),
        "codex" => Some(
            "[mcp_servers.flighttape]\ncommand = \"flighttape\"\nargs = [\"mcp\"]\n",
        ),
        _ => None,
    }
}

/// The command line entry: returns the exit code.
pub fn run_cli() -> i32 {
    let mut args: Vec<String> = Vec::new();
    for raw in std::env::args_os().skip(1) {
        match raw.into_string() {
            Ok(s) => args.push(s),
            Err(_) => return top_error("command line arguments must be valid UTF-8"),
        }
    }
    const COMMANDS: [&str; 14] = [
        "convert",
        "convert-dir",
        "validate",
        "play",
        "digest",
        "verify",
        "compare",
        "rollup",
        "slice",
        "screen",
        "export-html",
        "completions",
        "mcp",
        "mcp-config",
    ];
    // The top parser reads option-shaped tokens until
    // the command word: help and version answer where they stand,
    // an unknown option is set aside and reported only
    // once the subcommand has parsed clean, and a word
    // that is no command is refused where it stands,
    // argparse's own order throughout.
    let mut before: Vec<String> = Vec::new();
    let mut index = 0;
    let command: &str = loop {
        if index >= args.len() {
            return top_error("the following arguments are required: command");
        }
        let arg = &args[index];
        if arg == "--" {
            // Before the command word the separator is
            // the command word itself, as the pattern
            // argparse matches assigns it, and the
            // choice check below refuses it.
            break arg.as_str();
        }
        if looks_like_option(arg) {
            if is_top_help(arg) {
                if let Some(eq) = arg.find('=') {
                    if arg.starts_with("--") {
                        return top_error(&format!(
                            "argument -h/--help: ignored explicit argument '{}'",
                            &arg[eq + 1..]
                        ));
                    }
                }
                return print_top_help();
            }
            if is_top_version(arg) {
                if let Some(eq) = arg.find('=') {
                    if arg.starts_with("--") {
                        return top_error(&format!(
                            "argument -V/--version: ignored explicit argument '{}'",
                            &arg[eq + 1..]
                        ));
                    }
                }
                if out_line(&format!("flighttape {}", env!("CARGO_PKG_VERSION"))).is_err() {
                    err_line("error, cannot write version to stdout");
                    return 1;
                }
                return 0;
            }
            before.push(arg.clone());
            index += 1;
            continue;
        }
        break arg.as_str();
    };
    if !COMMANDS.contains(&command) {
        return top_error(&format!(
            "argument command: invalid choice: '{}' (choose from {})",
            command,
            COMMANDS
                .iter()
                .map(|name| format!("'{}'", name))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    let parsed = match parse_args(command, &args[index + 1..]) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    if !before.is_empty() {
        return top_error(&format!("unrecognized arguments: {}", before.join(" ")));
    }
    match command {
        "convert" | "convert-dir" => {
            let harness = match parsed.harness.as_deref() {
                None => Harness::Auto,
                Some(raw) => match Harness::parse(raw) {
                    Some(h) => h,
                    None => {
                        err_line(&format!(
                            "error, unsupported harness '{}' (expected auto, claude-code, codex, gemini, or openai-jsonl)",
                            raw
                        ));
                        return 2;
                    }
                },
            };
            let opts = ConvertOptions {
                harness,
                classify_tools: parsed.classify_tools,
            };
            if command == "convert" {
                convert_one(&parsed.positional[0], parsed.output.as_deref(), opts)
            } else {
                convert_dir(
                    &parsed.positional[0],
                    parsed.output.as_deref().unwrap_or(""),
                    opts,
                )
            }
        }
        "export-html" => export_html_command(&parsed.positional[0], parsed.output.as_deref()),
        "compare" => compare_command(&parsed.positional[0], &parsed.positional[1], parsed.check),
        "rollup" => rollup_command(&parsed.positional[0]),
        "slice" => slice_command(
            &parsed.positional[0],
            parsed.output.as_deref(),
            parsed.from_seq.as_deref(),
            parsed.to_seq.as_deref(),
            if parsed.kinds.is_empty() {
                None
            } else {
                Some(parsed.kinds.clone())
            },
        ),
        "screen" => screen_command(&parsed.positional[0], parsed.output.as_deref()),
        "completions" => {
            let shell = &parsed.positional[0];
            match completion_script(shell) {
                Some(script) => {
                    if out_raw(script).is_err() {
                        err_line("error, cannot write completion script to stdout");
                        1
                    } else {
                        0
                    }
                }
                None => {
                    err_line(&format!(
                        "error, unsupported shell {} (expected bash, zsh, fish, or powershell)",
                        shell
                    ));
                    1
                }
            }
        }
        "mcp" => crate::mcp::run_mcp_stdio(),
        "mcp-config" => {
            let client = &parsed.positional[0];
            match mcp_config_snippet(client) {
                Some(snippet) => {
                    if out_raw(snippet).is_err() {
                        err_line("error, cannot write MCP config snippet to stdout");
                        1
                    } else {
                        0
                    }
                }
                None => {
                    err_line(&format!(
                        "error, unsupported client {} (expected claude-code, codex, cursor, or gemini)",
                        client
                    ));
                    1
                }
            }
        }
        _ => {
            // validate, play, digest, verify share the
            // read; digest and verify never validate.
            let path = &parsed.positional[0];
            let tape = match read_tape(path) {
                Load::Failed(_) => return 1,
                Load::Tape(tape) => tape,
            };
            if command == "digest" || command == "verify" {
                let digest = match digest_of(&tape) {
                    Some(digest) => digest,
                    None => return 1,
                };
                if command == "digest" {
                    if out_line(&digest).is_err() {
                        err_line("error, cannot write digest to stdout");
                        return 1;
                    }
                    return 0;
                }
                let expected = parsed.positional[1]
                    .trim_matches(|ch: char| {
                        matches!(ch,
                            '\u{09}'..='\u{0D}' | '\u{20}' | '\u{85}' | '\u{A0}'
                            | '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{2028}'
                            | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}')
                    })
                    .to_lowercase();
                if expected == digest {
                    if out_line(&format!("digest matches, {}", digest)).is_err() {
                        err_line("error, cannot write verification result to stdout");
                        return 1;
                    }
                    return 0;
                }
                err_line(&format!(
                    "defect, digest mismatch, the tape digests to {}",
                    digest
                ));
                return 1;
            }
            let defects = validate_tape(&tape);
            if !defects.is_empty() {
                for defect in &defects {
                    err_line(&format!("defect, {}", defect));
                }
                return 1;
            }
            if command == "play" {
                if out_raw(&render_tape(&tape)).is_err() {
                    err_line("error, cannot write timeline to stdout");
                    return 1;
                }
                return 0;
            }
            let events = tape
                .get("events")
                .and_then(|events| events.as_array())
                .map(|items| items.len())
                .unwrap_or(0);
            if out_line(&format!("valid tape, {} events", events)).is_err() {
                err_line("error, cannot write validation result to stdout");
                return 1;
            }
            0
        }
    }
}

#[cfg(all(test, unix))]
mod screen_temp_tests {
    use super::*;
    use std::os::unix::ffi::OsStringExt;
    use std::os::unix::fs::PermissionsExt;

    fn tmpdir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "flighttape-temp-seam-{}-{}",
            std::process::id(),
            tag
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn entries(dir: &Path) -> Vec<std::ffi::OsString> {
        let mut names: Vec<std::ffi::OsString> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn the_candidate_suffix_is_eight_and_the_mode_is_mkstemp() {
        for attempt in 0..4 {
            assert_eq!(
                temp_suffix(attempt, Path::new("/tmp"), OsStr::new("report.json")).len(),
                8
            );
        }
        let dir = tmpdir("mode");
        let out = dir.join("report.json");
        write_report_atomically(&out, "report\n").unwrap();
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "report\n");
        let mode = std::fs::metadata(&out).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(entries(&dir), vec![std::ffi::OsString::from("report.json")]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_planted_file_or_directory_at_the_old_candidate_stands() {
        let dir = tmpdir("planted");
        let pid = std::process::id();
        let out = dir.join("report.json");
        let planted = dir.join(format!("report.json.{}", pid));
        std::fs::write(&planted, "sentinel").unwrap();
        write_report_atomically(&out, "report\n").unwrap();
        assert_eq!(std::fs::read_to_string(&planted).unwrap(), "sentinel");
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "report\n");
        let out_dir = dir.join("other.json");
        let planted_dir = dir.join(format!("other.json.{}", pid));
        std::fs::create_dir(&planted_dir).unwrap();
        write_report_atomically(&out_dir, "report\n").unwrap();
        assert!(planted_dir.is_dir());
        assert_eq!(std::fs::read_to_string(&out_dir).unwrap(), "report\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_temp_is_created_under_the_lexical_parent() {
        // The physical parent exists, the lexical does not:
        // creation at the lexical parent fails and nothing
        // lands in the physical directory.
        let dir = tmpdir("popped-phys");
        std::fs::create_dir_all(dir.join("elsewhere/real")).unwrap();
        std::os::unix::fs::symlink("elsewhere/real", dir.join("link")).unwrap();
        std::fs::create_dir_all(dir.join("elsewhere/outdir")).unwrap();
        let out = dir.join("link/../outdir/report.json");
        assert!(write_report_atomically(&out, "report\n").is_err());
        assert!(!dir.join("elsewhere/outdir/report.json").exists());
        // The lexical parent exists, the physical does not:
        // the rename refuses and the temp is removed.
        let dir = tmpdir("popped-lex");
        std::fs::create_dir_all(dir.join("elsewhere/real")).unwrap();
        std::os::unix::fs::symlink("elsewhere/real", dir.join("link")).unwrap();
        std::fs::create_dir_all(dir.join("outdir")).unwrap();
        let out = dir.join("link/../outdir/report.json");
        assert!(write_report_atomically(&out, "report\n").is_err());
        assert_eq!(
            entries(&dir.join("outdir")),
            Vec::<std::ffi::OsString>::new()
        );
        let _ = std::fs::remove_dir_all(dir.join("..").join(format!(
            "flighttape-temp-seam-{}-popped-phys",
            std::process::id()
        )));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_raw_byte_boundary_counts_bytes() {
        let dir = tmpdir("raw");
        let raw_name = |total: usize| {
            let mut bytes = vec![b'n'; total - 7];
            bytes.extend_from_slice(b"\xc3\xa9");
            bytes.extend_from_slice(b".json");
            assert_eq!(bytes.len(), total);
            std::ffi::OsString::from_vec(bytes)
        };
        #[cfg(target_vendor = "apple")]
        let max_bytes = 247;
        #[cfg(not(target_vendor = "apple"))]
        let max_bytes = 246;
        let out = dir.join(raw_name(max_bytes));
        write_report_atomically(&out, "report\n").unwrap();
        assert_eq!(std::fs::read(&out).unwrap(), b"report\n");
        let too_long = dir.join(raw_name(max_bytes + 1));
        assert!(write_report_atomically(&too_long, "report\n").is_err());
        assert!(!too_long.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
