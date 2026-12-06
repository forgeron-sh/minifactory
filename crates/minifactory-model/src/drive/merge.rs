//! How the server resolves a change to a drive file that started from an older version
//! than the one it holds (DEC-0117). Pure: the server reads and writes the files, this
//! module only decides.

/// What a conflict copy's name carries between the file's stem and its extension.
pub const CONFLICT_MARK: &str = ".conflict-";

/// The most cells of the line diff's table. A larger text is kept as a conflict rather than
/// merged: the table's memory is the product of the two line counts.
const MAX_CELLS: usize = 4_000_000;

/// The file as the server holds it now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Held<'a> {
    pub version: u64,
    /// `None` when the latest version is a deletion.
    pub bytes: Option<&'a [u8]>,
}

/// A change as the sender made it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Incoming<'a> {
    /// The version the sender started from; `None` when it had no such file.
    pub base: Option<u64>,
    /// `None` is a deletion.
    pub bytes: Option<&'a [u8]>,
}

/// The version the change started from, as far as the server still has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base<'a> {
    /// The sender had no file, or the version was a deletion: the common text is empty.
    Empty,
    Bytes(&'a [u8]),
    /// The version is no longer kept, so no common text can be found.
    Unknown,
}

/// What to do with a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileResolution {
    /// The file is unchanged since the sender's version: the change becomes the new version.
    Applied,
    /// The server already holds what the change says: nothing is written.
    Unchanged,
    /// Both sides changed text without overlapping: the merged bytes are the new version.
    Merged(Vec<u8>),
    /// The server's file stays as it is and the sender's bytes are written under a conflict
    /// copy's name.
    KeepBoth,
    /// The sender deleted a file that changed on the server: the file stays, and there is
    /// nothing of the sender's to copy.
    KeepServer,
}

/// Decides one change against the file the server holds, if it holds any.
pub fn resolve(incoming: &Incoming<'_>, held: Option<&Held<'_>>, base: Base<'_>) -> FileResolution {
    let Some(held) = held else {
        return FileResolution::Applied;
    };
    if incoming.base == Some(held.version) {
        return if incoming.bytes == held.bytes {
            FileResolution::Unchanged
        } else {
            FileResolution::Applied
        };
    }
    if incoming.bytes == held.bytes {
        return FileResolution::Unchanged;
    }
    match (held.bytes, incoming.bytes) {
        (Some(_), None) => FileResolution::KeepServer,
        (None, Some(_)) => FileResolution::KeepBoth,
        (Some(ours), Some(theirs)) => merged(base, ours, theirs),
        // Equal bytes were settled above.
        (None, None) => FileResolution::Unchanged,
    }
}

fn merged(base: Base<'_>, ours: &[u8], theirs: &[u8]) -> FileResolution {
    let base = match base {
        Base::Empty => Some(""),
        Base::Bytes(bytes) => text(bytes),
        Base::Unknown => None,
    };
    let merged = base
        .zip(text(ours))
        .zip(text(theirs))
        .and_then(|((base, ours), theirs)| merge_lines(base, ours, theirs));
    match merged {
        Some(text) => FileResolution::Merged(text.into_bytes()),
        None => FileResolution::KeepBoth,
    }
}

/// The bytes as text, if they are text: UTF-8 without a NUL byte.
fn text(bytes: &[u8]) -> Option<&str> {
    if bytes.contains(&0) {
        return None;
    }
    std::str::from_utf8(bytes).ok()
}

/// One side's change to the base: its lines `start..end` become `lines`.
#[derive(Debug, PartialEq, Eq)]
struct Hunk<'a> {
    start: usize,
    end: usize,
    lines: Vec<&'a str>,
}

