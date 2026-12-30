//! The template helpers.
//!
//! These are the helpers the benchmarking CLI provides to the weights template.

use handlebars::{
    Context, Handlebars, Helper, HelperDef, HelperResult, JsonRender, Output, RenderContext,
    RenderError,
};

/// The helper that separates every three characters of a value with an underscore, counting from
/// the end.
///
/// Intended for making the large numbers readable.
#[derive(Debug, Clone, Copy)]
pub struct Underscore;

impl HelperDef for Underscore {
    fn call<'reg: 'rc, 'rc>(
        &self,
        helper: &Helper<'reg, 'rc>,
        _: &'reg Handlebars<'reg>,
        _: &'rc Context,
        _: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let param = helper
            .param(0)
            .ok_or_else(|| RenderError::new("the underscore helper requires a parameter"))?;
        out.write(&underscore(&param.value().render()))?;
        Ok(())
    }
}

/// Separate every three characters of a value with an underscore, counting from the end.
pub fn underscore(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let groups: Vec<String> = chars
        .rchunks(3)
        .rev()
        .map(|group| group.iter().collect())
        .collect();
    groups.join("_")
}

/// The helper that joins the items of an array with a space.
#[derive(Debug, Clone, Copy)]
pub struct Join;

impl HelperDef for Join {
    fn call<'reg: 'rc, 'rc>(
        &self,
        helper: &Helper<'reg, 'rc>,
        _: &'reg Handlebars<'reg>,
        _: &'rc Context,
        _: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let param = helper
            .param(0)
            .ok_or_else(|| RenderError::new("the join helper requires a parameter"))?;
        let value = param.value();
        let joined = match value.as_array() {
            Some(items) => items
                .iter()
                .map(JsonRender::render)
                .collect::<Vec<String>>()
                .join(" "),
            None => value.render(),
        };
        out.write(&joined)?;
        Ok(())
    }
}
