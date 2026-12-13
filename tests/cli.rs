//! La commande `gigogne map`, lancée comme le ferait un agent.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

const MAP: &str = "\
domains:
  billing:
    name: Facturation
    components:
      invoice: { name: Facture, paths: [src/billing] }
      refund: { name: Remboursement, paths: [src/billing/refund] }
";

/// Un dépôt Git « sauvegarde », dans un dossier temporaire.
fn project(files: &[(&str, &str)]) -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap();
    let root = dir.path().join("sauvegarde");
    fs::create_dir(&root).unwrap();
    git(&root, &["init", "-q"]);
    for (file, content) in files {
        write(&root, file, content);
    }
    (dir, root)
}

fn write(root: &Path, file: &str, content: &str) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .arg("-C")
        .arg(root)
        .args(args)
        .status();
    assert!(status.unwrap().success(), "git {args:?}");
}

fn commit_all(root: &Path, tag: &str) {
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", tag]);
    git(root, &["tag", tag]);
}

fn gigogne_map(root: &Path) -> Output {
    gigogne(root, &["map"])
}

fn gigogne(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gigogne"))
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

#[test]
fn a_script_gives_a_single_line() {
    let (_dir, root) = project(&[("backup.sh", "")]);

    let output = gigogne_map(&root);

    assert_eq!(stdout(&output), "sauvegarde  1 fichier\n");
    assert!(output.status.success());
}

#[test]
fn a_mapped_project_shows_domains_components_and_leftovers() {
    let (_dir, root) = project(&[
        (".gigogne/domains.yml", MAP),
        ("src/billing/total.rs", ""),
        ("src/billing/tax.rs", ""),
        ("src/billing/refund/partial.rs", ""),
    ]);

    let output = gigogne_map(&root);

    assert_eq!(
        stdout(&output),
        "\
Facturation      3 fichiers
  Facture        2 fichiers
  Remboursement  1 fichier

NON RANGÉ  1 fichier
  .gigogne/domains.yml

NON DÉCRIT  Facturation
"
    );
    assert!(output.status.success());
}

const DESCRIBED_MAP: &str = "\
domains:
  billing:
    name: Facturation
    responsibility: Établir les factures
    components: { invoice: { name: Facture, paths: [billing] } }
  order:
    name: Commande
    sends: { billing: commandes payées }
    components: { cart: { name: Panier, paths: [order, .gigogne] } }
";

#[test]
fn the_map_shows_responsibilities_and_flows() {
    let (_dir, root) = project(&[
        (".gigogne/domains.yml", DESCRIBED_MAP),
        ("billing/a", ""),
        ("order/a", ""),
    ]);

    let output = gigogne_map(&root);

    assert_eq!(
        stdout(&output),
        "\
Facturation  1 fichier   Établir les factures
Commande     2 fichiers

FLUX DÉCLARÉS
  Commande → Facturation : commandes payées

NON DÉCRIT  Commande
"
    );
}

#[test]
fn the_page_carries_responsibilities_and_flows() {
    let (_dir, root) = project(&[
        (".gigogne/domains.yml", DESCRIBED_MAP),
        ("billing/a", ""),
        ("order/a", ""),
    ]);
    commit_all(&root, "v1");

    let output = gigogne(&root, &["diff", "v1", "--json"]);

    let data: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let billing = &data["domains"][0];
    assert_eq!(billing["responsibility"], "Établir les factures");
    assert_eq!(data["flows"][0]["data"], "commandes payées");
}
#[test]
fn an_invalid_map_names_the_file_and_fails() {
    let (_dir, root) = project(&[(".gigogne/domains.yml", "domains: {}")]);

    let output = gigogne_map(&root);

    let error = String::from_utf8(output.stderr).unwrap();
    assert!(
        error.starts_with(".gigogne/domains.yml : aucun domaine"),
        "{error}"
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
}

#[test]
fn a_diff_shows_what_changed_between_two_commits() {
    let (_dir, root) = project(&[
        (".gigogne/domains.yml", MAP),
        ("src/billing/total.rs", "1"),
        ("notes.txt", "1"),
    ]);
    commit_all(&root, "v1");
    write(&root, "src/billing/total.rs", "2");
    write(&root, "src/billing/tax.rs", "1");
    write(&root, "src/billing/vat.rs", "1");
    write(&root, "src/billing/refund/partial.rs", "1");
    fs::remove_file(root.join("notes.txt")).unwrap();
    commit_all(&root, "v2");

    let output = gigogne(&root, &["diff", "v1", "v2"]);

    assert_eq!(
        stdout(&output),
        "\
ÉCARTS AVEC L'INTENTION  non calculés : la branche n'a pas d'intention

Facturation      modifié
  Facture        modifié  2 ajoutés, 1 modifié
  Remboursement  ajouté   1 ajouté

NON RANGÉ  1 supprimé
  notes.txt  supprimé
"
    );
    assert!(output.status.success());
}

#[test]
fn a_diff_goes_up_to_the_last_commit_by_default() {
    let (_dir, root) = project(&[("backup.sh", "1")]);
    commit_all(&root, "v1");
    write(&root, "backup.sh", "2");
    commit_all(&root, "v2");

    let output = gigogne(&root, &["diff", "v1"]);

    assert_eq!(
        stdout(&output),
        "\
ÉCARTS AVEC L'INTENTION  non calculés : la branche n'a pas d'intention

sauvegarde  modifié  1 modifié
"
    );
}

#[test]
fn a_diff_without_change_says_so() {
    let (_dir, root) = project(&[("backup.sh", "1")]);
    commit_all(&root, "v1");

    let output = gigogne(&root, &["diff", "v1", "HEAD"]);

    assert_eq!(stdout(&output), "Aucun changement entre v1 et HEAD.\n");
    assert!(output.status.success());
}

#[test]
fn a_diff_with_an_unknown_commit_fails() {
    let (_dir, root) = project(&[("backup.sh", "1")]);
    commit_all(&root, "v1");

    let output = gigogne(&root, &["diff", "v9"]);

    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("« v9 » est introuvable"), "{error}");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn a_diff_can_be_read_by_a_program() {
    let (_dir, root) = project(&[("backup.sh", "1")]);
    commit_all(&root, "v1");
    git(&root, &["switch", "-q", "-c", "essai"]);

    let output = gigogne(&root, &["diff", "v1", "--json"]);

    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["version"], 1);
    assert_eq!(json["before"], "v1");
    assert_eq!(json["after"], "essai");
    assert_eq!(json["domains"][0]["name"], "sauvegarde");
    assert_eq!(json["domains"][0]["status"], "unchanged");
    assert!(output.status.success());
}

#[test]
fn a_script_gets_its_page_at_the_root_even_from_a_subfolder() {
    let (_dir, root) = project(&[("backup.sh", "1"), ("lib/zip.sh", "1")]);
    commit_all(&root, "v1");
    write(&root, "backup.sh", "2");
    commit_all(&root, "v2");

    let output = gigogne(&root.join("lib"), &["build", "v1"]);

    assert_eq!(stdout(&output), "Page écrite : .gigogne/page.html\n");
    let page = fs::read_to_string(root.join(".gigogne/page.html")).unwrap();
    assert!(page.contains(r#""modified":["backup.sh"]"#));
    assert!(output.status.success());
}

#[test]
fn changed_scenarios_are_listed_by_feature() {
    let feature = |steps: &str| format!("Feature: Basket\n{steps}");
    let first = "  @BASKET-1\n  Scenario: Pay\n    Then I see 10\n";
    let second = "  Scenario: Refund\n    Then I see 0\n";
    let (_dir, root) = project(&[("specs/basket.feature", &feature(first))]);
    commit_all(&root, "v1");
    write(
        &root,
        "specs/basket.feature",
        &feature(&(first.replace("10", "12") + second)),
    );
    write(&root, "broken.feature", "oops");
    commit_all(&root, "v2");

    let output = gigogne(&root, &["scenarios", "v1"]);

    let text = stdout(&output);
    let (unreadable, changes) = text.split_once("\n\n").unwrap();
    assert_eq!(
        unreadable,
        "Illisible : broken.feature (erreur de syntaxe Gherkin vers la ligne 2)"
    );
    assert_eq!(
        changes,
        "Basket\n  BASKET-1  modifié  Pay\n      - Then I see 10\n      + Then I see 12\n            ajouté   Refund\n"
    );
    assert!(output.status.success());
}

#[test]
fn a_script_without_scenarios_says_so() {
    let (_dir, root) = project(&[("backup.sh", "1")]);
    commit_all(&root, "v1");

    let output = gigogne(&root, &["scenarios", "v1"]);

    assert_eq!(
        stdout(&output),
        "Aucun scénario n'a changé entre v1 et HEAD.\n"
    );
}

fn json_value(json: &str) -> serde_json::Value {
    serde_json::from_str(json).unwrap()
}

/// Les données de la page, sans les lignes changées, qui ne sont pas dans `gigogne diff --json`.
fn page_data(page: &str) -> serde_json::Value {
    let (_, data) = page.split_once(r#"id="gigogne-data">"#).unwrap();
    let mut data = json_value(data.split_once("</script>").unwrap().0);
    assert!(data.as_object_mut().unwrap().remove("diffs").is_some());
    data
}

#[test]
fn the_page_data_and_the_page_carry_the_changed_scenarios() {
    let (_dir, root) = project(&[("backup.sh", "1")]);
    commit_all(&root, "v1");
    write(
        &root,
        "backup.feature",
        "Feature: Backup\n  Scenario: Copy\n    Then it is copied\n",
    );
    commit_all(&root, "v2");

    let json = stdout(&gigogne(&root, &["diff", "v1", "--json"]));
    gigogne(&root, &["build", "v1"]);

    let data: serde_json::Value = serde_json::from_str(&json).unwrap();
    let scenario = &data["scenarios"]["features"][0]["scenarios"][0];
    assert_eq!(scenario["title"], "Copy");
    assert_eq!(scenario["status"], "added");
    let page = fs::read_to_string(root.join(".gigogne/page.html")).unwrap();
    assert_eq!(page_data(&page), json_value(&json));
}

/// Deux scénarios : `BASKET-1`, dans `v1` et `v2`, et `BASKET-2`, ajouté par `v2`.
fn project_with_report(report: &str) -> (TempDir, PathBuf) {
    let first = "Feature: Basket\n  @BASKET-1\n  Scenario: Pay\n    Then I pay\n";
    let second = "  @BASKET-2\n  Scenario: Refund\n    Then I get it back\n";
    let (dir, root) = project(&[("basket.feature", first), (".gitignore", "*.xml")]);
    commit_all(&root, "v1");
    write(&root, "basket.feature", &format!("{first}{second}"));
    commit_all(&root, "v2");
    write(&root, "report.xml", report);
    (dir, root)
}

const REPORT: &str = "<testsuite><testcase name='BASKET-1'><failure/></testcase>\
    <testcase name='BASKET-2'/></testsuite>";

#[test]
fn test_results_are_shown_next_to_the_scenarios() {
    let (_dir, root) = project_with_report(REPORT);

    let output = gigogne(&root, &["scenarios", "v1", "--tests", "report.xml"]);

    assert_eq!(
        stdout(&output),
        "Basket\n  BASKET-2  ajouté  réussi  Refund\n\nInchangés, mais en échec\n  BASKET-1  Pay\n"
    );
    assert!(output.status.success());
}

#[test]
fn an_outdated_report_gives_no_result() {
    let (_dir, root) = project_with_report(REPORT);
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
    write(&root, "pay.sh", "");
    let file = fs::File::options().write(true).open(root.join("pay.sh"));
    file.unwrap().set_modified(later).unwrap();

    let output = gigogne(&root, &["scenarios", "v1", "--tests", "report.xml"]);

    assert_eq!(
        stdout(&output),
        "Rapport périmé : report.xml (pay.sh a changé depuis). Relance les tests.\n\n\
         Basket\n  BASKET-2  ajouté  à relancer  Refund\n"
    );
}

#[test]
fn test_results_only_apply_to_the_current_commit() {
    let (_dir, root) = project_with_report(REPORT);

    let output = gigogne(&root, &["scenarios", "v1", "v1", "--tests", "report.xml"]);

    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("HEAD"), "{error}");
    assert!(!output.status.success());
}

#[test]
fn a_missing_report_is_named() {
    let (_dir, root) = project_with_report(REPORT);

    let output = gigogne(&root, &["scenarios", "v1", "--tests", "nowhere.xml"]);

    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("nowhere.xml"), "{error}");
    assert!(error.contains("JUnit"), "{error}");
}

#[test]
fn the_page_carries_the_test_results() {
    let (_dir, root) = project_with_report(REPORT);

    let json = gigogne(&root, &["diff", "v1", "--json", "--tests", "report.xml"]);
    let build = gigogne(&root, &["build", "v1", "--tests", "report.xml"]);

    let data: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    let scenario = &data["scenarios"]["features"][0]["scenarios"][0];
    assert_eq!(scenario["outcome"], "passed");
    assert_eq!(data["results"]["regressions"][0]["id"], "BASKET-1");
    assert!(build.status.success());
    let page = fs::read_to_string(root.join(".gigogne/page.html")).unwrap();
    assert_eq!(page_data(&page), json_value(&stdout(&json)));
}

/// `PAY-1` et `PAY-2` existent dans `v1`, `PAY-3` est ajouté par `v2`. `v2` change le test de
/// `PAY-2` et laisse celui de `PAY-1` tel quel.
#[test]
fn the_page_tells_what_still_works_and_which_existing_tests_changed() {
    let scenario = |n| format!("  @PAY-{n}\n  Scenario: Case {n}\n    Then I pay {n}\n");
    let features = |last| (1..=last).map(scenario).collect::<String>();
    let test = |n, price| format!("def test_pay_{n}():\n    assert pay() == {price}\n\n");
    let (_dir, root) = project(&[
        ("pay.feature", &format!("Feature: Pay\n{}", features(2))),
        ("test_pay.py", &(test(1, 10) + &test(2, 20))),
        (".gitignore", "*.xml"),
    ]);
    commit_all(&root, "v1");
    write(
        &root,
        "pay.feature",
        &format!("Feature: Pay\n{}", features(3)),
    );
    let tests = test(1, 10) + &test(3, 30) + &test(2, 99);
    write(&root, "test_pay.py", &tests);
    commit_all(&root, "v2");
    let report =
        "<testsuite><testcase name='test_pay_2'/><testcase name='test_pay_3'/></testsuite>";
    write(&root, "report.xml", report);

    let json = stdout(&gigogne(
        &root,
        &["diff", "v1", "--json", "--tests", "report.xml"],
    ));

    let data: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        data["results"]["existing"],
        serde_json::json!({
            "total": 2,
            "passed": 1,
            "untested": [{ "id": "PAY-1", "title": "Case 1" }],
            "test_changed": [{ "id": "PAY-2", "title": "Case 2", "shared": false }],
        })
    );
}

/// `v2` change les deux composants de « heating », le Socle et la documentation de « web ».
fn project_with_links(links: &str) -> (TempDir, PathBuf) {
    let map = "domains:\n\
        \x20 heating:\n    name: Pilotage\n    components:\n\
        \x20     loop: { name: Boucle, paths: [loop] }\n\
        \x20     rules: { name: Règles, paths: [rules] }\n\
        \x20 web: { name: Suivi, components: { page: { name: Page, paths: [web] } } }\n\
        \x20 shared: { name: Socle, components: { all: { name: Projet, paths: [.gigogne, .gitignore] } } }\n";
    let old = "Feature: Heat\n  @HEAT-1\n  Scenario: Night\n    Then it heats\n";
    let (dir, root) = project(&[
        (".gigogne/domains.yml", map),
        (".gitignore", "*.xml"),
        ("loop/a.py", "1"),
        ("rules/a.py", "1"),
        ("web/heat.feature", old),
        ("web/README.md", "1"),
    ]);
    commit_all(&root, "v1");
    let new = "  @HEAT-2\n  Scenario: Now\n    Then it heats now\n";
    write(&root, "web/heat.feature", &format!("{links}{old}{new}"));
    for file in ["loop/a.py", "rules/a.py", "web/README.md"] {
        write(&root, file, "2");
    }
    write(&root, ".gitignore", "*.xml\n*.log");
    commit_all(&root, "v2");
    let report = "<testsuite><testcase name='HEAT-1'/><testcase name='HEAT-2'/></testsuite>";
    write(&root, "report.xml", report);
    (dir, root)
}

#[test]
fn the_page_links_changed_components_to_their_scenarios() {
    let (_dir, root) = project_with_links("@heating.loop\n");

    let json = stdout(&gigogne(
        &root,
        &["diff", "v1", "--json", "--tests", "report.xml"],
    ));

    let data: serde_json::Value = serde_json::from_str(&json).unwrap();
    let component = |domain: usize, rank: usize| &data["domains"][domain]["components"][rank];
    assert_eq!(
        component(0, 0)["protection"],
        serde_json::json!([
            { "id": "HEAT-1", "title": "Night", "status": "unchanged", "outcome": "passed" },
            { "id": "HEAT-2", "title": "Now", "status": "added", "outcome": "passed" },
        ])
    );
    assert_eq!(component(0, 1)["protection"], serde_json::json!([]));
    // Ni le Socle, ni un composant dont aucun code n'a changé.
    for domain in [1, 2] {
        assert_eq!(component(domain, 0)["status"], "modified");
        assert!(component(domain, 0).get("protection").is_none());
    }
    assert!(data.get("unlinked").is_none());
    // Relier un scénario ne change pas ce qu'il dit.
    let changed = &data["scenarios"]["features"][0]["scenarios"];
    assert_eq!(changed.as_array().unwrap().len(), 1);
}

#[test]
fn without_any_link_the_protection_is_unknown() {
    let (_dir, root) = project_with_links("");

    let json = stdout(&gigogne(&root, &["diff", "v1", "--json"]));

    let data: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(data["unlinked"], true);
    assert!(!json.contains("\"protection\""));
}

/// `v1` puis `v2` : un flux ajouté, un modifié et un supprimé.
fn project_with_changed_flows() -> (TempDir, PathBuf) {
    let map = |a: &str, b: &str| {
        format!(
            "domains:\n\
             \x20 a: {{ name: A, sends: {{ {a} }}, components: {{ x: {{ name: X, paths: [a, .gigogne] }} }} }}\n\
             \x20 b: {{ name: Bien, sends: {{ {b} }}, components: {{ y: {{ name: Y, paths: [b] }} }} }}\n\
             \x20 c: {{ name: C, components: {{ z: {{ name: Z, paths: [c] }} }} }}\n"
        )
    };
    let (dir, root) = project(&[
        (".gigogne/domains.yml", &map("b: ancien, c: mails", "")),
        ("a/1", ""),
        ("b/1", ""),
        ("c/1", ""),
    ]);
    commit_all(&root, "v1");
    write(
        &root,
        ".gigogne/domains.yml",
        &map("b: nouveau", "c: factures"),
    );
    commit_all(&root, "v2");
    (dir, root)
}

#[test]
fn a_diff_shows_the_flows_that_changed() {
    let (_dir, root) = project_with_changed_flows();

    let output = gigogne(&root, &["diff", "v1"]);

    assert_eq!(
        stdout(&output),
        "\
ÉCARTS AVEC L'INTENTION  non calculés : la branche n'a pas d'intention

A    modifié
  X  modifié  1 modifié

FLUX
  A → Bien  modifié
      - ancien
      + nouveau
  A → C     supprimé
      - mails
  Bien → C  ajouté
      + factures
"
    );
}

#[test]
fn the_page_carries_the_flows_that_changed() {
    let (_dir, root) = project_with_changed_flows();

    let output = gigogne(&root, &["diff", "v1", "--json"]);

    let data: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let flows = data["flows"].as_array().unwrap();
    let found: Vec<_> = flows
        .iter()
        .map(|f| format!("{}{} {} {}", f["from"], f["to"], f["status"], f["former"]))
        .collect();
    assert_eq!(
        found,
        [
            r#""a""b" "modified" "ancien""#,
            r#""a""c" "deleted" null"#,
            r#""b""c" "added" null"#,
        ]
    );
}

#[test]
fn an_unreadable_former_map_is_said() {
    let (_dir, root) = project(&[(".gigogne/domains.yml", "domains: {}"), ("a/1", "")]);
    commit_all(&root, "v1");
    let map = "domains: { a: { name: A, components: { x: { name: X, paths: [.] } } } }";
    write(&root, ".gigogne/domains.yml", map);
    commit_all(&root, "v2");

    let text = stdout(&gigogne(&root, &["diff", "v1"]));
    let json = stdout(&gigogne(&root, &["diff", "v1", "--json"]));

    assert!(
        text.ends_with("\nFLUX  non comparés : la carte de v1 est illisible\n"),
        "{text}"
    );
    assert!(json.contains(r#""unreadable_map":"v1""#), "{json}");
}

#[test]
fn a_diff_shows_the_paths_moved_in_the_map() {
    let map = |billing: &str, mail: &str, project: &str| {
        format!(
            "domains:
  billing: {{ name: Facturation, components: {{ x: {{ name: Facture, paths: [{billing}] }} }} }}
  mail: {{ name: Courrier, components: {{ x: {{ name: Envoi, paths: [{mail}] }} }} }}
  shared: {{ name: Socle, components: {{ x: {{ name: Projet, paths: [{project}] }} }} }}
"
        )
    };
    let before = map("src/billing, src/fax", "src/mail", ".");
    let (_dir, root) = project(&[(".gigogne/domains.yml", &before), ("src/fax/a", "")]);
    commit_all(&root, "v1");
    // Un changement de forme n'est pas un changement de chemin.
    let after = map("./src/billing/", "src/mail, src/fax", ".gigogne, README.md");
    write(&root, ".gigogne/domains.yml", &after);
    commit_all(&root, "v2");

    let text = stdout(&gigogne(&root, &["diff", "v1"]));

    let expected = "
CHEMINS DE LA CARTE
  Facturation / Facture
      - src/fax
  Courrier / Envoi
      + src/fax
  Socle / Projet
      - .
      + .gigogne
      + README.md
";
    assert!(text.ends_with(expected), "{text}");
    let json = stdout(&gigogne(&root, &["diff", "v1", "--json"]));
    let paths = r#""paths":{"added":["src/fax"],"removed":[]}"#;
    assert!(json.contains(paths), "{json}");

    write(&root, "src/fax/a", "2");
    commit_all(&root, "v3");
    let text = stdout(&gigogne(&root, &["diff", "v2"]));
    assert!(!text.contains("CHEMINS"), "{text}");
}

#[test]
fn the_page_names_the_branch_or_the_commit() {
    let (_dir, root) = project(&[("src/a", "")]);
    commit_all(&root, "v1");
    git(&root, &["switch", "-q", "-c", "docs/texte"]);
    let start = |args: &[&str]| {
        assert!(gigogne(&root, args).status.success());
        let page = fs::read_to_string(root.join(".gigogne/page.html")).unwrap();
        let (_, data) = page.split_once(r#""before":"v1","#).unwrap();
        data.split(r#","domains""#).next().unwrap().to_owned()
    };

    let branch = r#""after":"docs/texte","branch":"docs/texte""#;
    assert_eq!(start(&["build", "v1"]), branch);
    assert_eq!(start(&["build", "v1", "docs/texte"]), branch);
    // Une étiquette n'est pas une branche : elle reste telle que demandée.
    assert_eq!(start(&["build", "v1", "v1"]), r#""after":"v1""#);

    git(&root, &["switch", "-q", "--detach"]);
    let commit = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .current_dir(&root)
        .output()
        .unwrap();
    let commit = String::from_utf8(commit.stdout).unwrap();
    let commit = format!(r#""after":"{}""#, commit.trim());
    assert_eq!(start(&["build", "v1"]), commit);
}

#[test]
fn the_page_shows_the_plan_before_the_code() {
    let (_dir, root) = project(&[(".gigogne/domains.yml", MAP), ("src/billing/a", "")]);
    commit_all(&root, "v1");

    let missing = gigogne(&root, &["build", "v1", "--plan"]);
    let error = String::from_utf8(missing.stderr).unwrap();
    assert!(
        error.starts_with("Rien à présenter : la branche n'a pas d'intention."),
        "{error}"
    );
    assert_eq!(missing.status.code(), Some(1));

    let intent = r#"{ "goal": "Calculer la remise", "expected": ["billing.invoice"] }"#;
    write(&root, ".gigogne/changes/discount.json", intent);
    commit_all(&root, "v2");
    let page = |args: &[&str]| {
        assert!(gigogne(&root, args).status.success());
        fs::read_to_string(root.join(".gigogne/page.html")).unwrap()
    };

    let plan = page(&["build", "v1", "--plan"]);
    assert!(!plan.contains(r#""gaps":"#));
    assert!(plan.contains(r#""goals":["Calculer la remise"]"#));
    assert!(plan.contains(r#""status":"planned""#));
    // Après le code, la page montre ce qui a changé, et les écarts.
    let after = page(&["build", "v1"]);
    assert!(!after.contains(r#""plan":"#));
    let summary = r#""summary":{"goals":["Calculer la remise"],"done":[],"not_done":[]}"#;
    assert!(after.contains(summary));
    let gap = r#""gaps":{"found":[{"kind":"unchanged_component","name":"Facturation / Facture"}]}"#;
    assert!(after.contains(gap));
}

#[test]
fn a_new_map_moves_no_path() {
    let (_dir, root) = project(&[("billing/a", "")]);
    commit_all(&root, "v1");
    write(&root, ".gigogne/domains.yml", DESCRIBED_MAP);
    commit_all(&root, "v2");

    let text = stdout(&gigogne(&root, &["diff", "v1"]));

    assert!(!text.contains("CHEMINS"), "{text}");
}

#[test]
fn flows_are_new_when_the_map_is_new() {
    let (_dir, root) = project(&[("billing/a", "")]);
    commit_all(&root, "v1");
    write(&root, ".gigogne/domains.yml", DESCRIBED_MAP);
    commit_all(&root, "v2");

    let text = stdout(&gigogne(&root, &["diff", "v1"]));

    assert!(text.contains("Commande → Facturation  ajouté"), "{text}");
}

#[test]
fn init_says_what_it_wrote_and_what_to_do_next() {
    let (_dir, root) = project(&[("CLAUDE.md", "Répondre court\n"), ("src/a.rs", "")]);

    // Depuis un sous-dossier, l'installation se fait à la racine.
    let output = gigogne(&root.join("src"), &["init"]);

    assert_eq!(
        stdout(&output),
        "\
Gigogne est installé.
  .gigogne/guide.md                                     créé
  .gigogne/skills/README.md                             créé
  .gigogne/skills/domain-analysis/SKILL.md              créé
  .gigogne/skills/coupling-analysis/SKILL.md            créé
  .gigogne/skills/review-fidelity/SKILL.md              créé
  .gigogne/skills/licenses/tech-leads-club-LICENSE.txt  créé
  .gigogne/skills/licenses/agentic-atdd-MIT.txt         créé
  AGENTS.md                                             créé
  CLAUDE.md                                             complété
  .gitignore                                            créé

Relis ces fichiers et commite-les.
AGENTS.md dit à ton agent de lire le guide : demande-lui directement une évolution, avec tes mots.
"
    );
    let again = gigogne(&root, &["init"]);
    assert_eq!(
        stdout(&again),
        "Gigogne est déjà installé, et son guide et ses skills sont à jour.\n"
    );
}

#[test]
fn init_updates_an_old_guide() {
    let (_dir, root) = project(&[(".gigogne/guide.md", "vieux")]);
    let text = stdout(&gigogne(&root, &["init"]));
    let line = text.lines().find(|line| line.contains("guide.md"));
    assert!(line.unwrap().ends_with("  mis à jour"), "{text}");
    assert_ne!(
        fs::read_to_string(root.join(".gigogne/guide.md")).unwrap(),
        "vieux"
    );
}

#[test]
fn init_does_not_create_the_file_of_a_tool() {
    let (_dir, root) = project(&[]);
    assert!(gigogne(&root, &["init"]).status.success());
    assert!(!root.join("CLAUDE.md").exists());
}

#[cfg(unix)]
#[test]
fn init_writes_once_in_a_file_with_two_names() {
    let (_dir, root) = project(&[("AGENTS.md", "Parler français\n")]);
    std::os::unix::fs::symlink("AGENTS.md", root.join("CLAUDE.md")).unwrap();

    assert!(gigogne(&root, &["init"]).status.success());

    let text = fs::read_to_string(root.join("AGENTS.md")).unwrap();
    assert!(text.starts_with("Parler français\n\n## Gigogne"), "{text}");
    assert!(!text.contains("@AGENTS.md"), "{text}");
}

/// Une carte où « Facture » couvre ces chemins.
fn map_of(paths: &str) -> String {
    format!(
        "domains: {{ billing: {{ name: Facturation, components: {{ \
         invoice: {{ name: Facture, paths: [{paths}] }}, \
         other: {{ name: Reste, paths: [.gigogne] }} }} }} }}\n"
    )
}

#[test]
fn functions_of_an_unknown_language_are_refused() {
    let map = map_of("'facture.pl#total'");
    let (_dir, root) = project(&[
        (".gigogne/domains.yml", &map),
        ("facture.pl", "sub total {}"),
    ]);
    for command in ["map", "check"] {
        let output = gigogne(&root, &[command]);
        let error = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(!output.status.success(), "{command}");
        assert!(error.contains("« facture.pl »"), "{error}");
        assert!(error.contains("Python, JavaScript"), "{error}");
    }
}

#[test]
fn mapping_the_functions_of_a_script_is_not_a_change_of_its_code() {
    let script = "import os\ndef total(): pass\n";
    let whole = map_of("facture.py");
    let (_dir, root) = project(&[(".gigogne/domains.yml", &whole), ("facture.py", script)]);
    commit_all(&root, "v1");
    let functions = map_of("facture.py, 'facture.py#total'");
    write(&root, ".gigogne/domains.yml", &functions);
    commit_all(&root, "v2");

    let text = stdout(&gigogne(&root, &["diff", "v1"]));

    let changed = text.lines().find(|line| line.contains("Facture "));
    assert!(changed.is_none_or(|line| !line.contains("1 ")), "{text}");
}

#[test]
fn a_removed_script_keeps_its_functions_in_their_component() {
    let map = map_of("facture.py, 'facture.py#total'");
    let script = "import os\ndef total(): pass\n";
    let (_dir, root) = project(&[(".gigogne/domains.yml", &map), ("facture.py", script)]);
    commit_all(&root, "v1");
    fs::remove_file(root.join("facture.py")).unwrap();
    write(&root, "total.py", "");
    write(&root, ".gigogne/domains.yml", &map_of("total.py"));
    commit_all(&root, "v2");

    let text = stdout(&gigogne(&root, &["diff", "v1"]));

    assert!(text.contains("1 ajouté, 2 supprimés"), "{text}");
    assert!(!text.contains("NON RANGÉ"), "{text}");
}

#[test]
fn the_page_carries_the_changed_lines_but_not_the_terminal() {
    let script = "total = 0\n\ndef total():\n    return 1\n\ndef send():\n    return 2\n";
    let (_dir, root) = project(&[
        (
            ".gigogne/domains.yml",
            &map_of("a.py, a.py#total, a.py#send"),
        ),
        ("a.py", script),
        ("logo.png", "\0 1"),
    ]);
    commit_all(&root, "v1");
    let changed = script.replace("return 1", "return 10");
    write(&root, "a.py", &changed.replace("return 2", "return 20"));
    write(&root, "logo.png", "\0 2");
    write(&root, "notes.txt", "neuf\n");
    commit_all(&root, "v2");

    assert!(gigogne(&root, &["build", "v1", "v2"]).status.success());
    let page = fs::read_to_string(root.join(".gigogne/page.html")).unwrap();
    // Une fonction ne montre que ses lignes, avec leurs numéros dans le fichier.
    let total = r#""a.py#total":{"added":1,"removed":1,"hunks":[{"old":3,"new":3,"lines":[" def total():","-    return 1","+    return 10"]}]}"#;
    assert!(page.contains(total));
    assert!(page.contains(r#""logo.png":{"added":0,"removed":0,"hunks":[],"unreadable":true}"#));
    assert!(
        page.contains(
            r#""notes.txt":{"added":1,"removed":0,"hunks":[{"new":1,"lines":["+neuf"]}]}"#
        )
    );

    let json = stdout(&gigogne(&root, &["diff", "v1", "v2", "--json"]));
    assert!(!json.contains("return 10"), "{json}");
}
