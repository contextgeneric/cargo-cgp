//! A check of a component whose provider requires a lookup that grows through two others.
//!
//! `StartShow` provides `CanStart` by requiring `CanShow<u8>`. `ShowByPrint` provides `CanShow<T>`
//! by requiring `CanPrint<T>`, and `PrintInVec` provides `CanPrint<T>` by requiring
//! `CanShow<Vec<T>>`. The tool names the first larger requirement, `CanShow<Vec<u8>>`, and its help
//! says to replace `PrintInVec`, which requires it.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E021

use cgp::prelude::*;

#[cgp_component(Starter)]
pub trait CanStart {
    fn start(&self);
}

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T);
}

#[cgp_component(Printer)]
pub trait CanPrint<T> {
    fn print(&self, value: T);
}

#[cgp_impl(new ShowByPrint)]
#[uses(CanPrint<T>)]
impl<T> Shower<T> {
    fn show(&self, value: T) {
        self.print(value);
    }
}

#[cgp_impl(new PrintInVec)]
#[uses(CanShow<Vec<T>>)]
impl<T> Printer<T> {
    fn print(&self, value: T) {
        self.show(vec![value]);
    }
}

#[cgp_impl(new StartShow)]
#[uses(CanShow<u8>)]
impl Starter {
    fn start(&self) {
        self.show(1);
    }
}

pub struct App;

delegate_components! {
    App {
        StarterComponent: StartShow,
        ShowerComponent: ShowByPrint,
        PrinterComponent: PrintInVec,
    }
}

check_components! {
    App {
        StarterComponent,
    }
}

fn main() {}
