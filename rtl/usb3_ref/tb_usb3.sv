// Copyright (c) 2026 Chaitanya Sharma. All rights reserved. Proprietary and confidential.
//
// E2E-USB3 testbench: the PIPE PHY + USB 3 host (usb3_pipe_host, a Carcilator foreign module of crates/usb3-pipe-carc) <-> the RTL device controller behind PIPE
// (usb3_dev_pipe.sv). The host enumerates the device and runs bulk loopback traffic and U1 / U2 entry and exit; the USB 3 link / protocol checker watches the line, the
// PIPE checker the PIPE pins.
//   +FAULT=n         RTL fault (see usb3_dev_pipe.sv): 1 bad CRC-16 header, 2 extra LCRD, 3 skipped header sequence number, 4 short U1 exit LFPS answer, 5 wrong TS2,
//                    6..10 device-initiated power management faults (LGO_U3, no U1 residency, short U3 wakeup, FUNCTION_WAKE not enabled, LGO with unacknowledged packet),
//                    11..13 inband reset faults (device keeps its address after a Hot Reset, Hot Reset with only four Reset TS2, Warm Reset detected too late),
//                    14 LGO_U2 although only U1_ENABLE was set, 15..19 isochronous / stream faults (wrong PING_RESPONSE endpoint, iso seq, iso LPF, stream ID 0, data in Idle),
//                    20..77 the later faults of the Gen 2, dual-lane, loopback, compliance, polarity, block header and power management timer runs: see the header of usb3_dev_pipe.sv
//   +FAULTD=n        the same for the RTL devices behind the hubs (HUBR, DEV2); +HUBF=k the hub (0-based) that gets +FAULT (default 0); HUBR hubs in series, NDP ports each, HUBUX the link PM program (README 7.47)
//   +USB3_SIZES=a,b  bulk loopback sizes   +USB3_SEED=n   +USB3_QUIET   +USB3_NOUX   +USB3_SETTLE=n
// Output: "USB3 E2E PASS" or "USB3 E2E FAIL ..." (printed by the foreign module, which then calls $finish), "USB3 RULES" (the set of violated rule IDs), and a watchdog
// failure if nothing ends the run.
//
// README 7.49 (Gen 2 hubs): with HUBG2 = 1 the clock is a fast common one whose rising edges are the union of the 5 GT/s symbol grid (2000 ps) and the 10 GT/s grid (825 ps); every link has its own
// enable (cen_h for the host link, cen_l[i] for link i: the grid of the rate the link runs at), the same signal drives the RTL port and the PHY model of that link, so a port advances only on the edges
// of its own grid. Without HUBG2 the clock is the one PCLK of the host link (2000 ps, 825 ps at 10 GT/s) and every enable is 1.
`timescale 1ps/1ps

module tb;
  parameter integer TSEQ_SETS = 65536;     // TSEQ ordered sets in Polling.RxEQ (specification: 65536)
  parameter integer QUIET     = 6000000;   // Rx.Detect.Quiet in PCLK cycles (specification: 12 ms)
  parameter integer UX        = 1;         // run the U1 / U2 phase
  parameter integer PM        = 0;         // host program of the device-initiated power management scenario (1), without enabling remote wake (2)
  parameter integer DEV_PM_IDLE = 0;       // RTL: device-initiated U1 / U2 entry after this many idle cycles
  parameter integer DEV_PM_UX = 1;
  parameter integer ECHO_DELAY = 0;
  parameter integer DEV_WAKE  = 0;
  parameter integer U3_WAKE   = 0;
  parameter integer WARM      = 0;         // host: Warm Reset LFPS length in cycles (0: not used; specification 100 ms = 50,000,000)
  parameter integer ISO       = 0;         // host program: bulk IN streams and isochronous IN service intervals
  parameter integer WARM_DET  = 0;         // RTL: Warm Reset detection time in cycles
  parameter integer NEG       = 0;         // SuperSpeedPlus negotiation: host (HCAP2) and RTL (CAP2) run SCD1 / SCD2 / LBPM in Polling and train at the matched rate
  parameter integer HCAP2     = 1;         // host: Gen 2x1 capable
  parameter integer CAP2      = 1;         // RTL: Gen 2x1 capable
  parameter integer HX2       = 0;         // host: dual-lane capable (with HCAP2 0 Gen 1x2)
  parameter integer X2        = 0;         // RTL: dual-lane capable (with CAP2 0 Gen 1x2)
  parameter integer FB        = 0;         // PHY capability fallback after a failed training (Table 7-15): host model and RTL
  parameter integer LANES     = 1;         // 2: the PHY model has two lanes (PIPE Table 10-1 per-lane pins); the lane 1 pins are tied off in the RTL unless X2 is set
  parameter integer POLL_TO   = 180000000; // tPollingLFPSTimeout in PCLK cycles (360 ms; scaled in the compliance / timeout runs): host model, checker and RTL
  parameter integer ACT_TO    = 6000000;   // RTL: tPollingActiveTimeout / tPollingConfigurationTimeout in PCLK cycles (12 ms)
  parameter integer NOTIFY_BURST = 0;      // RTL: Device Notification header packets sent back to back after SET_CONFIGURATION (the host holds its Rx buffers with +USB3_DNHOLD)
  parameter integer HUB       = 0;         // host: a hub between the host model and the PHY, the device behind its port 1 (Gen 1 only)
  parameter integer ISO_PKTS  = 2;         // RTL: data packets per isochronous IN service interval (the host reads the same number: +USB3_ISOPKTS=n +USB3_ISOBURST=b)
  parameter integer LOOP      = 0;         // host: loopback master (Loopback bit in the Polling.Configuration TS2, BERT program); the RTL is the slave whenever it sees that bit
  parameter integer BHASSOC   = 0;        // RTL: associates BH0 and BH1 of a Gen 2x2 link (7.3.13); the host model's PIPE checker and `U3-W6` declaration know it (README 7.44)
  parameter integer HUBR      = 0;        // RTL hubs (usb3_hub.sv) in series between the host model and the PHY, the RTL device behind the downstream port 1 of the last one (README 7.43, 7.47)
  parameter integer HUBT      = 0;        // host program of the hub chapter items (README 7.48): bit 0 the U1 / U2 inactivity timers, the others as the items are added
  parameter integer HUBUX     = 0;        // host program: the hub puts the link of its port 1 to U1 / U2 (PORT_LINK_STATE) and a stream request for the sleeping port is deferred (README 7.47)
  parameter integer NDP       = 1;        // downstream ports of each hub (1..3)
  parameter integer DEV2      = 0;        // a second RTL device behind port 2 of the first hub (needs NDP >= 2)
  parameter integer HUBF      = 0;        // the hub (0-based) that gets +FAULT (the others run without)
  parameter integer HUBG2     = 0;        // README 7.49: SuperSpeedPlus hubs: the clock is the union of the 5 GT/s and the 10 GT/s grid with an enable per link; needs NEG = 1
  parameter integer DCAP      = 0;        // HUBG2: capability of the hub downstream ports, two bits per link (link h * NDP + p): 0 Gen 1x1 only, 1 Gen 2x1, 2 Gen 2x2
  parameter integer DEVCAP    = 0;        // HUBG2: the RTL devices behind the hubs, two bits each (bits 1:0 the one behind the last hub, bits 3:2 DEV2): 0 a SuperSpeed (Gen 1x1) device, 1 Gen 2x1, 2 Gen 2x2, 3 SuperSpeedPlus Gen 1x1
  parameter integer LNK2      = 0;        // HUBG2: bit i set: the PHYs of link i have two lanes
  parameter integer SINB      = 0;        // host program: multi-packet bulk IN streams (bursts, Burst End, retry, ACK(Deferred)); the RTL needs no parameter (vendor request 55h)
  parameter integer LOOPM     = 0;        // RTL: loopback master (the Loopback bit in its Polling.Configuration TS2, BERT program at Gen 1x1); the host is the slave
  parameter integer LOOP_SKP  = 0;         // RTL: Gen 1x1 loopback slave adds / removes SKP ordered sets (1 add, 2 remove, 3 alternate)
  parameter integer LDM       = 0;         // RTL: PTM, the device is the LDM Requester (LDM_MAX TS Requests LDM_GAP cycles apart)
  parameter integer LDM_GAP   = 3000;
  parameter integer LDM_MAX   = 3;
  parameter integer LOOP_LATE = 0;         // RTL: a loopback slave that stays in Polling.Idle this many cycles longer (the race the master's entry handshake covers)
  parameter integer HNEG      = -1;        // host: SuperSpeedPlus negotiation (-1: as NEG; 0 with NEG = 1: a plain SuperSpeed host, the RTL falls back to Gen 1)
  parameter longint WATCH_CYC = 400000000; // watchdog, PCLK cycles

  logic pclk = 1'b0;
  wire  phy_g2;
  // PCLK = the symbol clock of the PHY's rate: 2000 ps at 5 GT/s (500 MHz class), 825 ps at 10 GT/s (one symbol per cycle, defined here); the PHY model's phy_g2 output selects it
  // +PCLK_FIXED (fault run for U3-N7): PCLK stays at 2000 ps although the PHY runs at 10 GT/s, so the symbols leave the PHY at the wrong pitch
  logic pclk_fixed;
  initial pclk_fixed = $test$plusargs("PCLK_FIXED");

  // the time base of the hubs (ps at the edge) and the enables
  logic [63:0] tb_ps = 64'd0;
  logic        cen_g1 = 1'b1, cen_g2 = 1'b1;     // HUBG2: the edge is on the 5 GT/s grid / on the 10 GT/s grid
  localparam integer NL = 6;
  wire [NL-1:0] l_g2;                            // per link: the PHYs of the link run at 10 GT/s (outputs of the foreign module)
  wire          cen_h;
  wire [NL-1:0] cen_l;
  generate if (HUBG2 == 0) begin : g_clk
    always begin
      #((phy_g2 && !pclk_fixed) ? 412 : 1000) pclk = 1'b1;
      #((phy_g2 && !pclk_fixed) ? 413 : 1000) pclk = 1'b0;
    end
    always @(posedge pclk) tb_ps <= $time;
    assign cen_h = 1'b1;
    assign cen_l = {NL{1'b1}};
  end else begin : g_uclk
    // the union of the two symbol grids (1000 + 2000 k and 1000 + 825 k): a pulse of 5 ps on every grid point, the enables are set 10 ps before it, so the grids that coincide give one edge with both
    longint n1, n2, tn;
    initial begin
      n1 = 1000; n2 = 1000;
      forever begin
        tn = (n1 < n2) ? n1 : n2;
        #(tn - 10 - $time);
        cen_g1 = (tn == n1); cen_g2 = (tn == n2); tb_ps = tn;
        #10 pclk = 1'b1;
        #5  pclk = 1'b0;
        if (tn == n1) n1 = n1 + 2000;
        if (tn == n2) n2 = n2 + 825;
      end
    end
    assign cen_h = phy_g2 ? cen_g2 : cen_g1;
    genvar gc;
    for (gc = 0; gc < NL; gc = gc + 1) begin : g_cen
      assign cen_l[gc] = l_g2[gc] ? cen_g2 : cen_g1;
    end
  end endgenerate

  logic [6:0] fault;
  integer fv;
  initial begin
    fault = 7'd0;
    if ($value$plusargs("FAULT=%d", fv)) fault = fv[6:0];
  end

  // +FAULTD=n: an RTL fault of the devices behind the hub (+FAULT goes to the hub HUBF)
  logic [6:0] fault_d;
  integer fvd, hubf;
  initial begin
    hubf = HUBF;
    if ($value$plusargs("HUBF=%d", fvd)) hubf = fvd;
    fault_d = 7'd0;
    if ($value$plusargs("FAULTD=%d", fvd)) fault_d = fvd[6:0];
  end

  wire reset_n, tx_data_k, tx_elec_idle, tx_detect_rx, rx_termination, rx_polarity;
  wire [3:0] power_down;
  wire [7:0] tx_data;
  wire phy_status, rx_valid, rx_data_k, rx_elec_idle;
  wire [7:0] rx_data;
  wire [2:0] rx_status;
  wire [3:0] rate, tx_sync_header, rx_sync_header;
  wire tx_start_block, tx_data_valid, rx_start_block, rx_data_valid, tx_ones_zeros;
  // lane 1 (PIPE Table 10-1, per-lane signals; Rate, Reset# and TxDataValid are shared)
  wire tx_data_k1, tx_elec_idle1, tx_detect_rx1, rx_termination1, rx_polarity1;
  wire [3:0] power_down1;
  wire [7:0] tx_data1;
  wire phy_status1, rx_valid1, rx_data_k1, rx_elec_idle1;
  wire tx_start_block1, rx_start_block1, rx_data_valid1;
  wire [3:0] tx_sync_header1, rx_sync_header1;
  wire [7:0] rx_data1;
  wire [2:0] rx_status1;

  // PIPE of the hub downstream ports (d_) and of what is behind them (v_: a device or the next hub's upstream port): one entry per link, link h * NDP + p is port p (0-based) of hub h; the foreign module carries the
  // two PHYs of every link, the wire between them and the checkers (lane 0 and, for a link of LNK2, lane 1; 5 GT/s, with HUBG2 10 GT/s too)
  wire [NL-1:0]   d_reset_n, d_tx_data_k, d_tx_elec_idle, d_tx_detect_rx, d_rx_termination, d_rx_polarity, d_phy_status, d_rx_valid, d_rx_data_k, d_rx_elec_idle;
  wire [4*NL-1:0] d_power_down, d_rate;
  wire [8*NL-1:0] d_tx_data, d_rx_data;
  wire [3*NL-1:0] d_rx_status;
  wire [NL-1:0]   d_tx_start_block, d_tx_data_valid, d_tx_ones_zeros, d_rx_start_block, d_rx_data_valid;
  wire [4*NL-1:0] d_tx_sync_header, d_rx_sync_header;
  wire [NL-1:0]   d_tx_data_k1, d_tx_elec_idle1, d_tx_detect_rx1, d_rx_termination1, d_rx_polarity1, d_phy_status1, d_rx_valid1, d_rx_data_k1, d_rx_elec_idle1, d_tx_start_block1, d_rx_start_block1, d_rx_data_valid1;
  wire [4*NL-1:0] d_power_down1, d_tx_sync_header1, d_rx_sync_header1;
  wire [8*NL-1:0] d_tx_data1, d_rx_data1;
  wire [3*NL-1:0] d_rx_status1;
  wire [NL-1:0]   v_reset_n, v_tx_data_k, v_tx_elec_idle, v_tx_detect_rx, v_rx_termination, v_rx_polarity, v_phy_status, v_rx_valid, v_rx_data_k, v_rx_elec_idle;
  wire [4*NL-1:0] v_power_down, v_rate;
  wire [8*NL-1:0] v_tx_data, v_rx_data;
  wire [3*NL-1:0] v_rx_status;
  wire [NL-1:0]   v_tx_start_block, v_tx_data_valid, v_tx_ones_zeros, v_rx_start_block, v_rx_data_valid;
  wire [4*NL-1:0] v_tx_sync_header, v_rx_sync_header;
  wire [NL-1:0]   v_tx_data_k1, v_tx_elec_idle1, v_tx_detect_rx1, v_rx_termination1, v_rx_polarity1, v_phy_status1, v_rx_valid1, v_rx_data_k1, v_rx_elec_idle1, v_tx_start_block1, v_rx_start_block1, v_rx_data_valid1;
  wire [4*NL-1:0] v_power_down1, v_tx_sync_header1, v_rx_sync_header1;
  wire [8*NL-1:0] v_tx_data1, v_rx_data1;
  wire [3*NL-1:0] v_rx_status1;

  // the pins of link `i` (both PHYs, lane 0 and lane 1, the enable and the rate flag)
`define LNKPINS(i) \
  .d``i``_reset_n(d_reset_n[i]), .d``i``_power_down(d_power_down[4*i +: 4]), .d``i``_tx_data(d_tx_data[8*i +: 8]), .d``i``_tx_data_k(d_tx_data_k[i]), .d``i``_tx_elec_idle(d_tx_elec_idle[i]), .d``i``_tx_detect_rx(d_tx_detect_rx[i]), \
  .d``i``_rx_termination(d_rx_termination[i]), .d``i``_rx_polarity(d_rx_polarity[i]), .d``i``_rate(d_rate[4*i +: 4]), \
  .d``i``_tx_start_block(d_tx_start_block[i]), .d``i``_tx_sync_header(d_tx_sync_header[4*i +: 4]), .d``i``_tx_data_valid(d_tx_data_valid[i]), .d``i``_tx_ones_zeros(d_tx_ones_zeros[i]), \
  .d``i``_phy_status(d_phy_status[i]), .d``i``_rx_valid(d_rx_valid[i]), .d``i``_rx_data(d_rx_data[8*i +: 8]), .d``i``_rx_data_k(d_rx_data_k[i]), .d``i``_rx_elec_idle(d_rx_elec_idle[i]), .d``i``_rx_status(d_rx_status[3*i +: 3]), \
  .d``i``_rx_start_block(d_rx_start_block[i]), .d``i``_rx_sync_header(d_rx_sync_header[4*i +: 4]), .d``i``_rx_data_valid(d_rx_data_valid[i]), \
  .d``i``_power_down1(d_power_down1[4*i +: 4]), .d``i``_tx_data1(d_tx_data1[8*i +: 8]), .d``i``_tx_data_k1(d_tx_data_k1[i]), .d``i``_tx_elec_idle1(d_tx_elec_idle1[i]), .d``i``_tx_detect_rx1(d_tx_detect_rx1[i]), \
  .d``i``_rx_termination1(d_rx_termination1[i]), .d``i``_rx_polarity1(d_rx_polarity1[i]), .d``i``_tx_start_block1(d_tx_start_block1[i]), .d``i``_tx_sync_header1(d_tx_sync_header1[4*i +: 4]), \
  .d``i``_phy_status1(d_phy_status1[i]), .d``i``_rx_valid1(d_rx_valid1[i]), .d``i``_rx_data1(d_rx_data1[8*i +: 8]), .d``i``_rx_data_k1(d_rx_data_k1[i]), .d``i``_rx_elec_idle1(d_rx_elec_idle1[i]), .d``i``_rx_status1(d_rx_status1[3*i +: 3]), \
  .d``i``_rx_start_block1(d_rx_start_block1[i]), .d``i``_rx_sync_header1(d_rx_sync_header1[4*i +: 4]), .d``i``_rx_data_valid1(d_rx_data_valid1[i]), \
  .v``i``_reset_n(v_reset_n[i]), .v``i``_power_down(v_power_down[4*i +: 4]), .v``i``_tx_data(v_tx_data[8*i +: 8]), .v``i``_tx_data_k(v_tx_data_k[i]), .v``i``_tx_elec_idle(v_tx_elec_idle[i]), .v``i``_tx_detect_rx(v_tx_detect_rx[i]), \
  .v``i``_rx_termination(v_rx_termination[i]), .v``i``_rx_polarity(v_rx_polarity[i]), .v``i``_rate(v_rate[4*i +: 4]), \
  .v``i``_tx_start_block(v_tx_start_block[i]), .v``i``_tx_sync_header(v_tx_sync_header[4*i +: 4]), .v``i``_tx_data_valid(v_tx_data_valid[i]), .v``i``_tx_ones_zeros(v_tx_ones_zeros[i]), \
  .v``i``_phy_status(v_phy_status[i]), .v``i``_rx_valid(v_rx_valid[i]), .v``i``_rx_data(v_rx_data[8*i +: 8]), .v``i``_rx_data_k(v_rx_data_k[i]), .v``i``_rx_elec_idle(v_rx_elec_idle[i]), .v``i``_rx_status(v_rx_status[3*i +: 3]), \
  .v``i``_rx_start_block(v_rx_start_block[i]), .v``i``_rx_sync_header(v_rx_sync_header[4*i +: 4]), .v``i``_rx_data_valid(v_rx_data_valid[i]), \
  .v``i``_power_down1(v_power_down1[4*i +: 4]), .v``i``_tx_data1(v_tx_data1[8*i +: 8]), .v``i``_tx_data_k1(v_tx_data_k1[i]), .v``i``_tx_elec_idle1(v_tx_elec_idle1[i]), .v``i``_tx_detect_rx1(v_tx_detect_rx1[i]), \
  .v``i``_rx_termination1(v_rx_termination1[i]), .v``i``_rx_polarity1(v_rx_polarity1[i]), .v``i``_tx_start_block1(v_tx_start_block1[i]), .v``i``_tx_sync_header1(v_tx_sync_header1[4*i +: 4]), \
  .v``i``_phy_status1(v_phy_status1[i]), .v``i``_rx_valid1(v_rx_valid1[i]), .v``i``_rx_data1(v_rx_data1[8*i +: 8]), .v``i``_rx_data_k1(v_rx_data_k1[i]), .v``i``_rx_elec_idle1(v_rx_elec_idle1[i]), .v``i``_rx_status1(v_rx_status1[3*i +: 3]), \
  .v``i``_rx_start_block1(v_rx_start_block1[i]), .v``i``_rx_sync_header1(v_rx_sync_header1[4*i +: 4]), .v``i``_rx_data_valid1(v_rx_data_valid1[i]), \
  .l``i``_cen(cen_l[i]), .l``i``_g2(l_g2[i])

  usb3_pipe_host #(.ADDR(5), .SEED(1), .TSEQ_SETS(TSEQ_SETS), .QUIET(QUIET), .UX(UX), .PM(PM), .WARM(WARM), .ISO(ISO), .NEG((HNEG < 0) ? NEG : HNEG), .HCAP2(HCAP2), .HX2(HX2), .FB(FB), .LANES(LANES), .POLL_TO(POLL_TO), .ACT_TO(ACT_TO), .LOOP(LOOP), .LOOPM(LOOPM), .SINB(SINB), .HUBR(HUBR), .NDP(NDP), .DEV2(DEV2), .HUBUX(HUBUX), .HUBT(HUBT), .BHASSOC(BHASSOC), .HUB(HUB), .HUBG2(HUBG2), .LNK2(LNK2)) host (
    .pclk(pclk), .cen_h(cen_h), .reset_n(reset_n), .power_down(power_down), .tx_data(tx_data), .tx_data_k(tx_data_k), .tx_elec_idle(tx_elec_idle),
    .tx_detect_rx(tx_detect_rx), .rx_termination(rx_termination), .rx_polarity(rx_polarity),
    .rate(rate), .tx_start_block(tx_start_block), .tx_sync_header(tx_sync_header), .tx_data_valid(tx_data_valid), .tx_ones_zeros(tx_ones_zeros),
    .phy_status(phy_status), .rx_valid(rx_valid), .rx_data(rx_data), .rx_data_k(rx_data_k), .rx_elec_idle(rx_elec_idle), .rx_status(rx_status),
    .rx_start_block(rx_start_block), .rx_sync_header(rx_sync_header), .rx_data_valid(rx_data_valid), .phy_g2(phy_g2),
    .power_down1(power_down1), .tx_data1(tx_data1), .tx_data_k1(tx_data_k1), .tx_elec_idle1(tx_elec_idle1), .tx_detect_rx1(tx_detect_rx1),
    .rx_termination1(rx_termination1), .rx_polarity1(rx_polarity1),
    .phy_status1(phy_status1), .rx_valid1(rx_valid1), .rx_data1(rx_data1), .rx_data_k1(rx_data_k1), .rx_elec_idle1(rx_elec_idle1), .rx_status1(rx_status1),
    .tx_start_block1(tx_start_block1), .tx_sync_header1(tx_sync_header1), .rx_start_block1(rx_start_block1), .rx_sync_header1(rx_sync_header1), .rx_data_valid1(rx_data_valid1),
    `LNKPINS(0), `LNKPINS(1), `LNKPINS(2), `LNKPINS(3), `LNKPINS(4), `LNKPINS(5));

