use super::{PHASE2_REHEARSAL, TARGET_SCOPE_CHECK, banner, parse_version_marker};

#[test]
fn banner_renders() {
    assert_eq!(
        banner("1.2.3", "aarch64"),
        "lab-cli 1.2.3 on aarch64 (answer: 42)"
    );
}

#[test]
fn markers_parse() {
    assert_eq!(parse_version_marker(PHASE2_REHEARSAL), Some((0, 4, 0)));
    assert_eq!(parse_version_marker(TARGET_SCOPE_CHECK), Some((0, 27, 0)));
    assert_eq!(parse_version_marker("v1.20.0"), Some((1, 20, 0)));
    assert_eq!(parse_version_marker("1.2.3"), None);
    assert_eq!(parse_version_marker("v1.2"), None);
    assert_eq!(parse_version_marker("v1.2.3.4"), None);
}

#[test]
fn stack_probe_1_answers() {
    assert_eq!(super::stack_probe_1(), 11);
}

#[test]
fn stack_probe_2_answers() {
    assert_eq!(super::stack_probe_2(), 12);
}

#[test]
fn stack_probe_3_answers() {
    assert_eq!(super::stack_probe_3(), 13);
}

#[test]
fn stack_probe_4_answers() {
    assert_eq!(super::stack_probe_4(), 14);
}

#[test]
fn stack_probe_5_answers() {
    assert_eq!(super::stack_probe_5(), 15);
}
