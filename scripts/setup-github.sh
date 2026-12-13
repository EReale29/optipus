#!/usr/bin/env bash
# Applies the repository settings with the GitHub CLI. Idempotent: safe to run again.
# Usage: scripts/setup-github.sh [owner/repo]   (needs `gh auth login` with admin rights)
set -euo pipefail
REPO="${1:-EReale29/optipus}"

echo "== settings"
gh repo edit "$REPO" \
  --description "A game engine in Rust built to run demanding 3D games on modest PCs. Early stage: culling, batching and caching core, with a C API for C++ and C#." \
  --homepage "https://github.com/$REPO#readme" \
  --enable-issues --enable-discussions --enable-wiki=false --enable-projects=false \
  --enable-squash-merge --enable-merge-commit=false --enable-rebase-merge=false \
  --delete-branch-on-merge --enable-auto-merge \
  --add-topic game-engine,gamedev,rust,performance,low-end,culling,frustum-culling,batching,draw-calls,cache,ffi,cpp,csharp,optimization
gh api -X PUT "repos/$REPO/private-vulnerability-reporting" >/dev/null
gh api -X PUT "repos/$REPO/vulnerability-alerts" >/dev/null
gh api -X PUT "repos/$REPO/automated-security-fixes" >/dev/null || true
# release-please opens release pull requests with the workflow token.
gh api -X PUT "repos/$REPO/actions/permissions/workflow" -f default_workflow_permissions=read -F can_approve_pull_request_reviews=true >/dev/null
gh api -X PATCH "repos/$REPO" -F squash_merge_commit_title=PR_TITLE -F squash_merge_commit_message=PR_BODY >/dev/null

echo "== labels"
label() { gh label create "$1" --repo "$REPO" --color "$2" --description "$3" --force >/dev/null; }
label "bug"               d73a4a "Something does not work as documented"
label "enhancement"       a2eeef "New capability or improvement"
label "documentation"     0075ca "Docs, guides, examples"
label "performance"       f9a03f "Makes something faster or lighter, with a measurement"
label "good first issue"  7057ff "Small and well described: a good first contribution"
label "help wanted"       008672 "The maintainer would welcome help on this"
label "needs triage"      ededed "Not yet reviewed by a maintainer"
label "question"          d876e3 "Better asked in Discussions"
label "breaking change"   b60205 "Changes a public API or the C ABI"
label "area: cull"        c5def5 "optipus-cull"
label "area: batch"       c5def5 "optipus-batch"
label "area: cache"       c5def5 "optipus-cache"
label "area: ffi"         c5def5 "optipus-ffi, C/C++/C# bindings"
label "area: ci"          c5def5 "Workflows, tooling, releases"
label "dependencies"      0366d6 "Dependency updates (Dependabot)"
label "github_actions"    000000 "GitHub Actions updates (Dependabot)"

echo "== milestones"
milestone() {
  local n
  n=$(gh api "repos/$REPO/milestones?state=all&per_page=100" --jq "[.[] | select(.title == \"$1\")] | length")
  [[ "$n" == "0" ]] && gh api "repos/$REPO/milestones" -f title="$1" -f description="$2" >/dev/null || true
}
milestone "0.1 Performance core" "Culling, batching, caching and the C API, released on crates.io."
milestone "0.2 First pixels"     "A wgpu renderer drawing the batches, and a demo measured on low-end PCs."
milestone "0.3 Existing engines" "C API for every stage, Unreal (C++) and Unity (C#) integrations."

echo "== issues"
issue() { # title, labels, milestone, body
  local n
  n=$(gh issue list --repo "$REPO" --state all --search "\"$1\" in:title" --json title --jq "[.[] | select(.title == \"$1\")] | length")
  [[ "$n" == "0" ]] && gh issue create --repo "$REPO" --title "$1" --label "$2" --milestone "$3" --body "$4" >/dev/null || true
}
issue "Track pinned bytes in MemoryCache instead of summing them on every insert" \
  "good first issue,performance,area: cache" "0.1 Performance core" \
"\`MemoryCache::insert\` computes the bytes held by pinned entries by iterating over every entry (\`nodes_in_use().filter(...).sum()\` in \`crates/optipus-cache/src/lib.rs\`). That makes insertion O(n), as noted in \`docs/reference.md\`.

