//! Les fonctions d'un fichier : leur nom et leur texte, lus avec tree-sitter.

use std::collections::BTreeMap;
use std::ops::Range;

use tree_sitter::{Language, Node, Parser};

/// Les langages que Gigogne sait lire, tels qu'on les cite au développeur.
pub const LANGUAGES: &str = "Python, JavaScript, TypeScript, Bash, Rust et Go";

/// Un fichier, découpé en fonctions.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Parts {
    /// Texte de chaque fonction, par nom. Une classe contient ses méthodes : `Mailer/send`. Son
    /// propre texte, sans elles, est sous `Mailer`.
    pub functions: BTreeMap<String, String>,
    /// Ce qui est en dehors des fonctions, sans les lignes vides.
    pub rest: String,
}

/// Découpe un fichier, ou rien si son langage est inconnu.
pub fn split(file: &str, text: &str) -> Option<Parts> {
    let mut parser = Parser::new();
    parser.set_language(&language(file, text)?).ok()?;
    let tree = parser.parse(text, None)?;
    let mut reader = Reader {
        text,
        functions: BTreeMap::new(),
    };
    let found = reader.read(tree.root_node(), "");
    Some(Parts {
        rest: without(text, 0..text.len(), &found),
        functions: reader.functions,
    })
}

fn language(file: &str, text: &str) -> Option<Language> {
    let name = file.rsplit('/').next().unwrap_or(file);
    let extension = match name.rsplit_once('.') {
        Some((_, extension)) => extension,
        // Un script sans extension dit son langage sur sa première ligne.
        None => {
            let first = text.lines().next().filter(|line| line.starts_with("#!"))?;
            let program = first.split(['/', ' ']).rfind(|word| !word.is_empty())?;
            match program.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.') {
                "python" => "py",
                "node" => "js",
                "sh" | "bash" => "sh",
                _ => return None,
            }
        }
    };
    Some(match extension {
        "py" => tree_sitter_python::LANGUAGE.into(),
        "js" | "mjs" | "cjs" | "jsx" => tree_sitter_javascript::LANGUAGE.into(),
        "ts" | "mts" | "cts" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        "sh" | "bash" => tree_sitter_bash::LANGUAGE.into(),
        "rs" => tree_sitter_rust::LANGUAGE.into(),
        "go" => tree_sitter_go::LANGUAGE.into(),
        _ => return None,
    })
}

struct Reader<'a> {
    text: &'a str,
    functions: BTreeMap<String, String>,
}

