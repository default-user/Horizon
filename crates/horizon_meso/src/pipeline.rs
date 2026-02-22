//! Meso pipeline: run a dimension sequence over a query result set.

use denotum_types::{DimensionOutcome, ItemReport, MesoReport, QueryResult};

use crate::{DimensionRule, Outcome};

/// Configuration for a meso pipeline run.
pub struct PipelineConfig {
    /// Name of the dimension set (for reporting).
    pub dimension_set: String,
    /// The rules to apply (in order).
    pub rules: Vec<DimensionRule>,
}

/// The meso pipeline: applies a sequence of dimension rules to a result set.
pub struct Pipeline {
    config: PipelineConfig,
}

impl Pipeline {
    pub fn new(config: PipelineConfig) -> Self {
        Self { config }
    }

    /// Run the pipeline over `items` and produce a [`MesoReport`].
    pub fn run(&self, query_term: &str, items: Vec<QueryResult>) -> MesoReport {
        let item_count = items.len();
        let mut item_reports: Vec<ItemReport> = Vec::with_capacity(item_count);

        for item in &items {
            let dimension_outcomes: Vec<DimensionOutcome> = self
                .config
                .rules
                .iter()
                .map(|rule| {
                    let outcome: Outcome = rule.apply(item);
                    DimensionOutcome {
                        dimension_id: outcome.dimension.id().to_string(),
                        satisfied: outcome.satisfied,
                        annotation: outcome.annotation,
                    }
                })
                .collect();

            item_reports.push(ItemReport {
                result: item.clone(),
                dimension_outcomes,
            });
        }

        let satisfied_total: usize = item_reports
            .iter()
            .flat_map(|r| r.dimension_outcomes.iter())
            .filter(|o| o.satisfied)
            .count();
        let total_checks = item_count * self.config.rules.len();

        let summary = if item_count == 0 {
            format!(
                "No items matched query `{query_term}`. Run `horizon crystalize` to populate the bank."
            )
        } else {
            format!(
                "Query `{query_term}`: {item_count} item(s), {total_checks} dimension checks, \
                 {satisfied_total} satisfied ({:.0}%).",
                if total_checks > 0 {
                    satisfied_total as f64 / total_checks as f64 * 100.0
                } else {
                    0.0
                }
            )
        };

        MesoReport {
            query_term: query_term.to_string(),
            dimension_set: self.config.dimension_set.clone(),
            item_count,
            items: item_reports,
            summary,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::build_registry;

    fn sample_item(path: &str) -> QueryResult {
        QueryResult {
            path: path.into(),
            hash: "abc".into(),
            size_bytes: 100,
            fragments: vec!["# Heading".into()],
            score: 2.0,
        }
    }

    #[test]
    fn empty_items_produces_empty_report() {
        let pipeline = Pipeline::new(PipelineConfig {
            dimension_set: "Dimension52_v1".into(),
            rules: build_registry(),
        });
        let report = pipeline.run("test", vec![]);
        assert_eq!(report.item_count, 0);
        assert!(report.items.is_empty());
        assert!(report.summary.contains("No items"));
    }

    #[test]
    fn single_item_produces_53_outcomes() {
        let pipeline = Pipeline::new(PipelineConfig {
            dimension_set: "Dimension52_v1".into(),
            rules: build_registry(),
        });
        let report = pipeline.run("spec", vec![sample_item("spec.md")]);
        assert_eq!(report.item_count, 1);
        assert_eq!(report.items[0].dimension_outcomes.len(), 53);
    }

    #[test]
    fn report_summary_includes_query_term() {
        let pipeline = Pipeline::new(PipelineConfig {
            dimension_set: "Dimension52_v1".into(),
            rules: build_registry(),
        });
        let report = pipeline.run("horizon", vec![sample_item("README.md")]);
        assert!(report.summary.contains("horizon"));
    }

    #[test]
    fn report_roundtrips_json() {
        let pipeline = Pipeline::new(PipelineConfig {
            dimension_set: "Dimension52_v1".into(),
            rules: build_registry(),
        });
        let report = pipeline.run("test", vec![sample_item("a.md"), sample_item("b.md")]);
        let json = serde_json::to_string_pretty(&report).unwrap();
        let back: MesoReport = serde_json::from_str(&json).unwrap();
        assert_eq!(back.item_count, 2);
    }
}
