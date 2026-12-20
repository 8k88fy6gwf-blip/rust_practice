## Summary

What does this PR change and why?

## Type of change

- [ ] Bug fix
- [ ] New feature / exercise / project
- [ ] Documentation / roadmap update
- [ ] Embedded / robotics / simulation work
- [ ] Grader / tooling / CI

## Verification

- [ ] `python3 scripts/check_docs.py`
- [ ] `./grader/grade selfcheck` (if grader touched)
- [ ] Host crates: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
- [ ] Embedded target checks (`embedded/sim`, `embedded/drivers`, `embedded/firmware-template`, `embedded/board-firmware`)
- [ ] Optional features (`embedded/ros2-bridge --features serial/rosbridge`)
- [ ] ARM64 sort benchmark (if `sort-bench` changed)

## Hardware / measurements (if applicable)

Board/toolchain, scope/logic-analyzer evidence, timings, known limitations.

## Checklist

- [ ] Docs/READMEs updated; relative links valid
- [ ] Safety/actuator behavior considered and documented
- [ ] No secrets or untrusted binaries committed
