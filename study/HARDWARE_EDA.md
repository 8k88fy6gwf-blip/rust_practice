# Hardware, EDA & Chip Design — Active Recall Q&A Bank

Companion to [Primer 36 — Hardware, EDA & Chip Design](../catalogue/primers/36_hardware_eda_chip_design.md). Covers digital logic, RTL, verification, synthesis/P&R, timing/power, FPGA/ASIC, RISC-V, and Rust HDLs.

<details><summary>What is the difference between combinational and sequential logic?</summary>
Combinational outputs depend only on current inputs (gates, muxes, adders). Sequential logic stores state and updates on clock edges (flip-flops, registers); latches are level-sensitive and generally avoided in synchronous design.
</details>

<details><summary>Why do blocking vs non-blocking assignments matter in Verilog?</summary>
Non-blocking `<=` schedules updates for the end of the time step, modeling registers correctly; blocking `=` updates immediately and is right for combinational logic. Mixing them in clocked blocks causes simulation/synthesis mismatches and races.
</details>

<details><summary>What is a latch and why is it a lint hazard?</summary>
A latch is inferred when combinational logic does not assign an output in all branches, creating level-sensitive storage. Accidental latches cause timing/CDC issues and simulation mismatches; always assign defaults in `always_comb`.
</details>

<details><summary>What is a ready/valid handshake?</summary>
A transfer occurs when both `valid` and `ready` are high. The source holds data/valid stable until ready; the sink asserts ready when able to accept. It decouples pipeline stages and supports backpressure.
</details>

<details><summary>What is clock domain crossing (CDC) and how is it handled?</summary>
Signals crossing between unrelated clocks can metastabilize. Use multi-flop synchronizers for single bits, Gray-coded pointers/async FIFOs or handshake bridges for buses, and CDC constraints/tools to verify.
</details>

<details><summary>What is static timing analysis?</summary>
A graph-based check of all register-to-register timing paths: setup requires signal arrival before clock edge minus setup/uncertainty; hold requires not changing too soon. It uses characterized cell delays across PVT corners.
</details>

<details><summary>What is clock skew and how does it affect setup/hold?</summary>
Skew is arrival-time difference of the clock at launching and capturing flops. Useful skew can fix setup but risks hold violations; clock-tree synthesis balances skew and insertion delay.
</details>

<details><summary>Why are constraints (SDC/XDC) essential?</summary>
They tell tools what clocks exist, their frequencies, input/output delays, false paths, and multicycle paths. Missing constraints cause optimistic timing reports and hardware failures.
</details>

<details><summary>What are the main steps of an ASIC implementation flow?</summary>
RTL design -> verification -> synthesis -> floorplanning -> placement -> clock-tree synthesis -> routing -> signoff STA/physical verification -> tape-out. Each stage uses constraints and produces gate-level netlists/parasitics.
</details>

<details><summary>What is the difference between FPGA and ASIC implementation?</summary>
FPGAs use configurable logic blocks/routing and are reconfigurable in the field; ASICs are custom-fabricated fixed silicon with higher upfront cost but better PPA at volume. Both need RTL verification and timing closure.
</details>

<details><summary>What is a functional coverage point vs code coverage?</summary>
Code coverage measures which RTL lines/branches/toggles were exercised; functional coverage measures whether specified scenarios/protocol states/value bins were hit. Verification signoff needs functional coverage closure.
</details>

<details><summary>What is a system-level assertion (SVA) used for?</summary>
SVA expresses temporal properties over signals (e.g., request eventually acknowledged within N cycles). Assertions run in simulation and formal, catching protocol violations and deadlocks.
</details>

<details><summary>What is formal equivalence checking?</summary>
A mathematical proof that two circuits (e.g., RTL and gate-level netlist after synthesis) have identical behavior for all inputs/state. It is used in synthesis/ECO flows and security/verification.
</details>

<details><summary>What are the main dynamic power components?</summary>
Dynamic power is switching capacitance: `P_dyn = alpha * C * V^2 * f`, where alpha is activity, C load capacitance, V supply voltage, f frequency. Leakage power adds static dissipation.
</details>

<details><summary>Why is Yosys paired with nextpnr and Verilator in open-source flows?</summary>
Yosys synthesizes HDL to a netlist, nextpnr does place-and-route and timing for FPGAs, and Verilator simulates/co-simulates RTL quickly for verification.
</details>

<details><summary>What are the stages of a simple RISC-V pipeline?</summary>
Fetch, decode, execute, memory access, and writeback. Hazards require forwarding, stalls, or branch prediction/flush logic; exceptions and interrupts update CSRs and control flow.
</details>

<details><summary>What is the role of a bus protocol like AXI in SoCs?</summary>
AXI defines independent read/write channels with valid/ready handshakes, IDs for outstanding transactions, burst addressing, and ordering rules, enabling reusable IP integration and memory throughput.
</details>

<details><summary>How does Rust participate in hardware design and verification?</summary>
Rust offers embedded firmware (`embedded-hal`, `rtic`, `embassy`), HDLs/hardware generators (Veryl, Spade, Calyx), and fast verification/EDA tooling. It is not a replacement for Verilog/VHDL signoff flows but complements them.
</details>

<details><summary>How do you verify reset and X-propagation in RTL?</summary>
Assert reset sequences and reset values for all state, run reset-domain checks, enable X-propagation lint/simulation to catch uninitialized flops, and verify safe boot/recovery from any state.
</details>

<details><summary>What should be checked before tape-out?</summary>
RTL/formal/simulation coverage closure, CDC/RDC/lint clean, timing signoff across corners, physical verification (DRC/LVS/antenna), power/IR/EM analysis, DFT/scan, and post-silicon bring-up test plans.
</details>
