//! The tests.

use weights_renderer::PalletWeights;

use crate::{file_stem, to_snake_case};

/// Makes the pallet weights with the given pallet and instance, and no benchmarks.
fn pallet_weights(pallet: &str, instance: &str) -> PalletWeights {
    PalletWeights {
        pallet: pallet.into(),
        instance: instance.into(),
        benchmarks: vec![],
    }
}

/// This test verifies that the names are converted to the snake case as expected.
#[test]
fn to_snake_case_works() {
    assert_eq!(to_snake_case(""), "");
    assert_eq!(to_snake_case("Bioauth"), "bioauth");
    assert_eq!(to_snake_case("PotFees"), "pot_fees");
    assert_eq!(to_snake_case("Instance1"), "instance1");
    assert_eq!(
        to_snake_case("SystemBench :: < Runtime >"),
        "system_bench_runtime"
    );
    assert_eq!(to_snake_case("../../etc"), "etc");
}

/// This test verifies that the file is named after the pallet when the pallet has a single entry.
#[test]
fn file_stem_of_a_single_entry() {
    assert_eq!(
        file_stem(&pallet_weights("pallet_bioauth", "Bioauth"), false).unwrap(),
        "pallet_bioauth"
    );
    assert_eq!(
        file_stem(&pallet_weights("frame_system::extensions", "System"), false).unwrap(),
        "frame_system_extensions"
    );
}

/// This test verifies that the instance is added to the name of the file when the pallet has
/// more than one entry.
#[test]
fn file_stem_of_many_instances() {
    assert_eq!(
        file_stem(&pallet_weights("pallet_pot", "PotFees"), true).unwrap(),
        "pallet_pot_pot_fees"
    );
    assert_eq!(
        file_stem(&pallet_weights("pallet_pot", "PotTreasury"), true).unwrap(),
        "pallet_pot_pot_treasury"
    );
}

/// This test verifies that the instance that does not tell the entries apart is rejected.
#[test]
fn file_stem_rejects_unusable_instance() {
    assert!(file_stem(&pallet_weights("pallet_pot", " :: "), true).is_err());
}

/// This test verifies that the pallet names that can point outside of the output directory
/// are rejected.
#[test]
fn file_stem_rejects_invalid_pallet_names() {
    for pallet in [
        "",
        "../pallet_bioauth",
        "/tmp/pallet_bioauth",
        "pallet_bioauth/..",
        "pallet.bioauth",
        "pallet::",
        "::pallet",
        "pallet bioauth",
        "pallet\\bioauth",
    ] {
        assert!(
            file_stem(&pallet_weights(pallet, "Bioauth"), false).is_err(),
            "{pallet:?} should be rejected"
        );
    }
}
