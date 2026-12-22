# Apply replacements

## Overview

The **Apply replacements** workflow applies a replacements bundle to this
repository with the mdix-scaffold scripts. A bundle is a manifest plus an
archive of files, and the workflow writes them to their real paths and commits
the result.

## Folder layout

- `.mdix/replacements/replacements.mdix` - the manifest. It sets `target_root` and the
  `overrides::` entries.
- `.mdix/replacements/<name>.tar.gz` - the bundle. Members sit at their real
  repository paths, so `holll/src/lib.rs` lands at `holll/src/lib.rs`.

Files at the repository root (`Cargo.toml`, `Cargo.lock`, `README.md`) cannot be
told apart from the same names in game folders. They go in the archive under a
unique name such as `ROOT_Cargo.toml`, and the manifest maps each one:

```
overrides::
  target("ROOT_Cargo.toml", "Cargo.toml")
```

Keying an override on a bare name like `Cargo.toml` would also catch every
nested `Cargo.toml`, which is why the `ROOT_` names exist.

## Running

Upload the manifest and the archive to `.mdix/replacements/`, open the Actions tab,
select **Apply replacements**, and choose **Run workflow**. Dry run is the
default and lists what would be created or replaced. Set it to `false` to write
and commit.

| Input | Default | Meaning |
| --- | --- | --- |
| `template` | `.mdix/replacements/replacements.mdix` | Manifest path |
| `dry_run` | `true` | Preview only |
| `file_strategy` | `overwrite` | `overwrite`, `skip`, `backup`, or `rename` |
| `delete_processed_archives` | `false` | Delete the archive after a clean apply |

A push that touches `.mdix/replacements/` starts a dry run only. Uploading a new
archive under the same file name replaces the old one, so an archive with an old
layout is not applied twice.

## Modules

### `.github/workflows/apply replacements.yml`

**What it does:** Clones the repository, fetches the scaffold scripts from
`Mid-D-Man/mdix-scaffold`, validates the manifest, applies it, and on a real run
commits and pushes the change to the branch the run started on. The log is also
written to the run summary.

**Decisions:**
- It does not call the shared `generate-structure.yml` workflow. That workflow
  checks out with `actions/checkout`, which cannot fetch this repository's
  SHA-256 commit IDs.
- Git is used directly. It reads the object format from the server on clone, and
  the token is passed as a request header, so it is not stored in the clone's
  remote URL.
- The scaffold scripts come from the `main` branch of mdix-scaffold, as in the
  shared workflow.
- A pass with nothing to change commits nothing.

## CI and Workflows

- `.github/workflows/ci.yml` does not run after an apply. Pushes made with the
  workflow token do not start other workflows, so run **Rust CI** by hand from
  the Actions tab.

## Fixes and Problems

### `.github/workflows/apply replacements.yml`
- The first run used the shared workflow and failed in `actions/checkout`: it
  tried to fetch a 64 character commit ID into a SHA-1 repository and git
  reported that it could not find the remote ref.
- An earlier version defaulted to a `replacements/` folder at the repository
  root. Manifest validation then failed with a file-not-found error, because the
  manifest lives in `.mdix/replacements/`. The defaults match the shared
  workflow again.
