//! A GitHub Actions workflow laid out as DEC-0078 draws a run's graph: a column per stage
//! from `needs`, a `matrix` job once per value, a job that cannot run greyed with its `if`.
//! The caller hands over the file's text; reading it from the code backend is not done here.

use std::collections::BTreeMap;

use thiserror::Error;
use yaml_rust2::{Yaml, YamlLoader};

/// Why a text is not a workflow this module can lay out. Each names the job at fault.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WorkflowError {
    #[error("the workflow is not valid YAML: {message}")]
    Yaml { message: String },
    #[error("the workflow has no `jobs` mapping")]
    NoJobs,
    #[error("job `{job}`: `{field}` is not of a kind GitHub Actions accepts")]
    Field { job: String, field: &'static str },
    #[error("job `{job}` needs `{need}`, which the workflow does not define")]
    UnknownNeed { job: String, need: String },
    #[error("job `{job}` needs itself through its `needs`")]
    Cycle { job: String },
}

/// The jobs of a workflow, in the file's order, as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workflow {
    pub jobs: Vec<Job>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    /// The key under `jobs`, which `needs` refers to.
    pub id: String,
    pub name: Option<String>,
    pub needs: Vec<String>,
    /// The `if`, as written.
    pub condition: Option<String>,
    pub matrix: Matrix,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Matrix {
    None,
    /// The combinations after `exclude` and `include`, each as its keys and values in order.
    Values(Vec<Vec<(String, String)>>),
    /// A matrix computed when the run starts, as `${{ fromJSON(...) }}`: only the run
    /// knows its values.
    Expression(String),
}

/// Where a node sits: its column, then its place in the column from the top.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    pub stage: usize,
    pub row: usize,
}

/// One box of the graph: a job, or one value of a matrix job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub job: String,
    /// What GitHub shows for it: the job's name, with the matrix values.
    pub label: String,
    pub values: Vec<(String, String)>,
    pub unexpanded: Option<String>,
    pub condition: Option<String>,
    /// The job cannot run whatever happens: its `if` is false, or it needs a job that
    /// cannot run and does not ask to run regardless.
    pub greyed: bool,
}

/// A line from a node to a node that needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    pub from: Place,
    pub to: Place,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graph {
    pub stages: Vec<Vec<Node>>,
    /// Grouped by the node they reach, in reading order, then by the order of its `needs`.
    pub lines: Vec<Line>,
}

impl Graph {
    pub fn node(&self, place: Place) -> Option<&Node> {
        self.stages.get(place.stage)?.get(place.row)
    }

    /// The first node with this label, reading the stages left to right.
    pub fn find(&self, label: &str) -> Option<(Place, &Node)> {
        self.stages.iter().enumerate().find_map(|(stage, nodes)| {
            nodes
                .iter()
                .position(|node| node.label == label)
                .and_then(|row| {
                    let place = Place { stage, row };
                    self.node(place).map(|node| (place, node))
                })
        })
    }
}

pub fn parse(text: &str) -> Result<Workflow, WorkflowError> {
    let documents = YamlLoader::load_from_str(text).map_err(|error| WorkflowError::Yaml {
        message: error.to_string(),
    })?;
    let Some(Yaml::Hash(root)) = documents.first() else {
        return Err(WorkflowError::NoJobs);
    };
    let Some(Yaml::Hash(jobs)) = root.get(&key("jobs")) else {
        return Err(WorkflowError::NoJobs);
    };
    let mut parsed = Vec::with_capacity(jobs.len());
    for (id, body) in jobs {
        let Some(id) = scalar(id) else {
            return Err(WorkflowError::Field {
                job: self::text(id),
                field: "jobs",
            });
        };
        parsed.push(job(id, body)?);
    }
    Ok(Workflow { jobs: parsed })
}

