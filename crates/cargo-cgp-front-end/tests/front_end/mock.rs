//! A front end that answers every effect from its own fields, so a test runs a whole subcommand
//! without a toolchain, a network, or a terminal. The one real effect is the private directory of
//! an expansion, which it creates under a parent of its own in the system temp directory.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::{MAIN_SEPARATOR, Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, process};

use cargo_cgp_front_end::{
    CanDispatch as _, CanFetchIndex, CanFindFile, CanLocateSelf, CanReadEnv, CanReportError as _,
    CanRunProcess, CanStoreExpansion, CanTellUser, ErrorReporterComponent, ExpansionDir,
    OutputMode, PINNED_TOOLCHAIN, ProcessOutput, ProcessRequest, ReportAnyhowChain,
};
use cargo_cgp_handshake::{DriverVersion, version_record};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

/// The version of the front end under test, which every crate of the tool shares.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Where the healthy machine has the front end.
pub const FRONT_END: &str = "/home/u/.cargo/bin/cargo-cgp";
/// Where the healthy machine has the driver, beside the front end, as a Unix system writes it.
pub const DRIVER: &str = "/home/u/.cargo/bin/cargo-cgp-driver";
/// The compiler of the pinned toolchain on the healthy machine, which also built its driver.
pub const RUSTC: &str = "rustc 1.99.0-nightly (1111111 2026-12-17)";

/// One thing that a subcommand did. The log leaves out its reads of variables, its look-ups of
/// files, and the directory that it creates for an expansion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// It ran a program.
    Ran {
        /// The program and its arguments, joined by spaces, with `/` as the separator in each path
        /// on every platform.
        line: String,
        /// The variables that the program got beside the front end's own.
        envs: BTreeMap<String, String>,
        /// Where the program's output went.
        mode: OutputMode,
    },
    /// It printed a message on stderr.
    Message(String),
    /// It printed an answer on stdout.
    Answer(String),
    /// It asked where the running executable is.
    LocatedSelf,
    /// It asked the index for this crate.
    FetchedIndex(String),
    /// It read the expansion back from this file.
    ReadExpansion(PathBuf),
}

/// The event of a program that ran with `envs`.
pub fn ran(line: &str, envs: &[(&str, &str)], mode: OutputMode) -> Event {
    Event::Ran {
        line: line.to_owned(),
        envs: envs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect(),
        mode,
    }
}

/// The event of a message on stderr.
pub fn message(text: &str) -> Event {
    Event::Message(text.to_owned())
}

