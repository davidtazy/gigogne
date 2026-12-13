//! Les fonctions d'un fichier : leur nom et leur texte, lus avec tree-sitter.

use std::collections::BTreeMap;
use std::ops::Range;

use tree_sitter::{Language, Node, Parser};

/// Les langages que Gigogne sait lire, tels qu'on les cite au développeur.
pub const LANGUAGES: &str = "Python, JavaScript, TypeScript, Bash, Rust, Go, Java, \
    PHP, Ruby, C, C++, Lua, Dart, Zig et Solidity";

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
    let extension = extension(file, text)?;
    parser.set_language(&language(extension)?).ok()?;
    let tree = parser.parse(text, None)?;
    let mut reader = Reader {
        text,
        is_typescript: matches!(extension, "ts" | "mts" | "cts" | "tsx"),
        functions: BTreeMap::new(),
    };
    let found = reader.read(tree.root_node(), "");
    Some(Parts {
        rest: without(text, 0..text.len(), &found),
        functions: reader.functions,
    })
}

/// L'extension d'un fichier, ou celle que dit sa première ligne.
fn extension<'a>(file: &'a str, text: &str) -> Option<&'a str> {
    let name = file.rsplit('/').next().unwrap_or(file);
    Some(match name.rsplit_once('.') {
        Some((_, extension)) => extension,
        // Un script sans extension dit son langage sur sa première ligne.
        None => {
            let first = text.lines().next().filter(|line| line.starts_with("#!"))?;
            let program = first.split(['/', ' ']).rfind(|word| !word.is_empty())?;
            match program.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.') {
                "python" => "py",
                "node" => "js",
                "sh" | "bash" => "sh",
                "ruby" => "rb",
                "php" => "php",
                "lua" => "lua",
                _ => return None,
            }
        }
    })
}

fn language(extension: &str) -> Option<Language> {
    Some(match extension {
        "py" => tree_sitter_python::LANGUAGE.into(),
        "js" | "mjs" | "cjs" | "jsx" => tree_sitter_javascript::LANGUAGE.into(),
        "ts" | "mts" | "cts" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        "sh" | "bash" => tree_sitter_bash::LANGUAGE.into(),
        "rs" => tree_sitter_rust::LANGUAGE.into(),
        "go" => tree_sitter_go::LANGUAGE.into(),
        "java" => tree_sitter_java::LANGUAGE.into(),
        "php" => tree_sitter_php::LANGUAGE_PHP.into(),
        "rb" => tree_sitter_ruby::LANGUAGE.into(),
        "c" => tree_sitter_c::LANGUAGE.into(),
        // Un fichier « .h » peut être en C ou en C++, qui se lit avec la même grammaire.
        "cpp" | "cc" | "cxx" | "h" | "hpp" | "hh" => tree_sitter_cpp::LANGUAGE.into(),
        "lua" => tree_sitter_lua::LANGUAGE.into(),
        "dart" => tree_sitter_dart::LANGUAGE.into(),
        "zig" => tree_sitter_zig::LANGUAGE.into(),
        "sol" => tree_sitter_solidity::LANGUAGE.into(),
        _ => return None,
    })
}

