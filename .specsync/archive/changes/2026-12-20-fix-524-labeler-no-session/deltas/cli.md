## Added

### REQUIREMENT REQ-cli-083

No-session pull request reporting. The optional GitHub stage label template SHALL report a pull request that introduces no Chough session visibly instead of passing silently. When no session stage is chosen and no other reason applies, `tools/chough-label-prs.sh` SHALL set the reason to `no Chough session in this PR`, print `labeled PR #<n>: stage=none (no Chough session in this PR)` and, as REQ-cli-070 requires, exit 0 and apply no stage label. `.github/workflows/chough-labels.yml` SHALL capture the script output and, when it contains `stage=none (no Chough session in this PR)`, SHALL emit the GitHub annotation `::warning::PR #<n> introduced no Chough session — the lifecycle process was skipped or the session files are missing`. The annotation SHALL be a warning and not a failure, so a documentation-only pull request stays green, and the push-to-main relabel loop SHALL capture the output the same way and keep relabeling open pull requests. The existing `stage=none` reasons (multiple distinct stages, a stage outside the main line, a merge base that cannot be determined) SHALL print unchanged, and a pull request that introduces a session SHALL be labeled exactly as REQ-cli-070 describes. The installed `.github/workflows/chough-labels.yml` and `tools/chough-label-prs.sh` SHALL stay byte-identical to the template files (REQ-cli-070). Trace: LIFE-33.

#### Acceptance Criteria

- A pull request that introduces no Chough session makes the script print `labeled PR #<n>: stage=none (no Chough session in this PR)`, exit 0, apply no `chough-stage:*` label, and the workflow shows the `::warning::` annotation without failing the job.
- A pull request that introduces a session at one main stage is labeled exactly as REQ-cli-070 describes, and the existing `stage=none` reasons print as before with no new annotation.
- The installed workflow and script stay byte-identical to the `integrations/github/` template files, and the label-sync block, the seven label rows and the `actions/checkout` pin are unchanged.
