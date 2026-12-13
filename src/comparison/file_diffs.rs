//! Les lignes changées de chaque fichier, ou de chaque fonction, entre deux instantanés.

use std::collections::BTreeMap;
use std::path::Path;

use similar::{ChangeTag, TextDiff};

use super::Delta;
use crate::extraction::Snapshot;
use crate::extraction::inventory::{self, InventoryError};

/// Au-delà, le diff d'un fichier est coupé : la page doit rester légère.
pub const MAX_DIFF_LINES: usize = 500;
/// Au-delà, une ligne est coupée : un fichier généré peut tenir sur une seule.
const MAX_LINE_LENGTH: usize = 400;
/// Lignes inchangées gardées autour de chaque changement.
const CONTEXT: usize = 3;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct FileDiff {
    /// Nombre de lignes ajoutées et retirées, même si le diff est coupé.
    pub added: usize,
    pub removed: usize,
    pub hunks: Vec<Hunk>,
    /// Lignes du diff qui ne sont pas dans `hunks`, parce qu'il est trop long.
    pub hidden: usize,
    /// Le contenu n'est pas du texte.
    pub is_unreadable: bool,
}

/// Des lignes qui se suivent.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Hunk {
    /// Numéros de la première ligne, avant et après. Inconnus quand le texte d'une fonction est
    /// fait de plusieurs morceaux, comme celui d'une classe sans ses méthodes.
    pub old: Option<usize>,
    pub new: Option<usize>,
    /// Chaque ligne commence par `+`, `-` ou une espace.
    pub lines: Vec<String>,
}

/// Un texte, et le numéro de sa première ligne dans son fichier.
#[derive(Debug, Default)]
struct Extract {
    text: String,
    first_line: Option<usize>,
}

/// Le diff de chaque fichier du constat, par nom.
pub fn read(
    path: &Path,
    [before, after]: [(&str, &Snapshot); 2],
    delta: &Delta,
) -> Result<BTreeMap<String, FileDiff>, InventoryError> {
    let root = inventory::project_root(path)?;
    let former = inventory::read_commit(&root, before.0)?;
    let current = inventory::read_commit(&root, after.0)?;
    let components = delta.domains.iter().flat_map(|domain| &domain.components);
    let changes = components.map(|component| &component.changes);
    let files = changes
        .chain([&delta.unmapped])
        .flat_map(|changes| [&changes.added, &changes.modified, &changes.deleted])
        .flatten();
    let diffs = files.map(|file| {
        let old = read_extract(&root, file, before.1, &former);
        let new = read_extract(&root, file, after.1, &current);
        let diff = match (old, new) {
            (Some(old), Some(new)) => compare(&old, &new, MAX_DIFF_LINES),
            _ => FileDiff {
                is_unreadable: true,
                ..FileDiff::default()
            },
        };
        (file.clone(), diff)
    });
    Ok(diffs.collect())
}

/// Le texte d'un fichier ou d'une fonction, vide s'il n'existe pas dans cet instantané. Rien s'il
/// n'est pas lisible : une image, ou un autre dépôt rangé dans celui-ci.
fn read_extract(
    root: &Path,
    file: &str,
    snapshot: &Snapshot,
    commit: &BTreeMap<String, String>,
) -> Option<Extract> {
    let Some(content) = snapshot.hashes.get(file) else {
        return Some(Extract::default());
    };
    let read = |hash: &String| {
        let text = inventory::read_blob(root, hash).ok()?;
        (!text.contains('\0')).then_some(text)
    };
    match commit.get(file) {
        Some(hash) if hash == content => Some(Extract {
            text: read(hash)?,
            first_line: Some(1),
        }),
        // La carte range les fonctions de ce fichier : l'instantané contient déjà leur texte.
        _ => {
            let mut ends = file.match_indices('#').map(|(end, _)| &file[..end]);
            let script = ends.find_map(|script| commit.get(script));
            let whole = script.and_then(read).unwrap_or_default();
            Some(locate(content, &whole))
        }
    }
}

/// Situe une fonction dans son fichier, et lui rend le retrait de sa première ligne.
fn locate(content: &str, whole: &str) -> Extract {
    let start = whole.find(content).filter(|_| !content.is_empty());
    let Some(start) = start else {
        return Extract {
            text: content.to_owned(),
            first_line: None,
        };
    };
    let line = whole[..start].rfind('\n').map_or(0, |end| end + 1);
    let margin = &whole[line..start];
    let margin = if margin.trim().is_empty() { margin } else { "" };
    Extract {
        text: format!("{margin}{content}"),
        first_line: Some(whole[..start].matches('\n').count() + 1),
    }
}

