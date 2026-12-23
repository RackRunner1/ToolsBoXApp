# Contributing to ToolsBoXApp

Thanks for your interest in improving ToolsBoXApp.

ToolsBoXApp brings ToolsBoXMachine to the desktop as a Tauri application. It
runs locally, embeds the website content in the binary, and ships the `tbxa`
(alias `tbxm`) command for updates and removal. Contributions are welcome for
the Tauri app, the CLI, Linux and Windows packaging, AUR files, scripts, CI,
tests, and documentation.

By participating in this project, you agree to follow the
[Code of Conduct](CODE_OF_CONDUCT.md).

## Getting help

For questions, ideas, general help, bugs, and security reports, use the channels
listed in the README: [Getting Help and Contributing](README.md#getting-help-and-contributing).

## Reporting bugs

A useful bug report includes:

- what you expected to happen and what happened instead;
- steps to reproduce the problem;
- your operating system and version, desktop environment, and architecture;
- the ToolsBoXApp version or release tag (for example from the installer or
  release page);
- how the app was installed: `.deb`, `.rpm`, AppImage, Arch package, AUR, or
  Windows installer;
- relevant error output, console messages, or logs;
- for `tbxa` / `tbxm` issues, the command you ran and its output.

Remove personal data, tokens, credentials, and private site contents before
posting. Do not include sensitive files in public issues.

## Reporting security issues

Do not open a public issue for security vulnerabilities.

Report them privately using either of these channels:

- email: [security@tbxm.org](mailto:security@tbxm.org);
- the [Security tab](https://github.com/RackRunner1/ToolsBoXApp/security) of
  `RackRunner1/ToolsBoXApp` (GitHub private vulnerability reporting).

Include a description of the issue, its impact, and steps to reproduce it when
possible. Reports will be handled privately and coordinated before any public
disclosure.

## Scope and project boundaries

ToolsBoXApp is a lightweight desktop shell around ToolsBoXMachine content.
Contributions that fit the project include:

- the Tauri app in `app/` (Rust integration, window behavior, JavaScript shim,
  embedded content handling);
- the `tbxa` / `tbxm` CLI in `cli/` (update and uninstall commands);
- Linux packaging (`.deb`, `.rpm`, `.AppImage`, Arch package) and Windows
  installer (NSIS);
- AUR packaging files and the update script;
- Bash scripts, icons, desktop metadata, and GitHub workflows;
- tests and documentation.

### Content comes from ToolsBoXMachine

The `contents/` directory is synchronized from
[RackRunner1/ToolsBoXMachine](https://github.com/RackRunner1/ToolsBoXMachine).
Do not edit `contents/` or `app/web/` by hand, and do not open pull requests
that change generated content in this repository. Changes to tools, pages,
styles, or other website content must be contributed upstream to
ToolsBoXMachine.

App-specific transformations applied after synchronization, such as removing
website-only navigation links from the embedded copy, belong in
`scripts/apply-app-changes.sh`.

For larger changes or changes to the project direction, open an issue or use
the discussions listed in the README before starting significant work. Areas
to discuss first include:

- macOS support or additional package formats;
- adding network services, telemetry, analytics, or tracking to the app;
- adding or replacing major dependencies, frameworks, or the Tauri stack;
- weakening the Tauri CSP or capability permissions in
  `app/src-tauri/tauri.conf.json` and `app/src-tauri/capabilities/`;
- changing release automation, versioning, or AUR publication;
- significant behavior changes to the update or uninstall CLI commands.

These topics are not permanently closed, but they should be agreed on before
implementation work starts.

## Development setup

ToolsBoXApp is developed for Linux and Windows. macOS is not supported.

Requirements:

- Rust stable with Cargo. The CLI declares a minimum of Rust 1.77.2; the Tauri
  app declares Rust 1.94.
- Node.js 22 and npm, used for the Tauri CLI, asset preparation commands, and
  the JavaScript shim tests.
- Python 3 for the repository scripts, with Pillow installed for icon
  generation.
- System tools used by the build and packaging scripts: `bash`, `git`, `curl`,
  `rsync`, `zstd`, and `dpkg-deb` when building the Arch package on a
  Debian-based system. RPM tooling is needed for RPM packages.
- On Debian/Ubuntu, the Tauri system dependencies used by the CI workflow:

```sh
sudo apt-get update
sudo apt-get install -y \
  build-essential curl wget file \
  libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev \
  libwebkit2gtk-4.1-dev \
  rpm rsync python3-pil zstd
```

On Windows, the build scripts are Bash scripts and are run by CI with Bash and
a `python3` command available on `PATH`. Use Git Bash or an equivalent setup,
Rust, Node.js 22, Python 3 with Pillow, and the Tauri NSIS prerequisites.

Some files require LF line endings (`scripts/*.sh`, desktop files, and other
text files covered by `.gitattributes`). Keep LF endings when editing from
Windows.

### Fork and clone

Fork the repository on GitHub, then clone your fork:

```sh
git clone git@github.com:<your-username>/ToolsBoXApp.git
cd ToolsBoXApp
git remote add upstream git@github.com:RackRunner1/ToolsBoXApp.git
```

Create a topic branch:

```sh
git checkout -b fix/update-check
```

Do not push directly to `main`.

### Prepare and run locally

Install the JavaScript dependencies and prepare the embedded web assets:

```sh
cd app
npm install --no-audit --no-fund
npm run web
npm run dev
```

`npm run web` copies `contents/` into `app/web/` and applies the app-specific
changes from `scripts/apply-app-changes.sh`. `app/web/` is generated and
ignored except for `.gitkeep`.

To test content from a newer ToolsBoXMachine revision, you can synchronize
locally:

```sh
./scripts/sync-contents.sh
./scripts/prepare-web.sh
```

Do not commit the resulting generated changes to `contents/` or `app/web/` in
a ToolsBoXApp pull request. Content changes belong in ToolsBoXMachine and are
synchronized automatically by the release workflow.

### Build

Linux bundles (`.deb`, `.rpm`, `.AppImage`):

```sh
cd app
npm run build
```

Windows installer (NSIS):

```sh
cd app
npx tauri build --bundles nsis
```

The CLI:

```sh
cargo build --release --manifest-path cli/Cargo.toml
```

Arch package (requires a built `.deb` and `dpkg-deb` plus `zstd`):

```sh
./scripts/build-arch-pkg.sh 2026.1.1
```

Icons from the content logo:

```sh
cd app
npm run icons
```

Generated icons are not committed.

## Checks before opening a pull request

Run the relevant checks from the repository root.

```sh
cargo test --manifest-path cli/Cargo.toml
cargo fmt --manifest-path cli/Cargo.toml -- --check
cargo clippy --manifest-path cli/Cargo.toml

(cd app && npm run test:shim)

./scripts/prepare-web.sh
cargo fmt --manifest-path app/src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path app/src-tauri/Cargo.toml
cargo check --manifest-path app/src-tauri/Cargo.toml

cd app && npm run build
```

On Windows, run the NSIS build instead of the Linux bundle command:

```sh
cd app
npx tauri build --bundles nsis
```

Also test the behavior you changed manually. Run the app with `cd app && npm run
dev` from the repository root and exercise the affected screens and flows. The
CLI can modify installed packages, so test update/uninstall changes in a
disposable environment or virtual machine when possible, and document any
manual testing that could not be performed.

Required before opening a pull request:

- CLI tests pass;
- JavaScript shim tests pass;
- Rust formatting and clippy checks pass for the affected workspace;
- the Tauri app compiles;
- the full build succeeds for the platform you are testing;
- web assets are prepared successfully;
- affected behavior has been tested manually.

## Tests

Every code change that affects behavior must include an automated test or a
clear manual verification procedure in the pull request. Add or update tests
for the CLI in `cli/` and for the JavaScript shim in
`app/src-tauri/src/shim.test.js` when their behavior changes. Keep tests
deterministic and free of external network dependencies.

Documentation, packaging metadata, and CI-only changes do not require new
tests, but all relevant checks must still pass.

## Coding guidelines

- Keep the app lightweight, local-first, and usable offline once installed.
  Do not add telemetry, analytics, trackers, or unnecessary network calls.
- Preserve the security model in `tauri.conf.json` and
  `app/src-tauri/capabilities/`. Do not broaden file-system, asset-protocol, or
  CSP permissions without a clear reason and maintainer agreement.
- Keep Tauri-related dependency versions pinned as they are in
  `Cargo.toml` unless a dependency update is the purpose of the pull request.
  Discuss new crates or npm packages before adding them.
- Preserve the `tbxa` and `tbxm` alias behavior and the update/uninstall
  contracts documented in the README.
- In Bash scripts, use `set -euo pipefail`, quote paths, and resolve the
  repository root relative to the script when appropriate.
- Keep `scripts/apply-app-changes.sh` as the place for app-specific changes to
  synchronized website assets rather than editing `app/web/`.
- Update the README when installation, packaging, commands, or user-facing
  behavior changes.
- Write code, comments, documentation, commit messages, issues, and pull
  requests in English.

### Generated and automated files

Do not edit these files by hand unless the change is specifically about the
generation tooling:

- `contents/` — synchronized from `RackRunner1/ToolsBoXMachine`;
- `app/web/` — generated by `scripts/prepare-web.sh` (only `.gitkeep` is
  tracked);
- `app/src-tauri/icons/` and `app/src-tauri/fallback-logo.png` — generated by
  `scripts/generate-icons.sh`;
- build outputs and dependencies: `target/`, `app/src-tauri/target/`,
  `app/src-tauri/gen/`, `cli/target/`, `artifacts/`, `node_modules/`,
  `package-lock.json`.

## Packaging contributions

Packaging pull requests are welcome when they include local verification.

- Linux bundles: build with `cd app && npm run build`, then confirm the
  `.deb`, `.rpm`, and `.AppImage` outputs contain the app binary, desktop file,
  and the `tbxa` / `tbxm` CLI entries.
- Arch package: build the `.deb` first, then run
  `./scripts/build-arch-pkg.sh <version>` and check the generated
  `.pkg.tar.zst`.
- Windows: build with `cd app && npx tauri build --bundles nsis` and test the
  installer when possible.
- AUR: `aur/toolsboxapp-bin/PKGBUILD` and `.SRCINFO` are updated by
  `scripts/update-aur.sh` during releases. Keep both files in sync when
  changing the script or package metadata. Do not push to the AUR repository
  with `--push` unless you are the maintainer or explicitly authorized.

Mention which package formats and platforms you tested in the pull request.

## Releases and versioning

Releases are built and published automatically by
`.github/workflows/daily-release.yml` on a daily schedule and through manual
`workflow_dispatch` runs. The workflow synchronizes content from
ToolsBoXMachine, prepares web assets, runs tests, builds Linux and Windows
packages, creates the dated GitHub release (tag `YYYYMMDD`, version `YYYY.M.D`),
and updates the AUR package.

Do not manually bump release versions, edit generated release files, or create
release tags in a pull request. Version injection and tagging are handled by
the workflow. Changes to the release workflow itself are welcome, but should
be explained clearly and tested carefully.

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org/) for every
commit. Commit messages must be in English.

Format:

```text
<type>[(scope)]: <summary>
```

Common types: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `style`,
`ci`, `build`, `chore`, `remove`.

Examples:

```text
feat(cli): add clear progress output to update
fix(app): handle missing web assets on startup
build(packaging): include desktop file in arch package
ci(release): verify package checksums
docs: document local development setup
test(cli): cover install failure handling
```

Keep commits atomic and focused. Use a breaking-change marker (`!` or a
`BREAKING CHANGE:` footer) when a change breaks existing behavior or
configuration. The `chore(contents): ...` commits are created by release
automation and should not be used for manual content changes.

## Pull requests

- Open pull requests against `main` from a branch in your fork.
- Keep pull requests small and focused: one subject per pull request, without
  unrelated changes.
- Write a clear description explaining what changed, why, and how it was
  tested, including the platforms and package formats validated.
- Linking an issue is recommended, especially for larger changes or new
  behavior. Open an issue to discuss significant changes before implementing
  them.
- Keep your branch up to date with `main` from the upstream repository before
  opening and updating the pull request (rebase is preferred).
- Make sure all required checks above pass locally; there is no separate
  pull-request CI workflow, so maintainers may run the same checks or trigger
  the build workflow to verify your change.
- Push updates to your branch and address review feedback.

Draft pull requests are welcome for early feedback on work in progress.

## Review and response times

ToolsBoXApp is maintained on a best-effort basis. There is no guaranteed
response time for issues or pull requests; reviews depend on maintainer
availability. Thank you for your patience.

## License

ToolsBoXApp is released into the public domain under the [Unlicense](LICENSE).
There is no CLA to sign. By contributing, you agree that your contributions are
provided under the same Unlicense.