`define HUBTIE .fw_req(), .fw_hdr(), .fw_len(), .fw_df(), .fw_dl(), .fw_depth(), .fw_port(), .fw_avail(), .fw_end(), .fw_err(), .fw_data(), .fw_addr(11'd0), .fw_done(1'b0), .fi_abort(1'b0), .fi_valid(1'b0), .fi_hdr(96'd0), .fi_len(11'd0), .fi_df(1'b0), .fi_dl(1'b0), .fi_depth(3'd0), .fi_wr_en(1'b0), .fi_wr_en2(1'b0), .fi_wr_data2(8'd0), .fi_wr_addr(11'd0), .fi_wr_data(8'd0), .fi_ready(), .hub_conn(8'd0), .hub_en(8'd0), .hub_pen(8'hff), .hub_pls(32'd0), .hub_rdone(8'd0), .hub_hot(1'b0), .hub_go(3'd0), .hub_go_v(1'b0), .hub_wake(1'b0), .itp_v(1'b0), .itp_ts(27'd0), .itp_corr(14'd0), .itp_rxc(32'd0), .itp_o_v(), .itp_o_ts(), .itp_o_corr(), .itp_o_rxc(), .hub_depth_o(), .hub_go_o(), .hub_go_vo(), .rdone_o(), .pls_o(), .conn_o(), .en_o(), .hub_power(), .hub_reset(), .st_o(), .hub_full(8'd0), .fw2_v(), .fw2_hdr(), .fw2_port(), .fw2_df(), .fw2_depth(), .hub_hold(1'b0), .hub_cmd_v(1'b0), .hub_cmd(4'd0), .hub_cmd_d(8'd0), .hub_req_v(), .hub_req_port(), .hub_req_sel(), .hub_req_d(), .ev_o()

  // links with nothing behind them (no RTL on the v side): the MAC pins are tied off, the PHY of the link has no far-end termination
  function automatic integer link_pop(input integer i);
    begin
      link_pop = 0;
      if (HUBR != 0) begin
        if (i % NDP == 0 && i / NDP < HUBR) link_pop = 1;
        if (DEV2 != 0 && i == 1) link_pop = 1;
      end
    end
  endfunction
  // the v side of link i is a hub's upstream port (not the last hub's: that one has a device behind it): its lane 1 is not connected
  function automatic integer link_hubv(input integer i);
    link_hubv = (HUBR != 0 && i % NDP == 0 && i / NDP < HUBR - 1) ? 1 : 0;
  endfunction
  genvar gl;
  generate for (gl = 0; gl < NL; gl = gl + 1) begin : g_tie
    if (!link_pop(gl)) begin : g_off
      assign v_reset_n[gl] = 1'b0, v_power_down[4*gl +: 4] = 4'd2, v_tx_data[8*gl +: 8] = 8'd0, v_tx_data_k[gl] = 1'b0, v_tx_elec_idle[gl] = 1'b1, v_tx_detect_rx[gl] = 1'b0, v_rx_termination[gl] = 1'b0, v_rx_polarity[gl] = 1'b0, v_rate[4*gl +: 4] = 4'd0;
      assign v_tx_start_block[gl] = 1'b0, v_tx_sync_header[4*gl +: 4] = 4'd0, v_tx_data_valid[gl] = 1'b1, v_tx_ones_zeros[gl] = 1'b0;
    end
    if (!link_pop(gl) || link_hubv(gl)) begin : g_off1
      assign v_power_down1[4*gl +: 4] = 4'd2, v_tx_data1[8*gl +: 8] = 8'd0, v_tx_data_k1[gl] = 1'b0, v_tx_elec_idle1[gl] = 1'b1, v_tx_detect_rx1[gl] = 1'b0, v_rx_termination1[gl] = 1'b0, v_rx_polarity1[gl] = 1'b0;
      assign v_tx_start_block1[gl] = 1'b0, v_tx_sync_header1[4*gl +: 4] = 4'd0;
    end
    if (HUBR == 0 || gl >= HUBR * NDP) begin : g_dn
      assign d_reset_n[gl] = 1'b0, d_power_down[4*gl +: 4] = 4'd2, d_tx_data[8*gl +: 8] = 8'd0, d_tx_data_k[gl] = 1'b0, d_tx_elec_idle[gl] = 1'b1, d_tx_detect_rx[gl] = 1'b0, d_rx_termination[gl] = 1'b0, d_rx_polarity[gl] = 1'b0, d_rate[4*gl +: 4] = 4'd0;
      assign d_tx_start_block[gl] = 1'b0, d_tx_sync_header[4*gl +: 4] = 4'd0, d_tx_data_valid[gl] = 1'b1, d_tx_ones_zeros[gl] = 1'b0;
      assign d_power_down1[4*gl +: 4] = 4'd2, d_tx_data1[8*gl +: 8] = 8'd0, d_tx_data_k1[gl] = 1'b0, d_tx_elec_idle1[gl] = 1'b1, d_tx_detect_rx1[gl] = 1'b0, d_rx_termination1[gl] = 1'b0, d_rx_polarity1[gl] = 1'b0;
      assign d_tx_start_block1[gl] = 1'b0, d_tx_sync_header1[4*gl +: 4] = 4'd0;
    end
  end endgenerate

  // the RTL device (or the host's only device) and what is behind the hubs
  localparam integer DEVE = (HUBR > 0) ? (HUBR - 1) * NDP : 0;            // link of the device behind the last hub
  localparam integer DCE  = DEVCAP & 3;
  localparam integer DC2  = (DEVCAP >> 2) & 3;

  generate if (HUBR == 0) begin : g_dev
    usb3_dev_pipe #(.TSEQ_SETS(TSEQ_SETS), .QUIET(QUIET), .DEV_PM_IDLE(DEV_PM_IDLE), .DEV_PM_UX(DEV_PM_UX), .ECHO_DELAY(ECHO_DELAY), .DEV_WAKE(DEV_WAKE), .U3_WAKE(U3_WAKE), .WARM_DET(WARM_DET), .NEG(NEG), .CAP2(CAP2), .X2(X2), .FB(FB), .NOTIFY_BURST(NOTIFY_BURST), .ISO_PKTS(ISO_PKTS), .POLL_TO(POLL_TO), .ACT_TO(ACT_TO), .LOOP_LATE(LOOP_LATE), .LOOP_SKP(LOOP_SKP), .LOOP_M(LOOPM), .BH_ASSOC(BHASSOC), .LDM(LDM), .LDM_GAP(LDM_GAP), .LDM_MAX(LDM_MAX)) dut (
    .pclk(pclk), .cen(1'b1), .tb_ps(tb_ps), .cap_lim(1'b1), .spd_o(), .reset_n(reset_n), .power_down(power_down), .tx_data(tx_data), .tx_data_k(tx_data_k), .tx_elec_idle(tx_elec_idle),
    .tx_detect_rx(tx_detect_rx), .rx_termination(rx_termination), .rx_polarity(rx_polarity),
    .rate(rate), .tx_start_block(tx_start_block), .tx_sync_header(tx_sync_header), .tx_data_valid(tx_data_valid), .tx_ones_zeros(tx_ones_zeros),
    .phy_status(phy_status), .rx_valid(rx_valid), .rx_data(rx_data), .rx_data_k(rx_data_k), .rx_elec_idle(rx_elec_idle), .rx_status(rx_status),
    .rx_start_block(rx_start_block), .rx_sync_header(rx_sync_header), .rx_data_valid(rx_data_valid),
    .power_down1(power_down1), .tx_data1(tx_data1), .tx_data_k1(tx_data_k1), .tx_elec_idle1(tx_elec_idle1), .tx_detect_rx1(tx_detect_rx1),
    .rx_termination1(rx_termination1), .rx_polarity1(rx_polarity1),
    .phy_status1(phy_status1), .rx_valid1(rx_valid1), .rx_data1(rx_data1), .rx_data_k1(rx_data_k1), .rx_elec_idle1(rx_elec_idle1), .rx_status1(rx_status1),
    .tx_start_block1(tx_start_block1), .tx_sync_header1(tx_sync_header1), .rx_start_block1(rx_start_block1), .rx_sync_header1(rx_sync_header1), .rx_data_valid1(rx_data_valid1),
    .fault(fault), `HUBTIE);
  end else begin : g_hubs
    genvar h;
    for (h = 0; h < HUBR; h = h + 1) begin : g_h
      localparam integer UL = (h == 0) ? 0 : (h - 1) * NDP;   // the link whose v side is this hub's upstream port (hub 0: the host's PHY)
      wire [31:0] n_down, n_up;
      if (h == 0) begin : g_first
        usb3_hub #(.NDP(NDP), .TSEQ_SETS(TSEQ_SETS), .QUIET(QUIET), .POLL_TO(POLL_TO), .ACT_TO(ACT_TO), .WARM_DET(WARM_DET), .WARM(WARM), .LDM(LDM), .LDM_GAP(LDM_GAP), .NEG(HUBG2), .DCAP(DCAP >> (2 * h * NDP))) hubr (
          .pclk(pclk), .cen_u(cen_h), .cen_d(cen_l[h*NDP +: NDP]), .tb_ps(tb_ps), .reset_n(reset_n), .power_down(power_down), .tx_data(tx_data), .tx_data_k(tx_data_k), .tx_elec_idle(tx_elec_idle),
          .tx_detect_rx(tx_detect_rx), .rx_termination(rx_termination), .rx_polarity(rx_polarity),
          .rate(rate), .tx_start_block(tx_start_block), .tx_sync_header(tx_sync_header), .tx_data_valid(tx_data_valid), .tx_ones_zeros(tx_ones_zeros),
          .phy_status(phy_status), .rx_valid(rx_valid), .rx_data(rx_data), .rx_data_k(rx_data_k), .rx_elec_idle(rx_elec_idle), .rx_status(rx_status),
          .rx_start_block(rx_start_block), .rx_sync_header(rx_sync_header), .rx_data_valid(rx_data_valid),
          .d_reset_n(d_reset_n[h*NDP +: NDP]), .d_power_down(d_power_down[4*h*NDP +: 4*NDP]), .d_tx_data(d_tx_data[8*h*NDP +: 8*NDP]), .d_tx_data_k(d_tx_data_k[h*NDP +: NDP]),
          .d_tx_elec_idle(d_tx_elec_idle[h*NDP +: NDP]), .d_tx_detect_rx(d_tx_detect_rx[h*NDP +: NDP]), .d_rx_termination(d_rx_termination[h*NDP +: NDP]), .d_rx_polarity(d_rx_polarity[h*NDP +: NDP]),
          .d_rate(d_rate[4*h*NDP +: 4*NDP]), .d_phy_status(d_phy_status[h*NDP +: NDP]), .d_rx_valid(d_rx_valid[h*NDP +: NDP]), .d_rx_data(d_rx_data[8*h*NDP +: 8*NDP]),
          .d_rx_data_k(d_rx_data_k[h*NDP +: NDP]), .d_rx_elec_idle(d_rx_elec_idle[h*NDP +: NDP]), .d_rx_status(d_rx_status[3*h*NDP +: 3*NDP]),
          .d_tx_start_block(d_tx_start_block[h*NDP +: NDP]), .d_tx_sync_header(d_tx_sync_header[4*h*NDP +: 4*NDP]), .d_tx_data_valid(d_tx_data_valid[h*NDP +: NDP]), .d_tx_ones_zeros(d_tx_ones_zeros[h*NDP +: NDP]),
          .d_rx_start_block(d_rx_start_block[h*NDP +: NDP]), .d_rx_sync_header(d_rx_sync_header[4*h*NDP +: 4*NDP]), .d_rx_data_valid(d_rx_data_valid[h*NDP +: NDP]),
          .d_power_down1(d_power_down1[4*h*NDP +: 4*NDP]), .d_tx_data1(d_tx_data1[8*h*NDP +: 8*NDP]), .d_tx_data_k1(d_tx_data_k1[h*NDP +: NDP]), .d_tx_elec_idle1(d_tx_elec_idle1[h*NDP +: NDP]),
          .d_tx_detect_rx1(d_tx_detect_rx1[h*NDP +: NDP]), .d_rx_termination1(d_rx_termination1[h*NDP +: NDP]), .d_rx_polarity1(d_rx_polarity1[h*NDP +: NDP]),
          .d_tx_start_block1(d_tx_start_block1[h*NDP +: NDP]), .d_tx_sync_header1(d_tx_sync_header1[4*h*NDP +: 4*NDP]),
          .d_phy_status1(d_phy_status1[h*NDP +: NDP]), .d_rx_valid1(d_rx_valid1[h*NDP +: NDP]), .d_rx_data1(d_rx_data1[8*h*NDP +: 8*NDP]), .d_rx_data_k1(d_rx_data_k1[h*NDP +: NDP]),
          .d_rx_elec_idle1(d_rx_elec_idle1[h*NDP +: NDP]), .d_rx_status1(d_rx_status1[3*h*NDP +: 3*NDP]),
          .d_rx_start_block1(d_rx_start_block1[h*NDP +: NDP]), .d_rx_sync_header1(d_rx_sync_header1[4*h*NDP +: 4*NDP]), .d_rx_data_valid1(d_rx_data_valid1[h*NDP +: NDP]),
          .fault((h == hubf) ? fault : 7'd0), .n_down(n_down), .n_up(n_up));
      end else begin : g_next
        usb3_hub #(.NDP(NDP), .TSEQ_SETS(TSEQ_SETS), .QUIET(QUIET), .POLL_TO(POLL_TO), .ACT_TO(ACT_TO), .WARM_DET(WARM_DET), .WARM(WARM), .LDM(LDM), .LDM_GAP(LDM_GAP), .NEG(HUBG2), .DCAP(DCAP >> (2 * h * NDP))) hubr (
          .pclk(pclk), .cen_u(cen_l[UL]), .cen_d(cen_l[h*NDP +: NDP]), .tb_ps(tb_ps), .reset_n(v_reset_n[UL]), .power_down(v_power_down[4*UL +: 4]), .tx_data(v_tx_data[8*UL +: 8]), .tx_data_k(v_tx_data_k[UL]), .tx_elec_idle(v_tx_elec_idle[UL]),
          .tx_detect_rx(v_tx_detect_rx[UL]), .rx_termination(v_rx_termination[UL]), .rx_polarity(v_rx_polarity[UL]),
          .rate(v_rate[4*UL +: 4]), .tx_start_block(v_tx_start_block[UL]), .tx_sync_header(v_tx_sync_header[4*UL +: 4]), .tx_data_valid(v_tx_data_valid[UL]), .tx_ones_zeros(v_tx_ones_zeros[UL]),
          .phy_status(v_phy_status[UL]), .rx_valid(v_rx_valid[UL]), .rx_data(v_rx_data[8*UL +: 8]), .rx_data_k(v_rx_data_k[UL]), .rx_elec_idle(v_rx_elec_idle[UL]), .rx_status(v_rx_status[3*UL +: 3]),
          .rx_start_block(v_rx_start_block[UL]), .rx_sync_header(v_rx_sync_header[4*UL +: 4]), .rx_data_valid(v_rx_data_valid[UL]),
          .d_reset_n(d_reset_n[h*NDP +: NDP]), .d_power_down(d_power_down[4*h*NDP +: 4*NDP]), .d_tx_data(d_tx_data[8*h*NDP +: 8*NDP]), .d_tx_data_k(d_tx_data_k[h*NDP +: NDP]),
          .d_tx_elec_idle(d_tx_elec_idle[h*NDP +: NDP]), .d_tx_detect_rx(d_tx_detect_rx[h*NDP +: NDP]), .d_rx_termination(d_rx_termination[h*NDP +: NDP]), .d_rx_polarity(d_rx_polarity[h*NDP +: NDP]),
          .d_rate(d_rate[4*h*NDP +: 4*NDP]), .d_phy_status(d_phy_status[h*NDP +: NDP]), .d_rx_valid(d_rx_valid[h*NDP +: NDP]), .d_rx_data(d_rx_data[8*h*NDP +: 8*NDP]),
          .d_rx_data_k(d_rx_data_k[h*NDP +: NDP]), .d_rx_elec_idle(d_rx_elec_idle[h*NDP +: NDP]), .d_rx_status(d_rx_status[3*h*NDP +: 3*NDP]),
          .d_tx_start_block(d_tx_start_block[h*NDP +: NDP]), .d_tx_sync_header(d_tx_sync_header[4*h*NDP +: 4*NDP]), .d_tx_data_valid(d_tx_data_valid[h*NDP +: NDP]), .d_tx_ones_zeros(d_tx_ones_zeros[h*NDP +: NDP]),
          .d_rx_start_block(d_rx_start_block[h*NDP +: NDP]), .d_rx_sync_header(d_rx_sync_header[4*h*NDP +: 4*NDP]), .d_rx_data_valid(d_rx_data_valid[h*NDP +: NDP]),
          .d_power_down1(d_power_down1[4*h*NDP +: 4*NDP]), .d_tx_data1(d_tx_data1[8*h*NDP +: 8*NDP]), .d_tx_data_k1(d_tx_data_k1[h*NDP +: NDP]), .d_tx_elec_idle1(d_tx_elec_idle1[h*NDP +: NDP]),
          .d_tx_detect_rx1(d_tx_detect_rx1[h*NDP +: NDP]), .d_rx_termination1(d_rx_termination1[h*NDP +: NDP]), .d_rx_polarity1(d_rx_polarity1[h*NDP +: NDP]),
          .d_tx_start_block1(d_tx_start_block1[h*NDP +: NDP]), .d_tx_sync_header1(d_tx_sync_header1[4*h*NDP +: 4*NDP]),
          .d_phy_status1(d_phy_status1[h*NDP +: NDP]), .d_rx_valid1(d_rx_valid1[h*NDP +: NDP]), .d_rx_data1(d_rx_data1[8*h*NDP +: 8*NDP]), .d_rx_data_k1(d_rx_data_k1[h*NDP +: NDP]),
          .d_rx_elec_idle1(d_rx_elec_idle1[h*NDP +: NDP]), .d_rx_status1(d_rx_status1[3*h*NDP +: 3*NDP]),
          .d_rx_start_block1(d_rx_start_block1[h*NDP +: NDP]), .d_rx_sync_header1(d_rx_sync_header1[4*h*NDP +: 4*NDP]), .d_rx_data_valid1(d_rx_data_valid1[h*NDP +: NDP]),
          .fault((h == hubf) ? fault : 7'd0), .n_down(n_down), .n_up(n_up));
      end
    end
    // lane 1 of the host's PHY pair is idle: the pins stay undriven by the hub (a one-lane port)
    assign power_down1 = 4'd2, tx_data1 = 8'd0, tx_data_k1 = 1'b0, tx_elec_idle1 = 1'b1, tx_detect_rx1 = 1'b0, rx_termination1 = 1'b0, rx_polarity1 = 1'b0, tx_start_block1 = 1'b0, tx_sync_header1 = 4'd0;
    // the RTL device behind port 1 of the last hub (address assigned by the host; Gen 1x1 unless DEVCAP says more), and the second one behind port 2 of the first hub
    usb3_dev_pipe #(.TSEQ_SETS(TSEQ_SETS), .QUIET(QUIET), .POLL_TO(POLL_TO), .ACT_TO(ACT_TO), .WARM_DET(WARM_DET), .U3_WAKE(U3_WAKE), .NEG((DCE != 0) ? 1 : 0), .CAP2((DCE == 1 || DCE == 2) ? 1 : 0), .X2((DCE == 2) ? 1 : 0)) dev_end (
      .pclk(pclk), .cen(cen_l[DEVE]), .tb_ps(tb_ps), .cap_lim(1'b1), .spd_o(), .reset_n(v_reset_n[DEVE]), .power_down(v_power_down[4*DEVE +: 4]), .tx_data(v_tx_data[8*DEVE +: 8]), .tx_data_k(v_tx_data_k[DEVE]), .tx_elec_idle(v_tx_elec_idle[DEVE]),
      .tx_detect_rx(v_tx_detect_rx[DEVE]), .rx_termination(v_rx_termination[DEVE]), .rx_polarity(v_rx_polarity[DEVE]),
      .rate(v_rate[4*DEVE +: 4]), .tx_start_block(v_tx_start_block[DEVE]), .tx_sync_header(v_tx_sync_header[4*DEVE +: 4]), .tx_data_valid(v_tx_data_valid[DEVE]), .tx_ones_zeros(v_tx_ones_zeros[DEVE]),
      .phy_status(v_phy_status[DEVE]), .rx_valid(v_rx_valid[DEVE]), .rx_data(v_rx_data[8*DEVE +: 8]), .rx_data_k(v_rx_data_k[DEVE]), .rx_elec_idle(v_rx_elec_idle[DEVE]), .rx_status(v_rx_status[3*DEVE +: 3]),
      .rx_start_block(v_rx_start_block[DEVE]), .rx_sync_header(v_rx_sync_header[4*DEVE +: 4]), .rx_data_valid(v_rx_data_valid[DEVE]),
      .power_down1(v_power_down1[4*DEVE +: 4]), .tx_data1(v_tx_data1[8*DEVE +: 8]), .tx_data_k1(v_tx_data_k1[DEVE]), .tx_elec_idle1(v_tx_elec_idle1[DEVE]), .tx_detect_rx1(v_tx_detect_rx1[DEVE]),
      .rx_termination1(v_rx_termination1[DEVE]), .rx_polarity1(v_rx_polarity1[DEVE]),
      .phy_status1(v_phy_status1[DEVE]), .rx_valid1(v_rx_valid1[DEVE]), .rx_data1(v_rx_data1[8*DEVE +: 8]), .rx_data_k1(v_rx_data_k1[DEVE]), .rx_elec_idle1(v_rx_elec_idle1[DEVE]), .rx_status1(v_rx_status1[3*DEVE +: 3]),
      .tx_start_block1(v_tx_start_block1[DEVE]), .tx_sync_header1(v_tx_sync_header1[4*DEVE +: 4]), .rx_start_block1(v_rx_start_block1[DEVE]), .rx_sync_header1(v_rx_sync_header1[4*DEVE +: 4]), .rx_data_valid1(v_rx_data_valid1[DEVE]),
      .fault(fault_d), `HUBTIE);
    if (DEV2 != 0) begin : g_dev2
    usb3_dev_pipe #(.TSEQ_SETS(TSEQ_SETS), .QUIET(QUIET), .POLL_TO(POLL_TO), .ACT_TO(ACT_TO), .WARM_DET(WARM_DET), .U3_WAKE(U3_WAKE), .NEG((DC2 != 0) ? 1 : 0), .CAP2((DC2 == 1 || DC2 == 2) ? 1 : 0), .X2((DC2 == 2) ? 1 : 0)) dev2 (
      .pclk(pclk), .cen(cen_l[1]), .tb_ps(tb_ps), .cap_lim(1'b1), .spd_o(), .reset_n(v_reset_n[1]), .power_down(v_power_down[4*1 +: 4]), .tx_data(v_tx_data[8*1 +: 8]), .tx_data_k(v_tx_data_k[1]), .tx_elec_idle(v_tx_elec_idle[1]),
      .tx_detect_rx(v_tx_detect_rx[1]), .rx_termination(v_rx_termination[1]), .rx_polarity(v_rx_polarity[1]),
      .rate(v_rate[4*1 +: 4]), .tx_start_block(v_tx_start_block[1]), .tx_sync_header(v_tx_sync_header[4*1 +: 4]), .tx_data_valid(v_tx_data_valid[1]), .tx_ones_zeros(v_tx_ones_zeros[1]),
      .phy_status(v_phy_status[1]), .rx_valid(v_rx_valid[1]), .rx_data(v_rx_data[8*1 +: 8]), .rx_data_k(v_rx_data_k[1]), .rx_elec_idle(v_rx_elec_idle[1]), .rx_status(v_rx_status[3*1 +: 3]),
      .rx_start_block(v_rx_start_block[1]), .rx_sync_header(v_rx_sync_header[4*1 +: 4]), .rx_data_valid(v_rx_data_valid[1]),
      .power_down1(v_power_down1[4*1 +: 4]), .tx_data1(v_tx_data1[8*1 +: 8]), .tx_data_k1(v_tx_data_k1[1]), .tx_elec_idle1(v_tx_elec_idle1[1]), .tx_detect_rx1(v_tx_detect_rx1[1]),
      .rx_termination1(v_rx_termination1[1]), .rx_polarity1(v_rx_polarity1[1]),
      .phy_status1(v_phy_status1[1]), .rx_valid1(v_rx_valid1[1]), .rx_data1(v_rx_data1[8*1 +: 8]), .rx_data_k1(v_rx_data_k1[1]), .rx_elec_idle1(v_rx_elec_idle1[1]), .rx_status1(v_rx_status1[3*1 +: 3]),
      .tx_start_block1(v_tx_start_block1[1]), .tx_sync_header1(v_tx_sync_header1[4*1 +: 4]), .rx_start_block1(v_rx_start_block1[1]), .rx_sync_header1(v_rx_sync_header1[4*1 +: 4]), .rx_data_valid1(v_rx_data_valid1[1]),
      .fault(7'd0), `HUBTIE);
    end
  end endgenerate

  longint cycles = 0;
  always @(posedge pclk) begin
    cycles <= cycles + 1;
    if (cycles == WATCH_CYC) begin
      $display("USB3 E2E FAIL: watchdog (%0d cycles) without the host program ending", WATCH_CYC);
      $finish;
    end
  end
endmodule
