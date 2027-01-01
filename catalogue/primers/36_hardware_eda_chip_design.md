# Primer 36: Hardware, EDA & Chip Design — From RTL and Verification to Embedded Silicon

> Digital logic, RTL/HDL, simulation and verification, FPGA/ASIC flows, timing/power, RISC-V, open-source EDA, and hardware DSLs in Rust.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Digital logic, FSMs, timing, HDL basics | [Primer 24 — Operating Systems](24_operating_systems_internals.md) |
| 2 | RTL design, simulation, verification, formal | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |
| 3 | Synthesis, place-and-route, STA, power, FPGA/ASIC | [Primer 23 — Compilers & VMs](23_compilers_interpreters_vms.md) |
| 4 | RISC-V, hardware/software co-design, Rust HDLs | [Primer 33 — Cloud & Platform](33_cloud_devops_platform_engineering.md) |

Hardware differs from software: everything is concurrent, timing is physical, and bugs after tape-out are expensive. Think in clock domains, pipelines, handshakes, and formal properties.

## Digital logic and RTL

Boolean logic is built from gates, muxes, adders, comparators, and sequential elements (flip-flops/latches). Combinational logic depends only on current inputs; sequential logic updates on clock edges and resets. A synchronous design uses one clock per domain, proper reset synchronization, and **ready/valid** or AXI-style handshakes across boundaries.

**RTL** describes register transfers in Verilog/SystemVerilog or VHDL: `always @(posedge clk)` / `always_ff` blocks describe sequential state, `always_comb`/assign describes combinational logic. Avoid latches (incomplete combinational assignments), blocking/non-blocking misuse, and multi-driven nets. Clock domain crossing needs synchronizers, async FIFOs, or handshake bridges, with CDC tools/constraints.

Key building blocks to implement: counters, FIFOs, arbiters, AXI-lite/stream interfaces, pipelined multipliers, caches, and simple CPUs. For FPGA prototypes, constraints (`.xdc`/`.sdc`) map ports to pins and define clocks.

## Simulation, verification, and formal

Verification consumes more effort than design. Testbenches drive stimulus, check outputs, and track coverage (functional, code, assertion, toggle). SystemVerilog classes/UVM provide constrained-random stimulus, agents, scoreboards, and monitors. Assertions (SVA) specify temporal properties; formal tools (SymbiYosys, JasperGold, Symbi) prove or bounded-check them.

Useful verification techniques:
- **Golden model comparison**: cycle-accurate C/Rust reference vs RTL.
- **Constrained random + coverage closure**: randomize transactions within protocol constraints.
- **Formal property checking**: equivalence, deadlock freedom, FIFO conservation, arbiter fairness, and protocol handshakes.
- **Gate-level simulation**: after synthesis, run with timing back-annotation for reset/CDC/X-propagation checks.
- **Emulation/FPGA prototyping**: long software workloads before tape-out.

Co-simulation with Verilator lets software test RTL fast; cocotb drives HDL from Python. Rust can generate stimulus, scoreboards, or integrate via VPI/DPI-C or pipes.

## Synthesis, place-and-route, timing, and power

The ASIC flow: RTL -> synthesis (standard-cell mapping) -> floorplan -> placement -> clock-tree synthesis -> routing -> signoff (STA, DRC/LVS, power, IR drop). **Static timing analysis (STA)** checks setup (`arrival + setup <= clock period + uncertainty`) and hold (`arrival >= hold`), across process-voltage-temperature corners. Clock skew, jitter, and false/multicycle paths matter; timing constraints drive optimization.

Power comes from dynamic switching (`P = alpha C V^2 f`) plus leakage. Techniques: clock gating, multi-Vt cells, power domains/UPF, operand isolation, voltage/frequency scaling, and activity-aware design. Area, timing, and power (PPA) trade off continuously; always inspect critical paths and congestion, not only area.

FPGA flow: HDL -> synthesis -> tech mapping -> place & route -> bitstream. Open-source tools include Yosys (synthesis), nextpnr (P&R for Lattice/others), Verilator/Icarus (simulation), SymbiYosys (formal), OpenROAD (ASIC RTL-to-GDSII), Magic/KLayout, and OpenLane. Commercial flows (Synopsys, Cadence, Siemens) dominate production signoff.

## RISC-V and hardware/software co-design

RISC-V is an open, modular ISA (RV32I/RV64I base plus M/A/F/D/C/V extensions). A minimal pipeline: fetch -> decode -> execute -> memory -> writeback with hazards (data forwarding, stalls), branch handling, traps/interrupts, and CSRs. Compile C/Rust with a RISC-V toolchain (`riscv64-unknown-elf-gcc`, `riscv64gc-unknown-none-elf`) and run on Verilator/simulators or FPGA.

Memory-mapped I/O connects peripherals; DMA, interrupts, caches, and bus protocols (AXI/AHB/APB/Wishbone/TileLink) define SoC integration. Assertions and firmware tests validate the whole stack.

Rust intersects hardware through embedded Rust (`embedded-hal`, `cortex-m`, `riscv`, `rtic`, `embassy`), HDLs like **Veryl** and **Spade**, hardware generators (Calyx, Chisel-like FIRRTL ecosystems), formal/bitvector tooling, and verification harnesses. Rust is also used for EDA tooling/parsers and firmware security.

## Testing and correctness

- Lint RTL (Verilator `--lint-only`, SpyGlass, Verible) and treat warnings as errors.
- Maintain a reference model (Rust/C/Python) and run differential co-simulation.
- Track coverage (line/branch/condition/FSM/toggle/functional) and close gaps with directed tests.
- Run formal proofs for control protocols and invariants; assert reset behavior and X-safety.
- Validate timing constraints and run gate-level sims with SDF for critical blocks.

## Hands-on exercises

1. Design a synchronous FIFO with parameterizable depth and prove full/empty behavior with assertions.
2. Implement a 5-stage RV32I pipeline core with forwarding and test it with compiled C programs.
3. Write constrained-random testbench agents for an AXI-stream block and a golden scoreboard.
4. Run Yosys + nextpnr on a small FPGA design and inspect timing report/slack.
5. Translate a small RTL block to Veryl or Spade and compare generated Verilog.
6. Write CDC/clock/reset lint checks and fix common synchronization bugs.

## Further reading

- [Verilator documentation](https://verilator.org/guide/latest/)
- [Yosys documentation](https://yosyshq.readthedocs.io/)
- [OpenROAD project](https://openroad.readthedocs.io/)
- [RISC-V specifications](https://riscv.org/technical/specifications/)
- [Veryl hardware description language](https://github.com/veryl-lang/veryl)
- [Spade HDL documentation](https://spade-lang.org/)
- [Rust Embedded Book](https://docs.rust-embedded.org/book/)
- [LowRISC Ibex RISC-V core documentation](https://ibex-core.readthedocs.io/)
