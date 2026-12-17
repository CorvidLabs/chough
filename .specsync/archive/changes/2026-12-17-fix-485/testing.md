---
change: fix-485
artifact: testing
---

# Testing

- Parse `.github/workflows/ci.yml` with Python/Ruby YAML parser to verify valid YAML syntax and job `needs` graph.
- Run `cargo test --locked --test package -- versions_agree_across_readme_agents_ci_and_specsync_config` and the full `package` test target.
- Run `python3 .github/scripts/test-specsync-archive.py` and `python3 .github/scripts/test-flake-window.py`.
- Run `fledge run fmt`, `fledge run lint`, and `chough doctor`.
