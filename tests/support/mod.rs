//! Le lancement des tests d'acceptation, commun à tous les domaines.

use std::fmt::Debug;

use cucumber::World;
use cucumber::codegen::WorldInventory;

/// Exécute les scénarios du dossier `features`. Une étape sans code fait échouer les tests.
pub async fn run<W: World + WorldInventory + Debug>(features: &'static str) {
    W::cucumber().fail_on_skipped().run_and_exit(features).await;
}
