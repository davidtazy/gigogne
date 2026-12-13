//! Les tests existants qu'une évolution a modifiés, quel que soit leur langage.
//!
//! Gigogne ne comprend pas le code : il compare, avant et après, le bloc qui suit l'identifiant
//! d'un scénario. Un test qui ne porte pas d'identifiant n'est donc pas suivi.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::scenarios::ScenarioChanges;
use crate::extraction::inventory::{self, InventoryError};

/// Les identifiants, parmi `ids`, dont un test a été modifié ou supprimé entre deux commits du
/// projet qui contient `path`.
pub fn read(
    path: &Path,
    before: &str,
    after: &str,
    ids: &BTreeSet<String>,
) -> Result<BTreeSet<String>, InventoryError> {
    let root = inventory::project_root(path)?;
    let former = inventory::read_commit(&root, before)?;
    let current = inventory::read_commit(&root, after)?;
    let changed = |commit: &BTreeMap<String, String>, other: &BTreeMap<String, String>| {
        let files = commit.iter();
        files
            .filter(|(file, hash)| is_code(file) && other.get(*file) != Some(hash))
            .map(|(_, hash)| inventory::read_blob(&root, hash))
            .collect::<Result<Vec<_>, _>>()
    };
    Ok(compare(
        &changed(&former, &current)?,
        &changed(&current, &former)?,
        ids,
    ))
}

/// Les identifiants de tous les scénarios, y compris ceux que l'évolution supprime : le test de
/// l'un s'arrête où commence celui de l'autre.
pub fn known_ids<'a>(
    current: impl Iterator<Item = &'a Option<String>>,
    changes: &'a ScenarioChanges,
) -> BTreeSet<String> {
    let changed = changes.scenarios.iter().map(|delta| &delta.scenario.id);
    current.chain(changed).flatten().cloned().collect()
}

fn compare(before: &[String], after: &[String], ids: &BTreeSet<String>) -> BTreeSet<String> {
    let (former, current) = (blocks(before, ids), blocks(after, ids));
    let kept = |(id, block): &(&str, String)| {
        let mut same = current.iter().filter(|(other, _)| other == id);
        same.any(|(_, text)| text == block)
    };
    let modified = former.iter().filter(|found| !kept(found));
    modified.map(|(id, _)| (*id).to_owned()).collect()
}

/// Les scénarios et les documents citent des identifiants sans rien tester.
fn is_code(file: &str) -> bool {
    !file.ends_with(".feature") && !file.ends_with(".md") && !file.starts_with(".gigogne/")
}

/// Chaque bloc qui commence par une ligne citant un identifiant.
fn blocks<'a>(files: &[String], ids: &'a BTreeSet<String>) -> Vec<(&'a str, String)> {
    let ids: Vec<_> = ids.iter().map(|id| (id.as_str(), plain(id))).collect();
    let cited = |line: &str| -> Vec<&str> {
        let line = plain(line);
        let found = ids.iter().filter(|(_, plain)| mentions(&line, plain));
        found.map(|(id, _)| *id).collect()
    };
    let mut blocks = Vec::new();
    for file in files {
        let lines: Vec<_> = file.lines().filter(|l| !l.trim().is_empty()).collect();
        for (start, line) in lines.iter().enumerate() {
            let found = cited(line);
            if found.is_empty() {
                continue;
            }
            let length = block_length(&lines[start..], |line| !cited(line).is_empty());
            let margin = indent(line);
            let block = lines[start..start + length].iter();
            // Déplacer un test dans un groupe ne le modifie pas.
            let block: Vec<_> = block
                .map(|l| l.get(margin..).unwrap_or(l).trim_end())
                .collect();
            let block = block.join("\n");
            blocks.extend(found.into_iter().map(|id| (id, block.clone())));
        }
    }
    blocks
}

