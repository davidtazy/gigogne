//! Le lancement des tests d'acceptation, commun à tous les domaines.

use std::env;
use std::fmt::Debug;
use std::fs::{self, File};
use std::io;
use std::path::PathBuf;

use cucumber::codegen::WorldInventory;
use cucumber::writer::{Basic, Coloring, JUnit};
use cucumber::{World, WriterExt as _};

/// Dossier où écrire les rapports JUnit, un par dossier de scénarios.
const REPORTS: &str = "JUNIT_DIR";

/// Exécute les scénarios du dossier `features`. Une étape sans code fait échouer les tests.
pub async fn run<W: World + WorldInventory + Debug>(features: &'static str) {
    let tests = W::cucumber();
    let Some(folder) = env::var_os(REPORTS).filter(|folder| !folder.is_empty()) else {
        return tests.fail_on_skipped().run_and_exit(features).await;
    };
    let terminal = Basic::raw(io::stdout(), Coloring::Auto, 0).summarized();
    let report = JUnit::for_tee(report_file(folder.into(), features), 0);
    tests
        .with_writer(terminal.tee::<W, _>(report).normalized())
        .fail_on_skipped()
        .run_and_exit(features)
        .await;
}

/// `features/check` écrit son rapport dans `features-check.xml`.
fn report_file(folder: PathBuf, features: &str) -> File {
    let path = folder.join(features.replace('/', "-") + ".xml");
    fs::create_dir_all(&folder)
        .and_then(|()| File::create(&path))
        .unwrap_or_else(|e| panic!("{} : {e}", path.display()))
}
