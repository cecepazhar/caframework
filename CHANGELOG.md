# Changelog

All notable changes to CAFramework will be documented in this file.

## [Unreleased]
### Added
- Splash screen berbentuk kartu bersudut bulat, diatur lewat `[splash]` di app.toml (tampil 3–5 detik, menampilkan versi). Desktop memakai jendela splash terpisah yang transparan, lalu jendela utama tampil maximized. Android dan web memakai overlay dengan kartu yang sama.
- Command `splash_ready` dan `splash_step`.
- `app.css` mengimpor `@cecepazhar/caui/caui.css` (caui ≥ 1.4.0), sehingga kelas di komponen CAUI ikut terbangun.

### Fixed
- `new-app`: menerima folder tujuan berupa repo kosong (`.git`, README, LICENSE tidak ditimpa); nama aplikasi yang diawali "CAF" tidak lagi rusak; identifier `com.fathforce.caframework` kini benar-benar diganti; berkas `.html`/`.js`/`.css` ikut diganti namanya; berkas yang belum di-commit ikut tersalin; logo milik aplikasi baru ikut disalin; fixture tes tidak lagi dibuang.
- Generator binding TS tidak lagi menjadikan parameter yang disuntik Tauri (`Window`, `AppHandle`, `State`) sebagai argumen.

## [0.1.0-dev] - 2026-10-04
### Added
- Multi-profile architecture with RBAC permissions and PIN unlock.
- SQLCipher encryption with Argon2id DEK key-wrapping & BIP-39 recovery phrases.
- Svelte 5 runes UI with dark/light theming, titlebar controls, and i18n dictionaries.
- Generic AI context scrubber and assistant panel.
- Generic sync table structures with UUIDv7 IDs, monotonic revs, and change_log audit triggers.
- `caf-xtask` developer tooling (`codegen`, `guard`, `new-app`).

### Architecture
- Decoupled terminal and networking modules into clean, generic modular slices.
- Rewrote vault initialization with secure dual-slot key-wrapping.
- Ported frontend stores to Svelte 5 Runes.
