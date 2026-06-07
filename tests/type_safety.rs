#[test]
fn compile_fail_gate_after_measure() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/compile_fail/gate_after_measure.rs");
}
