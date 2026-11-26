//! The command `compare`: decide whether a candidate improves performance over
//! its predecessor, per `AUTORESEARCH.md`, sections *Measurement Procedure*
//! and *When a Change Improves a Metric*.
//!
//! # Input
//!
//! The alias of a machine and three row numbers in its table (module
//! [`table`]): the measurements of the predecessor, the candidate, and the
//! predecessor again, taken in this order. Since all rows of one table come
//! from one machine record, the three measurements satisfy item 1.
//!
//! # Steps
//!
//! 1. Check that the three rows form one comparison: their numbers increase
//!    in the order predecessor, candidate, predecessor, so that the second
//!    predecessor measurement follows the candidate (item 4); no commit is
//!    marked `-dirty`, so that every measurement can be reproduced from its
//!    commits; all three use the same commit of the harness (item 3); and
//!    the candidate's commits differ from the predecessor's.
//! 2. Check that the two predecessor measurements agree on everything that
//!    does not depend on the machine: the commits, the proof size and the
//!    table heights (item 5).
//! 3. The A/A check (item 4): for each time and memory metric, the two
//!    predecessor values `predecessor_1` and `predecessor_2` must lie within
//!    the metric's noise margin of each other: [`classify`] must find their
//!    ratio neutral. The predecessor's value is then their mean.
//! 4. [`classify`] each metric, and apply the acceptance rule
//!    ([`improves_performance`]).
//! 5. Write the verdict, a [`Report`], to `reports/<YYYY-MM-DD>-<name>.json`.
//!
//! The command decides the verdict and nothing else. The agent writes the
//! report for people, `reports/<YYYY-MM-DD>-<name>.md`, and the changelog
//! row from this file and the machine's table, as `AUTORESEARCH.md`,
//! section *Measurement Procedure*, item 7, and section *Changelog*,
//! describe.
//!
//! Steps 1 to 3 return an error instead of a report if a check fails.

use std::fs;

use serde::Deserialize;
use serde::Serialize;

use crate::machine;
use crate::measure::Measurement;
use crate::measure::Metrics;
use crate::table;

/// The six metrics of section *Metrics*.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Metric {
    TimeCaching,
    MemoryCaching,
    TimeFrugal,
    MemoryFrugal,
    MaxRowCount,
    ProofSize,
}

impl Metric {
    const ALL: [Metric; 6] = [
        Metric::TimeCaching,
        Metric::MemoryCaching,
        Metric::TimeFrugal,
        Metric::MemoryFrugal,
        Metric::MaxRowCount,
        Metric::ProofSize,
    ];

    /// The name of the metric in the table of section *Metrics*, with its unit.
    fn name(self) -> &'static str {
        match self {
            Metric::TimeCaching => "Prover time, caching path (s)",
            Metric::MemoryCaching => "Peak memory, caching path (GB)",
            Metric::TimeFrugal => "Prover time, frugal path (s)",
            Metric::MemoryFrugal => "Peak memory, frugal path (GB)",
            Metric::MaxRowCount => "Maximal row count (rows)",
            Metric::ProofSize => "Proof size (bytes)",
        }
    }

    /// The noise margin: 0.03 for time, 0.01 for memory, and 0 for the metrics
    /// that depend neither on the machine nor on randomness, the maximal row
    /// count and the proof size.
    fn noise_margin(self) -> f64 {
        match self {
            Metric::TimeCaching | Metric::TimeFrugal => 0.03,
            Metric::MemoryCaching | Metric::MemoryFrugal => 0.01,
            Metric::MaxRowCount | Metric::ProofSize => 0.0,
        }
    }

    fn is_deterministic(self) -> bool {
        self.noise_margin() == 0.0
    }

    fn value(self, metrics: &Metrics) -> f64 {
        match self {
            Metric::TimeCaching => metrics.time_caching,
            Metric::MemoryCaching => metrics.memory_caching,
            Metric::TimeFrugal => metrics.time_frugal,
            Metric::MemoryFrugal => metrics.memory_frugal,
            Metric::MaxRowCount => metrics.max_row_count as f64,
            Metric::ProofSize => metrics.proof_size as f64,
        }
    }
}

/// How the candidate's value of a metric compares with the predecessor's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Classification {
    Improves,
    Neutral,
    Degrades,
}

/// Classify the value `candidate` against the value `predecessor`. The
/// candidate *improves* the metric if
/// `candidate / predecessor < 1 - noise_margin`, *degrades* it if
/// `candidate / predecessor > 1 + noise_margin`, and is *neutral* otherwise.
///
/// For `noise_margin = 0`, the candidate improves the metric if
/// `candidate < predecessor`, degrades it if `candidate > predecessor`, and is
/// neutral if the two are equal. This is the rule of `AUTORESEARCH.md` for the
/// deterministic metrics, the maximal row count and the proof size.
pub fn classify(predecessor: f64, candidate: f64, noise_margin: f64) -> Classification {
    let ratio = candidate / predecessor;
    if ratio < 1.0 - noise_margin {
        Classification::Improves
    } else if ratio > 1.0 + noise_margin {
        Classification::Degrades
    } else {
        Classification::Neutral
    }
}

