//! SigmaOS-tools-hermes — agent trace spec CLI.
//!
//! Commands:
//!   trace <spec-file> [--execute]
//!        spec lines: `thought | action [| observation]`
//!        with --execute, action `echo TEXT` produces observation TEXT
//!        and marks the step Done; `fail REASON` marks Error.
//!        Prints per-step status and trace summary.

use std::io::Write;
use std::process::ExitCode;
use tools_hermes::{AgentStep, AgentTrace, StepStatus};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let execute = args.iter().any(|a| a == "--execute");
    let files: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();
    if files.len() != 2 || files[0] != "trace" {
        eprintln!("usage: hermes trace <spec-file> [--execute]");
        return ExitCode::from(2);
    }
    let text = match std::fs::read_to_string(files[1]) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error reading {}: {e}", files[1]);
            return ExitCode::FAILURE;
        }
    };
    let mut trace = AgentTrace::default();
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split('|').map(|s| s.trim()).collect();
        if parts.len() < 2 {
            eprintln!(
                "{}:{}: need `thought | action [| observation]`",
                files[1],
                lineno + 1
            );
            return ExitCode::FAILURE;
        }
        let mut step = AgentStep::new(parts[0], parts[1]);
        if let Some(obs) = parts.get(2) {
            if !obs.is_empty() {
                step.execute(obs);
            }
        } else if execute {
            if let Some(rest) = parts[1].strip_prefix("echo ") {
                step.execute(rest);
            } else if let Some(rest) = parts[1].strip_prefix("fail ") {
                step.fail(rest);
            }
        }
        trace.push(step);
    }
    let out = std::io::stdout();
    let mut w = out.lock();
    for (i, s) in trace.steps.iter().enumerate() {
        let status = match &s.status {
            StepStatus::Pending => "pending".to_string(),
            StepStatus::Running => "running".to_string(),
            StepStatus::Done => format!("done obs={:?}", s.observation),
            StepStatus::Error(e) => format!("error {e}"),
        };
        writeln!(
            w,
            "step {}: thought={:?} action={:?} -> {}",
            i + 1,
            s.thought,
            s.action,
            status
        )
        .ok();
    }
    writeln!(
        w,
        "steps={} done={} errors={}",
        trace.steps.len(),
        trace.done_count(),
        trace.has_errors()
    )
    .ok();
    ExitCode::SUCCESS
}
