//! Failures whose root-cause *sets* overlap without being equal, coalesced into one block.
//!
//! One omitted wiring entry (a single generic key covering every element type) is reached at two
//! instantiations, so it surfaces as two distinct missing-delegate root causes. Each
//! `check_components!` entry reaches one of the two, and the call of `report_both` reaches both. No
//! two of those three cause sets are equal, so a grouping by an *identical* cause set would report
//! one mistake as three blocks. The block at the call would be the worst of them: its roots are the
//! ones that the check blocks have drawn, so its own chain would be cut short against theirs, on
//! the one diagnostic at code that the programmer wrote.
//!
//! Pins the grouping by a shared cause: each of the three failures shares a cause with another, so
//! a single `[CGP-E001]` block names the affected consumers, points at all three sites (the first
//! as its caret), lists both causes, and renders the chains.
//!
//! Reproduces the [check-trait failure] class.
//!
//! [check-trait failure]:
//! https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E113

use core::fmt::Display;

use cgp::prelude::*;

#[cgp_component(Encoder)]
pub trait CanEncode<Value> {
    fn encode(&self, value: &Value) -> String;
}

/// Encodes any `Display` value directly.
#[cgp_impl(new EncodeDisplay)]
impl<Value: Display> Encoder<Value> {
    fn encode(&self, value: &Value) -> String {
        value.to_string()
    }
}

/// The wrapper a container encoder hands each of its elements to. One generic wiring entry covers
/// every element type at once, so omitting that entry leaves one missing key per element type the
/// wiring actually reaches.
pub struct Element<Value>(pub Value);

#[cgp_component(FirstReporter)]
pub trait CanReportFirst {
    fn report_first(&self) -> String;
}

#[cgp_impl(new ReportFirst)]
#[uses(CanEncode<Element<u32>>)]
impl FirstReporter {
    fn report_first(&self) -> String {
        self.encode(&Element(1u32))
    }
}

#[cgp_component(SecondReporter)]
pub trait CanReportSecond {
    fn report_second(&self) -> String;
}

#[cgp_impl(new ReportSecond)]
#[uses(CanEncode<Element<u64>>)]
impl SecondReporter {
    fn report_second(&self) -> String {
        self.encode(&Element(2u64))
    }
}

#[cgp_component(BothReporter)]
pub trait CanReportBoth {
    fn report_both(&self) -> String;
}

#[cgp_impl(new ReportBoth)]
#[uses(CanEncode<Element<u32>>, CanEncode<Element<u64>>)]
impl BothReporter {
    fn report_both(&self) -> String {
        self.encode(&Element(1u32)) + &self.encode(&Element(2u64))
    }
}

pub struct App;

delegate_components! {
    App {
        open EncoderComponent;

        FirstReporterComponent:
            ReportFirst,
        SecondReporterComponent:
            ReportSecond,
        BothReporterComponent:
            ReportBoth,

        // The one entry covering every element type is missing, which is the whole mistake:
        //
        //     @EncoderComponent.<Value> Element<Value>: EncodeElement,

        @EncoderComponent.[
            u32,
            u64,
        ]:
            EncodeDisplay,
    }
}

check_components! {
    App {
        FirstReporterComponent,
        SecondReporterComponent,
    }
}

pub struct Holder {
    pub app: App,
}

fn main() {
    let holder = Holder { app: App };

    let _ = holder.app.report_both();
}
