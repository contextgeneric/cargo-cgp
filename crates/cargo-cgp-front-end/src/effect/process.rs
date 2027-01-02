//! Running other programs.

use std::ffi::{OsStr, OsString};
use std::io;
use std::process::{Command, ExitStatus};

use cgp::prelude::*;

use crate::exit::exit_code;

/// One program to run, with its arguments and the variables it gets beside the front end's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessRequest {
    /// The program, a path or a name to search `PATH` for.
    pub program: OsString,
    /// Its arguments, in order.
    pub args: Vec<OsString>,
    /// The variables to set, where a later value of one name takes the place of an earlier one.
    pub envs: Vec<(OsString, OsString)>,
}

impl ProcessRequest {
    /// A request to run `program` without arguments, in the front end's own environment.
    pub fn new(program: impl Into<OsString>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            envs: Vec::new(),
        }
    }

    /// The request with `args` after the arguments it has.
    pub fn args(mut self, args: impl IntoIterator<Item = impl Into<OsString>>) -> Self {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    /// The request with the variable `name` set to `value`.
    pub fn env(mut self, name: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.envs.push((name.into(), value.into()));
        self
    }

    /// The value the request sets the variable `name` to, or `None` when it leaves it alone.
    pub fn env_value(&self, name: &str) -> Option<&OsStr> {
        self.envs
            .iter()
            .rev()
            .find(|(set, _)| set == name)
            .map(|(_, value)| value.as_os_str())
    }
}

/// Where a program's output goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    /// To the front end's own stdout and stderr, as it is printed.
    PassThrough,
    /// Into the [`ProcessOutput`], and the program gets no stdin.
    Capture,
}

/// How a program ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessOutput {
    /// Whether it succeeded.
    pub success: bool,
    /// The exit code to report for it, as [`exit_code`] gives it.
    pub code: i32,
    /// Its status as the operating system words it, such as `exit status: 1`.
    pub status: String,
    /// What it printed, or nothing under [`OutputMode::PassThrough`].
    pub stdout: Vec<u8>,
    /// What it printed on stderr, or nothing under [`OutputMode::PassThrough`].
    pub stderr: Vec<u8>,
}

impl ProcessOutput {
    /// The output of a program that ended with `status` and printed `stdout` and `stderr`.
    pub fn ended(status: ExitStatus, stdout: Vec<u8>, stderr: Vec<u8>) -> Self {
        Self {
            success: status.success(),
            code: exit_code(status),
            status: status.to_string(),
            stdout,
            stderr,
        }
    }
}

/// Running another program.
#[cgp_component(ProcessRunner)]
pub trait CanRunProcess {
    /// Run `request` to its end. The error is the operating system's own, for a program that could
    /// not be started or waited for: one that ran and failed is an `Ok` whose output says so.
    fn run_process(&self, request: &ProcessRequest, mode: OutputMode) -> io::Result<ProcessOutput>;
}

/// Runs a program as a child process.
#[cgp_impl(new RunOsProcess)]
impl ProcessRunner {
    fn run_process(&self, request: &ProcessRequest, mode: OutputMode) -> io::Result<ProcessOutput> {
        let mut command = Command::new(&request.program);
        command.args(&request.args);
        for (name, value) in &request.envs {
            command.env(name, value);
        }
        match mode {
            OutputMode::PassThrough => {
                let status = command.status()?;
                Ok(ProcessOutput::ended(status, Vec::new(), Vec::new()))
            }
            OutputMode::Capture => {
                let output = command.output()?;
                Ok(ProcessOutput::ended(
                    output.status,
                    output.stdout,
                    output.stderr,
                ))
            }
        }
    }
}