/// Nombre de lignes du bloc : jusqu'au retour à la marge, ou jusqu'au test suivant. Les lignes à
/// la marge comptent avant le corps, comme une étiquette au-dessus d'une fonction.
fn block_length(lines: &[&str], starts_another: impl Fn(&str) -> bool) -> usize {
    let margin = indent(lines[0]);
    let mut in_body = false;
    for (rank, line) in lines.iter().enumerate().skip(1) {
        let closes = line.trim_start().starts_with(['}', ')', ']', '{']);
        let outside = indent(line) < margin || (indent(line) == margin && in_body && !closes);
        if outside || starts_another(line) {
            return rank;
        }
        in_body |= indent(line) > margin;
    }
    lines.len()
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// `PANIER-1` s'écrit `panier_1` dans un nom de fonction.
fn plain(text: &str) -> String {
    text.to_lowercase().replace('_', "-")
}

/// `id` figure dans `text` sans être un morceau d'un identifiant plus long.
fn mentions(text: &str, id: &str) -> bool {
    text.match_indices(id).any(|(start, _)| {
        let before = text[..start].chars().next_back();
        let after = text[start + id.len()..].chars().next();
        ![before, after]
            .into_iter()
            .flatten()
            .any(char::is_alphanumeric)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changed(before: &str, after: &str) -> Vec<String> {
        let ids = ["PAY-1", "PAY-2", "PAY-10"].map(str::to_owned);
        let files = |text: &str| [text.to_owned()];
        let found = compare(&files(before), &files(after), &ids.into());
        found.into_iter().collect()
    }

    const PYTHON: &str = "def test_pay_1():\n    assert a\n\n    assert b\n\ndef test_pay_2(\n    x,\n):\n    assert c\n\ndef helper():\n    return 1\n";
    const SCRIPT: &str = "check({\n  'PAY-1': () => {\n    expect(a)\n  },\n\n  'PAY-2': () => {\n    expect(b)\n  },\n})\n";
    const RUST: &str = "mod tests {\n    #[test]\n    fn pay_1() {\n        a();\n    }\n\n    #[test]\n    fn pay_2() {\n        b();\n    }\n}\n";
    const JAVA: &str = "class T {\n    @Tag(\"PAY-1\")\n    @Test\n    void pays()\n    {\n        a();\n    }\n\n    @Test\n    void other() {\n        b();\n    }\n}\n";

    #[test]
    fn a_changed_or_removed_line_modifies_only_its_own_test() {
        for (code, from, to, id) in [
            (PYTHON, "assert b", "assert z", "PAY-1"),
            (PYTHON, "    assert b\n", "", "PAY-1"),
            (PYTHON, "assert c", "pass", "PAY-2"),
            (SCRIPT, "expect(a)", "expect(z)", "PAY-1"),
            (RUST, "b();", "", "PAY-2"),
            (JAVA, "a();", "z();", "PAY-1"),
        ] {
            assert_eq!(changed(code, &code.replace(from, to)), [id], "{code}");
        }
    }

    #[test]
    fn what_surrounds_a_test_does_not_modify_it() {
        for (code, from, to) in [
            (PYTHON, "return 1", "return 2"),
            (
                PYTHON,
                "def test_pay_2",
                "def test_pay_10():\n    new()\n\ndef test_pay_2",
            ),
            (
                PYTHON,
                "def helper",
                "def test_new():\n    new()\n\ndef helper",
            ),
            (
                RUST,
                "    #[test]\n    fn pay_2",
                "    #[test]\n    fn new() {\n        c();\n    }\n\n    #[test]\n    fn pay_2",
            ),
            (JAVA, "b();", "z();"),
            (SCRIPT, "\n\n", "\n"),
        ] {
            let after = code.replace(from, to);
            assert_ne!(after, code);
            assert!(changed(code, &after).is_empty(), "{after}");
        }
    }

    #[test]
    fn a_moved_test_is_not_modified_but_a_removed_one_is() {
        let test = "def test_pay_1():\n    assert a\n";
        let grouped = "class Pay:\n    def test_pay_1():\n        assert a\n";
        assert!(changed(test, grouped).is_empty());
        assert_eq!(changed(test, ""), ["PAY-1"]);
        // Un test nouveau n'existait pas avant.
        assert!(changed("", test).is_empty());
    }

    #[test]
    fn scenarios_and_documents_are_not_tests() {
        assert!(is_code("tests/test_pay.py"));
        for file in ["a.feature", "docs/plan.md", ".gigogne/changes/a.json"] {
            assert!(!is_code(file), "{file}");
        }
    }
}