impl Workflow {
    pub fn layout(&self) -> Result<Graph, WorkflowError> {
        let stage = self.stages()?;
        let greyed = self.greyed(&stage);
        let count = stage
            .values()
            .copied()
            .max()
            .map_or(0, |last| last.saturating_add(1));
        let mut stages: Vec<Vec<Node>> = vec![Vec::new(); count];
        let mut places: BTreeMap<&str, Vec<Place>> = BTreeMap::new();
        for job in &self.jobs {
            let column = stage.get(job.id.as_str()).copied().unwrap_or_default();
            let grey = greyed.get(job.id.as_str()).copied().unwrap_or_default();
            let Some(nodes) = stages.get_mut(column) else {
                continue;
            };
            for node in job.nodes(grey) {
                places.entry(job.id.as_str()).or_default().push(Place {
                    stage: column,
                    row: nodes.len(),
                });
                nodes.push(node);
            }
        }
        let mut lines = Vec::new();
        let mut targets: Vec<(Place, &Job)> = Vec::new();
        for job in &self.jobs {
            for to in places.get(job.id.as_str()).into_iter().flatten() {
                targets.push((*to, job));
            }
        }
        targets.sort_by_key(|(place, _)| *place);
        for (to, job) in targets {
            for need in &job.needs {
                for from in places.get(need.as_str()).into_iter().flatten() {
                    lines.push(Line { from: *from, to });
                }
            }
        }
        Ok(Graph { stages, lines })
    }

    /// Each job's column: one past the furthest of what it needs.
    fn stages(&self) -> Result<BTreeMap<&str, usize>, WorkflowError> {
        let by_id: BTreeMap<&str, &Job> =
            self.jobs.iter().map(|job| (job.id.as_str(), job)).collect();
        for job in &self.jobs {
            if let Some(need) = job
                .needs
                .iter()
                .find(|need| !by_id.contains_key(need.as_str()))
            {
                return Err(WorkflowError::UnknownNeed {
                    job: job.id.clone(),
                    need: need.clone(),
                });
            }
        }
        // Rounds of relaxation: a job is placed once all it needs are, so a cycle is what
        // remains when a round places nothing.
        let mut stage: BTreeMap<&str, usize> = BTreeMap::new();
        while stage.len() < self.jobs.len() {
            let before = stage.len();
            for job in &self.jobs {
                if stage.contains_key(job.id.as_str()) {
                    continue;
                }
                let mut column = 0_usize;
                let mut ready = true;
                for need in &job.needs {
                    match stage.get(need.as_str()) {
                        Some(at) => column = column.max(at.saturating_add(1)),
                        None => ready = false,
                    }
                }
                if ready {
                    stage.insert(job.id.as_str(), column);
                }
            }
            if stage.len() == before {
                let stuck = self
                    .jobs
                    .iter()
                    .find(|job| !stage.contains_key(job.id.as_str()))
                    .map(|job| job.id.clone())
                    .unwrap_or_default();
                return Err(WorkflowError::Cycle { job: stuck });
            }
        }
        Ok(stage)
    }

    /// Visited by stage, so what a job needs is decided before the job.
    fn greyed(&self, stage: &BTreeMap<&str, usize>) -> BTreeMap<&str, bool> {
        let mut order: Vec<&Job> = self.jobs.iter().collect();
        order.sort_by_key(|job| stage.get(job.id.as_str()).copied().unwrap_or_default());
        let mut greyed: BTreeMap<&str, bool> = BTreeMap::new();
        for job in order {
            let condition = job.condition.as_deref();
            let need_greyed = job
                .needs
                .iter()
                .any(|need| greyed.get(need.as_str()).copied().unwrap_or_default());
            let grey = condition.is_some_and(never_true)
                || (need_greyed && !condition.is_some_and(runs_regardless));
            greyed.insert(job.id.as_str(), grey);
        }
        greyed
    }
}

impl Job {
    fn nodes(&self, greyed: bool) -> Vec<Node> {
        let title = self.name.clone().unwrap_or_else(|| self.id.clone());
        let node =
            |label: String, values: Vec<(String, String)>, unexpanded: Option<String>| Node {
                job: self.id.clone(),
                label,
                values,
                unexpanded,
                condition: self.condition.clone(),
                greyed,
            };
        match &self.matrix {
            Matrix::None => vec![node(title, Vec::new(), None)],
            Matrix::Expression(text) => vec![node(title, Vec::new(), Some(text.clone()))],
            Matrix::Values(combinations) => combinations
                .iter()
                .map(|values| node(label(&title, values), values.clone(), None))
                .collect(),
        }
    }
}

