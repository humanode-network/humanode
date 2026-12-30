//! The tests.

use crate::{helpers::underscore, parse, Renderer};

/// The sample contents of a data file.
const SAMPLE_DATA: &str = r#"[
  {
    "pallet": "pallet_sample",
    "instance": "Sample",
    "benchmarks": [
      {
        "name": "do_something",
        "components": [
          { "name": "a", "is_used": true },
          { "name": "b", "is_used": false }
        ],
        "base_weight": 12345678,
        "base_reads": 2,
        "base_writes": 0,
        "base_calculated_proof_size": 0,
        "base_recorded_proof_size": 183,
        "component_weight": [{ "name": "a", "slope": 1234, "error": 56 }],
        "component_reads": [],
        "component_writes": [{ "name": "a", "slope": 1, "error": 0 }],
        "component_calculated_proof_size": [],
        "component_recorded_proof_size": [{ "name": "a", "slope": 40, "error": 0 }],
        "component_ranges": [{ "name": "a", "min": 0, "max": 3071 }],
        "comments": ["Storage: Sample Value (r:1 w:1)", "Proof Skipped: unknown `0x3a` (r:0 w:0)"],
        "min_execution_time": 340282366920938463463374607431768211455
      }
    ]
  }
]"#;

/// The sample template that uses the template features the weights template relies on.
const SAMPLE_TEMPLATE: &str = r#"pallet {{pallet}} ({{instance}})
{{#each benchmarks as |benchmark|}}
{{#each benchmark.comments as |comment|}}
// {{comment}}
{{/each}}
fn {{benchmark.name~}}
(
  {{~#each benchmark.components as |c| ~}}
  {{~#if (not c.is_used)}}_{{/if}}{{c.name}}: u32, {{/each~}}
) {
  base {{underscore benchmark.base_weight}} min {{underscore benchmark.min_execution_time}}
  {{#each benchmark.component_weight as |cw|}}
  + {{underscore cw.slope}} * {{cw.name}} (error {{cw.error}})
  {{/each}}
  {{#if (ne benchmark.base_reads "0")}}
  reads {{benchmark.base_reads}}
  {{/if}}
  {{#if (ne benchmark.base_writes "0")}}
  writes {{benchmark.base_writes}}
  {{/if}}
  {{#each benchmark.component_ranges as |range|}}
  {{range.name}} in [{{range.min}}, {{range.max}}]
  {{/each}}
}
{{/each}}
"#;

/// The expected result of rendering [`SAMPLE_DATA`] with [`SAMPLE_TEMPLATE`].
const SAMPLE_RENDERED: &str = r#"pallet pallet_sample (Sample)
// Storage: Sample Value (r:1 w:1)
// Proof Skipped: unknown `0x3a` (r:0 w:0)
fn do_something(a: u32, _b: u32, ) {
  base 12_345_678 min 340_282_366_920_938_463_463_374_607_431_768_211_455
  + 1_234 * a (error 56)
  reads 2
  a in [0, 3071]
}
"#;

/// This test verifies that the underscores separate every three characters from the end.
#[test]
fn underscore_works() {
    assert_eq!(underscore(""), "");
    assert_eq!(underscore("0"), "0");
    assert_eq!(underscore("123"), "123");
    assert_eq!(underscore("1234"), "1_234");
    assert_eq!(underscore("123456"), "123_456");
    assert_eq!(underscore("1234567"), "1_234_567");
}

/// This test verifies that the data file is parsed into the expected values.
#[test]
fn parse_works() {
    let data = parse(SAMPLE_DATA).unwrap();

    assert_eq!(data.len(), 1);
    assert_eq!(data[0].pallet, "pallet_sample");
    assert_eq!(data[0].instance, "Sample");
    assert_eq!(data[0].benchmarks.len(), 1);

    let benchmark = &data[0].benchmarks[0];
    assert_eq!(benchmark.name, "do_something");
    assert_eq!(benchmark.base_weight, 12_345_678);
    assert_eq!(benchmark.min_execution_time, u128::MAX);
    assert_eq!(benchmark.component_writes[0].slope, 1);
    assert_eq!(benchmark.component_ranges[0].max, 3071);
    assert!(!benchmark.components[1].is_used);
}

/// This test verifies that the data file with an unknown field is rejected.
#[test]
fn parse_rejects_unknown_fields() {
    let data =
        r#"[{ "pallet": "pallet_sample", "instance": "Sample", "benchmarks": [], "extra": 1 }]"#;

    assert!(parse(data).is_err());
}

/// This test verifies that the weights are rendered from the data file as expected.
#[test]
fn render_works() {
    let data = parse(SAMPLE_DATA).unwrap();

    let rendered = Renderer::default()
        .render(SAMPLE_TEMPLATE, &data[0])
        .unwrap();

    assert_eq!(rendered, SAMPLE_RENDERED);
}

/// This test verifies that an invalid template results in an error that names the pallet.
#[test]
fn render_reports_template_errors() {
    let data = parse(SAMPLE_DATA).unwrap();

    let error = Renderer::default()
        .render("{{#each benchmarks}}", &data[0])
        .unwrap_err();

    assert_eq!(error.pallet, "pallet_sample");
}
