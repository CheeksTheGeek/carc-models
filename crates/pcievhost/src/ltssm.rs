// SPDX-License-Identifier: GPL-3.0-or-later
//! C: ltssm.c. Engine port (PORTING.md sections 5 and 6). Generated stubs by tools/gen_engine_stubs.py: replace each `todo!()` with the port; keep exported signatures.

#![allow(clippy::needless_return, clippy::collapsible_if, clippy::collapsible_else_if)]

use crate::node::Engine;
#[allow(unused_imports)]
use crate::types::*;

/// Per-node state of ltssm.c that `node::Engine` does not already hold (`Engine::ltssm_x`). The owning engine group adds
/// fields here instead of editing `node.rs`; `Default` must equal the C initial values.
#[derive(Clone, Debug, Default)]
pub struct LtssmState {}

/// `ConfigLinkInit_t` (ltssm.h): `LINK_INIT_NO_CHANGE` (-1) leaves a setting as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConfigLinkInit {
    pub ltssm_linknum: i32,
    pub ltssm_n_fts: i32,
    pub ltssm_ts_ctl: i32,
    pub ltssm_detect_quiet_to: i32,
    pub ltssm_enable_tests: i32,
    pub ltssm_force_tests: i32,
    pub ltssm_poll_active_tx_count: i32,
    pub ltssm_disable_disp_state: i32,
}

/// `LINK_INIT_NO_CHANGE`.
pub const LINK_INIT_NO_CHANGE: i32 = -1;

impl Default for ConfigLinkInit {
    /// `INIT_CFG_LINK_STRUCT`: every field `LINK_INIT_NO_CHANGE`.
    fn default() -> Self {
        let n = LINK_INIT_NO_CHANGE;
        ConfigLinkInit { ltssm_linknum: n, ltssm_n_fts: n, ltssm_ts_ctl: n, ltssm_detect_quiet_to: n, ltssm_enable_tests: n, ltssm_force_tests: n, ltssm_poll_active_tx_count: n, ltssm_disable_disp_state: n }
    }
}

impl Engine {
    /// C: ltssm.c:GetGen6NegoWidth
    #[allow(unused_variables)]
    pub fn get_gen6_nego_width(&mut self) -> i32 {
        todo!("C: ltssm.c:GetGen6NegoWidth")
    }

    /// C: ltssm.c:SetGen6LaneFail
    #[allow(unused_variables)]
    pub fn set_gen6_lane_fail(&mut self, mask: i32) {
        todo!("C: ltssm.c:SetGen6LaneFail")
    }

    /// C: ltssm.c:SetGen6AltProtoAdv
    #[allow(unused_variables)]
    pub fn set_gen6_alt_proto_adv(&mut self, mask: i32) {
        todo!("C: ltssm.c:SetGen6AltProtoAdv")
    }

    /// C: ltssm.c:GetGen6AltProtoAdv
    #[allow(unused_variables)]
    pub fn get_gen6_alt_proto_adv(&mut self) -> i32 {
        todo!("C: ltssm.c:GetGen6AltProtoAdv")
    }

    /// C: ltssm.c:GetGen6AltProto
    #[allow(unused_variables)]
    pub fn get_gen6_alt_proto(&mut self) -> i32 {
        todo!("C: ltssm.c:GetGen6AltProto")
    }

    /// C: ltssm.c:GetFlitModeNegotiated
    #[allow(unused_variables)]
    pub fn get_flit_mode_negotiated(&mut self) -> i32 {
        todo!("C: ltssm.c:GetFlitModeNegotiated")
    }

