# The oracle: the C pcieVhost under Verilator

`run_oracle.sh [scenario ...]` builds and runs each `verilog/test/usercode*` scenario of the fork (oracle worktree
`/root/lab/pcievhost-oracle`, detached at `da59299` + the `PVH_TRACE` patch in `verilog/pcieVHost/pcieVHost.v`) with Verilator
5.032 and writes `runs/<scenario>/{log.txt, trace_0.txt.zst, trace_1.txt.zst}` and a line of `runs/summary.txt`.

Trace records (per node file, `pvh_trace_<node>.txt`):

| record | meaning |
|---|---|
| `O <t> <ElecIdleOut> <LinkOut0..15>` | settled outputs at each falling edge of `clk_main` (the G3 comparison) |
| `X <t> <node> <we> <lane> <out> <in>` | a lane exchange (`VWrite(LINKADDR0+lane)`): symbol written, symbol read |
| `L <t> <node> <we> <data> <DataIn>` | a `LINK_STATE` access: electrical-idle write, `{RxDetect, ElecIdleIn}` read |

## Results (2026-11-26)

44 of 45 scenarios end with `$finish` and every scenario that prints a scoreboard prints `PASS`. `usercodeSiEq` (the SI
equalisation convergence run) exceeds the 900 s cap the fork's own matrix uses; it needs a longer run for a golden trace.

## Timing contract (measured on `usercode`, Gen1)

* **Lanes.** An exchange at posedge T reads exactly the partner's settled output of posedge T-1 (1990/1990 exchanges on
  node 0, 1991/1991 on node 1): the testbench registers each direction on the falling edge (`ifdef VERILATOR` path of
  `test.v`). LRM-defined, so any simulator running the same testbench reproduces it.
* **Electrical idle is NOT symmetric.** Under Verilator `ElecIdleIn` is a one-bit port wired straight to the partner's
  `ElecIdleOut` (no register). At the first edge (t=12000) node 0 writes `LINK_STATE`=0 and reads `ElecIdleIn`=1 (partner
  still idle), node 1 writes in the same time step and reads 0: node 0's exchange runs first and node 1 sees node 0's
  same-edge write. A simulator that orders the two wrappers differently shifts node 1's view by one edge; the Rust glue can
  impose "node 0 first" if the G3 traces show it matters.
* **First exchange** of each node at t=12000 (the first `clk_main` posedge after `notReset` is sampled by the model).

## Known difference: usercodeGen2 under Carcilator (testbench clock semantics, not the model)

All 45 scenarios pass G3 in the b2b harness, which clocks the nodes in the oracle's order. Under Carcilator, 44 of 45 pass
edge for edge. usercodeGen2 passes its scoreboard but its lane trace is offset. It is the only scenario that switches
`clkmux` mid-run (Gen2ClkSel: div-2 clock -> full-rate clock). Its clk_main starts three Clk periods early under the
LRM: the time-0 X->1 of `Clk` and `clk_div2` is a posedge (LRM 9.4.2), and `clkmux`'s select flops have no reset value.
Verilator 5.032 (the oracle) is two-state and produces no time-0 edge; Carcilator, its LRM interpreter and Icarus 12
agree with each other (checked by the Carcilator session, 2026-11-26). Initialising the selects does not help, because
the time-0 edge alone starts the pipeline early. In the other scenarios the extra edges fall before reset and the
compare's alignment absorbs them.
