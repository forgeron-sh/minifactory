//! The agent of the stages as a program: the command in `MINIFACTORY_BENCH_AGENT` is run
//! once per stage as `<program> <stage> <BEN-ID> [<option>]`, with the bench as JSON on its
//! standard input, and answers with the stage's result as JSON on its standard output. The
//! try runs in the throwaway worktree. A Claude session under the skill of the `bench`
//! agent is wrapped by such a program; so is the fake of the tests.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use minifactory_model::bench::Bench;
use serde::de::DeserializeOwned;

use super::pipeline::{Framing, Recommending, Researched, StageAgent, Tried};
use crate::failure::Failure;

pub const AGENT_VAR: &str = "MINIFACTORY_BENCH_AGENT";

const WHAT: &str = "the bench agent failed";

pub struct External {
    program: String,
}

impl External {
    pub fn from_env() -> Result<Self, Failure> {
        match std::env::var(AGENT_VAR) {
            Ok(program) if !program.trim().is_empty() => Ok(Self { program }),
            Ok(_) | Err(_) => Err(Failure::new(
                "cannot run the bench agent",
                format!("{AGENT_VAR} names no program"),
                Some(format!(
                    "set {AGENT_VAR} to the program that runs a stage of the bench, as .claude/skills/run-bench says"
                )),
            )),
        }
    }

    fn ask<T: DeserializeOwned>(
        &self,
        stage: &str,
        bench: &Bench,
        option: Option<&str>,
        dir: Option<&Path>,
    ) -> Result<T, Failure> {
        let input = serde_json::to_vec(bench)
            .map_err(|err| Failure::new(WHAT, format!("cannot write the bench: {err}"), None))?;
        let mut command = Command::new(&self.program);
        command
            .arg(stage)
            .arg(bench.id.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(option) = option {
            command.arg(option);
        }
        if let Some(dir) = dir {
            command.current_dir(dir);
        }
        let mut child = command.spawn().map_err(|err| {
            Failure::new(
                WHAT,
                format!("{} did not start: {err}", self.program),
                Some(format!("check {AGENT_VAR}")),
            )
        })?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(&input)
                .map_err(|err| Failure::new(WHAT, format!("cannot send the bench: {err}"), None))?;
        }
        let output = child
            .wait_with_output()
            .map_err(|err| Failure::new(WHAT, err, None))?;
        if !output.status.success() {
            return Err(Failure::new(
                format!("{WHAT} at the {stage} stage"),
                String::from_utf8_lossy(&output.stderr),
                None,
            ));
        }
        serde_json::from_slice(&output.stdout).map_err(|err| {
            Failure::new(
                format!("{WHAT} at the {stage} stage"),
                format!("its answer is not the stage's JSON: {err}"),
                None,
            )
        })
    }
}

impl StageAgent for External {
    fn frame(&self, bench: &Bench) -> Result<Framing, Failure> {
        self.ask("frame", bench, None, None)
    }

    fn research(&self, bench: &Bench) -> Result<Researched, Failure> {
        self.ask("research", bench, None, None)
    }

    fn try_option(&self, bench: &Bench, option: &str, worktree: &Path) -> Result<Tried, Failure> {
        self.ask("try", bench, Some(option), Some(worktree))
    }

    fn recommend(&self, bench: &Bench) -> Result<Recommending, Failure> {
        self.ask("recommend", bench, None, None)
    }
}
