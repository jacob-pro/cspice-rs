// Keep process-wide body definitions isolated from the shared unit tests.
#[test]
fn define_body_alias() -> Result<(), cspice::Error> {
    let spice = cspice::CSpice::acquire();
    spice.bodies().define("TEST EARTH", 399)?;
    assert_eq!(spice.bodies().id("TEST EARTH")?, Some(399));
    assert_eq!(spice.bodies().id("EARTH")?, Some(399));
    assert_eq!(spice.bodies().name(399)?.as_deref(), Some(c"TEST EARTH"));
    Ok(())
}
