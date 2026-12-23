## Description

<!-- Briefly describe what this PR does and why -->

## Type of Change

<!-- Check the relevant boxes -->

- [ ] Bug fix (`fix`)
- [ ] New feature (`feat`)
- [ ] Documentation (`docs`)
- [ ] Tests (`test`)
- [ ] Style (`style`)
- [ ] Refactor (`refactor`)
- [ ] Performance improvement (`perf`)
- [ ] Packaging / build (`build`)
- [ ] CI / workflow (`ci`)
- [ ] Maintenance (`chore`)

## Scope

<!-- Which part of the project is affected? (e.g., app/Tauri, CLI, packaging, scripts, CI, docs) -->
<!-- Note: content changes belong in RackRunner1/ToolsBoXMachine, not in contents/ or app/web/. -->

## How to Test

<!-- Describe the commands and manual checks used to verify this change -->
<!-- Example commands: cargo test --manifest-path cli/Cargo.toml; (cd app && npm run test:shim); ./scripts/prepare-web.sh; cargo check --manifest-path app/src-tauri/Cargo.toml -->

1.
2.
3.

Platforms and package formats tested:

- [ ] Linux (distribution: )
- [ ] Windows (version: )
- [ ] Package formats: [e.g. .deb, .rpm, .AppImage, Arch package, AUR, -setup.exe]

## Screenshot (if applicable)

<!-- Add a screenshot or video of the visual change -->

## Checklist

<!-- Check each item before requesting a review -->

- [ ] My commits follow the Conventional Commits format
- [ ] CLI tests pass (`cargo test --manifest-path cli/Cargo.toml`)
- [ ] JavaScript shim tests pass (`npm run test:shim` in `app/`)
- [ ] Rust formatting and clippy checks pass for the affected workspace(s)
- [ ] The Tauri app compiles
- [ ] Web assets are prepared successfully (`./scripts/prepare-web.sh`)
- [ ] The full build succeeds for the affected platform(s) (`npm run build` or `npx tauri build --bundles nsis`)
- [ ] I added or updated tests for behavior changes, or documented manual verification
- [ ] I tested the affected behavior manually
- [ ] I updated the documentation if needed
- [ ] My changes don't edit generated files (`contents/`, `app/web/`, `app/src-tauri/icons/`, build artifacts) or include content changes from ToolsBoXMachine
- [ ] My changes preserve the app's local/offline behavior and Tauri security configuration unless intentionally documented
- [ ] My changes are focused and contain no unrelated edits
- [ ] My code follows the project style (Rust formatting, `set -euo pipefail` in Bash scripts, LF endings)

## References

<!-- Add related issue numbers: Closes #123, Fixes #456 -->

Closes #