impl Reader<'_> {
    /// Lit les définitions contenues dans `node`, et dit où elles se trouvent.
    fn read(&mut self, node: Node, prefix: &str) -> Vec<Range<usize>> {
        let mut found = Vec::new();
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            let definition = unwrap(child);
            let Some((name, is_container)) = self.name(definition) else {
                found.extend(self.read(child, prefix));
                continue;
            };
            let name = format!("{prefix}{name}");
            // Une fonction est lue d'un bloc, même si elle en contient d'autres.
            let inside = match is_container {
                true => self.read(definition, &format!("{name}/")),
                false => Vec::new(),
            };
            let range = self.start(child)..child.end_byte();
            let own = match is_container {
                true => without(self.text, range.clone(), &inside),
                false => self.text[range.clone()].to_owned(),
            };
            // Le même nom peut revenir : surcharges, ou `struct` et `impl` en Rust.
            let text = self.functions.entry(name).or_default();
            text.push_str(&own);
            text.push('\n');
            found.push(range);
        }
        found
    }

    /// Le nom d'une fonction ou d'une classe, et si elle en contient d'autres.
    fn name(&self, node: Node) -> Option<(String, bool)> {
        let field = |name| Some(self.source(node.child_by_field_name(name)?));
        let name = || Some(field("name")?.trim_matches(['"', '\'']).to_owned());
        match node.kind() {
            "function_definition"
            | "function_declaration"
            | "generator_function_declaration"
            | "method_definition"
            | "function_item" => Some((name()?, false)),
            // En Go, une méthode est écrite hors de son type : `func (m *Mailer) Send()`.
            "method_declaration" => {
                let receiver = field("receiver")?.trim_matches(['(', ')']);
                let owner = base(receiver.split_whitespace().last()?);
                Some((format!("{owner}/{}", name()?), false))
            }
            "variable_declarator" => {
                let value = node.child_by_field_name("value")?.kind();
                let is_function = matches!(
                    value,
                    "arrow_function" | "function_expression" | "generator_function"
                );
                is_function.then_some((name()?, false))
            }
            "class_definition"
            | "class_declaration"
            | "abstract_class_declaration"
            | "internal_module"
            | "module"
            | "struct_item"
            | "enum_item"
            | "union_item"
            | "trait_item"
            | "type_spec" => Some((name()?, true)),
            // `mod billing;` renvoie à un autre fichier.
            "mod_item" => {
                node.child_by_field_name("body")?;
                Some((name()?, true))
            }
            "impl_item" => Some((base(field("type")?).to_owned(), true)),
            _ => None,
        }
    }

    /// Le début d'une définition, avec les commentaires et les attributs collés au-dessus.
    fn start(&self, node: Node) -> usize {
        let mut first = node;
        while let Some(above) = first.prev_sibling() {
            let is_note = matches!(
                above.kind(),
                "comment" | "line_comment" | "block_comment" | "attribute_item"
            );
            let touches = above.end_position().row + 1 >= first.start_position().row;
            let line = self.text[..above.start_byte()].rsplit('\n').next();
            let is_alone = line.is_some_and(|before| before.trim().is_empty());
            let is_shebang = above.start_byte() == 0 && self.source(above).starts_with("#!");
            if !is_note || !touches || !is_alone || is_shebang {
                break;
            }
            first = above;
        }
        first.start_byte()
    }

    fn source(&self, node: Node) -> &str {
        &self.text[node.byte_range()]
    }
}

/// La définition qu'un autre élément enveloppe : un décorateur, un `export`, un `const`.
fn unwrap(node: Node) -> Node {
    let inside = match node.kind() {
        "decorated_definition" => node.child_by_field_name("definition"),
        "export_statement" => node.child_by_field_name("declaration"),
        "lexical_declaration"
        | "variable_declaration"
        | "expression_statement"
        | "type_declaration"
            if node.named_child_count() == 1 =>
        {
            node.named_child(0)
        }
        _ => None,
    };
    inside.map_or(node, unwrap)
}

/// `Mailer`, pour `&Mailer`, `*Mailer`, `Mailer<T>` ou `Mailer[T]`.
fn base(name: &str) -> &str {
    let name = name.trim_start_matches(['&', '*', ' ']);
    name.split(['<', '[']).next().unwrap_or(name).trim()
}