/// One metric's line in the verdict. The values are exact in memory, where
/// the classification uses them, and rounded in the JSON file ([`rounded`]).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricRow {
    pub metric: Metric,
    /// The first predecessor measurement.
    #[serde(serialize_with = "rounded")]
    pub predecessor_1: f64,
    /// The second predecessor measurement.
    #[serde(serialize_with = "rounded")]
    pub predecessor_2: f64,
    /// The predecessor's value: `(predecessor_1 + predecessor_2) / 2`.
    #[serde(serialize_with = "rounded")]
    pub predecessor: f64,
    /// The candidate's value.
    #[serde(serialize_with = "rounded")]
    pub candidate: f64,
    pub classification: Classification,
}

/// Write `value` to the JSON file rounded to two decimals, the precision of
/// the machine's table, and as an integer if it is one. The maximal row
/// count and the proof size are always integers; without this, the file
/// would show them as `309487.0`, and a mean such as that of 15.02 and 15.03
/// as `15.024999999999999`.
fn rounded<S: serde::Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    let value = (value * 100.0).round() / 100.0;
    if value.fract() == 0.0 {
        serializer.serialize_i64(value as i64)
    } else {
        serializer.serialize_f64(value)
    }
}

/// The acceptance rule of section *When a Change Improves a Metric*. The
/// change improves performance if one of the following holds.
///
/// 1. It improves at least one metric other than the proof size, degrades no
///    metric other than the proof size, and the candidate's proof size is at
///    most 1.5 times the predecessor's.
/// 2. It improves the proof size and degrades no metric.
pub fn improves_performance(rows: &[MetricRow]) -> bool {
    let is_proof_size = |row: &&MetricRow| row.metric == Metric::ProofSize;
    let proof_size = rows.iter().find(is_proof_size).unwrap();
    let others: Vec<&MetricRow> = rows.iter().filter(|r| !is_proof_size(r)).collect();

    let others_improve = others
        .iter()
        .any(|r| r.classification == Classification::Improves);
    let others_degrade = others
        .iter()
        .any(|r| r.classification == Classification::Degrades);
    let proof_growth_allowed = proof_size.candidate <= 1.5 * proof_size.predecessor;

    let rule_1 = others_improve && !others_degrade && proof_growth_allowed;
    let rule_2 = proof_size.classification == Classification::Improves && !others_degrade;
    rule_1 || rule_2
}

/// The verdict of the command `compare`, as it writes it to
/// `reports/<YYYY-MM-DD>-<name>.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    /// The name of the change, as given to `compare`.
    pub name: String,
    /// The date of the comparison, `YYYY-MM-DD`.
    pub date: String,
    /// The alias of the machine, whose table is `measurements/<machine>.md`.
    pub machine: String,
    /// The numbers of the rows of the first predecessor measurement, the
    /// candidate measurement and the second predecessor measurement.
    pub rows: [usize; 3],
    /// Every metric's values and classification.
    pub metrics: Vec<MetricRow>,
    /// Whether the candidate improves performance, per the acceptance rule
    /// ([`improves_performance`]).
    pub improves_performance: bool,
}