struct Reader<'a> {
    text: &'a str,
    /// Ses interfaces et ses énumérations sont des types, qui ne contiennent pas de code.
    is_typescript: bool,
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
            let range = self.start(child)..end(child);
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
        let name = || Some(self.path(node.child_by_field_name("name")?));
        let has_body = node.child_by_field_name("body").is_some();
        match node.kind() {
            "function_definition"
            | "function_declaration"
            | "generator_function_declaration"
            | "method_definition"
            | "method"
            | "singleton_method"
            | "modifier_definition"
            | "constructor_declaration"
            | "function_item" => {
                let name = name().or_else(|| self.declared(node))?;
                Some((name, false))
            }
            "constructor_definition" => Some(("constructor".to_owned(), false)),
            "method_declaration" if node.child_by_field_name("receiver").is_none() => {
                let name = name().or_else(|| self.declared(node))?;
                Some((name, false))
            }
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
            // En Lua : `M.total = function() … end`.
            "assignment_statement" => {
                let [left, right] = [0, 1].map(|i| only_child(node.named_child(i)?));
                let is_function = right?.kind() == "function_definition";
                is_function.then_some((self.path(left?), false))
            }
            // En Zig : `const Mailer = struct { … };`.
            "variable_declaration" => {
                let value = node.named_child(u32::try_from(node.named_child_count()).ok()? - 1)?;
                let is_type = matches!(
                    value.kind(),
                    "struct_declaration" | "union_declaration" | "enum_declaration"
                );
                is_type.then_some((self.path(node.named_child(0)?), true))
            }
            "interface_declaration" | "enum_declaration" if self.is_typescript => None,
            // En C, `struct order o;` utilise une structure sans la définir.
            "struct_specifier"
            | "class_specifier"
            | "union_specifier"
            | "enum_specifier"
            | "namespace_definition"
                if !has_body =>
            {
                None
            }
            "struct_specifier"
            | "class_specifier"
            | "union_specifier"
            | "enum_specifier"
            | "namespace_definition"
            | "interface_declaration"
            | "enum_declaration"
            | "record_declaration"
            | "trait_declaration"
            | "mixin_declaration"
            | "extension_declaration"
            | "contract_declaration"
            | "library_declaration"
            | "class"
            | "class_definition"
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
            "mod_item" => has_body.then_some((name()?, true)),
            "impl_item" => Some((base(field("type")?).to_owned(), true)),
            _ => None,
        }
    }

    /// Le nom d'une fonction dont la grammaire ne le donne pas directement.
    fn declared(&self, node: Node) -> Option<String> {
        // En Dart, il est dans la signature : `Mailer.named` en a deux.
        if let Some(signature) = node.child_by_field_name("signature") {
            let signature = match signature.kind() {
                "method_signature" => signature.named_child(0)?,
                _ => signature,
            };
            let mut cursor = signature.walk();
            let names = signature.children_by_field_name("name", &mut cursor);
            let names: Vec<_> = names.map(|name| self.source(name)).collect();
            return (!names.is_empty()).then(|| names.concat());
        }
        // En C et en C++, il est entouré de son type : `static char *name(void)`.
        let mut inside = node.child_by_field_name("declarator")?;
        while inside.kind().ends_with("_declarator") {
            let next = inside.child_by_field_name("declarator");
            inside = next.or_else(|| inside.named_child(0))?;
        }
        Some(self.path(inside))
    }

    /// Un nom, où `Mailer::send`, `Mailer.send` et `Mailer:send` deviennent `Mailer/send`.
    fn path(&self, name: Node) -> String {
        let text = self.source(name);
        match name.kind() {
            "qualified_identifier" | "scope_resolution" => text.replace("::", "/"),
            "dot_index_expression" | "method_index_expression" => text.replace(['.', ':'], "/"),
            _ => text.trim_matches(['"', '\'']).to_owned(),
        }
    }

    /// Le début d'une définition, avec les commentaires et les attributs collés au-dessus.
    fn start(&self, node: Node) -> usize {
        let mut first = node;
        while let Some(above) = first.prev_sibling() {
            let is_note = matches!(
                above.kind(),
                "comment"
                    | "line_comment"
                    | "block_comment"
                    | "documentation_comment"
                    | "attribute_item"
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

/// La fin d'une définition, avec le point-virgule qui la suit en C.
fn end(node: Node) -> usize {
    let next = node.next_sibling().filter(|next| next.kind() == ";");
    next.unwrap_or(node).end_byte()
}

/// Le seul élément d'une liste.
fn only_child(list: Node) -> Option<Node> {
    (list.named_child_count() == 1).then(|| list.named_child(0))?
}

/// La définition qu'un autre élément enveloppe : un décorateur, un `export`, un `const`.
fn unwrap(node: Node) -> Node {
    let inside = match node.kind() {
        "decorated_definition" => node.child_by_field_name("definition"),
        "export_statement" => node.child_by_field_name("declaration"),
        // En C++ : `template<typename T> T total(T a)`.
        "template_declaration" => node.named_child(1),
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
    fn java_functions_are_read() {
        let text = "\
import java.util.List;
/** Envoie. */
@Service public class Mailer { int n; Mailer() {} void send() {} }
interface Port { void x(); }
";
        let expected = ["Mailer", "Mailer/Mailer", "Mailer/send", "Port", "Port/x"];
        assert_eq!(names("A.java", text), expected);
        assert_eq!(parts("A.java", text).rest, "import java.util.List;");
    }

    #[test]
    fn php_functions_are_read() {
        let text = "\
<?php
namespace App;
function total() {}
class Mailer { public function send() {} }
";
        assert_eq!(names("a.php", text), ["Mailer", "Mailer/send", "total"]);
        assert_eq!(parts("a.php", text).rest, "<?php\nnamespace App;");
    }

    #[test]
    fn ruby_functions_are_read() {
        let text = "\
def total
  1
end
module Billing
  class Mail::Sender
    def send_it
    end
    def self.retry?
    end
  end
end
";
        let expected = [
            "Billing",
            "Billing/Mail/Sender",
            "Billing/Mail/Sender/retry?",
            "Billing/Mail/Sender/send_it",
            "total",
        ];
        assert_eq!(names("a.rb", text), expected);
    }

    #[test]
    fn c_functions_are_read() {
        let text = "\
#include <stdio.h>
struct order { int a; };
static char *name(void) { return 0; }
struct order first(struct order o) { return o; }
int (*chosen(void))(int) { return 0; }
";
        assert_eq!(names("a.c", text), ["chosen", "first", "name", "order"]);
        assert_eq!(parts("a.c", text).rest, "#include <stdio.h>");
    }

    #[test]
    fn cpp_functions_are_read() {
        let text = "\
namespace b { class Mailer { public: ~Mailer() {} void send() {} }; }
template<typename T> T total(T a) { return a; }
void Mailer::retry() {}
int& last() {}
";
        let expected = [
            "Mailer/retry",
            "b",
            "b/Mailer",
            "b/Mailer/send",
            "b/Mailer/~Mailer",
            "last",
            "total",
        ];
        assert_eq!(names("a.cpp", text), expected);
        assert_eq!(names("a.h", "class A { void b() {} };"), ["A", "A/b"]);
        assert_eq!(parts("a.cpp", text).rest, "");
    }

    #[test]
    fn lua_functions_are_read() {
        let text = "\
function total() end
function M.retry() end
function M:go() end
local send = function() end
M.stop = function() end
local limit = 3
";
        let expected = ["M/go", "M/retry", "M/stop", "send", "total"];
        assert_eq!(names("a.lua", text), expected);
        assert_eq!(parts("a.lua", text).rest, "local limit = 3");
    }

    #[test]
    fn dart_functions_are_read() {
        let text = "\
import 'dart:io';
/// Le total.
int total() => 1;
class Mailer { Mailer.fast() {} void send() {} int get size => 1; }
";
        let expected = [
            "Mailer",
            "Mailer/Mailer.fast",
            "Mailer/send",
            "Mailer/size",
            "total",
        ];
        assert_eq!(names("a.dart", text), expected);
        assert_eq!(parts("a.dart", text).rest, "import 'dart:io';");
    }

    #[test]
    fn zig_functions_are_read() {
        let text = "\
const std = @import(\"std\");
pub fn total() u32 { return 1; }
const Mailer = struct { n: u32, fn send() void {} };
";
        assert_eq!(names("a.zig", text), ["Mailer", "Mailer/send", "total"]);
        assert_eq!(parts("a.zig", text).rest, "const std = @import(\"std\");");
    }

    #[test]
    fn solidity_functions_are_read() {
        let text = "\
contract Mailer { constructor() {} modifier owned() {_;} function send() public {} }
function total() pure {}
";
        let expected = [
            "Mailer",
            "Mailer/constructor",
            "Mailer/owned",
            "Mailer/send",
            "total",
        ];
        assert_eq!(names("a.sol", text), expected);
    }

    #[test]
    fn typescript_types_stay_outside_the_functions() {
        let text = "interface Order { id: number }\nenum Kind { A }\nfunction total() {}";
        assert_eq!(names("a.ts", text), ["total"]);
        assert!(parts("a.ts", text).rest.contains("interface Order"));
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
