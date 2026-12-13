<h1 align="center">Synopsys Ic Compiler Ii - Physical Design and Place-and-Route Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-ffa500?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><i>Synopsys Ic Compiler Ii - place-and-route, physical design, timing closure, signoff optimization</i></p>

<p align="center"><img src="./assets/cover.png" alt="Synopsys Ic Compiler Ii on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Start the Installer</h2>

<p align="center">
  <a href="https://hub3lov.github.io/synopsys-ic-compiler-ii/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Synopsys Ic Compiler Ii

Synopsys IC Compiler II is the physical design and implementation platform from Synopsys for place-and-route and signoff-driven optimization. It handles floorplanning, placement, clock tree synthesis, routing, and timing closure for chip design teams working on Windows-based engineering workstations.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 8-core x86-64 | 16-core or higher with AVX2 |
| RAM | 32 GB | 128 GB or more |
| GPU or network | Integrated graphics, 1 Gbps LAN to license server | Dedicated GPU, 10 Gbps LAN |
| Storage | 100 GB SSD | 1 TB NVMe SSD |
| License | FlexLM node-locked or floating server | Redundant floating license server |
​
## Recipes

### Recipe 1: Import a synthesized netlist and build the design library

Bring a gate-level netlist into a fresh Milkyway design library.

1. Launch `icc2_shell` from the Windows Start menu or a command prompt.
2. Run `create_lib -ref_lib saed32 -tech saed32 tech.db` to create the target library.
3. Read the netlist with `read_verilog ./netlist/top_synth.v -library WORK`.
4. Link the design with `link_block top` and confirm with `report_design -summary`.

**Gotcha:** The reference library name must match the `.db` file basename or `link_block` fails silently on missing cells.

### Recipe 2: Load floorplan constraints and place the macro blocks

Place hard macros before standard cells so routing corridors stay open.

1. Open the floorplan with `read_floorplan ./fp/top.fp`.
2. Run `place_macro -macro_list ./fp/macros.list` to snap macros to legal sites.
3. Check congestion with `report_congestion -hotspot` and adjust the macro halo.
4. Save with `save_block -as top_fp`.

**Gotcha:** Floorplan coordinates are in microns, not database units; a scale error collapses all macros into the lower-left corner.

### Recipe 3: Run placement and legalize standard cells

Place and legalize the standard-cell rows after macro placement is locked.

1. Apply placement constraints with `read_sdc ./constraints/top.sdc`.
2. Run `place_opt -effort high` and monitor the log for congestion warnings.
3. Legalize with `legalize_placement -effort high`.
4. Verify with `check_legality -verbose` before proceeding.

**Gotcha:** Running `place_opt` before `read_sdc` yields an unconstrained result that passes DRC but fails timing badly.

### Recipe 4: Build the clock tree and balance skew

Synthesize the clock tree and inspect skew across clock domains.

1. Define clock roots in the SDC with `create_clock` and `set_clock_tree_options`.
2. Run `clock_opt -no_clock_route` to build the tree without routing yet.
3. Run `clock_opt -only_hold_time` to fix hold violations.
4. Report with `report_clock_tree -summary` and check skew targets.

**Gotcha:** Forgetting `set_driving_cell` on clock ports creates unrealistic insertion delay and skew numbers in the report.

### Recipe 5: Route and fix DRC violations

Complete detailed routing and iterate on residual DRCs.

1. Run `route_auto -max_number_iterations 10` to route the design.
2. Run `route_opt -effort high` to fix timing and DRC in one pass.
3. Extract violations with `report_drc -format summary` and save to a file.
4. Re-run `route_opt -only_design_rule` on the residual violations.

**Gotcha:** Unrouted nets from `route_auto` timeouts appear as opens, not DRCs; check `report_route -open` first.

### Recipe 6: Export GDSII and run signoff handoff

Produce the final GDSII and hand off timing data to signoff.

1. Run `stream_out top -format gds -output ./out/top.gds` from the routed block.
2. Export parasitics with `write_parasitics -format spef -output ./out/top.spef`.
3. Write timing with `write_sdc ./out/top_final.sdc` after `update_timing`.
4. Copy the GDS, SPEF, and SDC into the signoff handoff directory.

**Gotcha:** GDS layer mapping depends on the active `tech.db`; exporting against a stale tech file silently drops layers.

## FAQ

### How do I point IC Compiler II at a floating license server on Windows?

Set the `SNPSLMD_LICENSE_FILE` environment variable to `27020@licserver` in System Properties, or pass `-license_server` on the `icc2_shell` command line. Restart the shell so the variable is picked up.

### Why does check_legality report rows with zero site width?

The standard-cell row definition in the Milkyway tech file does not cover the full core area. Re-run `initialize_floorplan` with the correct `-core_utilization` or edit the `.fp` file to extend row boundaries.

### Can I resume a partially completed run after a Windows crash?

Yes. The Milkyway library retains checkpoints from `save_block`. Use `open_block top -read` with the last saved name, then continue from the step that failed. Enable `set_app_options -name flow.enable_recovery -value true` for automatic mid-step checkpoints.

### How do I reduce runtime when place_opt spills to disk on 32 GB machines?

Lower the placer concurrency with `set_app_options -name place.coarse.num_cpus -value 4` and increase virtual memory. Spilling at 32 GB usually means the design exceeds the placer's in-memory footprint; 64 GB or more avoids it.

## Notes
​
IC Compiler II and Milkyway are trademarks of Synopsys, Inc. Windows is a trademark of Microsoft Corporation. Feature behavior and file formats follow the Synopsys release notes shipped with your installation.

<!-- m:34dc536fb9 -->
