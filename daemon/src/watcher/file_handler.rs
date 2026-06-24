pub fn handle_file_saved(path: &str) -> std::io::Result<std::process::Output> {
    std::process::Command::new("phasegate")
        .arg("verify")
        .arg(path)
        .arg("--json")
        .output()
}
