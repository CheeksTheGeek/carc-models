// SPDX-License-Identifier: GPL-3.0-or-later
//! C: pcie.c. Engine port (PORTING.md sections 5 and 6). Generated stubs by tools/gen_engine_stubs.py: replace each `todo!()` with the port; keep exported signatures.

#![allow(clippy::needless_return, clippy::collapsible_if, clippy::collapsible_else_if)]

use crate::node::Engine;
#[allow(unused_imports)]
use crate::types::*;

/// Per-node state of pcie.c that `node::Engine` does not already hold (`Engine::pcie_x`). The owning engine group adds
/// fields here instead of editing `node.rs`; `Default` must equal the C initial values.
#[derive(Clone, Debug, Default)]
pub struct PcieState {}

impl Engine {
    /// C: pcie.c:MaybeInjectLcrcError (static: the owner may reshape it)
    // SIG: pkt: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) fn maybe_inject_lcrc_error(&mut self, pkt: &mut [PktData]) {
        todo!("C: pcie.c:MaybeInjectLcrcError")
    }

    /// C: pcie.c:MaybeAddFlitFec (static: the owner may reshape it)
    // SIG: pkt: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) fn maybe_add_flit_fec(&mut self, pkt: &mut [PktData]) {
        todo!("C: pcie.c:MaybeAddFlitFec")
    }

    /// C: pcie.c:RestoreFlitErrors (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn restore_flit_errors(&mut self) {
        todo!("C: pcie.c:RestoreFlitErrors")
    }

    /// C: pcie.c:MaybeInjectFlitErrors (static: the owner may reshape it)
    // SIG: pkt: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) fn maybe_inject_flit_errors(&mut self, pkt: &mut [PktData]) {
        todo!("C: pcie.c:MaybeInjectFlitErrors")
    }

    /// C: pcie.c:WaitTxSeqWindow (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn wait_tx_seq_window(&mut self) {
        todo!("C: pcie.c:WaitTxSeqWindow")
    }

    /// C: pcie.c:MaybeInjectLengthError (static: the owner may reshape it)
    // SIG: pkt: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) fn maybe_inject_length_error(&mut self, pkt: &mut [PktData]) {
        todo!("C: pcie.c:MaybeInjectLengthError")
    }

    /// C: pcie.c:MaybeInjectEcrcError (static: the owner may reshape it)
    // SIG: pkt: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) fn maybe_inject_ecrc_error(&mut self, pkt: &mut [PktData]) {
        todo!("C: pcie.c:MaybeInjectEcrcError")
    }

    /// C: pcie.c:MaybeInjectPoison (static: the owner may reshape it)
    // SIG: pkt: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) fn maybe_inject_poison(&mut self, pkt: &mut [PktData]) {
        todo!("C: pcie.c:MaybeInjectPoison")
    }

    /// C: pcie.c:MaybeInjectNullify (static: the owner may reshape it)
    // SIG: pkt: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) fn maybe_inject_nullify(&mut self, pkt: &mut [PktData]) {
        todo!("C: pcie.c:MaybeInjectNullify")
    }

    /// C: pcie.c:SendPacket
    #[allow(unused_variables)]
    pub async fn send_packet(&mut self) {
        todo!("C: pcie.c:SendPacket")
    }

    /// C: pcie.c:FlitCarrierEmit (static: the owner may reshape it)
    // SIG: flit: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) async fn flit_carrier_emit(&mut self, flit: &[u8], queue: i32) {
        todo!("C: pcie.c:FlitCarrierEmit")
    }

    /// C: pcie.c:FlitReplayStore (static: the owner may reshape it)
    // SIG: flit: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) fn flit_replay_store(&mut self, seq: i32, flit: &[u8]) {
        todo!("C: pcie.c:FlitReplayStore")
    }

    /// C: pcie.c:FlitStreamAck
    #[allow(unused_variables)]
    pub fn flit_stream_ack(&mut self, seq: i32) {
        todo!("C: pcie.c:FlitStreamAck")
    }

    /// C: pcie.c:FlitStreamReplayFrom
    #[allow(unused_variables)]
    pub async fn flit_stream_replay_from(&mut self, last_good: i32) {
        todo!("C: pcie.c:FlitStreamReplayFrom")
    }

    /// C: pcie.c:FlitStreamSendUpdateFc
    #[allow(unused_variables)]
    pub async fn flit_stream_send_update_fc(&mut self, vc: i32, nprh: i32, prh: i32, prd: i32) {
        todo!("C: pcie.c:FlitStreamSendUpdateFc")
    }

    /// C: pcie.c:FlitStreamSendAckNak
    #[allow(unused_variables)]
    pub async fn flit_stream_send_ack_nak(&mut self, replay_cmd: i32, last_seq: i32) {
        todo!("C: pcie.c:FlitStreamSendAckNak")
    }

    /// C: pcie.c:FlitStreamFlush
    #[allow(unused_variables)]
    pub async fn flit_stream_flush(&mut self) {
        todo!("C: pcie.c:FlitStreamFlush")
    }

    /// C: pcie.c:RegisterFlitCallback
    #[allow(unused_variables)]
    pub fn register_flit_callback(&mut self, cb: Option<FlitCallback>) {
        todo!("C: pcie.c:RegisterFlitCallback")
    }

    /// C: pcie.c:FlitStreamSendTlp
    // SIG: tlp: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn flit_stream_send_tlp(&mut self, tlp: &[u8], len: i32) {
        todo!("C: pcie.c:FlitStreamSendTlp")
    }

    /// C: pcie.c:MemWrite
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn mem_write(&mut self, addr: u64, data: &[PktData], length: i32, tag: i32, rid: u32, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:MemWrite")
    }

    /// C: pcie.c:MemWriteDigest
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn mem_write_digest(&mut self, addr: u64, data: &[PktData], length: i32, tag: i32, rid: u32, digest: bool, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:MemWriteDigest")
    }

    /// C: pcie.c:MemRead
    #[allow(unused_variables)]
    pub async fn mem_read(&mut self, addr: u64, length: i32, tag: i32, rid: u32, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:MemRead")
    }

    /// C: pcie.c:MemReadDigest
    #[allow(unused_variables)]
    pub async fn mem_read_digest(&mut self, addr: u64, length: i32, tag: i32, rid: u32, digest: bool, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:MemReadDigest")
    }

    /// C: pcie.c:MemReadLockDigest
    #[allow(unused_variables)]
    pub async fn mem_read_lock_digest(&mut self, addr: u64, length: i32, tag: i32, rid: u32, lock: bool, digest: bool, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:MemReadLockDigest")
    }

    /// C: pcie.c:Completion
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn completion(&mut self, addr: u64, data: &[PktData], status: i32, fbe: i32, lbe: i32, length: i32, tag: i32, cid: u32, rid: u32, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:Completion")
    }

    /// C: pcie.c:CompletionDigest
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn completion_digest(&mut self, addr: u64, data: &[PktData], status: i32, fbe: i32, lbe: i32, length: i32, tag: i32, cid: u32, rid: u32, digest: bool, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:CompletionDigest")
    }

    /// C: pcie.c:CompletionDelay
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn completion_delay(&mut self, addr: u64, data: &[PktData], status: i32, fbe: i32, lbe: i32, length: i32, tag: i32, cid: u32, rid: u32) -> Option<PktId> {
        todo!("C: pcie.c:CompletionDelay")
    }

    /// C: pcie.c:PartCompletion
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn part_completion(&mut self, addr: u64, data: &[PktData], status: i32, fbe: i32, lbe: i32, rlength: i32, length: i32, tag: i32, cid: u32, rid: u32, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:PartCompletion")
    }

    /// C: pcie.c:PartCompletionDelay
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn part_completion_delay(&mut self, addr: u64, data: &[PktData], status: i32, fbe: i32, lbe: i32, rlength: i32, length: i32, tag: i32, cid: u32, rid: u32, digest: bool, delay: bool, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:PartCompletionDelay")
    }

    /// C: pcie.c:PartCompletionLockDelay
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn part_completion_lock_delay(&mut self, addr: u64, data: &[PktData], status: i32, fbe: i32, lbe: i32, rlength: i32, length: i32, tag: i32, cid: u32, rid: u32, lock: bool, digest: bool, delay: bool, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:PartCompletionLockDelay")
    }

    /// C: pcie.c:PartCompletionDigest
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn part_completion_digest(&mut self, addr: u64, data: &[PktData], status: i32, fbe: i32, lbe: i32, rlength: i32, length: i32, tag: i32, cid: u32, rid: u32, digest: bool, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:PartCompletionDigest")
    }

    /// C: pcie.c:IoWrite
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn io_write(&mut self, addr: u64, data: &[PktData], length: i32, tag: i32, rid: u32, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:IoWrite")
    }

    /// C: pcie.c:IoWriteDigest
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn io_write_digest(&mut self, addr: u64, data: &[PktData], length: i32, tag: i32, rid: u32, digest: bool, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:IoWriteDigest")
    }

    /// C: pcie.c:IoRead
    #[allow(unused_variables)]
    pub async fn io_read(&mut self, addr: u64, length: i32, tag: i32, rid: u32, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:IoRead")
    }

    /// C: pcie.c:IoReadDigest
    #[allow(unused_variables)]
    pub async fn io_read_digest(&mut self, addr: u64, length: i32, tag: i32, rid: u32, digest: bool, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:IoReadDigest")
    }

    /// C: pcie.c:CfgWrite
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn cfg_write(&mut self, addr: u64, data: &[PktData], length: i32, tag: i32, rid: u32, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:CfgWrite")
    }

    /// C: pcie.c:CfgWriteDigest
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn cfg_write_digest(&mut self, addr: u64, data: &[PktData], length: i32, tag: i32, rid: u32, digest: bool, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:CfgWriteDigest")
    }

    /// C: pcie.c:CfgRead
    #[allow(unused_variables)]
    pub async fn cfg_read(&mut self, addr: u64, length: i32, tag: i32, rid: u32, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:CfgRead")
    }

    /// C: pcie.c:CfgReadDigest
    #[allow(unused_variables)]
    pub async fn cfg_read_digest(&mut self, addr: u64, length: i32, tag: i32, rid: u32, digest: bool, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:CfgReadDigest")
    }

    /// C: pcie.c:Message
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn message(&mut self, code: i32, data: &[PktData], length: i32, tag: i32, rid: u32, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:Message")
    }

    /// C: pcie.c:MessageDigest
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn message_digest(&mut self, code: i32, data: &[PktData], length: i32, tag: i32, rid: u32, digest: bool, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:MessageDigest")
    }

    /// C: pcie.c:MessageVendorDigest
    // SIG: data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn message_vendor_digest(&mut self, code: i32, data: &[PktData], length: i32, tag: i32, rid: u32, vend_data: u64, digest: bool, queue: bool) -> Option<PktId> {
        todo!("C: pcie.c:MessageVendorDigest")
    }

    /// C: pcie.c:SendAck
    #[allow(unused_variables)]
    pub fn send_ack(&mut self, sequence: i32) {
        todo!("C: pcie.c:SendAck")
    }

    /// C: pcie.c:SendNak
    #[allow(unused_variables)]
    pub fn send_nak(&mut self, sequence: i32) {
        todo!("C: pcie.c:SendNak")
    }

    /// C: pcie.c:SendFC
    #[allow(unused_variables)]
    pub async fn send_fc(&mut self, type_: i32, vc: i32, hdrfc: i32, datafc: i32, queue: bool) {
        todo!("C: pcie.c:SendFC")
    }

    /// C: pcie.c:SendPM
    #[allow(unused_variables)]
    pub async fn send_pm(&mut self, type_: i32, queue: bool) {
        todo!("C: pcie.c:SendPM")
    }

    /// C: pcie.c:SendVendor
    #[allow(unused_variables)]
    pub async fn send_vendor(&mut self, queue: bool, data: i32) {
        todo!("C: pcie.c:SendVendor")
    }

    /// C: pcie.c:SendOs
    #[allow(unused_variables)]
    pub async fn send_os(&mut self, type_: i32) {
        todo!("C: pcie.c:SendOs")
    }

    /// C: pcie.c:SendTsInternal (static: the owner may reshape it)
    // SIG: eq: UNMAPPED
    // SIG: modts_sym: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) async fn send_ts_internal(&mut self, identifier: i32, lane_num: i32, link_num: i32, n_fts: i32, control: i32, gen_: i32, change_speed: i32, change_auto: i32, eq: /* C: const TsEqPayload_t *eq */ (), modts_sym: &[i32]) {
        todo!("C: pcie.c:SendTsInternal")
    }

    /// C: pcie.c:SendModTs
    // SIG: sym: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub async fn send_mod_ts(&mut self, identifier: i32, sym: &[i32]) {
        todo!("C: pcie.c:SendModTs")
    }

    /// C: pcie.c:SendTsGen
    #[allow(unused_variables)]
    pub async fn send_ts_gen(&mut self, identifier: i32, lane_num: i32, link_num: i32, n_fts: i32, control: i32, gen_: i32) {
        todo!("C: pcie.c:SendTsGen")
    }

    /// C: pcie.c:SendTsEq
    #[allow(unused_variables)]
    pub async fn send_ts_eq(&mut self, identifier: i32, lane_num: i32, link_num: i32, n_fts: i32, control: i32, gen_: i32, change_speed: i32, change_auto: i32, preset: i32, coeff_cm1: i32, coeff_c0: i32, coeff_cp1: i32, fs: i32, lf: i32, eq_phase: i32, precode: i32) {
        todo!("C: pcie.c:SendTsEq")
    }

    /// C: pcie.c:GetPrecodeRequest
    #[allow(unused_variables)]
    pub fn get_precode_request(&mut self) -> i32 {
        todo!("C: pcie.c:GetPrecodeRequest")
    }

    /// C: pcie.c:GetModTsAltProto
    #[allow(unused_variables)]
    pub fn get_mod_ts_alt_proto(&mut self) -> i32 {
        todo!("C: pcie.c:GetModTsAltProto")
    }

    /// C: pcie.c:GetModTsVendorId
    #[allow(unused_variables)]
    pub fn get_mod_ts_vendor_id(&mut self) -> u32 {
        todo!("C: pcie.c:GetModTsVendorId")
    }

    /// C: pcie.c:GetModTsApDetails
    #[allow(unused_variables)]
    pub fn get_mod_ts_ap_details(&mut self) -> u32 {
        todo!("C: pcie.c:GetModTsApDetails")
    }

    /// C: pcie.c:GetRawTsSymbols
    #[allow(unused_variables)]
    pub fn get_raw_ts_symbols(&mut self, lane: i32) -> [i32; TS_LENGTH] {
        todo!("C: pcie.c:GetRawTsSymbols")
    }

    /// C: pcie.c:SendTs
    #[allow(unused_variables)]
    pub async fn send_ts(&mut self, identifier: i32, lane_num: i32, link_num: i32, n_fts: i32, control: i32, is_gen2: bool) {
        todo!("C: pcie.c:SendTs")
    }

    /// C: pcie.c:SendIdle
    #[allow(unused_variables)]
    pub async fn send_idle(&mut self, ticks: i32) {
        todo!("C: pcie.c:SendIdle")
    }

    /// C: pcie.c:WaitForCompletionN
    #[allow(unused_variables)]
    pub async fn wait_for_completion_n(&mut self, count: u32) {
        todo!("C: pcie.c:WaitForCompletionN")
    }

    /// C: pcie.c:WaitForCompletion
    #[allow(unused_variables)]
    pub async fn wait_for_completion(&mut self) {
        todo!("C: pcie.c:WaitForCompletion")
    }

    /// C: pcie.c:InitialisePcie
    #[allow(unused_variables)]
    pub fn initialise_pcie(&mut self, cb_func: Option<PktCallback>) {
        todo!("C: pcie.c:InitialisePcie")
    }

    /// C: pcie.c:RegisterOsCallback
    #[allow(unused_variables)]
    pub fn register_os_callback(&mut self, cb_func: Option<OsCallback>) {
        todo!("C: pcie.c:RegisterOsCallback")
    }

    /// C: pcie.c:ResetEventCount
    #[allow(unused_variables)]
    pub fn reset_event_count(&mut self, type_: i32) -> i32 {
        todo!("C: pcie.c:ResetEventCount")
    }

    /// C: pcie.c:ReadEventCount
    // SIG: ts_data: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub fn read_event_count(&mut self, type_: i32, ts_data: &mut [u32]) -> i32 {
        todo!("C: pcie.c:ReadEventCount")
    }

    /// C: pcie.c:GetTS
    #[allow(unused_variables)]
    pub fn get_ts(&mut self, lane: i32) -> Ts {
        todo!("C: pcie.c:GetTS")
    }

    /// C: pcie.c:GetLinkStatus2
    #[allow(unused_variables)]
    pub fn get_link_status2(&mut self) -> u16 {
        todo!("C: pcie.c:GetLinkStatus2")
    }

    /// C: pcie.c:ResetRetimerLatch
    #[allow(unused_variables)]
    pub fn reset_retimer_latch(&mut self) {
        todo!("C: pcie.c:ResetRetimerLatch")
    }

    /// C: pcie.c:GetCycleCount
    #[allow(unused_variables)]
    pub fn get_cycle_count(&mut self) -> u32 {
        todo!("C: pcie.c:GetCycleCount")
    }

    /// C: pcie.c:InitFc
    #[allow(unused_variables)]
    pub async fn init_fc(&mut self) {
        todo!("C: pcie.c:InitFc")
    }

    /// C: pcie.c:GetSiModeEnable
    #[allow(unused_variables)]
    pub fn get_si_mode_enable(&mut self) -> i32 {
        todo!("C: pcie.c:GetSiModeEnable")
    }

    /// C: pcie.c:ConfigurePcie
    #[allow(unused_variables)]
    pub fn configure_pcie(&mut self, type_: i32, value: i32) {
        todo!("C: pcie.c:ConfigurePcie")
    }

    /// C: pcie.c:PcieRand
    #[allow(unused_variables)]
    pub fn pcie_rand(&mut self) -> u32 {
        todo!("C: pcie.c:PcieRand")
    }

    /// C: pcie.c:PcieSeed
    #[allow(unused_variables)]
    pub fn pcie_seed(&mut self, seed: u32) {
        todo!("C: pcie.c:PcieSeed")
    }

    /// C: pcie.c:SetTxDisabled
    #[allow(unused_variables)]
    pub fn set_tx_disabled(&mut self) {
        todo!("C: pcie.c:SetTxDisabled")
    }

    /// C: pcie.c:SetTxEnabled
    #[allow(unused_variables)]
    pub fn set_tx_enabled(&mut self) {
        todo!("C: pcie.c:SetTxEnabled")
    }

    /// C: pcie.c:getPcieVersionString
    #[allow(unused_variables)]
    pub fn get_pcie_version_string(&mut self, sbuf: &mut String, bufsize: i32) {
        todo!("C: pcie.c:getPcieVersionString")
    }

    /// C: pcie.c:SelectGen1Clock
    #[allow(unused_variables)]
    pub fn select_gen1_clock(&mut self) {
        todo!("C: pcie.c:SelectGen1Clock")
    }

    /// C: pcie.c:SelectGen2Clock
    #[allow(unused_variables)]
    pub fn select_gen2_clock(&mut self) {
        todo!("C: pcie.c:SelectGen2Clock")
    }

    /// C: pcie.c:SelectGen3Clock
    #[allow(unused_variables)]
    pub fn select_gen3_clock(&mut self) {
        todo!("C: pcie.c:SelectGen3Clock")
    }

    /// C: pcie.c:SelectGen4Clock
    #[allow(unused_variables)]
    pub fn select_gen4_clock(&mut self) {
        todo!("C: pcie.c:SelectGen4Clock")
    }

    /// C: pcie.c:SelectGen5Clock
    #[allow(unused_variables)]
    pub fn select_gen5_clock(&mut self) {
        todo!("C: pcie.c:SelectGen5Clock")
    }
}
