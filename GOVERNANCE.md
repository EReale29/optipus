# Governance

## Today: a maintainer-led project

Optipus was started by [@EReale29](https://github.com/EReale29), who is currently its only
maintainer and has the final say on technical direction, releases and moderation. This is
stated plainly so contributors know how decisions are made today.

## How decisions are made

- **Small changes** (fixes, tests, docs, internal refactors): decided in the pull request review.
- **Significant changes** (new public API, new crate, new dependency, breaking change, change of
  supported platforms): proposed in an issue or Discussion first, with the problem, the options
  considered and the trade-offs. The proposal stays open at least 7 days for comments before a
  decision, which is written down in the thread.
- **Disagreements** are settled by discussion and evidence (tests, measurements). If no
  consensus emerges, the maintainers decide and explain why.

## Becoming a maintainer

Contributors who have made sustained, high-quality contributions and reviews over several
months may be invited to become maintainers, with triage, then write access. The goal is to
have at least two maintainers so the project does not depend on one person. Maintainers are
listed in `.github/CODEOWNERS`.

## Releases

Maintainers cut releases from `main` when a milestone or a set of fixes is ready. Versions
follow Semantic Versioning; release notes come from the changelog and the conventional-commit
history.

## Changes to this document

Changes to governance follow the process for significant changes above.
