# Commit & Changelog Conventions

The changelog is generated from commits by the release workflows
(`.github/workflows/_release.yml` for a release,
`.github/workflows/changelog-preview.yml` for a pull request preview) using
the `conventional-changelog-conventionalcommits` preset through
`TriPSs/conventional-changelog-action`. The only custom configuration is
`.github/.config.cjs`, which overrides the version bump calculation; the
preset itself is stock.

## Commit message format

Write commits in [Conventional Commits](https://www.conventionalcommits.org/)
format:

```text
<type>(<scope>): <subject>
```

- `type` — the type of change (see below)
- `scope` — optional; the part of the codebase you changed
- `subject` — a short description of the change

The type decides the changelog section. The scope shows in the entry. The
subject becomes the entry text.

Example:

```text
feat(api): add user search endpoint
fix(parser): handle empty input
```

## Which commits appear

These types create changelog entries:

| Type | Section heading | Meaning |
|------|-----------------|---------|
| `feat` | Features | A new user-facing feature |
| `fix` | Bug Fixes | A bug fix |
| `perf` | Performance Improvements | A performance improvement |
| `revert` | Reverts | A reverted change |

These types do NOT create entries:

```text
docs, style, chore, refactor, test, build, ci
```

The exclusion is intentional. These commits appear often, and including
them hides the user-facing entries. They still count toward the version
bump (see below).

Breaking commits additionally appear under a Breaking Changes heading in
the generated entry.

## Bump control

The bump type comes from the custom `whatBump` in `.github/.config.cjs`:

| Subject | Bump |
|---------|------|
| `chore!(major): ...` | major |
| `chore!(minor): ...` | minor |
| anything else | patch |

Example: `chore!(major): drop the legacy config format` bumps the version
to the next major but creates no entry.

This repo is a single crate: the version lives in the `version` field of
`Cargo.toml` at the repository root, and the release workflow's
patch-version step rewrites it. There are no per-member versions to bump
independently. Commit scope is a human-readable convention; it has no
effect on the bump logic.

## Per-repo changelog mode

Each project chooses how its `CHANGELOG.md` is maintained. Create a
`.github/changelog-mode` file in the project repo. The file holds one word:
`auto` or `manual`. A missing file means `auto` (this repo currently has
no such file, so it runs in auto mode).

**auto** (default) — the release workflow regenerates `CHANGELOG.md` from
the commits and commits it on the release branch.

**manual** — the release workflow does NOT generate `CHANGELOG.md`. On
release, `.github/scripts/materialize-unreleased.cjs` renames the topmost
`## [Unreleased]` section to `## <version> (<date>)` for the release body.
Version bumping and tag creation still happen automatically. On a pull
request, the preview shows the materialized release body (the
`## [Unreleased]` section renamed to `## <version> (<date>)`), matching
what the release will post.

If the topmost section is not `## [Unreleased]` (or the file has none), the
tooling inserts one before materializing it. The inserted section is then
renamed in the same release, so the release body is just the version
heading; it never shows a previous release's notes. Add and populate a
`## [Unreleased]` section during development so the preview and release
body carry the real entries.

## Generated vs manual

| Aspect | auto | manual |
|--------|------|--------|
| `CHANGELOG.md` | generated and committed by the release | hand-written; `[Unreleased]` header renamed to version + date by the release |
| GitHub release body | generated changelog | renamed `[Unreleased]` section (version + date) |
| PR preview | changelog preview with the next version | materialized release body (the `[Unreleased]` section renamed to `## <version> (<date>)`) |
| Version bump and tag | automatic | automatic |

On every pull request, the preview workflow posts the generated changelog
for the next version as a comment. In auto mode a maintainer can replace
that preview text with an `## Override Changelog` section in the PR
description or in a comment on the PR; the bot uses the latest maintainer
comment that contains the section.