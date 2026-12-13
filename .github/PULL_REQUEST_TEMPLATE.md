## What and why

<!-- What does this change, and which problem does it solve? Link the issue: "Closes #123". -->

## How it was tested

<!-- Tests added or updated. For performance changes: before/after numbers, the command used,
and the machine (CPU, GPU, RAM, OS). -->

## Checklist

- [ ] The title follows Conventional Commits (`feat(cull): …`, `fix: …`, `docs: …`).
- [ ] `cargo fmt`, `cargo clippy -D warnings`, `cargo test` and `cargo doc` pass locally (`scripts/check.sh`).
- [ ] New public items are documented.
- [ ] No new dependency, or it was agreed in the linked issue.
- [ ] No new `unsafe` outside `optipus-ffi`; any `unsafe` there has a `// SAFETY:` comment.
- [ ] The title reads well as a changelog entry (it becomes one at release time).

By submitting this pull request, I agree that my contribution is dual licensed under MIT OR
Apache-2.0, as described in CONTRIBUTING.md.
