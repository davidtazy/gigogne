//! Les données de la page : contrat entre le moteur et la page web.
//!
//! Le format est décrit par `schemas/page.schema.json`. Tout changement incompatible
//! augmente `VERSION`.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::comparison::check::SHARED;
use crate::comparison::file_diffs::FileDiff;
use crate::comparison::flows::FlowChanges;
use crate::comparison::gaps::{Component, Gaps};
use crate::comparison::paths::{PathChanges, PathDelta};
use crate::comparison::{ComponentDelta, Delta, FileChanges, Status};
use crate::extraction::inventory::Revision;
use crate::extraction::map::Classification;
use crate::framing::changed_tests::TestChange;
use crate::framing::intent::{Budget, Intent, Share};
use crate::framing::results::{Outcome, Results};
use crate::framing::scenarios::{
    Line, LineStatus, Scenario, ScenarioChanges, ScenarioDelta, is_code,
};
use crate::framing::summary::Summary;

pub const VERSION: u32 = 1;

#[derive(Debug, Default, Serialize)]
pub struct PageData {
    pub version: u32,
    /// Noms des commits comparés, tels que demandés.
    pub before: String,
    pub after: String,
    /// La branche montrée. Absente pour un simple commit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    pub domains: Vec<PageDomain>,
    /// Déclarés dans la carte, pas vérifiés dans le code.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub flows: Vec<PageFlow>,
    /// Ce que l'agent compte faire. Absent après le code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<PagePlan>,
    /// Ce que l'agent dit avoir fait. Absent avant le code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<PageSummary>,
    /// Ce qui diffère de l'intention. Absent avant le code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gaps: Option<PageGaps>,
    /// Commit dont la carte est illisible : les flux n'ont pas pu être comparés.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unreadable_map: Option<String>,
    /// Changements dans des fichiers qu'aucun composant ne couvre.
    pub unmapped: PageFiles,
    /// Les lignes changées de chaque fichier. Absentes hors de la page : elles sont longues.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub diffs: BTreeMap<String, PageDiff>,
    pub scenarios: PageScenarios,
    /// Aucun scénario n'est relié à un composant : on ne sait pas ce qui est protégé.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unlinked: bool,
    /// Absent sans rapport de tests.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<PageResults>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct PageDiff {
    /// Nombre de lignes ajoutées et retirées, même si le diff est coupé.
    pub added: usize,
    pub removed: usize,
    pub hunks: Vec<PageHunk>,
    /// Lignes du diff que la page n'a pas reçues, parce qu'il est trop long.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hidden: Option<usize>,
    /// Le contenu n'est pas du texte.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unreadable: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct PageHunk {
    /// Numéros de la première ligne, avant et après, s'ils sont connus.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new: Option<usize>,
    /// Chaque ligne commence par `+`, `-` ou une espace.
    pub lines: Vec<String>,
}

