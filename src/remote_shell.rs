use std::process::Command;

/// Runs a shell command and prints its output.
///
/// This function splits the command string by whitespace, then executes it using
/// `std::process::Command`. The output is printed to the console.
///
/// # Arguments
/// * `command` - The command to run (e.g., "cargo check" or "ls -a")
///
/// # Example
/// ```
/// // Usage example:
/// run_command("cargo check".to_string());
/// run_command("ls -a".to_string());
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

    // Execute the command and capture output
    let output = Command::new(executable)
        .args(&args)
        .output()
        .expect("Failed to execute command");

    // Print the output if there's any
    if !output.stdout.is_empty() {
        println!("stdout: {}", String::from_utf8_lossy(&output.stdout));
    }

    if !output.stderr.is_empty() {
        eprintln!("stderr: {}", String::from_utf8_lossy(&output.stderr));
    }

    // Print the exit status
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
