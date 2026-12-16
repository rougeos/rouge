//! Classes and variants that must not compile, with the error each gives (tests/ui/*.stderr).
//! Refresh the expected output with `TRYBUILD=overwrite cargo test -p kit-macros --test compile_fail`
//! and read the diff.

#[test]
fn compile_fail() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
}