/// Écrit par l'agent : une affirmation, que rien ne vérifie.
#[derive(Debug, Serialize)]
pub struct PageSummary {
    /// Ce que l'évolution devait apporter, repris de l'intention.
    pub goals: Vec<String>,
    pub done: Vec<String>,
    pub not_done: Vec<String>,
    /// Les fichiers qui n'ont pas pu être lus, et pourquoi.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unreadable: Option<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct PageGaps {
    /// Pourquoi les écarts ne sont pas connus. La liste est alors vide.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown: Option<String>,
    pub found: Vec<PageGap>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct PageGap {
    pub kind: PageGapKind,
    /// Le composant ou le scénario concerné, tel que le développeur le lit.
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PageGapKind {
    UnannouncedComponent,
    UnchangedComponent,
    UnannouncedScenario,
    MissingScenario,
}

#[derive(Debug, Serialize)]
pub struct PagePlan {
    pub goals: Vec<String>,
    /// Les travaux prévus, en phrases simples.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub work: Vec<String>,
    pub budget: PageBudget,
}

/// Ce que l'évolution annonce, et la limite pour rester compréhensible.
#[derive(Debug, Serialize)]
pub struct PageBudget {
    pub domains: PageShare,
    pub components: PageShare,
    pub scenarios: PageShare,
}

#[derive(Debug, Serialize)]
pub struct PageShare {
    pub used: usize,
    pub limit: usize,
}

/// Ce que disent les rapports de tests, en plus du résultat de chaque scénario changé.
#[derive(Debug, Default, Serialize)]
pub struct PageResults {
    /// Scénarios en échec que l'évolution n'a pas changés.
    pub regressions: Vec<PageRegression>,
    pub outdated: Vec<PageOutdated>,
    pub existing: PageExisting,
}

/// Les comportements existants : les scénarios que l'évolution n'a pas changés.
#[derive(Debug, Default, Serialize)]
pub struct PageExisting {
    pub total: usize,
    pub passed: usize,
    /// Ceux qu'aucun test n'a vérifiés.
    pub untested: Vec<PageExistingScenario>,
    /// Ceux dont l'évolution a modifié un test.
    pub test_changed: Vec<PageChangedTest>,
}

#[derive(Debug, Serialize)]
pub struct PageExistingScenario {
    pub id: Option<String>,
    pub title: String,
}

#[derive(Debug, Serialize)]
pub struct PageChangedTest {
    pub id: String,
    pub title: String,
    /// Le test lui-même n'a pas changé, seulement le reste de son fichier.
    pub shared: bool,
}

#[derive(Debug, Serialize)]
pub struct PageRegression {
    pub id: Option<String>,
    pub title: String,
    pub feature: String,
    pub lines: Vec<String>,
}

/// Un rapport plus ancien que le code.
#[derive(Debug, Serialize)]
pub struct PageOutdated {
    pub report: String,
    /// Fichier changé depuis.
    pub file: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PageOutcome {
    Passed,
    Failed,
    Untested,
    Outdated,
}

/// Les scénarios changés, et les fichiers que Gigogne n'a pas su lire.
#[derive(Debug, Default, Serialize)]
pub struct PageScenarios {
    pub features: Vec<PageFeature>,
    pub unreadable: Vec<PageUnreadable>,
}

#[derive(Debug, Serialize)]
pub struct PageFeature {
    pub name: String,
    pub scenarios: Vec<PageScenario>,
}

#[derive(Debug, Serialize)]
pub struct PageScenario {
    pub id: Option<String>,
    pub title: String,
    pub status: PageStatus,
    /// Absent sans rapport de tests, et pour un scénario supprimé.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<PageOutcome>,
    /// Le scénario en entier ; l'avant et l'après s'il est modifié.
    pub lines: Vec<PageLine>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct PageLine {
    pub status: PageLineStatus,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PageLineStatus {
    Added,
    Removed,
    Unchanged,
}

#[derive(Debug, Serialize)]
pub struct PageUnreadable {
    pub file: String,
    pub reason: String,
}

/// Des données envoyées par un domaine à un autre, désignés par leur identifiant.
#[derive(Debug, Serialize)]
pub struct PageFlow {
    pub from: String,
    pub to: String,
    pub data: String,
    pub status: PageStatus,
    /// Données envoyées avant, si elles ont changé.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub former: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PageDomain {
    pub id: String,
    pub name: String,
    /// Ce que fait le domaine. Absent si la carte ne le dit pas.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub responsibility: Option<String>,
    pub status: PageStatus,
    pub components: Vec<PageComponent>,
}

#[derive(Debug, Serialize)]
pub struct PageComponent {
    pub id: String,
    pub name: String,
    pub status: PageStatus,
    /// Nombre de fichiers au commit d'arrivée.
    pub file_count: usize,
    pub files: PageFiles,
    /// Absent si la carte n'a pas changé pour ce composant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paths: Option<PagePaths>,
    /// Les scénarios reliés à ce composant, dont le code a changé. Le lien est déclaré, pas mesuré.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protection: Option<Vec<PageLinkedScenario>>,
}

#[derive(Debug, Serialize)]
pub struct PageLinkedScenario {
    pub id: Option<String>,
    pub title: String,
    /// `Unchanged` : il existait avant.
    pub status: PageStatus,
    /// Absent sans rapport de tests.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<PageOutcome>,
}

/// Chemins que la carte ajoute ou retire à un composant.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct PagePaths {
    pub added: Vec<String>,
    pub removed: Vec<String>,
}

/// Fichiers qui ont changé.
#[derive(Debug, Default, Serialize)]
pub struct PageFiles {
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub deleted: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PageStatus {
    Added,
    Modified,
    Deleted,
    Unchanged,
    /// Annoncé, avant le code.
    Planned,
    /// Annoncé, et encore sans aucun fichier.
    PlannedNew,
}

impl PageData {
    /// Réunit le constat et les composants inchangés du commit d'arrivée.
    pub fn new(before: &str, after: &str, delta: &Delta, arrival: &Classification) -> Self {
        // Les clés gardent l'ordre de la carte : par identifiant.
        let mut domains: BTreeMap<&str, PageDomain> = BTreeMap::new();
        for domain in &arrival.domains {
            let components: Vec<_> = domain
                .components
                .iter()
                .filter(|component| !component.files.is_empty())
                .map(|component| PageComponent {
                    id: component.id.clone(),
                    name: component.name.clone(),
                    status: PageStatus::Unchanged,
                    file_count: component.files.len(),
                    files: PageFiles::default(),
                    paths: None,
                    protection: None,
                })
                .collect();
            if !components.is_empty() {
                let page = PageDomain {
                    id: domain.id.clone(),
                    name: domain.name.clone(),
                    responsibility: domain.responsibility.clone(),
                    status: PageStatus::Unchanged,
                    components,
                };
                domains.insert(&domain.id, page);
            }
        }
        // Un domaine vidé de ses fichiers reste décrit par la carte.
        let described = |id: &str| {
            let domain = arrival.domains.iter().find(|domain| domain.id == id);
            domain.and_then(|domain| domain.responsibility.clone())
        };
        for domain in &delta.domains {
            let page = domains.entry(&domain.id).or_insert_with(|| PageDomain {
                id: domain.id.clone(),
                name: domain.name.clone(),
                responsibility: described(&domain.id),
                status: PageStatus::Unchanged,
                components: Vec::new(),
            });
            page.status = domain.status.into();
            for component in &domain.components {
                page.apply(component);
            }
        }
        // La page ne montre pas les domaines sans fichier : leurs flux ne mèneraient nulle part.
        let shown = |id: &String| domains.contains_key(id.as_str());
        let flows = arrival
            .flows
            .iter()
            .filter(|f| shown(&f.from) && shown(&f.to));
        let flows = flows.map(|flow| PageFlow {
            from: flow.from.clone(),
            to: flow.to.clone(),
            data: flow.data.clone(),
            status: PageStatus::Unchanged,
            former: None,
        });
        let flows = flows.collect();
        Self {
            version: VERSION,
            before: before.to_owned(),
            after: after.to_owned(),
            branch: None,
            flows,
            unreadable_map: None,
            plan: None,
            summary: None,
            gaps: None,
            domains: domains.into_values().collect(),
            unmapped: (&delta.unmapped).into(),
            diffs: BTreeMap::new(),
            scenarios: PageScenarios::default(),
            unlinked: false,
            results: None,
        }
    }

    /// Signale les flux changés, et remet sur le schéma ceux qui ont disparu.
    #[must_use]
    pub fn with_flows(mut self, changes: &FlowChanges) -> Self {
        for delta in &changes.flows {
            let (from, to) = (&delta.from.id, &delta.to.id);
            let same_ends = |flow: &&mut PageFlow| flow.from == *from && flow.to == *to;
            let shown = |id: &String| self.domains.iter().any(|domain| domain.id == *id);
            if let Some(flow) = self.flows.iter_mut().find(same_ends) {
                flow.status = delta.status.into();
                flow.former.clone_from(&delta.former);
            } else if delta.status == Status::Deleted && shown(from) && shown(to) {
                self.flows.push(PageFlow {
                    from: from.clone(),
                    to: to.clone(),
                    data: delta.data.clone(),
                    status: PageStatus::Deleted,
                    former: None,
                });
            }
        }
        self.flows
            .sort_by(|a, b| (&a.from, &a.to).cmp(&(&b.from, &b.to)));
        self.unreadable_map.clone_from(&changes.unreadable);
        self
    }

    /// Nomme ce que la page montre : une branche, sinon un commit.
    #[must_use]
    pub fn with_name(mut self, name: Revision) -> Self {
        match name {
            Revision::Branch(branch) => {
                self.after.clone_from(&branch);
                self.branch = Some(branch);
            }
            Revision::Commit(commit) => self.after = commit,
        }
        self
    }

    /// Ajoute les écarts avec l'intention, ou la raison pour laquelle on ne les connaît pas.
    #[must_use]
    pub fn with_gaps(mut self, gaps: &Result<Gaps, String>) -> Self {
        self.gaps = Some(match gaps {
            Ok(gaps) => gaps.into(),
            Err(reason) => PageGaps {
                unknown: Some(reason.clone()),
                found: Vec::new(),
            },
        });
        self
    }

    /// Ajoute les lignes changées de chaque fichier. La page contient alors du code source.
    #[must_use]
    pub fn with_diffs(mut self, diffs: BTreeMap<String, FileDiff>) -> Self {
        let diffs = diffs.into_iter();
        self.diffs = diffs.map(|(file, diff)| (file, diff.into())).collect();
        self
    }

    /// Ajoute ce que l'agent dit avoir fait, même s'il n'a rien dit.
    #[must_use]
    pub fn with_summary(mut self, summary: PageSummary) -> Self {
        self.summary = Some(summary);
        self
    }

    /// Présente l'évolution avant le code : signale les composants annoncés, et ajoute ceux
    /// que la page ne connaît pas encore.
    #[must_use]
    pub fn with_plan(mut self, intent: &Intent, map: &Classification) -> Self {
        for id in &intent.expected {
            let (domain_id, component_id) = id.split_once('.').unwrap_or((id, id));
            let described = map.domains.iter().find(|domain| domain.id == domain_id);
            let position = self
                .domains
                .binary_search_by(|d| d.id.as_str().cmp(domain_id))
                .unwrap_or_else(|position| {
                    let domain = PageDomain {
                        id: domain_id.to_owned(),
                        name: described.map_or(domain_id, |d| &d.name).to_owned(),
                        responsibility: described.and_then(|d| d.responsibility.clone()),
                        status: PageStatus::PlannedNew,
                        components: Vec::new(),
                    };
                    self.domains.insert(position, domain);
                    position
                });
            let components = described.map_or(&[][..], |d| &d.components);
            let component = components.iter().find(|c| c.id == component_id);
            let name = component.map_or(component_id, |c| &c.name);
            self.domains[position].plan(component_id, name);
        }
        let Budget {
            domains,
            components,
            scenarios,
        } = intent.budget();
        // Avant le code, tout ce qui est annoncé manque encore : ce ne sont pas des écarts.
        self.gaps = None;
        self.summary = None;
        self.unlinked = false;
        for component in self.domains.iter_mut().flat_map(|d| &mut d.components) {
            component.protection = None;
        }
        self.plan = Some(PagePlan {
            goals: intent.goals.clone(),
            work: intent.work.clone(),
            budget: PageBudget {
                domains: domains.into(),
                components: components.into(),
                scenarios: scenarios.into(),
            },
        });
        self
    }

    /// Signale les composants dont la carte a changé les chemins.
    #[must_use]
    pub fn with_paths(mut self, changes: &PathChanges) -> Self {
        for delta in &changes.components {
            let (id, _) = &delta.id;
            let position = self.domains.binary_search_by(|d| d.id.cmp(id));
            let position = position.unwrap_or_else(|position| {
                let domain = PageDomain {
                    id: id.clone(),
                    name: delta.domain.clone(),
                    responsibility: None,
                    status: delta.status.into(),
                    components: Vec::new(),
                };
                self.domains.insert(position, domain);
                position
            });
            self.domains[position].apply_paths(delta);
        }
        self
    }

    /// Relie à ses scénarios chaque composant dont le code a changé. `all` : ceux de l'arrivée.
    #[must_use]
    pub fn with_protection(
        mut self,
        all: &[Scenario],
        changes: &ScenarioChanges,
        results: Option<&Results>,
    ) -> Self {
        // Un projet d'un seul composant n'a pas besoin de lien.
        let only = self
            .domains
            .iter()
            .map(|d| d.components.len())
            .sum::<usize>()
            == 1;
        let unlinked = !only && all.iter().all(|scenario| scenario.components.is_empty());
        for domain in self.domains.iter_mut().filter(|d| d.id != SHARED) {
            for component in &mut domain.components {
                let PageFiles {
                    added,
                    modified,
                    deleted,
                } = &component.files;
                let mut files = added.iter().chain(modified).chain(deleted);
                if component.status == PageStatus::Deleted || !files.any(|file| is_code(file)) {
                    continue;
                }
                if unlinked {
                    self.unlinked = true;
                    continue;
                }
                let id = format!("{}.{}", domain.id, component.id);
                let linked = all.iter().filter(|s| only || s.components.contains(&id));
                let linked = linked.map(|scenario| PageLinkedScenario {
                    id: scenario.id.clone(),
                    title: scenario.title.clone(),
                    status: changes
                        .scenarios
                        .iter()
                        .find(|delta| delta.scenario == *scenario)
                        .map_or(PageStatus::Unchanged, |delta| delta.status.into()),
                    outcome: results
                        .and_then(|results| results.outcome(scenario))
                        .map(PageOutcome::from),
                });
                component.protection = Some(linked.collect());
            }
        }
        self
    }

    /// Ajoute les scénarios changés, regroupés par fonctionnalité, et ce que les tests en disent.
    #[must_use]
    pub fn with_scenarios(mut self, changes: &ScenarioChanges, results: Option<&Results>) -> Self {
        let mut features: Vec<PageFeature> = Vec::new();
        for delta in &changes.scenarios {
            let name = &delta.scenario.feature;
            let mut scenario = PageScenario::from(delta);
            scenario.outcome = results
                .and_then(|results| results.outcome(&delta.scenario))
                .map(PageOutcome::from);
            match features.iter_mut().find(|feature| feature.name == *name) {
                Some(feature) => feature.scenarios.push(scenario),
                None => features.push(PageFeature {
                    name: name.clone(),
                    scenarios: vec![scenario],
                }),
            }
        }
        let unreadable = changes.unreadable.iter().map(|u| PageUnreadable {
            file: u.file.clone(),
            reason: u.reason.clone(),
        });
        self.scenarios = PageScenarios {
            features,
            unreadable: unreadable.collect(),
        };
        self.results = results.map(|results| PageResults::new(results, changes));
        self
    }
}

impl PageDomain {
    /// Reporte un changement sur le composant, en l'ajoutant s'il a disparu à l'arrivée.
    fn apply(&mut self, delta: &ComponentDelta) {
        let status = delta.status.into();
        let files = (&delta.changes).into();
        let position = self.components.binary_search_by(|c| c.id.cmp(&delta.id));
        match position {
            Ok(i) => {
                self.components[i].status = status;
                self.components[i].files = files;
            }
            Err(i) => self.components.insert(
                i,
                PageComponent {
                    id: delta.id.clone(),
                    name: delta.name.clone(),
                    status,
                    file_count: 0,
                    files,
                    paths: None,
                    protection: None,
                },
            ),
        }
    }
}

impl PageSummary {
    pub fn new(goals: &[String], summary: &Summary) -> Self {
        let unreadable = summary.unreadable.iter();
        let unreadable: Vec<_> = unreadable
            .map(|u| format!("{} ({})", u.file, u.reason))
            .collect();
        Self {
            goals: goals.to_vec(),
            done: summary.done.clone(),
            not_done: summary.not_done.clone(),
            unreadable: (!unreadable.is_empty()).then(|| unreadable.join(", ")),
        }
    }
}

impl From<&Gaps> for PageGaps {
    fn from(gaps: &Gaps) -> Self {
        use PageGapKind::{
            MissingScenario, UnannouncedComponent, UnannouncedScenario, UnchangedComponent,
        };
        let name = |component: &Component| match component {
            Component::Known { domain, name } => format!("{domain} / {name}"),
            Component::Unknown(id) => format!("{id}, absent de la carte"),
        };
        let scenario = |(id, title): &(Option<String>, String)| match id {
            Some(id) => format!("{id} {title}"),
            None => title.clone(),
        };
        let names = [
            (
                UnannouncedComponent,
                gaps.unannounced.iter().map(name).collect::<Vec<_>>(),
            ),
            (
                UnchangedComponent,
                gaps.unchanged.iter().map(name).collect(),
            ),
            (
                UnannouncedScenario,
                gaps.unannounced_scenarios.iter().map(scenario).collect(),
            ),
            (MissingScenario, gaps.missing_scenarios.clone()),
        ];
        let found = names.into_iter();
        let found = found
            .flat_map(|(kind, names)| names.into_iter().map(move |name| PageGap { kind, name }));
        Self {
            unknown: None,
            found: found.collect(),
        }
    }
}

impl From<Share> for PageShare {
    fn from(Share { used, limit }: Share) -> Self {
        Self { used, limit }
    }
}

impl PageDomain {
    /// Signale un composant annoncé. Sans aucun fichier, il reste à créer.
    fn plan(&mut self, id: &str, name: &str) {
        match self.components.binary_search_by(|c| c.id.as_str().cmp(id)) {
            Ok(i) if self.components[i].file_count > 0 => {
                self.components[i].status = PageStatus::Planned;
            }
            Ok(i) => self.components[i].status = PageStatus::PlannedNew,
            Err(i) => {
                let component = PageComponent {
                    id: id.to_owned(),
                    name: name.to_owned(),
                    status: PageStatus::PlannedNew,
                    file_count: 0,
                    files: PageFiles::default(),
                    paths: None,
                    protection: None,
                };
                self.components.insert(i, component);
            }
        }
        if self.status != PageStatus::PlannedNew {
            self.status = PageStatus::Planned;
        }
    }

    /// Reporte des chemins changés. Le statut que donnent les fichiers l'emporte.
    fn apply_paths(&mut self, delta: &PathDelta) {
        let id = &delta.id.1;
        let position = self.components.binary_search_by(|c| c.id.cmp(id));
        let position = position.unwrap_or_else(|position| {
            let component = PageComponent {
                id: id.clone(),
                name: delta.component.clone(),
                status: delta.status.into(),
                file_count: 0,
                files: PageFiles::default(),
                paths: None,
                protection: None,
            };
            self.components.insert(position, component);
            position
        });
        let component = &mut self.components[position];
        component.paths = Some(PagePaths {
            added: delta.added.clone(),
            removed: delta.removed.clone(),
        });
        if component.status == PageStatus::Unchanged {
            component.status = delta.status.into();
        }
        if self.status == PageStatus::Unchanged {
            self.status = PageStatus::Modified;
        }
    }
}

impl PageResults {
    fn new(results: &Results, changes: &ScenarioChanges) -> Self {
        let regressions = results.regressions(changes).into_iter();
        let outdated = results.reports.iter().filter_map(|report| {
            Some(PageOutdated {
                report: report.name.clone(),
                file: report.outdated_by.clone()?,
            })
        });
        Self {
            regressions: regressions
                .map(|scenario| PageRegression {
                    id: scenario.id.clone(),
                    title: scenario.title.clone(),
                    feature: scenario.feature.clone(),
                    lines: whole_text(scenario).map(str::to_owned).collect(),
                })
                .collect(),
            outdated: outdated.collect(),
            existing: PageExisting::new(results, changes),
        }
    }
}

impl PageExisting {
    fn new(results: &Results, changes: &ScenarioChanges) -> Self {
        let existing = results.existing(changes);
        let untested = existing.iter().filter(|(_, o)| *o == Outcome::Untested);
        let untested = untested.map(|(scenario, _)| PageExistingScenario {
            id: scenario.id.clone(),
            title: scenario.title.clone(),
        });
        let test_changed = existing.iter().filter_map(|(scenario, _)| {
            let id = scenario.id.as_ref()?;
            let change = results.changed_tests.get(id)?;
            Some(PageChangedTest {
                id: id.clone(),
                title: scenario.title.clone(),
                shared: *change == TestChange::Shared,
            })
        });
        let passed = existing.iter().filter(|(_, o)| *o == Outcome::Passed);
        Self {
            total: existing.len(),
            passed: passed.count(),
            untested: untested.collect(),
            test_changed: test_changed.collect(),
        }
    }
}

impl From<Outcome> for PageOutcome {
    fn from(outcome: Outcome) -> Self {
        match outcome {
            Outcome::Passed => Self::Passed,
            Outcome::Failed => Self::Failed,
            Outcome::Untested => Self::Untested,
            Outcome::Outdated => Self::Outdated,
        }
    }
}

/// Les lignes d'un scénario, sans les lignes vides.
fn whole_text(scenario: &Scenario) -> impl Iterator<Item = &str> {
    let text = scenario.text.iter().flat_map(|text| text.lines());
    text.filter(|text| !text.trim().is_empty())
}

impl From<&ScenarioDelta> for PageScenario {
    fn from(delta: &ScenarioDelta) -> Self {
        let whole = |status| {
            whole_text(&delta.scenario)
                .map(|text| PageLine {
                    status,
                    text: text.to_owned(),
                })
                .collect()
        };
        let lines = match delta.status {
            Status::Added => whole(PageLineStatus::Added),
            Status::Deleted => whole(PageLineStatus::Removed),
            Status::Modified => {
                // Une ligne vide ne dit rien, sauf si c'est elle qui a changé.
                let lines = delta.lines.iter().map(PageLine::from);
                lines
                    .filter(|line| {
                        line.status != PageLineStatus::Unchanged || !line.text.trim().is_empty()
                    })
                    .collect()
            }
        };
        Self {
            id: delta.scenario.id.clone(),
            title: delta.scenario.title.clone(),
            status: delta.status.into(),
            outcome: None,
            lines,
        }
    }
}

impl From<&Line> for PageLine {
    fn from(line: &Line) -> Self {
        let status = match line.status {
            LineStatus::Added => PageLineStatus::Added,
            LineStatus::Removed => PageLineStatus::Removed,
            LineStatus::Unchanged => PageLineStatus::Unchanged,
        };
        Self {
            status,
            text: line.text.clone(),
        }
    }
}

impl From<Status> for PageStatus {
    fn from(status: Status) -> Self {
        match status {
            Status::Added => Self::Added,
            Status::Modified => Self::Modified,
            Status::Deleted => Self::Deleted,
        }
    }
}

impl From<FileDiff> for PageDiff {
    fn from(diff: FileDiff) -> Self {
        let hunks = diff.hunks.into_iter().map(|hunk| PageHunk {
            old: hunk.old,
            new: hunk.new,
            lines: hunk.lines,
        });
        Self {
            added: diff.added,
            removed: diff.removed,
            hunks: hunks.collect(),
            hidden: (diff.hidden > 0).then_some(diff.hidden),
            unreadable: diff.is_unreadable,
        }
    }
}

impl From<&FileChanges> for PageFiles {
    fn from(changes: &FileChanges) -> Self {
        Self {
            added: changes.added.clone(),
            modified: changes.modified.clone(),
            deleted: changes.deleted.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::comparison::file_diffs::Hunk;
    use crate::comparison::{compare, flows, paths};
    use crate::extraction::Snapshot;
    use crate::extraction::map::ProjectMap;
    use crate::framing::results::Report;
    use crate::framing::scenarios::{self, FeatureFile, Unreadable};

    const MAP: &str = "\
domains:
  billing:
    name: Facturation
    components:
      invoice: { name: Facture, paths: [src/invoice] }
      refund: { name: Remboursement, paths: [src/refund] }
      tax: { name: Taxe, paths: [src/tax] }
  mail: { name: Courrier, components: { send: { name: Envoi, paths: [src/mail] } } }
";
    const FORMER_MAP: &str = "\
domains:
  fax: { name: Fax, components: { send: { name: Envoi, paths: [src/fax] } } }
";

    fn snapshot(map: &str, files: &[(&str, &str)]) -> Snapshot {
        let names: Vec<_> = files.iter().map(|(file, _)| file.to_string()).collect();
        Snapshot {
            classification: ProjectMap::parse(map).unwrap().classify(&names),
            hashes: files
                .iter()
                .map(|(file, hash)| (file.to_string(), hash.to_string()))
                .collect(),
        }
    }

    fn page(before: &Snapshot, after: &Snapshot) -> PageData {
        PageData::new("v1", "v2", &compare(before, after), &after.classification)
    }

    /// Nom, statut et nombre de fichiers de chaque composant, précédé de son domaine.
    fn outline(page: &PageData) -> Vec<(&str, PageStatus, &str, PageStatus, usize)> {
        let mut found = Vec::new();
        for d in &page.domains {
            for c in &d.components {
                found.push((
                    d.name.as_str(),
                    d.status,
                    c.name.as_str(),
                    c.status,
                    c.file_count,
                ));
            }
        }
        found
    }

    #[test]
    fn changed_and_unchanged_components_are_side_by_side() {
        use PageStatus::{Added, Modified, Unchanged};
        let before = snapshot(MAP, &[("src/invoice/a.rs", "1"), ("src/mail/a.rs", "1")]);
        let after = snapshot(
            MAP,
            &[
                ("src/invoice/a.rs", "1"),
                ("src/mail/a.rs", "1"),
                ("src/refund/a.rs", "1"),
                ("src/refund/b.rs", "1"),
            ],
        );

        // « Taxe » est dans la carte mais n'a aucun fichier : il n'apparaît pas.
        assert_eq!(
            outline(&page(&before, &after)),
            [
                ("Facturation", Modified, "Facture", Unchanged, 1),
                ("Facturation", Modified, "Remboursement", Added, 2),
                ("Courrier", Unchanged, "Envoi", Unchanged, 1),
            ]
        );
    }

    #[test]
    fn a_deleted_domain_unknown_to_the_current_map_is_present() {
        use PageStatus::Deleted;
        let before = snapshot(FORMER_MAP, &[("src/fax/a.rs", "1")]);
        let after = snapshot(MAP, &[("src/mail/a.rs", "1")]);
        let mut page = page(&before, &after);
        page.domains.retain(|d| d.name == "Fax");

        assert_eq!(outline(&page), [("Fax", Deleted, "Envoi", Deleted, 0)]);
        assert_eq!(
            page.domains[0].components[0].files.deleted,
            ["src/fax/a.rs"]
        );
    }

    fn feature(name: &str, scenarios: &str) -> FeatureFile {
        FeatureFile {
            path: format!("{name}.feature"),
            content: format!("Feature: {name}\n{scenarios}"),
        }
    }

    const PAY: &str = "@BASKET-1\nScenario: Pay\n  When I pay\n";

    #[test]
    fn scenarios_are_grouped_by_feature_with_their_whole_text() {
        use PageLineStatus::Removed;
        let text = "Scenario: Note\n  Then I read\n    \"\"\"\n    one\n    two\n    \"\"\"\n";
        let before = [feature("Basket", &format!("{PAY}{text}"))];
        let after = [feature("Mail", PAY)];
        let page = PageData::default().with_scenarios(&scenarios::compare(&before, &after), None);

        let outline: Vec<_> = page
            .scenarios
            .features
            .iter()
            .map(|f| (f.name.as_str(), f.scenarios.len()))
            .collect();
        assert_eq!(outline, [("Basket", 1)]);
        let note = &page.scenarios.features[0].scenarios[0];
        assert_eq!(
            (note.id.as_deref(), note.status),
            (None, PageStatus::Deleted)
        );
        // Un texte de plusieurs lignes donne plusieurs lignes.
        assert_eq!(note.lines.len(), 3, "{:?}", note.lines);
        assert!(note.lines.iter().all(|line| line.status == Removed));
    }

    #[test]
    fn scenarios_follow_the_published_schema() {
        let before = [feature("Basket", PAY)];
        let after = [
            feature(
                "Basket",
                &format!(
                    "{}Scenario: New\n  When I go\n",
                    PAY.replace("I pay", "I leave")
                ),
            ),
            FeatureFile {
                path: "broken.feature".into(),
                content: "oops".into(),
            },
        ];
        let page = PageData {
            version: VERSION,
            ..PageData::default()
        };
        let page = page.with_scenarios(&scenarios::compare(&before, &after), None);

        assert_eq!(page.scenarios.features[0].scenarios.len(), 2);
        assert_eq!(page.scenarios.unreadable.len(), 1);
        assert_follows_schema(&page);
    }

    #[test]
    fn domains_and_flows_follow_the_published_schema() {
        let map = "\
domains:
  a: { name: A, responsibility: Trier, sends: { b: tri, c: rien }, components: { x: { name: X, paths: [a] } } }
  b: { name: B, components: { y: { name: Y, paths: [b] } } }
  c: { name: C, components: { z: { name: Z, paths: [c] } } }
";
        let before = snapshot(map, &[("a/1", "1"), ("b/1", "1")]);
        // « a » a perdu tous ses fichiers ; « c » n'en a jamais eu.
        let after = snapshot(map, &[("b/1", "1")]);

        let page = PageData::new("v1", "v2", &compare(&before, &after), &after.classification);

        assert_eq!(page.domains[0].responsibility.as_deref(), Some("Trier"));
        let flows: Vec<_> = page.flows.iter().map(|f| f.data.as_str()).collect();
        assert_eq!(flows, ["tri"]);
        assert_follows_schema(&page);

        // « b » reçoit autre chose, et un flux vers « c », absent de la page, a disparu.
        let former = map.replace("b: tri", "b: vrac");
        let current = map.replace(", c: rien", "");
        let [former, current] =
            [former, current].map(|map| ProjectMap::parse(&map).unwrap().classify(&[]));
        let page = page.with_flows(&FlowChanges {
            flows: flows::compare(&former, &current),
            unreadable: Some("v1".into()),
        });
        assert_eq!(page.flows.len(), 1);
        assert_eq!(page.flows[0].status, PageStatus::Modified);
        assert_eq!(page.flows[0].former.as_deref(), Some("vrac"));
        assert_follows_schema(&page);
    }

    /// La page d'une branche qui passe de la carte `before` à la carte `after`.
    fn page_of_maps(before: &str, after: &str, files: [&[(&str, &str)]; 2]) -> PageData {
        // Les deux commits sont rangés selon la carte actuelle.
        let [old, new] = files.map(|files| snapshot(after, files));
        let map = |yaml| ProjectMap::parse(yaml).unwrap();
        page(&old, &new).with_paths(&PathChanges {
            components: paths::compare(&map(before), &map(after)),
            unreadable: None,
        })
    }

    #[test]
    fn a_branch_is_named_in_the_published_format() {
        let empty = PageData {
            version: VERSION,
            ..PageData::default()
        };
        let page = empty.with_name(Revision::Branch("docs/texte".into()));
        assert_eq!(page.branch.as_deref(), Some("docs/texte"));
        assert_follows_schema(&page);
    }

    #[test]
    fn gaps_are_listed_or_said_unknown() {
        use PageGapKind::*;
        let known = Component::Known {
            domain: "Suivi".into(),
            name: "Historique".into(),
        };
        let gaps = Gaps {
            unannounced: vec![known],
            unchanged: vec![Component::Unknown("a.typo".into())],
            unannounced_scenarios: vec![
                (Some("A-2".into()), "Payer".into()),
                (None, "Lire".into()),
            ],
            missing_scenarios: vec!["A-1".into()],
        };
        let empty = || PageData {
            version: VERSION,
            ..PageData::default()
        };

        let page = empty().with_gaps(&Ok(gaps));

        let found = page.gaps.as_ref().unwrap().found.iter();
        let found: Vec<_> = found.map(|gap| (gap.kind, gap.name.as_str())).collect();
        assert_eq!(
            found,
            [
                (UnannouncedComponent, "Suivi / Historique"),
                (UnchangedComponent, "a.typo, absent de la carte"),
                (UnannouncedScenario, "A-2 Payer"),
                (UnannouncedScenario, "Lire"),
                (MissingScenario, "A-1"),
            ]
        );
        assert_follows_schema(&page);

        let page = empty().with_gaps(&Err("pas d'intention".into()));
        let gaps = page.gaps.as_ref().unwrap();
        assert_eq!(gaps.unknown.as_deref(), Some("pas d'intention"));
        assert_follows_schema(&page);
    }

    #[test]
    fn the_changed_lines_follow_the_schema() {
        let hunk = |old, new| Hunk {
            old,
            new,
            lines: vec!["+a".into()],
        };
        let long = FileDiff {
            added: 2,
            hunks: vec![hunk(Some(1), Some(1)), hunk(None, None)],
            hidden: 1,
            ..FileDiff::default()
        };
        let image = FileDiff {
            is_unreadable: true,
            ..FileDiff::default()
        };
        let diffs = [("a.rs".into(), long), ("a.png".into(), image)];
        let page = PageData {
            version: VERSION,
            ..PageData::default()
        };
        let page = page.with_diffs(diffs.into());
        assert_eq!(page.diffs["a.rs"].hidden, Some(1));
        assert!(page.diffs["a.png"].unreadable);
        assert_follows_schema(&page);
    }

    #[test]
    fn the_summary_of_the_agent_is_carried_as_written() {
        let empty = || PageData {
            version: VERSION,
            ..PageData::default()
        };
        let text = |text: &str| vec![text.to_owned()];
        let mut summary = Summary {
            done: text("Fait"),
            not_done: text("Pas fait"),
            ..Summary::default()
        };
        let page = empty().with_summary(PageSummary::new(&text("But"), &summary));
        let found = page.summary.as_ref().unwrap();
        assert_eq!((&found.goals, &found.done), (&text("But"), &text("Fait")));
        assert_eq!(found.not_done, text("Pas fait"));
        assert_eq!(found.unreadable, None);
        assert_follows_schema(&page);

        summary.unreadable.push(Unreadable {
            file: "a.json".into(),
            reason: "vide".into(),
        });
        let page = empty().with_summary(PageSummary::new(&[], &summary));
        let found = page.summary.as_ref().unwrap();
        assert_eq!(found.unreadable.as_deref(), Some("a.json (vide)"));
        assert_follows_schema(&page);
    }

    #[test]
    fn a_plan_shows_what_will_change_and_what_will_be_created() {
        use PageStatus::{Planned, PlannedNew, Unchanged};
        let files = [("src/invoice/a", "1"), ("src/mail/a", "1")];
        let now = snapshot(MAP, &files);
        // « Taxe » est dans la carte, mais n'a encore aucun fichier.
        let expected = ["billing.invoice", "billing.tax", "fax.send"];
        let intent = Intent {
            goals: vec!["Essayer".into()],
            work: vec!["Calculer la taxe".into()],
            expected: expected.iter().map(|id| id.to_string()).collect(),
            ..Intent::default()
        };

        let done = PageSummary::new(&[], &Summary::default());
        let page = page(&now, &now)
            .with_summary(done)
            .with_plan(&intent, &now.classification);

        assert_eq!(
            outline(&page),
            [
                ("Facturation", Planned, "Facture", Planned, 1),
                ("Facturation", Planned, "Taxe", PlannedNew, 0),
                ("fax", PlannedNew, "send", PlannedNew, 0),
                ("Courrier", Unchanged, "Envoi", Unchanged, 1),
            ]
        );
        let plan = page.plan.as_ref().unwrap();
        assert_eq!(plan.goals, ["Essayer"]);
        assert_eq!(plan.work, ["Calculer la taxe"]);
        assert!(page.summary.is_none());
        assert_eq!(
            (plan.budget.domains.used, plan.budget.domains.limit),
            (2, 1)
        );
        assert_follows_schema(&page);
    }

    #[test]
    fn a_boundary_that_moves_alone_modifies_its_component_and_domain() {
        use PageStatus::{Modified, Unchanged};
        let files: &[_] = &[("src/invoice/a", "1"), ("src/mail/a", "1")];
        let page = page_of_maps(
            &MAP.replace("[src/mail]", "[src/mail, src/fax]"),
            MAP,
            [files, files],
        );

        assert_eq!(
            outline(&page),
            [
                ("Facturation", Unchanged, "Facture", Unchanged, 1),
                ("Courrier", Modified, "Envoi", Modified, 1),
            ]
        );
        let paths = page.domains[1].components[0].paths.as_ref().unwrap();
        assert_eq!(
            (paths.added.len(), &*paths.removed),
            (0, &["src/fax".to_owned()][..])
        );
        assert!(page.domains[0].components[0].paths.is_none());
        assert_follows_schema(&page);
    }

    #[test]
    fn a_component_removed_from_the_map_stays_on_the_page() {
        use PageStatus::{Deleted, Modified};
        // « Envoi » reprend les fichiers du domaine « Fax », qui disparaît de la carte.
        let before = format!("{MAP}{}", FORMER_MAP.trim_start_matches("domains:\n"));
        let after = MAP.replace("[src/mail]", "[src/mail, src/fax]");
        let files: &[_] = &[("src/fax/a", "1")];

        let page = page_of_maps(&before, &after, [files, files]);

        assert_eq!(
            outline(&page),
            [
                ("Fax", Deleted, "Envoi", Deleted, 0),
                ("Courrier", Modified, "Envoi", Modified, 1),
            ]
        );
        assert_follows_schema(&page);
    }

    #[test]
    fn a_status_given_by_the_files_is_kept() {
        let before = MAP.replace("[src/mail]", "[src/fax]");
        let page = page_of_maps(&before, MAP, [&[], &[("src/mail/a", "1")]]);

        let added = PageStatus::Added;
        assert_eq!(outline(&page), [("Courrier", added, "Envoi", added, 1)]);
    }

    #[test]
    fn results_follow_the_published_schema() {
        let files = [feature(
            "Basket",
            &format!("{PAY}Scenario: New\n  When I go\n"),
        )];
        let all = scenarios::compare(&[], &files);
        let none = scenarios::compare(&files, &files);
        let cases = "<testcase name='BASKET-1'><failure/></testcase><testcase name='New'/>";
        let xml = format!("<testsuite>{cases}</testsuite>");
        let report = || Report::parse("r.xml", &xml).unwrap();
        let mut outdated = report();
        outdated.outdated_by = Some("a.rs".into());
        let results = |reports| {
            let scenarios = all.scenarios.iter().map(|d| d.scenario.clone());
            Results::new(scenarios.collect(), reports)
        };
        let page = |changes: &ScenarioChanges, results: &Results| {
            let page = PageData {
                version: VERSION,
                ..PageData::default()
            };
            page.with_scenarios(changes, Some(results))
        };

        let changed = page(&all, &results(vec![report()]));
        let found = changed.scenarios.features[0].scenarios.iter();
        let outcomes: Vec<_> = found.map(|s| s.outcome).collect();
        assert_eq!(
            outcomes,
            [Some(PageOutcome::Failed), Some(PageOutcome::Passed)]
        );
        assert_follows_schema(&changed);

        let regression = page(&none, &results(vec![report()]));
        let found = &regression.results.as_ref().unwrap().regressions;
        assert_eq!(found[0].lines, ["When I pay"]);
        assert_follows_schema(&regression);

        let unknown = page(&all, &results(vec![outdated]));
        assert_eq!(unknown.results.as_ref().unwrap().outdated[0].file, "a.rs");
        assert_follows_schema(&unknown);
    }

    fn assert_follows_schema(page: &PageData) {
        let schema = include_str!("../../schemas/page.schema.json");
        let schema: serde_json::Value = serde_json::from_str(schema).unwrap();
        let validator = jsonschema::validator_for(&schema).unwrap();
        let json = serde_json::to_value(page).unwrap();
        let errors: Vec<_> = validator
            .iter_errors(&json)
            .map(|e| e.to_string())
            .collect();
        assert!(errors.is_empty(), "{errors:?}\n{json:#}");
    }

    #[test]
    fn the_json_follows_the_published_schema() {
        let before = snapshot(
            FORMER_MAP,
            &[
                ("src/fax/a.rs", "1"),
                ("notes.txt", "1"),
                ("src/mail/a.rs", "1"),
            ],
        );
        let after = snapshot(MAP, &[("src/mail/a.rs", "1"), ("src/invoice/a.rs", "1")]);

        for page in [page(&before, &after), page(&after, &after)] {
            assert_follows_schema(&page);
        }
    }
}