/// What the operating system answers to a request to run a program.
#[derive(Debug, Clone)]
pub enum Run {
    /// The program ran to its end.
    Ends(ProcessOutput),
    /// The program did not start.
    DoesNotStart(ErrorKind, &'static str),
}

/// A program that is not installed.
pub const NOT_FOUND: Run = Run::DoesNotStart(ErrorKind::NotFound, "No such file or directory");
/// A program that the user may not run.
pub const DENIED: Run = Run::DoesNotStart(ErrorKind::PermissionDenied, "Permission denied");

/// A program that succeeds and prints `stdout`.
pub fn prints(stdout: impl Into<Vec<u8>>) -> Run {
    Run::Ends(ProcessOutput {
        success: true,
        code: 0,
        status: "exit status: 0".to_owned(),
        stdout: stdout.into(),
        stderr: Vec::new(),
    })
}

/// A program that fails with `code` and prints `stderr`.
pub fn fails(code: i32, stderr: &str) -> Run {
    Run::Ends(ProcessOutput {
        success: false,
        code,
        status: format!("exit status: {code}"),
        stdout: Vec::new(),
        stderr: stderr.as_bytes().to_vec(),
    })
}

/// The front end's question to rustup for the compiler of `toolchain`.
pub fn version_query(toolchain: &str) -> String {
    format!("rustup run {toolchain} rustc --version")
}

/// The front end's question to rustup for the sysroot of `toolchain`.
pub fn sysroot_query(toolchain: &str) -> String {
    format!("rustup run {toolchain} rustc --print sysroot")
}

/// Where the healthy machine has the driver, with the suffix that a program has on this platform.
fn driver() -> String {
    format!("{DRIVER}{}", env::consts::EXE_SUFFIX)
}

/// The front end's question to the driver for its identity.
pub fn driver_query() -> String {
    format!("{} --version", driver())
}

/// The record of a driver of `version` that the compiler `rustc` built.
pub fn driver_record(version: &str, rustc: &str) -> String {
    let version = DriverVersion {
        tool_version: version.to_owned(),
        built_against_rustc: rustc.to_owned(),
    };
    version_record(&version, PINNED_TOOLCHAIN)
}

/// A front end on a machine that its fields describe.
pub struct MockFrontEnd {
    /// The front end's own variables.
    pub envs: BTreeMap<&'static str, OsString>,
    /// Its executable, or `None` when the operating system cannot tell.
    pub exe: Option<PathBuf>,
    /// The files that exist.
    pub files: Vec<PathBuf>,
    /// The index's entry for the front end, or the message of a request that failed.
    pub index: Result<String, &'static str>,
    /// What the driver writes as the expansion.
    pub expansion: Option<String>,
    /// Whether a directory for an expansion can be created.
    pub has_temp_dir: bool,
    /// Whether stdout takes what is written to it.
    pub stdout_works: bool,
    /// The answers to the programs whose line starts with each text. The last match counts.
    programs: Vec<(String, Run)>,
    log: RefCell<Vec<Event>>,
    /// Where the directory of the last expansion was created, removed with the mock.
    expansion_parent: RefCell<Option<ExpansionParent>>,
}

/// A directory that no other mock uses, removed when dropped.
///
/// The name of an expansion's directory is free again once the run removes it. In a shared parent,
/// another test of the process could take it before a test asks whether it is gone.
struct ExpansionParent(PathBuf);

impl ExpansionParent {
    fn create() -> io::Result<Self> {
        static CREATED: AtomicU32 = AtomicU32::new(0);
        let number = CREATED.fetch_add(1, Ordering::Relaxed);
        let name = format!("cargo-cgp-mock-{}-{number}", process::id());
        let dir = env::temp_dir().join(name);
        fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }
}

impl Drop for ExpansionParent {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

delegate_components! {
    MockFrontEnd {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        ErrorReporterComponent: ReportAnyhowChain,
    }
}

check_components! {
    MockFrontEnd {
        ErrorReporterComponent,
    }
}

impl MockFrontEnd {
    /// A machine where everything works: `setup` has run, cargo's target directory is
    /// `/work/target`, and the index holds nothing newer than this front end.
    pub fn healthy() -> Self {
        let healthy = Self {
            envs: BTreeMap::new(),
            exe: Some(FRONT_END.into()),
            files: vec![driver().into()],
            index: Ok(index_of(&[VERSION])),
            expansion: Some("struct App;\n".to_owned()),
            has_temp_dir: true,
            stdout_works: true,
            programs: Vec::new(),
            log: RefCell::new(Vec::new()),
            expansion_parent: RefCell::new(None),
        };
        healthy
            .with_program(
                &version_query(PINNED_TOOLCHAIN),
                prints(format!("{RUSTC}\n")),
            )
            .with_program(&sysroot_query(PINNED_TOOLCHAIN), prints("/sysroot\n"))
            .with_program(&driver_query(), prints(driver_record(VERSION, RUSTC)))
            .with_program(
                "cargo metadata",
                prints(r#"{"target_directory":"/work/target"}"#),
            )
            .with_program("cargo check", prints(""))
            .with_program("cargo rustc", prints(""))
            .with_program("cargo install", prints(""))
            .with_program("rustup toolchain install", prints(""))
            .with_program(&format!("{FRONT_END} setup"), prints(""))
    }

    /// The machine with `run` as the answer to each program whose line starts with `line`.
    pub fn with_program(mut self, line: &str, run: Run) -> Self {
        self.programs.push((line.to_owned(), run));
        self
    }

    /// The machine with the variable `name` set to `value`.
    pub fn with_env(mut self, name: &'static str, value: impl Into<OsString>) -> Self {
        self.envs.insert(name, value.into());
        self
    }

    /// Run the subcommand line `args`, and give its exit code or the report of its error.
    pub fn dispatch_line(&self, args: &str) -> Result<i32, String> {
        let args: Vec<String> = args.split_whitespace().map(str::to_owned).collect();
        self.dispatch(&args)
            .map_err(|error| self.error_report(&error))
    }

    /// The events so far, in order.
    pub fn events(&self) -> Vec<Event> {
        self.log.borrow().clone()
    }

    /// The lines of the programs that ran, in order.
    pub fn programs(&self) -> Vec<String> {
        self.events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Ran { line, .. } => Some(line),
                _ => None,
            })
            .collect()
    }

