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
pub mod common;
mod usercode;
pub mod model;
mod model_si;

/// Every scenario name.
pub fn names() -> &'static [&'static str] {
    &["smoke", "usercode"]
}

/// Node 0 runs `host` (`VUserMain0`), node 1 `endpoint` (`VUserMain1`).
fn two<H, E, HF, EF>(node: u32, host: H, endpoint: E) -> Make
where
    H: FnOnce(Port, u32) -> HF + 'static,
    E: FnOnce(Port, u32) -> EF + 'static,
    HF: Future<Output = ()> + 'static,
    EF: Future<Output = ()> + 'static,
{
    if node == 0 {
        Box::new(move |port| Box::pin(host(port, node)))
    } else {
        Box::new(move |port| Box::pin(endpoint(port, node)))
    }
}

/// The program of node `node` in scenario `name`.
pub fn program(name: &str, node: u32) -> Option<Make> {
    match name {
        "smoke" => Some(Box::new(move |port| Box::pin(smoke::main(port, node)))),
        "usercode" => Some(two(node, usercode::host, usercode::endpoint)),
        _ => None,
    }
}
