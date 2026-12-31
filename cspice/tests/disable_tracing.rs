use cspice::CSpice;

// Keep this test in its own process because tracing cannot be re-enabled.
#[test]
fn disabling_tracing_persists_across_handles() {
    CSpice::acquire().disable_tracing();

    let spice = CSpice::acquire();
    let error = spice.kernels().furnish("NON_EXISTENT_FILE").unwrap_err();
    let error = error.as_spice_error().unwrap();
    assert_eq!(error.short_message, "SPICE(NOSUCHFILE)");
    assert!(error.long_message.contains("NON_EXISTENT_FILE"));
    assert!(error.traceback.is_empty());
    assert!(!error.to_string().contains("Traceback:"));
}
