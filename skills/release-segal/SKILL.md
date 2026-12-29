---
name: release-segal
description: Prepare or publish a Segal release, including the paired Rust crates, Git tag, GitHub release and registry consumer verification. Use for Segal release requests or resuming a partial release.
---

# Release Segal

Follow the scope authorized by the maintainer. For preparation only, stop at the PR.
Publishing a crate is irreversible. Before resuming, read back the registry, remote
tag and GitHub release. Skip matching steps and stop on conflicting versions,
checksums or commits. Never move an existing release tag.

## Prepare the version PR

Start from updated main. Set V to the requested version without the v prefix.
Update both package versions and the root segal-cpui-macros dependency version,
keeping its macros path. Run `cargo check --workspace` and inspect Cargo.lock for
only the two workspace version changes. Keep unrelated upgrades separate and
respect the [14-day rule](../../docs/generic-design-system.md). Check README
examples and package descriptions. Date the CHANGELOG.md section and include
breaking changes and migration guidance. Save the section body outside the tree
as release notes. Run the checks below and open a PR to main.

## Verify the final commit

After merge, fetch origin/main and check out the merged release SHA in a clean
worktree. Record `SHA=$(git rev-parse HEAD)`. Verify the two versions, release
notes and successful CI for that SHA, including Windows and renders. With mise
activated, run all of these again on that commit. Stop on any failure or dirty tree.

```sh
cargo fmt --all --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --locked
cargo deny --locked check
mise run check:repo
git status --porcelain
```

## Publish in dependency order

Confirm the crates.io account has publishing rights with `cargo owner --list` for
each package. Check the exact version on crates.io before each upload. Keep the
same clean SHA throughout. Run one command at a time.

1. `cargo publish --locked -p segal-cpui-macros`
2. Read back the macro version and wait until the registry index serves it.
   Cargo resolves the published macro dependency when packaging the library.
3. `cargo publish --locked -p segal-cpui`
4. Read back the library version too. Examples and integration tests are excluded
   by the root package include list. Investigate other packaging warnings.

For each crate, GET `https://crates.io/api/v1/crates/<crate>/<V>` with an
identifying User-Agent. Check version.num equals V and version.yanked is false.
Save version.checksum. Inspect the downloaded .crate archive's
`.cargo_vcs_info.json` and compare git.sha1 with SHA. If an upload times out,
check the API and index again before retrying.

## Tag and release

Create an annotated tag on the verified commit and push only that tag.

```sh
git tag -a "v$V" "$SHA" -m "Segal $V"
git push origin "refs/tags/v$V"
git ls-remote origin "refs/tags/v$V^{}"
```

Require the peeled remote SHA to match. Set NOTES to the saved notes path.
Run `gh release create "v$V" --verify-tag --title "Segal $V" --notes-file "$NOTES"`.
Read back `gh release view "v$V" --json tagName,name,body,isDraft,isPrerelease,url`.
Compare the tag, title and body with the intended release and verify publication
and prerelease status.

## Verify a fresh install

Segal is a library. Outside the checkout create a new binary project with no
lockfile, path dependencies or patches. Copy examples/gallery.rs to src/main.rs.
Use the README's segal-cpui version requirement and the exact cpui version from
the release manifest. From the consumer directory, with the pinned Rust toolchain
on PATH, run in a separate shell with empty directories.

```sh
export CARGO_HOME="$(mktemp -d)"
export CARGO_TARGET_DIR="$(mktemp -d)"
cargo build
cargo tree --locked
```

Require both Segal packages to resolve from crates.io at V. Compare each
Cargo.lock checksum and the SHA-256 of each cached .crate under
`$CARGO_HOME/registry/cache` with the saved API checksum. Report the PR,
SHA, check results, both registry URLs, remote tag, GitHub release URL,
consumer results and any pending showcase deployment.
