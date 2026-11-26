// SPDX-License-Identifier: GPL-3.0-or-later
//! C: pcie_utils.c. Engine port (PORTING.md sections 5 and 6). Generated stubs by tools/gen_engine_stubs.py: replace each `todo!()` with the port; keep exported signatures.

#![allow(clippy::needless_return, clippy::collapsible_if, clippy::collapsible_else_if)]

use crate::node::Engine;
#[allow(unused_imports)]
use crate::types::*;

/// Per-node state of pcie_utils.c that `node::Engine` does not already hold (`Engine::utils_x`). The owning engine group adds
/// fields here instead of editing `node.rs`; `Default` must equal the C initial values.
#[derive(Clone, Debug, Default)]
pub struct UtilsState {}

impl Engine {
    /// C: pcie_utils.c:CalcNewRxCredits (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn calc_new_rx_credits(&mut self, rxfc: u32, currfc: u32, maxcredits: u32, hdrcheck: i32) -> u32 {
        todo!("C: pcie_utils.c:CalcNewRxCredits")
    }

    /// C: pcie_utils.c:ProcessRxFlowControl (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn process_rx_flow_control(&mut self, intype: i32, payload_length: i32) {
        todo!("C: pcie_utils.c:ProcessRxFlowControl")
    }

    /// C: pcie_utils.c:UpdateConsumedFC (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn update_consumed_fc(&mut self) {
        todo!("C: pcie_utils.c:UpdateConsumedFC")
    }

    /// C: pcie_utils.c:CheckSkips (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn check_skips(&mut self) {
        todo!("C: pcie_utils.c:CheckSkips")
    }

    /// C: pcie_utils.c:AckNakFieldValid (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn ack_nak_field_valid(&mut self, sequence: i32) -> i32 {
        todo!("C: pcie_utils.c:AckNakFieldValid")
    }

    /// C: pcie_utils.c:AckPkt (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn ack_pkt(&mut self, sequence: i32) {
        todo!("C: pcie_utils.c:AckPkt")
    }

    /// C: pcie_utils.c:NakPkt (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn nak_pkt(&mut self, sequence: i32) {
        todo!("C: pcie_utils.c:NakPkt")
    }

    /// C: pcie_utils.c:CheckDelayQueue (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn check_delay_queue(&mut self) {
        todo!("C: pcie_utils.c:CheckDelayQueue")
    }

    /// C: pcie_utils.c:checkBars (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn check_bars(&mut self, addr: u64, bytelen: u32) -> bool {
        todo!("C: pcie_utils.c:checkBars")
    }

    /// C: pcie_utils.c:PcieSendErrMsg
    #[allow(unused_variables)]
    pub fn pcie_send_err_msg(&mut self, code: i32, reason: &str) {
        todo!("C: pcie_utils.c:PcieSendErrMsg")
    }

    /// C: pcie_utils.c:FlitLcrcOk (static: the owner may reshape it)
    // SIG: pkt: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) fn flit_lcrc_ok(&mut self, pkt: &mut [PktData]) -> i32 {
        todo!("C: pcie_utils.c:FlitLcrcOk")
    }

    /// C: pcie_utils.c:StripFlitFec (static: the owner may reshape it)
    // SIG: pkt: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) fn strip_flit_fec(&mut self, pkt: &mut [PktData]) -> i32 {
        todo!("C: pcie_utils.c:StripFlitFec")
    }

    /// C: pcie_utils.c:ProcessInput (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn process_input(&mut self, pkt: PktId, edb: i32) {
        todo!("C: pcie_utils.c:ProcessInput")
    }

    /// C: pcie_utils.c:ProcessOS (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn process_os(&mut self, lane: i32, type_: i32, ts_data: Option<&Ts>, cb: Option<OsCallback>) {
        todo!("C: pcie_utils.c:ProcessOS")
    }

    /// C: pcie_utils.c:CheckFree
    #[allow(unused_variables)]
    pub fn check_free(&mut self) {
        todo!("C: pcie_utils.c:CheckFree")
    }

    /// C: pcie_utils.c:CalcNewRand
    #[allow(unused_variables)]
    pub fn calc_new_rand(&mut self, seed: u32) -> u32 {
        todo!("C: pcie_utils.c:CalcNewRand")
    }

    /// C: pcie_utils.c:PcieCompare (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn pcie_compare(&mut self) -> i32 {
        todo!("C: pcie_utils.c:PcieCompare")
    }

    /// C: pcie_utils.c:PcieSortQueue (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn pcie_sort_queue(&mut self, head_p: PktId, end: PktId) -> Option<PktId> {
        todo!("C: pcie_utils.c:PcieSortQueue")
    }

    /// C: pcie_utils.c:CalcByteCount
    #[allow(unused_variables)]
    pub fn calc_byte_count(&mut self, len: i32, fbe: i32, lbe: i32) -> i32 {
        todo!("C: pcie_utils.c:CalcByteCount")
    }

    /// C: pcie_utils.c:CalcLoAddr
    #[allow(unused_variables)]
    pub fn calc_lo_addr(&mut self, fbe: i32) -> i32 {
        todo!("C: pcie_utils.c:CalcLoAddr")
    }

    /// C: pcie_utils.c:CalcBe
    #[allow(unused_variables)]
    pub fn calc_be(&mut self, inaddr: i32, byte_len: i32) -> i32 {
        todo!("C: pcie_utils.c:CalcBe")
    }

    /// C: pcie_utils.c:CalcDllpCrc
    // SIG: dllp: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn calc_dllp_crc(&mut self, dllp: &mut [PktData]) {
        todo!("C: pcie_utils.c:CalcDllpCrc")
    }

    /// C: pcie_utils.c:CalcEcrc
    // SIG: pkt: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn calc_ecrc(&mut self, pkt: &mut [PktData]) {
        todo!("C: pcie_utils.c:CalcEcrc")
    }

    /// C: pcie_utils.c:CalcLcrc
    // SIG: pkt: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn calc_lcrc(&mut self, pkt: &mut [PktData]) {
        todo!("C: pcie_utils.c:CalcLcrc")
    }

    /// C: pcie_utils.c:CreateTlpTemplate
    #[allow(unused_variables)]
    pub fn create_tlp_template(&mut self, type_: i32, addr: u64, bytelen: i32, digest_present: i32, payload_start: &mut usize) -> Option<PktId> {
        todo!("C: pcie_utils.c:CreateTlpTemplate")
    }

    /// C: pcie_utils.c:CreateDllpTemplate
    #[allow(unused_variables)]
    pub fn create_dllp_template(&mut self, type_: i32, payload_start: &mut usize) -> Option<PktId> {
        todo!("C: pcie_utils.c:CreateDllpTemplate")
    }

    /// C: pcie_utils.c:CheckCredits
    #[allow(unused_variables)]
    pub fn check_credits(&mut self, disable_fc: i32, fc_state: u32, hdr_credits: u32, data_credits: u32, tx_hdr: u32, tx_data: u32, payload_len: i32) -> i32 {
        todo!("C: pcie_utils.c:CheckCredits")
    }

    /// C: pcie_utils.c:InitPcieState
    #[allow(unused_variables)]
    pub fn init_pcie_state(&mut self) {
        todo!("C: pcie_utils.c:InitPcieState")
    }

    /// C: pcie_utils.c:AddPktToQueue
    #[allow(unused_variables)]
    pub fn add_pkt_to_queue(&mut self, packet: PktId) {
        todo!("C: pcie_utils.c:AddPktToQueue")
    }

    /// C: pcie_utils.c:AddPktToQueueDelay
    #[allow(unused_variables)]
    pub fn add_pkt_to_queue_delay(&mut self, packet: PktId) {
        todo!("C: pcie_utils.c:AddPktToQueueDelay")
    }

    /// C: pcie_utils.c:ExtractPhyInput
    // SIG: rawlinkin: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn extract_phy_input(&mut self, rawlinkin: &[u32]) {
        todo!("C: pcie_utils.c:ExtractPhyInput")
    }

    /// C: pcie_utils.c:TxFcInitInt
    #[allow(unused_variables)]
    pub async fn tx_fc_init_int(&mut self) {
        todo!("C: pcie_utils.c:TxFcInitInt")
    }

    /// C: pcie_utils.c:RxFcInit
    #[allow(unused_variables)]
    pub fn rx_fc_init(&mut self, type_: i32, hdrval: i32, dataval: i32) {
        todo!("C: pcie_utils.c:RxFcInit")
    }

    /// C: pcie_utils.c:FcInitNoteFi2Trigger (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn fc_init_note_fi2_trigger(&mut self) {
        todo!("C: pcie_utils.c:FcInitNoteFi2Trigger")
    }
}
