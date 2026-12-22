# Repository Documentation

Put library-wide conventions, workspace policies, and repository workflows in
this root `docs/` directory. Put design, architecture, systems, and build
details for an individual game in that game's own `docs/` directory.

## Repository-wide documents

- [Documentation and commenting guidelines](DOCUMENTATION_AND_COMMENTING_GUIDELINES.md)
- [Repository CI](repository-ci.md)
- [Android build](android-build.md)
- [Apply replacements](apply-replacements.md)

The root ignore rules exclude generated `build/` output while preserving
game-owned `docs/build/` documentation.
