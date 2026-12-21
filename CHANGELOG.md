# Changelog

## Unreleased

### Added

- Add CONTRIBUTING.md (2026-12-02, `d8ff2f2`)
- Add SECURITY.md (2026-12-02, `f87ef3e`)
- Add docs directory (2026-12-02, `b2f610a`)
- Add CHANGELOG.md (2026-12-02, `9f31870`)
- enhance aether.nvim with real implementation (2026-11-30, `926abb0`)
- Add See Also links and fix tools-sigmaos.sh permissions (2026-11-29, `e03ba9a`)
- Add missing component files (AGENTS.md, tools-sigmaos.sh, README) (2026-11-29, `66a2be0`)
- Implement Neovim plugin manager CLI replacing thin stub (2026-11-29, `1ff1ca5`)
- Add Wiki documentation link to README (2026-11-24, `57930c7`)
- Add AGENTS.md and COMPONENT.tomL for SigmaOS standards (2026-11-23, `a9d52bf`)
- Add standard cargo test CI workflow (2026-11-16, `13625a2`)
- Add README and LICENSE (2026-11-16, `a692602`)
- Add aether.nvim component domain model (2026-11-16, `08b17dd`)

### Fixed

- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `aa0c9db`)
- replace phantom Component boilerplate in main.rs with compiling entry (2026-11-17, `45e75d4`)
- Fix package name for crates.io validity (2026-11-16, `21adeea`)
- honor selection foreground and background in visual mode (#8) (2026-09-28, `7b64e5d`)
- Fix aether reload skipped by overzealous dedup (2026-05-18, `d93ef97`)

### Changed

- Write state atomically with owner-only permissions (2026-12-02, `3e8f7e8`)
- Document CLI usage in README (2026-11-29, `c25a5b0`)
- tools-sigmaos v2.1: dual manifest dep parsing + check command (2026-11-24, `876c809`)
- Upgrade tools-sigmaos.sh to v2 with interconnect commands (2026-11-24, `32bed2a`)
- SigmaOS fork branding (2026-11-23, `938b4d6`)
- Remove build artifacts and ignore target dir (2026-11-16, `bab44c6`)
- Update repository owner references (2026-08-27, `567efb7`)
- Support magenta and bright_magenta as aliases for purple (2026-06-03, `736fdc2`)
- Forward external spec reloads to lazy.nvim's reloader (2026-05-23, `386ff6f`)
- Always load known plugin highlight groups (2026-05-23, `5227b4b`)
- Reapply "Fire User LazyReload after theme reload" (2026-05-23, `e69a00c`)
- Revert "Fire User LazyReload after theme reload" (2026-05-23, `a99d98f`)
- Fire User LazyReload after theme reload (2026-05-23, `92ff1fc`)
- Drop terminal-refresh hack; match tokyonight's behavior (2026-05-23, `a8c006f`)
- Close cached lazygit terminal on palette change (2026-05-23, `51252ac`)
