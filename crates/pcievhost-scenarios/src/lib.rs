// SPDX-License-Identifier: GPL-3.0-or-later
//! The scenario programs: what `VUserMain0`/`VUserMain1` of each `verilog/test/usercode*` directory do, as `async` Rust
//! programs of the Rust pcieVhost. `program(name, node)` is what the Carcilator glue calls at `pvh_init`.

use pcievhost::exec::Port;
use std::future::Future;
use std::pin::Pin;

/// A node's program.
pub type Program = Pin<Box<dyn Future<Output = ()>>>;
/// Builds a node's program from its port.
pub type Make = Box<dyn FnOnce(Port) -> Program>;

mod smoke;

/// Every scenario name.
pub fn names() -> &'static [&'static str] {
    &["smoke"]
}

/// The program of node `node` in scenario `name`.
pub fn program(name: &str, node: u32) -> Option<Make> {
    match name {
        "smoke" => Some(Box::new(move |port| Box::pin(smoke::main(port, node)))),
        _ => None,
    }
}