fn compare(old: &Extract, new: &Extract, max_diff_lines: usize) -> FileDiff {
    let old_lines: Vec<_> = old.text.lines().collect();
    let new_lines: Vec<_> = new.text.lines().collect();
    let found = TextDiff::from_slices(&old_lines, &new_lines);
    let mut diff = FileDiff::default();
    let mut room = max_diff_lines;
    for group in found.grouped_ops(CONTEXT) {
        let first = |start: usize, extract: &Extract| Some(start + extract.first_line?);
        let mut hunk = Hunk {
            old: first(group[0].old_range().start, old),
            new: first(group[0].new_range().start, new),
            lines: Vec::new(),
        };
        for change in group.iter().flat_map(|op| found.iter_changes(op)) {
            let sign = match change.tag() {
                ChangeTag::Delete => {
                    diff.removed += 1;
                    '-'
                }
                ChangeTag::Insert => {
                    diff.added += 1;
                    '+'
                }
                ChangeTag::Equal => ' ',
            };
            if room == 0 {
                diff.hidden += 1;
            } else {
                room -= 1;
                hunk.lines
                    .push(format!("{sign}{}", shorten(change.value())));
            }
        }
        if !hunk.lines.is_empty() {
            diff.hunks.push(hunk);
        }
    }
    diff
}

fn shorten(line: &str) -> String {
    match line.char_indices().nth(MAX_LINE_LENGTH) {
        Some((end, _)) => format!("{}…", &line[..end]),
        None => line.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diff_of(old: &Extract, new: &Extract) -> FileDiff {
        compare(old, new, MAX_DIFF_LINES)
    }

    fn file(text: &str) -> Extract {
        Extract {
            text: text.into(),
            first_line: Some(1),
        }
    }

    fn numbered(count: usize) -> String {
        (1..=count).map(|i| format!("{i}\n")).collect()
    }

    #[test]
    fn a_replaced_line_keeps_three_lines_around() {
        let diff = diff_of(
            &file(&numbered(20)),
            &file(&numbered(20).replace("10\n", "dix\nonze\n")),
        );
        assert_eq!((diff.added, diff.removed, diff.hidden), (2, 1, 0));
        let hunk = Hunk {
            old: Some(7),
            new: Some(7),
            lines: [
                " 7", " 8", " 9", "-10", "+dix", "+onze", " 11", " 12", " 13",
            ]
            .map(str::to_owned)
            .into(),
        };
        assert_eq!(diff.hunks, [hunk]);
    }

    #[test]
    fn distant_changes_are_apart_with_their_own_numbers() {
        let after = format!("0\n{}", numbered(40).replace("30\n", ""));
        let diff = diff_of(&file(&numbered(40)), &file(&after));
        let starts: Vec<_> = diff.hunks.iter().map(|hunk| (hunk.old, hunk.new)).collect();
        assert_eq!(starts, [(Some(1), Some(1)), (Some(27), Some(28))]);
    }

    #[test]
    fn an_added_or_deleted_file_has_all_its_lines() {
        let added = diff_of(&file(""), &file("a\nb\n"));
        assert_eq!(added.hunks[0].lines, ["+a", "+b"]);
        let deleted = diff_of(&file("a\nb"), &file(""));
        assert_eq!(deleted.hunks[0].lines, ["-a", "-b"]);
        assert_eq!((deleted.added, deleted.removed), (0, 2));
    }

    #[test]
    fn a_long_diff_is_cut_but_fully_counted() {
        let diff = diff_of(&file(""), &file(&numbered(MAX_DIFF_LINES + 120)));
        assert_eq!(MAX_DIFF_LINES, 500);
        assert_eq!(diff.hunks[0].lines.len(), 500);
        assert_eq!((diff.added, diff.hidden), (620, 120));
    }

    #[test]
    fn a_long_line_is_cut() {
        let diff = diff_of(&file(""), &file(&"é".repeat(1000)));
        assert_eq!(diff.hunks[0].lines[0].chars().count(), MAX_LINE_LENGTH + 2);
    }

    #[test]
    fn only_line_endings_give_no_line() {
        let diff = diff_of(&file("a\r\nb"), &file("a\nb\n"));
        assert_eq!(diff, FileDiff::default());
    }

    #[test]
    fn a_function_keeps_its_place_in_the_file() {
        let whole = "import os\n\nclass A:\n    def b(self):\n        pass\n";
        let found = locate("def b(self):\n        pass", whole);
        assert_eq!(found.first_line, Some(4));
        assert_eq!(found.text, "    def b(self):\n        pass");
        // Une classe sans ses méthodes n'est pas d'un seul tenant.
        assert_eq!(locate("class A:\n    x = 1", whole).first_line, None);
    }
}
