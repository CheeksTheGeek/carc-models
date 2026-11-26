#!/bin/bash
# Regenerate docs/ref/pcie4_uscale_plus_ports.md: Vivado (batch, any host that can run it) generates pcie4_uscale_plus at the
# four AXI widths (tools/pcie4/widths.tcl) and the instantiation templates' port lists become the table.
# Env: VIVADO (vivado binary), WORK (scratch dir), LD_LIBRARY_PATH (on hosts without libncurses5/libtinfo5: a dir holding them).
set -eu
HERE=$(cd "$(dirname "$0")/.." && pwd)
VIVADO=${VIVADO:-/mnt/ct101/tools/Xilinx/2025.2/Vivado/bin/vivado}
WORK=${WORK:-/mnt/bulk/carc-scratch-models/vivado-ip}
mkdir -p $WORK/ip && cd $WORK
HOME=${VHOME:-$WORK/home} "$VIVADO" -mode batch -nojournal -nolog -source "$HERE/tools/pcie4/widths.tcl" > widths.log 2>&1
grep "^DONE" widths.log
python3 -I "$HERE/tools/pcie4/ports_table.py" $WORK/ip "$HERE/docs/ref/pcie4_uscale_plus_ports.md"
