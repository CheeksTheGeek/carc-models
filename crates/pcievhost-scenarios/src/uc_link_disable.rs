// SPDX-License-Identifier: GPL-3.0-or-later
//! Scenario `usercodeLinkDisable`: `verilog/test/usercodeLinkDisable/VUserMain0.cpp` (node 0) and `VUserMain1.c` (node 1). NOT YET PORTED (stub).

use pcievhost::bus::addr;
use pcievhost::exec::Port;
use pcievhost::vprint;

/// `VUserMain0`.
pub async fn host(port: Port, node: u32) {
    vprint!("scenario usercodeLinkDisable: not yet ported (node {})\n", node);
    port.stop(addr::PVH_FATAL);
}

/// `VUserMain1`.
pub async fn endpoint(port: Port, node: u32) {
    vprint!("scenario usercodeLinkDisable: not yet ported (node {})\n", node);
    port.stop(addr::PVH_FATAL);
}