    /// C: ltssm.c:LtssmWatchdog (static: the owner may reshape it)
    // SIG: count: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) fn ltssm_watchdog(&mut self, count: &mut [i32], limit: i32, substate: &str) -> i32 {
        todo!("C: ltssm.c:LtssmWatchdog")
    }

    /// C: ltssm.c:Detect (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn detect(&mut self, link_width: i32) -> i32 {
        todo!("C: ltssm.c:Detect")
    }

    /// C: ltssm.c:Polling (static: the owner may reshape it)
    // SIG: active_lanes: pointer: slice (C length implicit); a single out-value is a one-element slice
    #[allow(unused_variables)]
    pub(crate) async fn polling(&mut self, active_lanes: &mut [i32], gen_: i32) -> i32 {
        todo!("C: ltssm.c:Polling")
    }

    /// C: ltssm.c:Configuration (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn configuration(&mut self, active_lanes: i32, gen_: i32, target_state: i32) -> i32 {
        todo!("C: ltssm.c:Configuration")
    }

    /// C: ltssm.c:TxL0s (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn tx_l0s(&mut self, target_state: i32, active_lanes: i32, ticks: i32) -> i32 {
        todo!("C: ltssm.c:TxL0s")
    }

    /// C: ltssm.c:CommitDataRate (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) fn commit_data_rate(&mut self, committed_rate: i32) {
        todo!("C: ltssm.c:CommitDataRate")
    }

    /// C: ltssm.c:RecoveryEqualization (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn recovery_equalization(&mut self, committed_rate: i32) {
        todo!("C: ltssm.c:RecoveryEqualization")
    }

    /// C: ltssm.c:LtssmModTsStep (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn ltssm_mod_ts_step(&mut self, want_ts2: i32) {
        todo!("C: ltssm.c:LtssmModTsStep")
    }

    /// C: ltssm.c:Recovery (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn recovery(&mut self, gen_: i32, target_state: i32) -> i32 {
        todo!("C: ltssm.c:Recovery")
    }

    /// C: ltssm.c:Disabled (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn disabled(&mut self, gen_: i32) -> i32 {
        todo!("C: ltssm.c:Disabled")
    }

    /// C: ltssm.c:Loopback (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn loopback(&mut self, gen_: i32) -> i32 {
        todo!("C: ltssm.c:Loopback")
    }

    /// C: ltssm.c:HotReset (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn hot_reset(&mut self, hot_reset_to: i32, gen_: i32) -> i32 {
        todo!("C: ltssm.c:HotReset")
    }

    /// C: ltssm.c:SendEiosq (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn send_eiosq(&mut self) {
        todo!("C: ltssm.c:SendEiosq")
    }

    /// C: ltssm.c:L1 (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn l1(&mut self, time_in_l1_param: i32) -> i32 {
        todo!("C: ltssm.c:L1")
    }

    /// C: ltssm.c:L2 (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn l2(&mut self, time_in_l2_param: i32) -> i32 {
        todo!("C: ltssm.c:L2")
    }

    /// C: ltssm.c:LinkState (static: the owner may reshape it)
    #[allow(unused_variables)]
    pub(crate) async fn link_state(&mut self, ltssm_state: i32, target_state: i32, link_width: i32, gen_: i32) -> i32 {
        todo!("C: ltssm.c:LinkState")
    }

    /// C: ltssm.c:InitLinkGen
    #[allow(unused_variables)]
    pub async fn init_link_gen(&mut self, link_width: i32, gen_: i32) {
        todo!("C: ltssm.c:InitLinkGen")
    }

    /// C: ltssm.c:InitLink
    #[allow(unused_variables)]
    pub async fn init_link(&mut self, link_width: i32) {
        todo!("C: ltssm.c:InitLink")
    }

    /// C: ltssm.c:LtssmChangeRate
    #[allow(unused_variables)]
    pub async fn ltssm_change_rate(&mut self, gen_: i32) {
        todo!("C: ltssm.c:LtssmChangeRate")
    }

    /// C: ltssm.c:LtssmRetrain
    #[allow(unused_variables)]
    pub async fn ltssm_retrain(&mut self) {
        todo!("C: ltssm.c:LtssmRetrain")
    }

    /// C: ltssm.c:LtssmHotReset
    #[allow(unused_variables)]
    pub async fn ltssm_hot_reset(&mut self) {
        todo!("C: ltssm.c:LtssmHotReset")
    }

    /// C: ltssm.c:LtssmL1Entry
    #[allow(unused_variables)]
    pub async fn ltssm_l1_entry(&mut self) {
        todo!("C: ltssm.c:LtssmL1Entry")
    }

    /// C: ltssm.c:LtssmEnterL0s
    #[allow(unused_variables)]
    pub async fn ltssm_enter_l0s(&mut self) {
        todo!("C: ltssm.c:LtssmEnterL0s")
    }

    /// C: ltssm.c:LtssmLoopback
    #[allow(unused_variables)]
    pub async fn ltssm_loopback(&mut self) {
        todo!("C: ltssm.c:LtssmLoopback")
    }

    /// C: ltssm.c:LtssmLinkDisable
    #[allow(unused_variables)]
    pub async fn ltssm_link_disable(&mut self) {
        todo!("C: ltssm.c:LtssmLinkDisable")
    }

    /// C: ltssm.c:LtssmEnterL2
    #[allow(unused_variables)]
    pub async fn ltssm_enter_l2(&mut self) {
        todo!("C: ltssm.c:LtssmEnterL2")
    }

    /// C: ltssm.c:ConfigLinkInit
    #[allow(unused_variables)]
    pub fn config_link_init(&mut self, cfg: crate::ltssm::ConfigLinkInit) {
        todo!("C: ltssm.c:ConfigLinkInit")
    }

    /// C: ltssm.c:ConfigurePcieLtssm
    #[allow(unused_variables)]
    pub fn configure_pcie_ltssm(&mut self, type_: i32, value: i32) {
        todo!("C: ltssm.c:ConfigurePcieLtssm")
    }
}
