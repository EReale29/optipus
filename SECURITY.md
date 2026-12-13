# Security policy

## Supported versions

Optipus is pre-1.0. Only the latest release and the `main` branch receive security fixes.

| Version | Supported |
| --- | --- |
| `main` | Yes |
| latest 0.x release | Yes |
| older releases | No |

## Reporting a vulnerability

**Do not open a public issue.** Use GitHub's private vulnerability reporting:
[Report a vulnerability](https://github.com/EReale29/optipus/security/advisories/new).

Please include the affected crate and version, a description, a minimal reproduction and the
impact you expect. You will get an acknowledgement within 7 days and an assessment within 14.
Fixes are released as soon as they are ready, followed by a published advisory; reporters are
credited unless they prefer otherwise.

## Scope

In scope: memory safety issues (especially in `optipus-ffi`, the only crate with `unsafe`),
panics or unbounded resource use reachable from the public API, and problems in the release
pipeline. Bugs in your own game code calling Optipus are out of scope unless the API contract
is at fault.

## What the project does

- The core crates forbid `unsafe` code and have no third-party dependencies.
- CI runs CodeQL, `cargo-deny` (advisories, licenses, sources), secret scanning with gitleaks,
  and Dependabot for GitHub Actions and Cargo.
- `main` is protected and every change goes through a reviewed pull request.