/// The hunks that turn `base` into `other`, in order and apart from each other, or `None`
/// when the texts are too large to diff.
fn hunks<'a>(base: &[&str], other: &[&'a str]) -> Option<Vec<Hunk<'a>>> {
    let prefix = base
        .iter()
        .zip(other)
        .take_while(|(left, right)| left == right)
        .count();
    let suffix = base
        .iter()
        .rev()
        .zip(other.iter().rev())
        .take(base.len().min(other.len()) - prefix)
        .take_while(|(left, right)| left == right)
        .count();
    let base_middle = base.get(prefix..base.len() - suffix)?;
    let other_middle = other.get(prefix..other.len() - suffix)?;
    let width = other_middle.len() + 1;
    if (base_middle.len() + 1).checked_mul(width)? > MAX_CELLS {
        return None;
    }
    // `table[i * width + j]`: the longest common run of `base_middle[i..]` and
    // `other_middle[j..]`.
    let mut table = vec![0_u32; (base_middle.len() + 1) * width];
    for i in (0..base_middle.len()).rev() {
        for j in (0..other_middle.len()).rev() {
            let cell = if base_middle.get(i) == other_middle.get(j) {
                table.get((i + 1) * width + j + 1).copied()? + 1
            } else {
                table
                    .get((i + 1) * width + j)
                    .copied()?
                    .max(table.get(i * width + j + 1).copied()?)
            };
            *table.get_mut(i * width + j)? = cell;
        }
    }
    let mut out: Vec<Hunk<'a>> = Vec::new();
    let (mut i, mut j) = (0, 0);
    let mut open: Option<Hunk<'a>> = None;
    while i < base_middle.len() || j < other_middle.len() {
        let same = base_middle.get(i) == other_middle.get(j)
            && i < base_middle.len()
            && j < other_middle.len();
        if same {
            if let Some(hunk) = open.take() {
                out.push(hunk);
            }
            i += 1;
            j += 1;
            continue;
        }
        let hunk = open.get_or_insert(Hunk {
            start: prefix + i,
            end: prefix + i,
            lines: Vec::new(),
        });
        let down = table.get((i + 1) * width + j).copied();
        let right = table.get(i * width + j + 1).copied();
        let delete = i < base_middle.len()
            && (j == other_middle.len() || down.unwrap_or(0) >= right.unwrap_or(0));
        if delete {
            i += 1;
            hunk.end = prefix + i;
        } else if let Some(line) = other_middle.get(j) {
            hunk.lines.push(line);
            j += 1;
        } else {
            return None;
        }
    }
    out.extend(open);
    Some(out)
}

/// Whether two hunks touch the same part of the base, or sit next to each other.
fn touch(left: &Hunk<'_>, right: &Hunk<'_>) -> bool {
    left.start <= right.end && right.start <= left.end
}

/// The three-way merge of `ours` and `theirs`, both made from `base`, by lines. `None` when
/// the two changed lines that touch each other, or when the texts are too large to diff.
pub fn merge_lines(base: &str, ours: &str, theirs: &str) -> Option<String> {
    let base_lines: Vec<&str> = base.split_inclusive('\n').collect();
    let ours_lines: Vec<&str> = ours.split_inclusive('\n').collect();
    let theirs_lines: Vec<&str> = theirs.split_inclusive('\n').collect();
    let ours_hunks = hunks(&base_lines, &ours_lines)?;
    let theirs_hunks = hunks(&base_lines, &theirs_lines)?;
    let mut out = String::new();
    let mut position = 0;
    let (mut left, mut right) = (ours_hunks.iter().peekable(), theirs_hunks.iter().peekable());
    loop {
        let next = match (left.peek(), right.peek()) {
            (None, None) => break,
            (Some(&one), None) => {
                left.next();
                one
            }
            (None, Some(&two)) => {
                right.next();
                two
            }
            (Some(&one), Some(&two)) => {
                if one == two {
                    left.next();
                    right.next();
                    one
                } else if touch(one, two) {
                    return None;
                } else if one.start < two.start {
                    left.next();
                    one
                } else {
                    right.next();
                    two
                }
            }
        };
        out.extend(base_lines.get(position..next.start)?.iter().copied());
        out.extend(next.lines.iter().copied());
        position = next.end;
    }
    out.extend(base_lines.get(position..)?.iter().copied());
    Some(out)
}

/// The name a conflict copy of `path` gets for `session`: the session between the stem and
/// the last extension. A path that is a copy already is renamed for the new session rather
/// than marked twice. `taken` says whether a name is in use; a used name gets a number.
pub fn conflict_path(path: &str, session: &str, taken: impl Fn(&str) -> bool) -> String {
    let (folder, name) = match path.rsplit_once('/') {
        Some((folder, name)) => (Some(folder), name),
        None => (None, path),
    };
    let original = original_name(name);
    let (stem, extension) = match original.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => (stem, Some(extension)),
        Some(_) | None => (original.as_str(), None),
    };
    let build = |suffix: &str| {
        let name = match extension {
            Some(extension) => format!("{stem}{CONFLICT_MARK}{session}{suffix}.{extension}"),
            None => format!("{stem}{CONFLICT_MARK}{session}{suffix}"),
        };
        match folder {
            Some(folder) => format!("{folder}/{name}"),
            None => name,
        }
    };
    let first = build("");
    if !taken(&first) {
        return first;
    }
    (2_u64..)
        .map(|number| build(&format!("-{number}")))
        .find(|candidate| !taken(candidate))
        .unwrap_or(first)
}

/// A file name without the conflict mark a copy carries.
fn original_name(name: &str) -> String {
    let Some(at) = name.find(CONFLICT_MARK) else {
        return name.to_owned();
    };
    let (before, marked) = name.split_at(at);
    let after = marked.get(CONFLICT_MARK.len()..).unwrap_or("");
    match after.find('.') {
        Some(dot) => format!("{before}{}", after.get(dot..).unwrap_or("")),
        None => before.to_owned(),
    }
}

#[cfg(test)]
mod tests;
