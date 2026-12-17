- Annotate native `specsync change answer` and `specsync change approve` handoffs on stderr
  with the corresponding `chough change` commands without modifying stdout or emitting
  duplicate `Next:` lines on `new`/`answer` (#476).
- Resolve `--actor` in `chough change approve` through the configured human identity table
  just like a relayed gate close (#475).
- Link an already-recorded definition approval on gate close when the approval ledger's
  structured note fields match the exact decision words and citation instead of running a
  duplicate native approve (#487).
