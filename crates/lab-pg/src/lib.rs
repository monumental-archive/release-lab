::pgrx::pg_module_magic!();

// The harness `cargo pgrx test` reaches for by name. pgrx requires the
// module and the two function names; where the module LIVES is ours, and
// `inline_modules` says beside this file rather than inside it — the
// self-named layout `mod_module_files` picks, as in lab-core.
#[cfg(test)]
pub mod pg_test;

/// The one thing the extension exists to do, callable from SQL.
#[::pgrx::pg_extern]
const fn lab_answer() -> i32 {
    // `cast_signed` rather than `as`: the org ladder refuses a silent
    // conversion and `i32::try_from` is not const. Nothing is lost —
    // lab-core answers a literal 42, three orders inside `i32::MAX` —
    // and the method name says the reinterpretation out loud.
    lab_core::answer().cast_signed()
}

/// Names the version, so an upgraded installation can say what it runs.
#[::pgrx::pg_extern]
fn lab_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

// `cfg(any(test, feature = "pg_test"))` is pgrx's requirement, not a
// choice: `cargo pgrx test` compiles these INTO the extension under that
// feature. `tests_outside_test_module` wants a bare `cfg(test)`, and the
// belt turns it off.
#[cfg(any(test, feature = "pg_test"))]
#[::pgrx::pg_schema]
mod tests {
    #[::pgrx::pg_test]
    fn answers() {
        assert_eq!(
            crate::lab_answer(),
            42_i32,
            "the extension must answer through SQL what lab-core answers in Rust"
        );
        // The version check kills the two mutants that replaced the
        // version with an empty or a made-up string, which nothing
        // asserted before the first mutation run (canon #1355).
        assert_eq!(
            crate::lab_version(),
            env!("CARGO_PKG_VERSION"),
            "the extension must name the version it was built as"
        );
    }
}