/// GitHub's name for one value of a matrix job: the name with `${{ matrix.key }}`
/// replaced when it uses one, else the values after it in brackets.
fn label(title: &str, values: &[(String, String)]) -> String {
    let mut text = title.to_owned();
    let mut used = false;
    for (name, value) in values {
        let mut rest = text.as_str();
        let mut out = String::new();
        while let Some(open) = rest.find("${{") {
            let (before, after) = rest.split_at(open);
            let Some(close) = after.find("}}") else {
                break;
            };
            let (expression, tail) = after.split_at(close.saturating_add(2));
            let inner = expression
                .trim_start_matches("${{")
                .trim_end_matches("}}")
                .trim();
            out.push_str(before);
            if inner.strip_prefix("matrix.") == Some(name.as_str()) {
                out.push_str(value);
                used = true;
            } else {
                out.push_str(expression);
            }
            rest = tail;
        }
        out.push_str(rest);
        text = out;
    }
    if used || values.is_empty() {
        return text;
    }
    let shown: Vec<&str> = values.iter().map(|(_, value)| value.as_str()).collect();
    format!("{text} ({})", shown.join(", "))
}

/// The expression with its `${{ }}` taken off, as GitHub reads an `if`.
fn bare(condition: &str) -> &str {
    let trimmed = condition.trim();
    trimmed
        .strip_prefix("${{")
        .and_then(|rest| rest.strip_suffix("}}"))
        .map_or(trimmed, str::trim)
}

fn never_true(condition: &str) -> bool {
    bare(condition) == "false"
}

/// A status function other than `success()` lets a job run after a need that did not.
fn runs_regardless(condition: &str) -> bool {
    let text = bare(condition);
    ["always()", "failure()", "cancelled()"]
        .iter()
        .any(|call| text.contains(call))
}

fn key(text: &str) -> Yaml {
    Yaml::String(text.to_owned())
}

/// A scalar as the text GitHub would substitute for it.
fn scalar(value: &Yaml) -> Option<String> {
    match value {
        Yaml::String(text) | Yaml::Real(text) => Some(text.clone()),
        Yaml::Integer(number) => Some(number.to_string()),
        Yaml::Boolean(flag) => Some(flag.to_string()),
        Yaml::Null => Some(String::new()),
        Yaml::Array(_) | Yaml::Hash(_) | Yaml::Alias(_) | Yaml::BadValue => None,
    }
}

/// Any value as text: a matrix value may be a mapping, shown in flow style.
fn text(value: &Yaml) -> String {
    match value {
        Yaml::Array(items) => {
            let items: Vec<String> = items.iter().map(text).collect();
            format!("[{}]", items.join(", "))
        }
        Yaml::Hash(entries) => {
            let entries: Vec<String> = entries
                .iter()
                .map(|(name, value)| format!("{}: {}", text(name), text(value)))
                .collect();
            format!("{{{}}}", entries.join(", "))
        }
        Yaml::String(_)
        | Yaml::Real(_)
        | Yaml::Integer(_)
        | Yaml::Boolean(_)
        | Yaml::Null
        | Yaml::Alias(_)
        | Yaml::BadValue => scalar(value).unwrap_or_default(),
    }
}

