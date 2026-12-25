//! Tests for writing the front-end's answers to stdout, whose reader may have closed the pipe.

use std::io::{self, Write};

use cargo_cgp_front_end::stdout::write_output;

/// A writer whose every write fails with `kind`, as stdout does once its reader is gone.
struct FailingWriter(io::ErrorKind);

impl Write for FailingWriter {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(self.0.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Property: `write_output` fails exactly when the write fails for a reason other than a closed
/// pipe. Regression: `cargo cgp expand | head` on a long expansion ended with a broken-pipe error.
#[test]
fn only_a_closed_pipe_is_not_a_write_failure() {
    let mut written = Vec::new();
    write_output(&mut written, "text").expect("a working writer");
    assert_eq!(written, b"text");

    write_output(&mut FailingWriter(io::ErrorKind::BrokenPipe), "text")
        .expect("a closed pipe is not a failure");
    let error = write_output(&mut FailingWriter(io::ErrorKind::StorageFull), "text")
        .expect_err("a full disk is a failure");
    assert_eq!(error.kind(), io::ErrorKind::StorageFull);
}
