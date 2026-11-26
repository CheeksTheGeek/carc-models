// SPDX-License-Identifier: GPL-3.0-or-later
//! C: mem.c. Engine port (PORTING.md sections 5 and 6). Generated stubs by tools/gen_engine_stubs.py: replace each `todo!()` with the port; keep exported signatures.

#![allow(clippy::needless_return, clippy::collapsible_if, clippy::collapsible_else_if)]

use crate::node::Engine;
#[allow(unused_imports)]
use crate::types::*;

/// mem.c per-node state (`PrimaryTable[node]` and what hangs off it). Group E3 fills in the fields.
#[derive(Clone, Debug, Default)]
pub struct MemState {}

impl Engine {
    /// C: mem.c:InitialiseMem
    #[allow(unused_variables)]
    pub fn initialise_mem(&mut self) {
        todo!("C: mem.c:InitialiseMem")
    }

    /// C: mem.c:InitialisePrimaryTable (static: the owner may reshape it)
    // SIG: table: UNMAPPED
    #[allow(unused_variables)]
    pub(crate) fn initialise_primary_table(&mut self, table: /* C: const pPrimaryTbl_t table */ ()) {
        todo!("C: mem.c:InitialisePrimaryTable")
    }

    /// C: mem.c:InitialiseTable (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn initialise_table(&mut self, table: &mut Vec<String>) {
        todo!("C: mem.c:InitialiseTable")
    }

    /// C: mem.c:bitrev (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn bitrev(&mut self, data: u32, bits: i32) -> u32 {
        todo!("C: mem.c:bitrev")
    }

    /// C: mem.c:GenHash12 (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn gen_hash12(&mut self, addr: u64) -> u32 {
        todo!("C: mem.c:GenHash12")
    }

    /// C: mem.c:WriteRamByteBlock
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn write_ram_byte_block(&mut self, addr: u64, data: &[PktData], fbe: i32, lbe: i32, length: i32) {
        todo!("C: mem.c:WriteRamByteBlock")
    }

    /// C: mem.c:ReadRamByteBlock
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn read_ram_byte_block(&mut self, addr: u64, data: &mut [PktData], length: i32) -> i32 {
        todo!("C: mem.c:ReadRamByteBlock")
    }

    /// C: mem.c:WriteRamByte
    #[allow(unused_variables)]
    pub fn write_ram_byte(&mut self, inaddr: u64, data: u32) {
        todo!("C: mem.c:WriteRamByte")
    }

    /// C: mem.c:WriteRamHWord
    #[allow(unused_variables)]
    pub fn write_ram_h_word(&mut self, addr: u64, data: u32, le: i32) {
        todo!("C: mem.c:WriteRamHWord")
    }

    /// C: mem.c:WriteRamWord
    #[allow(unused_variables)]
    pub fn write_ram_word(&mut self, addr: u64, data: u32, le: i32) {
        todo!("C: mem.c:WriteRamWord")
    }

    /// C: mem.c:WriteRamDWord
    #[allow(unused_variables)]
    pub fn write_ram_d_word(&mut self, addr: u64, data: u64, le: i32) {
        todo!("C: mem.c:WriteRamDWord")
    }

    /// C: mem.c:ReadRamByte
    #[allow(unused_variables)]
    pub fn read_ram_byte(&mut self, addr: u64) -> u32 {
        todo!("C: mem.c:ReadRamByte")
    }

    /// C: mem.c:ReadRamHWord
    #[allow(unused_variables)]
    pub fn read_ram_h_word(&mut self, addr: u64, le: i32) -> u32 {
        todo!("C: mem.c:ReadRamHWord")
    }

    /// C: mem.c:ReadRamWord
    #[allow(unused_variables)]
    pub fn read_ram_word(&mut self, addr: u64, le: i32) -> u32 {
        todo!("C: mem.c:ReadRamWord")
    }

    /// C: mem.c:ReadRamDWord
    #[allow(unused_variables)]
    pub fn read_ram_d_word(&mut self, addr: u64, le: i32) -> u64 {
        todo!("C: mem.c:ReadRamDWord")
    }

    /// C: mem.c:WriteConfigSpace
    #[allow(unused_variables)]
    pub fn write_config_space(&mut self, addr: u32, data: u32) {
        todo!("C: mem.c:WriteConfigSpace")
    }

    /// C: mem.c:WriteConfigSpaceBuf
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn write_config_space_buf(&mut self, addr: u32, data: &[PktData], fbe: i32, lbe: i32, length: i32, use_mask: bool) {
        todo!("C: mem.c:WriteConfigSpaceBuf")
    }

    /// C: mem.c:ReadConfigSpace
    #[allow(unused_variables)]
    pub fn read_config_space(&mut self, addr: u32) -> u32 {
        todo!("C: mem.c:ReadConfigSpace")
    }

    /// C: mem.c:ReadConfigSpaceBuf
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn read_config_space_buf(&mut self, addr: u32, data: &mut [PktData], len: i32) {
        todo!("C: mem.c:ReadConfigSpaceBuf")
    }

    /// C: mem.c:ReadConfigSpaceBufChk
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn read_config_space_buf_chk(&mut self, addr: u32, data: &mut [PktData], len: i32, check: bool) -> bool {
        todo!("C: mem.c:ReadConfigSpaceBufChk")
    }

    /// C: mem.c:WriteConfigSpaceMask
    #[allow(unused_variables)]
    pub fn write_config_space_mask(&mut self, addr: u32, data: u32) {
        todo!("C: mem.c:WriteConfigSpaceMask")
    }

    /// C: mem.c:WriteConfigSpaceMaskBuf
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn write_config_space_mask_buf(&mut self, addr: u32, data: &[PktData], length: i32) {
        todo!("C: mem.c:WriteConfigSpaceMaskBuf")
    }

    /// C: mem.c:ReadConfigSpaceMask
    #[allow(unused_variables)]
    pub fn read_config_space_mask(&mut self, addr: u32) -> u32 {
        todo!("C: mem.c:ReadConfigSpaceMask")
    }

    /// C: mem.c:ReadConfigSpaceMaskBuf
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn read_config_space_mask_buf(&mut self, addr: u32, data: &mut [PktData], len: i32) {
        todo!("C: mem.c:ReadConfigSpaceMaskBuf")
    }

    /// C: mem.c:ReadConfigSpaceMaskBufChk
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn read_config_space_mask_buf_chk(&mut self, addr: u32, data: &mut [PktData], len: i32, check: bool) -> bool {
        todo!("C: mem.c:ReadConfigSpaceMaskBufChk")
    }
}
