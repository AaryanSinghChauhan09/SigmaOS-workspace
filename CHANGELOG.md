# Changelog

## Unreleased

### Added

- Add CONTRIBUTING.md (2026-12-02, `c04956b`)
- Add SECURITY.md (2026-12-02, `f6f8694`)
- Add docs directory (2026-12-02, `b8e3e6f`)
- Add CHANGELOG.md (2026-12-02, `ba11496`)
- Add See Also links and fix tools-sigmaos.sh permissions (2026-11-29, `02f5af5`)
- Add missing component files (AGENTS.md, tools-sigmaos.sh, README) (2026-11-29, `0ce7a6f`)
- Implement real CLI replacing thin scaffold entry point (2026-11-29, `34a89bd`)
- Add .gitignore policy: *.md files moved to Wikis (2026-11-20, `65391cc`)
- elevate maturity to Implemented with #![forbid(unsafe_code)] and AAA tests (2026-11-19, `7444b30`)
- Add standard cargo test CI workflow (2026-11-16, `5489025`)
- Add README and LICENSE (2026-11-16, `b37acfb`)
- Add mkinitramfs bin: sysroot dir -> bootable cpio initramfs image (2026-11-06, `e654599`)

### Fixed

- repair/complete COMPONENT.toml description (2026-12-01, `a471d44`)
- replace phantom Component boilerplate in main.rs with compiling entry (2026-11-17, `8d54ace`)

### Changed

- drop three never-published members; fix member test (2026-12-08, `cb1d30d`)
- Normalize license to GPL-3.0-or-later (2026-12-02, `190ce6a`)
- Update Cargo.lock (2026-12-01, `2e97719`)
- Document CLI usage in README (2026-11-29, `bdc732c`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `12eb1c6`)
- remove 1 dead orphan modules (unreachable scaffold files) (2026-11-21, `4e4688c`)
- Remove wiki staging files (docs live in GitHub Wiki) (2026-11-21, `e06f8c1`)
- Initial wiki content for SigmaOS-SigmaOS-workspace component (2026-11-20, `b597d5f`)
- Initial wiki content for SigmaOS-SigmaOS-workspace component (2026-11-20, `4433faa`)
- Include interrupt+allocators: add crates/SigmaOS-kernel dep-resolution symlink (2026-11-06, `7ebf75b`)
- SigmaOS-workspace: cargo workspace unifying 11 core component repos via crates/ symlinks (2026-11-06, `7a79186`)
