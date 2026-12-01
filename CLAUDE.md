# CLAUDE.md — nativelink-demo-rust

## This repo

**Purpose:** The demo target. A small Rust workspace built with Bazel. The GitHub App installs here, opens its setup PR, and CI plus parallel agent sessions build against the shared cache. Bazel disk cache runs side by side as the baseline.

**Phases that run here:**
- Phase 0: pin Bazel in `.bazelversion` (left empty until then) and pin toolchains.
- Demo workload (`crates/`): enough Rust targets to make cache hits measurable.
- Demo scripts (`scripts/`): run parallel agent sessions and cold/warm builds.
- CI (`.github/workflows/`): CI matrix using `nativelink-action` in self-hosted mode. Fork PRs build without the cache. Never use `pull_request_target`.

Phase numbers and gates come from the build plan. Record decisions in `docs/DECISIONS.md` when set.

## Context

```
CONTEXT — NativeLink take-home (VP of Product, Trace Machina)

WHO I AM: DeVaris Brown. Product leader who built CI/build products at Heroku
(Pipelines, CI, Build) and owned the Pants-to-Bazel migration at Twitter. The
audience is Trace Machina engineers (robotics + core platform) and the CEO.

THE ASSIGNMENT
- Task 2: Prototype a GitHub or GitLab Marketplace app for a self-service
  NativeLink deployment. Single docker/OCI container, not production-ready.
  Justify the choice. Demo to all engineers.
- Task 3: Propose a product overhaul for one aspect of the customer-facing
  experience. Justify scope and priority. Share the prioritization framework.
  The assignment titles it "Documentation": the output must read as a
  customer-facing doc and stand alone without Task 2.

WHAT ALREADY EXISTS (do not duplicate; extend)
- TraceMachina/nativelink-action: writes .bazelrc to point Bazel at NativeLink
  Cloud. Inputs api_key/account/prefix (required), cache_url/bes_url/
  scheduler_url for self-hosted. Config only, no container. ~2 stars.
- Docs (docs.nativelink.com): Quickstart, Verify your cache, Connect your
  build (Bazel, Buck2, Siso, Chromium, Pants, BuildStream, CMake/recc),
  stores incl. S3, TLS and auth, Troubleshooting, OSS vs Enterprise.
- No docs page covers GitHub Actions / CI. No doctor/check command exists.
- Pricing: Open Source (free, self-hosted, unlimited) -> Enterprise Tier 1/2
  (admin UI + build dashboards, MCP server, autoscaling, SSO, support).
  Confirmed by Trace Machina: the focus is self-hosted + Enterprise. They
  want to charge for a lightweight self-service product at some point.
  Cloud is out of scope.
- Positioning: "When agents write your code, your build system is the
  bottleneck."

THE BET
A GitHub App that sets up ONE self-hosted NativeLink container as a SHARED
cache for CI and AI coding-agent sessions. Install the app -> it opens a PR
that wires the existing nativelink-action (self-hosted mode) and agent setup
files to that cache. Demo: parallel agent sessions + CI matrix share one warm
cache; Bazel disk-cache shown side by side as the honest baseline.
The app is an early version of the paid lightweight self-service product:
free to install, with a paid self-serve plan between OSS and Enterprise
(GitHub Marketplace paid plans are the likely payment rail).

NON-NEGOTIABLES
- Never invent config keys, flags or APIs. Verify against source and cite.
- Extend nativelink-action; never fork or replace it.
- Free PR receipt stays minimal (hit rate, time saved) and links to the
  upgrade path (paid self-serve, then Enterprise). Do not rebuild
  Enterprise features for free.
- Fork PRs: GitHub withholds secrets from them, so they build without the
  cache. Never use pull_request_target to work around this.
- No remote execution in the demo (the stock container has no toolchain).
- Every claim in docs or the demo is backed by a measured number or a link.
- US English. Direct prose. No marketing adjectives.

OUT OF SCOPE (MoSCoW "Won't"): GitLab, remote execution, multi-tenant
hosting, billing, autoscaling, production HA.
```

## Sibling repos

| Repo | Local path | GitHub | Visibility |
|---|---|---|---|
| nativelink-shared-cache | `~/nativelink-takehome/nativelink-shared-cache` | https://github.com/devarispbrown/nativelink-shared-cache | public |
| nativelink-demo-rust | `~/nativelink-takehome/nativelink-demo-rust` | https://github.com/devarispbrown/nativelink-demo-rust | public |
| nativelink-proposal | `~/nativelink-takehome/nativelink-proposal` | https://github.com/devarispbrown/nativelink-proposal | private |
| nativelink (fork) | `~/nativelink-takehome/upstream/nativelink` (symlink to `~/Code/projects/nativelink`) | https://github.com/devarispbrown/nativelink | public fork |
| nativelink-action (fork) | `~/nativelink-takehome/upstream/nativelink-action` | https://github.com/devarispbrown/nativelink-action | public fork |

Upstream forks: `upstream` remote points at TraceMachina with push disabled. Do not touch the `feat/config-named-unknown-fields` branch in the nativelink clone.

## Rules

- **Verify before claiming.** Check every config key, flag, API, and number against source code, docs, or a measured run before writing it down. If you cannot verify it, say so.
- **Cite sources in code comments.** When code depends on upstream behavior, add a comment with the file path and commit SHA (or docs URL) that proves it.
- **Record decisions in `docs/DECISIONS.md` as they are made.** One entry per decision: date, decision, alternatives, reason, source links.
- **Commit at each gate.** When a phase gate passes, commit with a message that names the gate.
- **Never commit secrets.** A gitleaks pre-commit hook blocks them. Do not bypass it with `--no-verify`.
