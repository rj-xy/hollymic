# Releasing

GitHub repo [rj-xy/hollymic](https://github.com/rj-xy/hollymic) since 2026-11-24 (default branch `staging`, personal account `rj-xy`; in `~/rj-xy` always use `GH_TOKEN="$(gh auth token --user rj-xy)"`). CI builds a Linux tarball artifact on every push. Releases since 2026-11-29: [.github/workflows/release.yml](../.github/workflows/release.yml).

## Rules

- **Releases are immutable, and every release increases the version** (RJ, 2026-11-29). Never edit, re-upload or delete a published release, and never move or reuse a tag. A fix is a new release with a higher version. The workflow refuses a version that already exists or isn't higher than the latest release, and the repo has GitHub's immutable releases turned on (2026-11-29), so a published release's assets and tag can't change.

## Make a release

1. Bump `version` in `Cargo.toml` (and run `cargo build` so `Cargo.lock` follows), commit, push `staging`.
2. Start the Release workflow, either way:
   - tag and push: `git tag v0.1.0 && git push origin v0.1.0` (the tag must match `Cargo.toml`)
   - or GitHub → Actions → Release → Run workflow (it tags the commit `v<version>` itself)
3. It checks the version (and that the release doesn't exist yet), runs the tests and `scripts/package.sh` on `ubuntu-22.04` (x86_64) and `ubuntu-22.04-arm` (aarch64), then publishes the release with both `.tar.gz` files and their `.sha256`, install notes and GitHub's generated change list.

Then the one-liner installs it:

```bash
curl -fsSL https://raw.githubusercontent.com/rj-xy/hollymic/staging/install.sh | bash
```

`install.sh` picks the first of: `--file`; a tarball in the current folder or its `dist/` (a local build); the latest release (`download_latest`); a tarball in `~/Downloads`. A copy left in `~/Downloads` comes last, so it can't win over a newer release when updating.

## The tarball

```bash
scripts/package.sh            # builds target/release, writes dist/hollymic-<version>-<os>-<arch>.tar.gz and .sha256
bash install.sh --file dist/hollymic-0.1.0-linux-x86_64.tar.gz
```

It holds `hollymic`, `install.sh`, `README.md`, `VERSION`, `icons/hollymic-<size>.png`, and on Linux `hollymic.desktop` and `70-hollymic.rules`.

Built on Ubuntu 22.04 so it links against an older glibc and runs on older distros. The aarch64 build is compiled and tested in CI only, not on real hardware. No macOS builds until macOS works (see [WIP.md](WIP.md#macos)).
