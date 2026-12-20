use std::process::Command;

/// Runs a shell command and prints its output.
///
/// This function splits the command string by whitespace, then executes it using
/// `std::process::Command`. The output is printed to the console.
///
/// # Arguments
/// * `command` - The command to run (e.g., "cargo check" or "ls -a")
///
/// # Examples
/// ```
/// use Koraknic::remote_shell;
///
/// // Example: run a simple command
/// remote_shell::run_command("echo hello".to_string());
/// println!("Done");
/// ```
pub fn run_command(command: String) {
    // Split the command by whitespace to get the executable and arguments
    let parts: Vec<&str> = command.split_whitespace().collect();

    if parts.is_empty() {
        eprintln!("Error: Empty command");
        return;
    }

    let executable = parts[0];
    let args: Vec<&str> = parts[1..].to_vec();

    let output = Command::new(executable)
        .args(&args)
        .output()
        .expect("Failed to execute command");

    if !output.stdout.is_empty() {
        println!("stdout: {}", String::from_utf8_lossy(&output.stdout));
    }

    if !output.stderr.is_empty() {
        eprintln!("stderr: {}", String::from_utf8_lossy(&output.stderr));
    }

    println!("exit_status: {}", output.status);
}

/// Runs a shell command and returns its output as a Result.
///
/// This variant provides more control over handling the output compared to
/// `run_command`. You can choose to handle the output yourself.
///
/// # Arguments
/// * `command` - The command to run (e.g., "cargo check" or "ls -a")
///
/// # Returns
/// * `Ok(String)` - The stdout output if the command was successful
/// * `Err(String)` - The stderr output if the command failed
pub fn run_command_with_result(command: String) -> Result<String, String> {
    // Split the command by whitespace to get the executable and arguments
    let parts: Vec<&str> = command.split_whitespace().collect();

    if parts.is_empty() {
        return Err("Empty command".to_string());
    }

    let executable = parts[0];
    let args: Vec<&str> = parts[1..].to_vec();

    // Execute the command and capture output
    let output = Command::new(executable)
        .args(&args)
        .output()
        .map_err(|e| format!("Failed to execute command: {}", e))?;

    // Return stdout if successful, or stderr if command failed
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run_command_with_result_empty_string() {
        // Test that an empty command string returns an error
        let result = run_command_with_result("".to_string());
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Empty command");
    }

    #[test]
    fn test_run_command_with_result_simple_command() {
        // Test that a simple command like "ls" returns Ok
        let result = run_command_with_result("ls".to_string());
        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn test_run_command_with_result_ls_a() {
        // Test that "ls -a" returns Ok
        let result = run_command_with_result("ls -a".to_string());
        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn test_run_command_with_result_cargo_version() {
        // Test that "cargo --version" returns Ok
        let result = run_command_with_result("cargo --version".to_string());
        assert!(result.is_ok());
        let output = result.unwrap();
        assert!(output.contains("cargo"));
    }
}
