use std::process::Command;

#[test]
fn array_members_survive_constructor_evaluation() {
    for dialect in ["-std=c++11", "-std=gnu++11"] {
        let result = Command::new(env!("CARGO_BIN_EXE_urc"))
            .args([
                dialect,
                "-fsyntax-only",
                "tests/fixtures/constexpr_arrays.cpp",
            ])
            .output()
            .expect("run the compiler");
        assert!(
            result.status.success(),
            "{dialect}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}
