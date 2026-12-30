//! The command line tool that renders the runtime weights from the analyzed benchmark results.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

use anyhow::Context as _;
use clap::Parser as _;
use weights_renderer::PalletWeights;

#[cfg(test)]
mod tests;

/// Render the runtime weights from the analyzed benchmark results.
#[derive(Debug, clap::Parser)]
struct Cli {
    /// The path to the data file with the analyzed benchmark results.
    #[arg(long)]
    data_file: PathBuf,

    /// The path to the template to render the weights with.
    #[arg(long)]
    template: PathBuf,

    /// The path to the directory to write the rendered weights to, a file per pallet.
    #[arg(long, short = 'o')]
    output: PathBuf,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let data = std::fs::read_to_string(&cli.data_file)
        .with_context(|| format!("unable to read the data file {:?}", cli.data_file))?;
    let template = std::fs::read_to_string(&cli.template)
        .with_context(|| format!("unable to read the template {:?}", cli.template))?;

    let data = weights_renderer::parse(&data)?;

    let mut pallet_entries = BTreeMap::<&str, u32>::new();
    for pallet_weights in &data {
        let entries = pallet_entries
            .entry(pallet_weights.pallet.as_str())
            .or_default();
        *entries = entries.saturating_add(1);
    }

    let renderer = weights_renderer::Renderer::default();
    let mut rendered_files = BTreeSet::new();

    for pallet_weights in &data {
        let has_many_instances = pallet_entries
            .get(pallet_weights.pallet.as_str())
            .is_some_and(|entries| *entries > 1);
        let file_stem = file_stem(pallet_weights, has_many_instances)?;

        // Each file holds the weights of a single entry of the data file.
        if !rendered_files.insert(file_stem.clone()) {
            anyhow::bail!(
                "the pallet {} with the instance {} is present in the data file more than once",
                pallet_weights.pallet,
                pallet_weights.instance
            );
        }

        let rendered = renderer.render(&template, pallet_weights)?;

        let mut path = cli.output.join(file_stem);
        path.set_extension("rs");

        std::fs::write(&path, rendered)
            .with_context(|| format!("unable to write the weights to {path:?}"))?;
        println!("Created file: {path:?}");
    }

    Ok(())
}

/// Makes the name of the file to write the weights to, without the extension.
///
/// The name is the path of the pallet with the `::` replaced by `_`.
/// When the data file has more than one entry for the pallet, the instance in the snake case is
/// added to tell the files apart; this is how the benchmarking CLI names its files.
///
/// The names come from the data file, so the result is made of the ASCII letters, digits and
/// underscores only, to never point outside of the output directory.
fn file_stem(pallet_weights: &PalletWeights, has_many_instances: bool) -> anyhow::Result<String> {
    let pallet = &pallet_weights.pallet;

    let is_valid_segment = |segment: &str| {
        !segment.is_empty()
            && segment
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    };
    if !pallet.split("::").all(is_valid_segment) {
        anyhow::bail!("the pallet name {pallet:?} is not a valid path of a pallet");
    }

    let mut file_stem = pallet.replace("::", "_");

    if has_many_instances {
        let instance = to_snake_case(&pallet_weights.instance);
        if instance.is_empty() {
            anyhow::bail!(
                "the pallet {pallet} is present in the data file more than once, and the instance \
                {:?} does not tell the entries apart",
                pallet_weights.instance
            );
        }
        file_stem.push('_');
        file_stem.push_str(&instance);
    }

    Ok(file_stem)
}

/// Converts a name to the snake case, keeping the ASCII letters and digits only.
fn to_snake_case(name: &str) -> String {
    let mut snake_case = String::new();
    let mut is_at_boundary = false;
    let mut is_after_lowercase_or_digit = false;

    for ch in name.chars() {
        if !ch.is_ascii_alphanumeric() {
            is_at_boundary = true;
            is_after_lowercase_or_digit = false;
            continue;
        }

        if ch.is_ascii_uppercase() && is_after_lowercase_or_digit {
            is_at_boundary = true;
        }

        if is_at_boundary && !snake_case.is_empty() {
            snake_case.push('_');
        }

        snake_case.push(ch.to_ascii_lowercase());
        is_at_boundary = false;
        is_after_lowercase_or_digit = !ch.is_ascii_uppercase();
    }

    snake_case
}