    /// The messages that were printed on stderr, in order.
    pub fn messages(&self) -> Vec<String> {
        self.events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Message(text) => Some(text),
                _ => None,
            })
            .collect()
    }

    /// The answers that were printed on stdout, in order.
    pub fn answers(&self) -> Vec<String> {
        self.events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Answer(text) => Some(text),
                _ => None,
            })
            .collect()
    }

    fn log(&self, event: Event) {
        self.log.borrow_mut().push(event);
    }
}

/// An index entry with one line for each of `versions`.
pub fn index_of(versions: &[&str]) -> String {
    versions
        .iter()
        .map(|version| format!("{{\"vers\":\"{version}\",\"yanked\":false}}\n"))
        .collect()
}

impl CanReadEnv for MockFrontEnd {
    fn env_var(&self, name: &str) -> Option<OsString> {
        self.envs.get(name).cloned()
    }
}

impl CanLocateSelf for MockFrontEnd {
    fn current_exe(&self) -> io::Result<PathBuf> {
        self.log(Event::LocatedSelf);
        self.exe
            .clone()
            .ok_or_else(|| io::Error::other("no such process"))
    }
}

impl CanFindFile for MockFrontEnd {
    fn is_file(&self, path: &Path) -> bool {
        self.files.iter().any(|file| file == path)
    }
}

impl CanFetchIndex for MockFrontEnd {
    fn fetch_index(&self, crate_name: &str) -> Result<String, anyhow::Error> {
        self.log(Event::FetchedIndex(crate_name.to_owned()));
        self.index.clone().map_err(anyhow::Error::msg)
    }
}

impl CanStoreExpansion for MockFrontEnd {
    fn create_expansion_dir(&self) -> io::Result<ExpansionDir> {
        if self.has_temp_dir {
            let parent = ExpansionParent::create()?;
            let dir = ExpansionDir::create_in(&parent.0);
            *self.expansion_parent.borrow_mut() = Some(parent);
            dir
        } else {
            Err(io::Error::other("No space left on device"))
        }
    }

    fn read_expansion(&self, path: &Path) -> Option<String> {
        assert!(
            path.parent().is_some_and(Path::exists),
            "the directory of the expansion lasts until it is read"
        );
        self.log(Event::ReadExpansion(path.to_owned()));
        self.expansion.clone()
    }
}

impl CanTellUser for MockFrontEnd {
    fn print_message(&self, text: &str) {
        self.log(message(text));
    }

    fn print_answer(&self, text: &str) -> io::Result<()> {
        if !self.stdout_works {
            return Err(io::Error::other("No space left on device"));
        }
        self.log(Event::Answer(text.to_owned()));
        Ok(())
    }
}

impl CanRunProcess for MockFrontEnd {
    fn run_process(&self, request: &ProcessRequest, mode: OutputMode) -> io::Result<ProcessOutput> {
        let line = [&request.program]
            .into_iter()
            .chain(&request.args)
            .map(|word| word.to_string_lossy())
            .collect::<Vec<_>>()
            .join(" ")
            .replace(MAIN_SEPARATOR, "/");
        self.log(Event::Ran {
            line: line.clone(),
            envs: request
                .envs
                .iter()
                .map(|(name, value)| {
                    let text = |word: &OsString| word.to_string_lossy().into_owned();
                    (text(name), text(value))
                })
                .collect(),
            mode,
        });
        let (_, run) = self
            .programs
            .iter()
            .rev()
            .find(|(start, _)| line.starts_with(start))
            .unwrap_or_else(|| panic!("the mock has no answer to `{line}`"));
        match run {
            Run::Ends(output) => Ok(output.clone()),
            Run::DoesNotStart(kind, text) => Err(io::Error::new(*kind, *text)),
        }
    }
}