/// Compare rows `rows = [predecessor_1, candidate, predecessor_2]` of the
/// table of the machine `alias`, and write the verdict to
/// `reports/<YYYY-MM-DD>-<name>.json`. Prints the path and whether the
/// candidate improves performance.
///
/// The [module documentation](self) lists the checks and steps in order.
///
/// Fails, and writes nothing, if a row number does not exist in the table,
/// if the row numbers do not increase, if a commit is marked `-dirty`, if
/// the three rows use different commits of the harness, if the candidate has
/// the predecessor's commits, if the two
/// predecessor rows differ in a commit, the proof size or a table height, or
/// if the two predecessor rows fail the A/A check.
pub fn compare(name: &str, alias: &str, rows: [usize; 3]) -> Result<(), String> {
    let measurements = table::read(alias)?;
    let row = |number: usize| {
        number
            .checked_sub(1)
            .and_then(|i| measurements.get(i))
            .cloned()
            .ok_or_else(|| format!("the table of {alias} has no row {number}"))
    };
    let p1 = row(rows[0])?;
    let c = row(rows[1])?;
    let p2 = row(rows[2])?;

    // Step 1: the three rows form one comparison.
    if !(rows[0] < rows[1] && rows[1] < rows[2]) {
        return Err(format!(
            "the rows must be in the order of measurement, predecessor < candidate < \
             predecessor, but are {rows:?}"
        ));
    }
    if [&p1, &c, &p2].iter().any(|m| m.commits.any_dirty()) {
        return Err(
            "a measurement has a commit marked -dirty: uncommitted code cannot \
                    decide a verdict"
                .into(),
        );
    }
    if c.commits.harness != p1.commits.harness || p2.commits.harness != p1.commits.harness {
        return Err("the three measurements use different commits of the harness".into());
    }
    let measured_code = |m: &Measurement| {
        let commits = &m.commits;
        [
            commits.triton_vm.clone(),
            commits.tasm_lib.clone(),
            commits.twenty_first.clone(),
        ]
    };
    if measured_code(&c) == measured_code(&p1) {
        return Err("the candidate has the same commits as the predecessor".into());
    }

    // Step 2: the predecessor's deterministic values reproduce.
    let deterministic_values =
        |m: &Measurement| (m.commits.clone(), m.metrics.proof_size, m.table_heights);
    if deterministic_values(&p1) != deterministic_values(&p2) {
        return Err(
            "the two predecessor measurements differ in commits, proof size \
                    or table heights"
                .into(),
        );
    }

    // Steps 3 and 4: the A/A check, and the classification of every metric.
    let mut metric_rows = vec![];
    for metric in Metric::ALL {
        let predecessor_1 = metric.value(&p1.metrics);
        let predecessor_2 = metric.value(&p2.metrics);
        let noise_margin = metric.noise_margin();
        let aa_check = classify(predecessor_1, predecessor_2, noise_margin);
        if !metric.is_deterministic() && aa_check != Classification::Neutral {
            return Err(format!(
                "A/A check failed for {}: {predecessor_1} and {predecessor_2} differ by \
                 more than the noise margin {noise_margin}. The machine was too noisy; \
                 repeat the comparison.",
                metric.name()
            ));
        }
        let predecessor = (predecessor_1 + predecessor_2) / 2.0;
        let candidate = metric.value(&c.metrics);
        metric_rows.push(MetricRow {
            metric,
            predecessor_1,
            predecessor_2,
            predecessor,
            candidate,
            classification: classify(predecessor, candidate, noise_margin),
        });
    }

    // Step 5: the verdict.
    let report = Report {
        name: name.to_string(),
        date: machine::command_output("date", &["+%F"]),
        machine: alias.to_string(),
        rows,
        improves_performance: improves_performance(&metric_rows),
        metrics: metric_rows,
    };
    let directory = machine::repository_root().join("reports");
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join(format!("{}-{}.json", report.date, report.name));
    let json = serde_json::to_string_pretty(&report).unwrap();
    fs::write(&path, json).unwrap();
    println!(
        "{}: improves performance: {}",
        path.display(),
        report.improves_performance
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classification_follows_the_noise_margin() {
        assert_eq!(classify(100.0, 96.0, 0.03), Classification::Improves);
        assert_eq!(classify(100.0, 98.0, 0.03), Classification::Neutral);
        assert_eq!(classify(100.0, 104.0, 0.03), Classification::Degrades);
        assert_eq!(classify(5.0, 4.0, 0.0), Classification::Improves);
        assert_eq!(classify(5.0, 5.0, 0.0), Classification::Neutral);
    }

    /// Rows in which every metric except proof size has the given
    /// classification, and proof size goes from 100 to `proof_size`.
    fn rows(others: Classification, proof_size: f64) -> Vec<MetricRow> {
        Metric::ALL
            .into_iter()
            .map(|metric| {
                let (x, y) = match metric {
                    Metric::ProofSize => (100.0, proof_size),
                    _ => (1.0, 1.0),
                };
                let classification = match metric {
                    Metric::ProofSize => classify(x, y, 0.0),
                    _ => others,
                };
                MetricRow {
                    metric,
                    predecessor_1: x,
                    predecessor_2: x,
                    predecessor: x,
                    candidate: y,
                    classification,
                }
            })
            .collect()
    }

    #[test]
    fn acceptance_rule() {
        use Classification::*;
        // Rule 1: proof size may grow by up to 50 %.
        assert!(improves_performance(&rows(Improves, 150.0)));
        assert!(!improves_performance(&rows(Improves, 151.0)));
        assert!(!improves_performance(&rows(Degrades, 100.0)));
        // Rule 2: a smaller proof suffices if nothing degrades.
        assert!(improves_performance(&rows(Neutral, 99.0)));
        assert!(!improves_performance(&rows(Neutral, 100.0)));
        assert!(!improves_performance(&rows(Degrades, 99.0)));
    }

    #[test]
    fn values_are_rounded_in_json() {
        let row = MetricRow {
            metric: Metric::MemoryFrugal,
            predecessor_1: 15.02,
            predecessor_2: 15.03,
            predecessor: (15.02 + 15.03) / 2.0,
            candidate: 309487.0,
            classification: Classification::Neutral,
        };
        let json = serde_json::to_string(&row).unwrap();
        assert!(json.contains(r#""predecessor":15.02,"#), "{json}");
        assert!(json.contains(r#""candidate":309487,"#), "{json}");
    }
}
