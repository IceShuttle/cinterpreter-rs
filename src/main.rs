use rustyline::DefaultEditor;
use rustyline::error::ReadlineError;
use std::fs::File;
use std::io::{self, Write};
use std::process::{Command, Stdio};

fn compile(code: &str) -> bool {
    let mut file = File::create("cint.c").expect("Failed to create file");
    file.write_all(code.as_bytes()).ok();

    let output = Command::new("gcc")
        .args(["cint.c", "-o", "cint.out"])
        .output(); // .output() waits for completion

    match output {
        Ok(out) => out.status.success(),
        Err(_) => false,
    }
}

fn main() {
    let mut rl = DefaultEditor::new().expect("Failed to init editor");
    // We add \n after the semicolon line to ensure C's parser is happy
    let mut bp = String::from("#include<stdio.h>\nint main(){\nsetbuf(stdout, NULL);\n");
    let mut code_lines: Vec<String> = Vec::new();
    let mut recorded_inputs = String::new();
    let mut last_output_len = 0;
    let mut bc:i32 = 0;
    let mut closure_start: i32 = -1;

    loop {
        let prompt = match bc > 0 {
            true => "",
            false => ">>>",
        };
        match rl.readline(prompt) {
            Ok(line) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let _ = rl.add_history_entry(trimmed);

                if trimmed.starts_with('#') {
                    bp = format!("{}\n{}", trimmed, bp);
                } else {
                    // Logic to add semicolons like the Python version
                    let mut formatted = trimmed.to_string();
                    if !trimmed.ends_with(';') && !trimmed.ends_with('{') && !trimmed.ends_with('}')
                    {
                        formatted.push(';');
                    }
                    code_lines.push(formatted);
                }

                // Block tracking
                if trimmed.contains('{') {
                    if bc == 0 {
                        closure_start = (code_lines.len() as i32) - 1;
                    }
                    bc += trimmed.matches('{').count() as i32;
                }
                if trimmed.contains('}') {
                    bc -= trimmed.matches('}').count() as i32;
                }

                let final_code = format!("{}\n{}\nreturn 0;}}", bp, code_lines.join("\n"));

                if bc > 0 {
                    continue;
                }

                if !compile(&final_code) {
                    println!("! Compilation Error");
                    if closure_start >= 0 {
                        code_lines.truncate(closure_start as usize);
                    } else {
                        code_lines.pop();
                    }
                    bc = 0;
                    continue;
                }

                // START PROCESS
                let mut child = Command::new("./cint.out")
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .expect("Failed to spawn");

                // FEED INPUT (The "Tape")
                if let Some(mut stdin) = child.stdin.take() {
                    stdin.write_all(recorded_inputs.as_bytes()).ok();
                }

                // CAPTURE OUTPUT (Equivalent to Python's output, _ = p.communicate())
                let output = child.wait_with_output().expect("Failed to wait");
                let stdout_str = String::from_utf8_lossy(&output.stdout).to_string();

                // DIFF PRINTING
                if stdout_str.len() > last_output_len {
                    println!("{}", &stdout_str[last_output_len..]);
                    io::stdout().flush().ok();
                    last_output_len = stdout_str.len();
                }

                // HANDLE INPUT REQUESTS
                if trimmed.contains("scanf") || trimmed.contains("get") {
                    let mut user_in = String::new();
                    if io::stdin().read_line(&mut user_in).is_ok() {
                        recorded_inputs.push_str(&user_in);
                    }
                }
            }
            Err(ReadlineError::Eof) => break,
            Err(_) => continue,
        }
    }
}
