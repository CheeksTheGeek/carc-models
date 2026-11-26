// SPDX-License-Identifier: GPL-3.0-or-later
//! C: displink.c. Engine port (PORTING.md sections 5 and 6). Generated stubs by tools/gen_engine_stubs.py: replace each `todo!()` with the port; keep exported signatures.

#![allow(clippy::needless_return, clippy::collapsible_if, clippy::collapsible_else_if)]

use crate::node::Engine;
#[allow(unused_imports)]
use crate::types::*;

/// Per-node state of displink.c that `node::Engine` does not already hold (`Engine::displink_x`). The owning engine group adds
/// fields here instead of editing `node.rs`; `Default` must equal the C initial values.
#[derive(Clone, Debug, Default)]
pub struct DispState {}

impl Engine {
    /// C: displink.c:IsDispEnabled (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn is_disp_enabled(&mut self, rx: i32, flags: i32) -> bool {
        todo!("C: displink.c:IsDispEnabled")
    }

    /// C: displink.c:ConfigDispFormat
    #[allow(unused_variables)]
    pub fn config_disp_format(&mut self, enable: bool) {
        todo!("C: displink.c:ConfigDispFormat")
    }

    /// C: displink.c:ContDisp
    #[allow(unused_variables)]
    pub fn cont_disp(&mut self) {
        todo!("C: displink.c:ContDisp")
    }

    /// C: displink.c:CheckContDisp
    #[allow(unused_variables)]
    pub fn check_cont_disp(&mut self) {
        todo!("C: displink.c:CheckContDisp")
    }

    /// C: displink.c:DispTc (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn disp_tc(&mut self, prefixstr: &str, offstr: &str, tl_type: u32, tl_tc: u32, tl_td: u32, tl_ep: u32, tl_attr: u32, tl_length: u32) {
        todo!("C: displink.c:DispTc")
    }

    /// C: displink.c:DispPayload (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn disp_payload(&mut self, prefixstr: &str, tloffstr: &str, pkt: PktId, data_offset: u32, tl_length: u32) {
        todo!("C: displink.c:DispPayload")
    }

    /// C: displink.c:DispTlpCrc (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn disp_tlp_crc(&mut self, prefixstr: &str, tloffstr: &str, dlloffstr: &str, tl_td: u32, pkt: PktId) {
        todo!("C: displink.c:DispTlpCrc")
    }

    /// C: displink.c:DispRaw
    // SIG: linkin: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn disp_raw(&mut self, linkin: &[PktData], rx: i32) {
        todo!("C: displink.c:DispRaw")
    }

    /// C: displink.c:DispOS
    #[allow(unused_variables)]
    pub fn disp_os(&mut self, type_: i32, ts_data: Option<&Ts>, lane: i32, rx: bool) {
        todo!("C: displink.c:DispOS")
    }

    /// C: displink.c:DispDll
    #[allow(unused_variables)]
    pub fn disp_dll(&mut self, pkt: PktId, rx: bool) {
        todo!("C: displink.c:DispDll")
    }

    /// C: displink.c:DispTl
    #[allow(unused_variables)]
    pub fn disp_tl(&mut self, pkt: PktId, rx: bool) {
        todo!("C: displink.c:DispTl")
    }

    /// C: displink.c:DispTlGen3
    #[allow(unused_variables)]
    pub fn disp_tl_gen3(&mut self, pkt: PktId, rx: bool) {
        todo!("C: displink.c:DispTlGen3")
    }

    /// C: displink.c:DispDllGen3
    #[allow(unused_variables)]
    pub fn disp_dll_gen3(&mut self, pkt: PktId, rx: bool) {
        todo!("C: displink.c:DispDllGen3")
    }

    /// C: displink.c:DispOSGen3
    #[allow(unused_variables)]
    pub fn disp_os_gen3(&mut self, type_: i32, ts_data: Option<&Ts>, lane: i32, rx: bool) {
        todo!("C: displink.c:DispOSGen3")
    }
}
