## Added

### REQUIREMENT REQ-cli-077

`chough stage advance` from test to accept SHALL refuse (refused:no-test-evidence) when
the session records no verification evidence covering the requirements the change's
linked criteria and cases bind: no passed verification naming a commit for the change,
and no recorded evidence rows covering its requirements. The refusal SHALL name the
requirements that lack coverage and a fix line naming `chough cases run` and
`chough evidence add`. When evidence is present and covers the linked requirements, the
advance SHALL behave exactly as before. Chough's own next output and the advance's gate
SHALL agree: the evidence gate next advertises is the gate the advance enforces.

#### Acceptance Criteria

- The advance refuses with refused:no-test-evidence naming the uncovered requirements when no covering evidence exists.
- With covering evidence (passed verification naming a commit, or recorded evidence rows), the advance is unchanged.
- next's Why: line and the refusal agree on the gate.