/// Le texte de `range` sans ces morceaux, ni les lignes vides : ajouter une fonction ailleurs ne
/// doit pas le changer.
fn without(text: &str, range: Range<usize>, removed: &[Range<usize>]) -> String {
    let mut kept = String::new();
    let mut position = range.start;
    for hole in removed {
        kept.push_str(text.get(position..hole.start).unwrap_or_default());
        position = position.max(hole.end);
    }
    kept.push_str(text.get(position..range.end).unwrap_or_default());
    let lines = kept.lines().map(str::trim_end);
    let lines: Vec<_> = lines.filter(|line| !line.is_empty()).collect();
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(file: &str, text: &str) -> Parts {
        split(file, text).unwrap()
    }

    fn names(file: &str, text: &str) -> Vec<String> {
        parts(file, text).functions.into_keys().collect()
    }

    #[test]
    fn python_functions_and_classes_are_read() {
        let text = "\
import os
NOTE = '''
def fake(): pass
'''

# Le total.
@cached
def total(order):
    def inner(): pass
    return 1

class Mailer:
    retries = 3
    def send(self): pass

if __name__ == '__main__':
    total([])
";
        let parts = parts("a.py", text);
        let names: Vec<_> = parts.functions.keys().collect();
        assert_eq!(names, ["Mailer", "Mailer/send", "total"]);
        let total = &parts.functions["total"];
        assert!(total.starts_with("# Le total.\n@cached\ndef total"));
        assert!(total.contains("inner"));
        assert!(parts.functions["Mailer"].contains("retries = 3"));
        assert!(!parts.functions["Mailer"].contains("send"));
        for outside in ["import os", "fake", "__main__"] {
            assert!(parts.rest.contains(outside), "{outside}");
        }
        assert!(!parts.rest.contains("cached"));
    }

    #[test]
    fn javascript_functions_are_read() {
        let text = "\
export default function total() {}
const send = async (i) => { return i }
const LIMIT = 3
function* pages() {}
export class Mailer { retry() {} }
";
        let expected = ["Mailer", "Mailer/retry", "pages", "send", "total"];
        assert_eq!(names("a.js", text), expected);
        assert_eq!(names("a.jsx", "const A = () => <b>x</b>"), ["A"]);
    }

    #[test]
    fn typescript_functions_are_read() {
        let text = "\
export const send = (i: string): void => {}
export namespace Billing { export function total(): number { return 1 } }
abstract class Mailer { retry(): void {} }
";
        let expected = ["Billing", "Billing/total", "Mailer", "Mailer/retry", "send"];
        assert_eq!(names("a.ts", text), expected);
        assert_eq!(names("a.tsx", "const A = () => <b>x</b>"), ["A"]);
    }

    #[test]
    fn bash_functions_are_read_even_without_an_extension() {
        let text =
            "#!/usr/bin/env bash\ntotal() {\n  echo 1\n}\nfunction send { echo 2; }\ntotal\n";
        assert_eq!(names("facture.sh", text), ["send", "total"]);
        let parts = parts("bin/facture", text);
        assert_eq!(parts.functions.len(), 2);
        assert_eq!(parts.rest, "#!/usr/bin/env bash\ntotal");
    }

    #[test]
    fn rust_functions_are_read() {
        let text = "\
mod other;
mod billing { pub fn total() {} }
/// Envoie.
struct Mailer<T>(T);
impl<T> Mailer<T> {
    /// Encore.
    #[must_use]
    fn send(&self) {}
}
fn main() {}
";
        let parts = parts("a.rs", text);
        let names: Vec<_> = parts.functions.keys().collect();
        let expected = ["Mailer", "Mailer/send", "billing", "billing/total", "main"];
        assert_eq!(names, expected);
        assert!(parts.functions["Mailer"].contains("struct Mailer"));
        assert!(parts.functions["Mailer/send"].contains("/// Encore."));
        assert_eq!(parts.rest, "mod other;");
    }

    #[test]
    fn go_functions_are_read() {
        let text = "\
package main
type Mailer struct{}
func (m *Mailer) Send() {}
func total() int { return 1 }
";
        assert_eq!(names("a.go", text), ["Mailer", "Mailer/Send", "total"]);
    }

    #[test]
    fn two_functions_with_one_name_are_read_together() {
        let text = "class A:\n    @property\n    def x(self): pass\n    @x.setter\n    def x(self, v): pass\n";
        let parts = parts("a.py", text);
        assert!(parts.functions["A/x"].contains("setter"));
    }

    #[test]
    fn a_function_around_does_not_change_the_rest() {
        let before = parts("a.py", "import os\n\ndef a(): pass\n\nos.exit()\n");
        let after = parts(
            "a.py",
            "import os\n\n\ndef b(): pass\n\ndef a(): pass\n\nos.exit()\n",
        );
        assert_eq!(before.rest, after.rest);
        assert_eq!(before.functions["a"], after.functions["a"]);
    }

    #[test]
    fn a_syntax_error_does_not_hide_the_other_functions() {
        let text = "def total(a:\n    return 1\n\ndef send(x):\n    return x\n";
        let parts = parts("a.py", text);
        assert!(parts.functions.contains_key("send"));
        assert!(parts.rest.contains("total"), "rien n'est perdu : {parts:?}");
    }

    #[test]
    fn an_unknown_language_is_not_guessed() {
        assert_eq!(split("notes.md", "# total"), None);
        assert_eq!(split("facture", "total"), None);
        assert_eq!(split("facture", "#!/usr/bin/perl\n"), None);
    }
}
