use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("light_octave_kit")
        .unwrap()
        .assert()
        .success();
}