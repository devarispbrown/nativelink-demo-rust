# nativelink-demo-rust

A small robotics-style service built with Bazel and rules_rust. It is the demo workspace for [nativelink-shared-cache](https://github.com/devarispbrown/nativelink-shared-cache): CI runners and coding-agent sessions build it against one shared NativeLink cache, and Bazel's disk cache runs beside it as the baseline.

## Crate graph

```mermaid
graph TD
  telemetry["telemetry<br/>prost + serde messages,<br/>Arrow IPC export"]
  planner["planner<br/>A* + smoothing (nalgebra),<br/>footprint collision (parry2d), rayon"]
  control["control<br/>PID follower,<br/>URDF arm kinematics (k)"]
  sim["sim (binary + lib)<br/>closed-loop missions,<br/>rigid-body settle check (rapier3d)"]
  api["api (binary + lib)<br/>tokio + axum telemetry ingest,<br/>track PNG (image), tower-http"]
  planner --> control
  control --> sim
  planner --> sim
  telemetry --> sim
  telemetry --> api
```

An arrow points from a crate to the crates that depend on it. `api` does not depend on `planner`, `control`, or `sim`, so an edit to `planner` leaves `telemetry` and `api` untouched.

Third-party crates come from `third_party/Cargo.toml` and a pinned `third_party/Cargo.lock` through `crate_universe` (`crate.from_cargo` in `MODULE.bazel`).

## Pinned versions

| Tool | Version | Where |
|---|---|---|
| Bazel | 9.3.3 | `.bazelversion` |
| rules_rust | 0.75.0 | `MODULE.bazel` |
| Rust toolchain | 1.99.1 (hermetic, downloaded by rules_rust) | `MODULE.bazel` |
| Third-party crates | exact versions in `third_party/Cargo.lock` | |

## Commands

```sh
bazel test //...                              # build everything, run every crate's tests
bazel run //crates/sim -- --missions 3        # one JSON report per mission
bazel run //crates/api                        # serves 127.0.0.1:8088
scripts/agent_edit.sh planner                 # simulate an agent's edit to one crate
scripts/agent_edit.sh --reset                 # undo all simulated edits
scripts/determinism_check.sh                  # two clean builds, compare action digests
```

## Measured

All numbers come from [`.github/workflows/workspace-checks.yml`](.github/workflows/workspace-checks.yml) on GitHub-hosted `ubuntu-latest` runners (4 vCPU).

<!-- MEASURED -->

## Build properties

- **Hermetic Rust.** rules_rust downloads the pinned Rust 1.99.1 toolchain. Actions run with `--sandbox_default_allow_network=false` and `--incompatible_strict_action_env` (`.bazelrc`).
- **Deterministic.** `scripts/determinism_check.sh` builds twice from nothing in two different output bases and compares every action digest (the remote cache key) and every output digest. Two crates broke this while the workspace was being built; both were C code compiled by a Cargo build script, and both leaked the absolute output-base path:
  - `zstd-sys` (a `tower-http` compression codec) put it in its link flags. The workspace now uses only pure-Rust codecs.
  - `psm` (pulled in by Polars through `stacker`) put it in an assembled object file. A `crate.annotation` passing `-ffile-prefix-map=${pwd}=.` fixed it (CI run 46785397712: 962/962 digests identical). Polars was later removed to keep the cold build under 10 minutes, so the annotation is gone too.

  This matters for a shared cache: a client whose output base differs from the writer's would otherwise miss every action downstream of such a crate.
- **Not hermetic yet:** the C linker comes from the host. A hermetic C/C++ toolchain is listed under "Not included".

## Simulating an agent's edit

`scripts/agent_edit.sh <crate>` increments the `REVISION` constant in `crates/<crate>/src/tuning.rs`. It is deterministic: the same starting tree gives the same edit. It changes one source file, which is what a small agent change looks like to the build graph: the edited crate and everything that depends on it rebuild, nothing else does.

## Why this shape

- **It looks like a robotics stack.** Messages and logging (`telemetry`), planning (`planner`), control (`control`), simulation (`sim`), and an operator-facing service (`api`) are the layers a robotics team keeps in separate packages. The dependencies are the libraries such teams use: nalgebra, parry and rapier for geometry and physics, URDF for robot descriptions, Arrow for log export, tokio and axum for services.
- **It is Rust.** The assignment points at an accelerated Rust compiler. Rust builds are compile-heavy and cache well, so they show what a shared cache saves.
- **Its edit pattern is realistic.** A deep chain (`planner` → `control` → `sim`) next to an independent branch (`api`) lets the demo show an edit invalidating only part of the graph.

## Not included

- **A C++ target with Eigen and a hermetic C++ toolchain.** toolchains_llvm 1.13.0's LLVM 23.1.5 archives are 2.0 GB (Linux x86_64) and 1.6 GB (macOS arm64). Downloading and unpacking them would dominate the cold build, and a remote cache does not shorten downloads.
- **Production hardening of `api`.** It binds `127.0.0.1` by default and has no authentication. It sends no CORS headers (`CorsLayer::new()`).

License: Apache-2.0.
