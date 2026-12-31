//! Rendering of the runtime weights from the analyzed benchmark results.
//!
//! The analyzed benchmark results are the values the benchmarking CLI computes from the raw
//! benchmark samples and passes to the weights template: the base weights, the component slopes,
//! the storage reads and writes, and so on.
//! This crate defines the data file that holds these values, and renders the weights from
//! the data file with the same kind of template the benchmarking CLI takes.

// TODO(#1716): the data structures and the template helpers here mirror the ones the benchmarking
// CLI keeps private; this crate is not needed once the CLI renders the weights from the analyzed
// data itself.

use handlebars::Handlebars;
use serde::{Deserialize, Serialize};

mod helpers;
#[cfg(test)]
mod tests;

/// The analyzed benchmark results of a single pallet.
///
/// A data file holds a list of these.
///
/// The fields mirror the data the benchmarking CLI passes to the weights template, except for
/// the ones that describe the environment the benchmarks were run in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PalletWeights {
    /// The name of the pallet.
    pub pallet: String,

    /// The instance of the pallet.
    pub instance: String,

    /// The analyzed results of the benchmarks of the pallet.
    pub benchmarks: Vec<Benchmark>,
}

/// The analyzed results of a single benchmark.
///
/// The numbers that are 128 bit wide are plain numbers in the data file, and are passed to
/// the template as strings, the same way the benchmarking CLI passes them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Benchmark {
    /// The name of the benchmark.
    pub name: String,

    /// The components of the benchmark.
    pub components: Vec<Component>,

    /// The base weight.
    #[serde(serialize_with = "serialize_as_string")]
    pub base_weight: u128,

    /// The base amount of the storage reads.
    #[serde(serialize_with = "serialize_as_string")]
    pub base_reads: u128,

    /// The base amount of the storage writes.
    #[serde(serialize_with = "serialize_as_string")]
    pub base_writes: u128,

    /// The base calculated proof size.
    #[serde(serialize_with = "serialize_as_string")]
    pub base_calculated_proof_size: u128,

    /// The base recorded proof size.
    #[serde(serialize_with = "serialize_as_string")]
    pub base_recorded_proof_size: u128,

    /// The weight slopes of the components.
    pub component_weight: Vec<ComponentSlope>,

    /// The storage reads slopes of the components.
    pub component_reads: Vec<ComponentSlope>,

    /// The storage writes slopes of the components.
    pub component_writes: Vec<ComponentSlope>,

    /// The calculated proof size slopes of the components.
    pub component_calculated_proof_size: Vec<ComponentSlope>,

    /// The recorded proof size slopes of the components.
    pub component_recorded_proof_size: Vec<ComponentSlope>,

    /// The ranges of the components.
    pub component_ranges: Vec<ComponentRange>,

    /// The comments on the benchmark.
    pub comments: Vec<String>,

    /// The minimum execution time.
    #[serde(serialize_with = "serialize_as_string")]
    pub min_execution_time: u128,
}

/// The component of a benchmark.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Component {
    /// The name of the component.
    pub name: String,

    /// Whether the component is used in the resulting weight.
    pub is_used: bool,
}

/// The slope of some value of a benchmark in relation to a component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentSlope {
    /// The name of the component.
    pub name: String,

    /// The slope.
    #[serde(serialize_with = "serialize_as_string")]
    pub slope: u128,

    /// The standard error of the slope.
    #[serde(serialize_with = "serialize_as_string")]
    pub error: u128,
}

/// The range of the values of a component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentRange {
    /// The name of the component.
    pub name: String,

    /// The minimal value of the component.
    pub min: u32,

    /// The maximal value of the component.
    pub max: u32,
}

/// Serialize a number as a string.
fn serialize_as_string<S>(value: &u128, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.collect_str(value)
}

/// An error that can occur while reading the data file.
#[derive(Debug, thiserror::Error)]
#[error("unable to parse the weights data: {0}")]
pub struct ParseError(#[from] serde_json::Error);

/// An error that can occur while rendering the weights.
#[derive(Debug, thiserror::Error)]
#[error("unable to render the weights of the pallet {pallet}: {source}")]
pub struct RenderError {
    /// The name of the pallet the weights were rendered for.
    pub pallet: String,

    /// The underlying error.
    #[source]
    pub source: Box<handlebars::RenderError>,
}

/// Parse the contents of a data file.
pub fn parse(data: &str) -> Result<Vec<PalletWeights>, ParseError> {
    Ok(serde_json::from_str(data)?)
}

/// The renderer of the weights.
pub struct Renderer<'a> {
    /// The template engine.
    handlebars: Handlebars<'a>,
}

impl Default for Renderer<'_> {
    fn default() -> Self {
        let mut handlebars = Handlebars::new();
        handlebars.register_helper("underscore", Box::new(helpers::Underscore));
        handlebars.register_helper("join", Box::new(helpers::Join));
        // The output is not HTML, so the values are rendered as is.
        handlebars.register_escape_fn(handlebars::no_escape);
        Self { handlebars }
    }
}

impl Renderer<'_> {
    /// Render the weights of a pallet with the given template.
    pub fn render(
        &self,
        template: &str,
        pallet_weights: &PalletWeights,
    ) -> Result<String, RenderError> {
        self.handlebars
            .render_template(template, pallet_weights)
            .map_err(|source| RenderError {
                pallet: pallet_weights.pallet.clone(),
                source: Box::new(source),
            })
    }
}