fn job(id: String, body: &Yaml) -> Result<Job, WorkflowError> {
    let wrong = |field: &'static str| WorkflowError::Field {
        job: id.clone(),
        field,
    };
    let empty = yaml_rust2::yaml::Hash::new();
    let fields = match body {
        Yaml::Hash(fields) => fields,
        Yaml::Null => &empty,
        Yaml::String(_)
        | Yaml::Real(_)
        | Yaml::Integer(_)
        | Yaml::Boolean(_)
        | Yaml::Array(_)
        | Yaml::Alias(_)
        | Yaml::BadValue => return Err(wrong("jobs")),
    };
    let name = match fields.get(&key("name")) {
        None => None,
        Some(value) => Some(scalar(value).ok_or_else(|| wrong("name"))?),
    };
    let needs = match fields.get(&key("needs")) {
        None | Some(Yaml::Null) => Vec::new(),
        Some(Yaml::Array(items)) => items
            .iter()
            .map(|item| scalar(item).ok_or_else(|| wrong("needs")))
            .collect::<Result<_, _>>()?,
        Some(value) => vec![scalar(value).ok_or_else(|| wrong("needs"))?],
    };
    let condition = match fields.get(&key("if")) {
        None => None,
        Some(value) => Some(scalar(value).ok_or_else(|| wrong("if"))?),
    };
    let matrix = match fields
        .get(&key("strategy"))
        .and_then(|strategy| strategy.as_hash())
        .and_then(|strategy| strategy.get(&key("matrix")))
    {
        None => Matrix::None,
        Some(Yaml::Hash(axes)) => matrix(axes).ok_or_else(|| wrong("matrix"))?,
        Some(value) => Matrix::Expression(scalar(value).ok_or_else(|| wrong("matrix"))?),
    };
    // A need written twice is one need, and one line.
    let mut needs: Vec<String> = needs;
    let mut seen = std::collections::BTreeSet::new();
    needs.retain(|need| seen.insert(need.clone()));
    Ok(Job {
        id,
        name,
        needs,
        condition,
        matrix,
    })
}

type Combination = Vec<(String, String)>;

/// GitHub's expansion: the product of the axes, first axis outermost; `exclude` removes
/// what it matches; an `include` entry extends every combination whose original values it
/// does not change, and stands alone when it extends none.
fn matrix(axes: &yaml_rust2::yaml::Hash) -> Option<Matrix> {
    let mut combinations: Vec<Combination> = vec![Vec::new()];
    let mut original: Vec<String> = Vec::new();
    let mut exclude: Vec<Combination> = Vec::new();
    let mut include: Vec<Combination> = Vec::new();
    for (axis, values) in axes {
        let axis = scalar(axis)?;
        match axis.as_str() {
            "include" | "exclude" => {
                let Yaml::Array(_) = values else {
                    // Entries from an expression are only known to the run.
                    return Some(Matrix::Expression(text(values)));
                };
                let parsed = entries(values)?;
                if axis == "include" {
                    include = parsed;
                } else {
                    exclude = parsed;
                }
            }
            _ => {
                let Yaml::Array(values) = values else {
                    // An axis from an expression is only known to the run.
                    return Some(Matrix::Expression(text(values)));
                };
                let mut next = Vec::with_capacity(combinations.len().saturating_mul(values.len()));
                for combination in &combinations {
                    for value in values {
                        let mut extended = combination.clone();
                        extended.push((axis.clone(), text(value)));
                        next.push(extended);
                    }
                }
                combinations = next;
                original.push(axis);
            }
        }
    }
    if original.is_empty() {
        combinations.clear();
    }
    combinations.retain(|combination| !exclude.iter().any(|entry| matches(combination, entry)));
    // An include extends only the combinations of the axes: one an earlier include added
    // stands as its own job, as GitHub runs it.
    let mut added: Vec<Combination> = Vec::new();
    for entry in include {
        let mut extended_any = false;
        for combination in &mut combinations {
            let changes_original = entry.iter().any(|(name, value)| {
                original.contains(name)
                    && combination
                        .iter()
                        .any(|(have, held)| have == name && held != value)
            });
            if changes_original {
                continue;
            }
            for (name, value) in &entry {
                match combination.iter_mut().find(|(have, _)| have == name) {
                    Some((_, held)) => held.clone_from(value),
                    None => combination.push((name.clone(), value.clone())),
                }
            }
            extended_any = true;
        }
        if !extended_any {
            added.push(entry);
        }
    }
    combinations.extend(added);
    Some(Matrix::Values(combinations))
}

fn matches(combination: &[(String, String)], entry: &[(String, String)]) -> bool {
    entry.iter().all(|(name, value)| {
        combination
            .iter()
            .any(|(have, held)| have == name && held == value)
    })
}

fn entries(values: &Yaml) -> Option<Vec<Combination>> {
    let Yaml::Array(items) = values else {
        return None;
    };
    items
        .iter()
        .map(|item| {
            item.as_hash()?
                .iter()
                .map(|(name, value)| Some((scalar(name)?, text(value))))
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests;