**Proposal:** keep a \`pinned_bytes\` counter, updated in \`pin\` (0 → 1 pin), \`unpin\` (1 → 0), \`remove\` and on replacement, and use it in \`insert\`.

**Done when:** the counter is maintained, \`matches_reference_model\` still passes, a test covers pin/unpin/remove/replace, and the reference page no longer mentions O(n)."

issue "Add bounding-sphere culling to Frustum" \
  "good first issue,enhancement,area: cull" "0.1 Performance core" \
"Many engines store a bounding sphere per object; testing a sphere against six planes is cheaper than a box.

**Proposal:** add \`Frustum::classify_sphere(center: Vec3, radius: f32) -> Containment\` in \`crates/optipus-cull/src/lib.rs\`: outside if any plane distance < -radius, inside if every distance >= radius.

**Done when:** implemented with doc comment, tested next to \`classifies_boxes_around_a_camera\` (including a sphere crossing the near plane), listed in \`docs/reference.md\` and the changelog. The roadmap lists this item for 0.1."

issue "Expose optipus_grid_len and optipus_grid_clear in the C API" \
  "good first issue,enhancement,area: ffi" "0.1 Performance core" \
"C++ and C# users cannot ask how many objects a grid holds, nor empty it without destroying it (e.g. on level load).

**Proposal:** add \`size_t optipus_grid_len(const OptipusGrid*)\` and \`void optipus_grid_clear(OptipusGrid*)\` (needs a \`LooseGrid::clear\` in optipus-cull), null-safe like the other functions.

**Done when:** both functions exist in \`crates/optipus-ffi/src/lib.rs\` and \`include/optipus.h\`, are covered by the ffi unit test, used in at least one example, and documented in \`docs/reference.md\`."

issue "Document conversions from glam and other math libraries" \
  "good first issue,documentation" "0.1 Performance core" \
"Optipus takes column-major \`[f32; 16]\` matrices and its own \`Vec3\`/\`Aabb\`. Users of glam, nalgebra or DirectXMath have to guess the conversions, and row-major matrices silently break culling (see troubleshooting).

**Proposal:** a section in \`docs/configuration.md\` (or a new \`docs/integrations.md\`) with tested snippets: glam \`Mat4::to_cols_array\`, nalgebra \`as_slice\`, DirectXMath transpose, Unity/Unreal conventions. No new dependency in the crates.

**Done when:** snippets are written and linked from the quick start."

issue "Add Criterion benchmarks and report them in CI" \
  "help wanted,performance,area: ci" "0.1 Performance core" \
"Today the only benchmark is the \`city\` example, which prints timings but cannot catch regressions.

**Proposal:** a \`benches/\` crate (Criterion is fine there: dev-only, not in the core crates' dependencies) covering grid insert/move/query, \`Batcher::build\` and cache insert/get at several sizes; a CI job that runs them and posts a comparison on pull requests (e.g. with a benchmark-action), non-blocking at first.

Please discuss the tool choice in this issue before starting."

issue "Measure the city benchmark on low-end PCs" \
  "help wanted,performance" "0.2 First pixels" \
"Optipus targets modest hardware, but it has only been measured on one machine (Apple M2 laptop, see README).

**How to help:** run \`cargo run --release -p optipus --example city\` and post the output in a comment with your CPU, RAM, OS and whether the PC is a laptop. Integrated-graphics laptops, older quad-cores and handhelds are the most useful.

Results will feed a public table of reference machines for the 0.2 demo."

issue "C API for batching and caching" \
  "help wanted,enhancement,area: ffi" "0.3 Existing engines" \
"\`optipus.h\` only covers the culling grid. Unreal and Unity integrations (0.3) need \`Batcher\` and \`MemoryCache\` too.

Open questions to settle here before coding: ownership of cached values across the boundary (opaque user pointers + an eviction callback?), and whether to return batches as a \`repr(C)\` array view valid until the next build."

issue "Prototype a wgpu renderer that draws the batches" \
  "help wanted,enhancement" "0.2 First pixels" \
"The first visible milestone: a minimal renderer (new crate, wgpu as its only dependency) that takes \`Batcher\` output and issues one instanced draw per batch, with a frame-time overlay, running the \`city\` scene.

Scope for a first PR: a window, one unlit material, instanced cubes, culling + batching every frame. Please comment with your plan before starting; this sets the engine's rendering architecture."

echo "== branch protection on main"
gh api -X PUT "repos/$REPO/branches/main/protection" --input - >/dev/null <<'JSON'
{
  "required_status_checks": {
    "strict": true,
    "checks": [
      { "context": "Format and lint" },
      { "context": "Test (windows-latest)" },
      { "context": "Test (ubuntu-latest)" },
      { "context": "Test (macos-latest)" },
      { "context": "Minimum Rust version (1.80)" },
      { "context": "API documentation" }
    ]
  },
  "enforce_admins": false,
  "required_pull_request_reviews": {
    "required_approving_review_count": 0,
    "dismiss_stale_reviews": true,
    "require_code_owner_reviews": false
  },
  "restrictions": null,
  "required_linear_history": true,
  "allow_force_pushes": false,
  "allow_deletions": false,
  "required_conversation_resolution": true
}
JSON
echo "done"
