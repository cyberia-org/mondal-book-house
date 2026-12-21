# 📚 Mondal Book House — Pure Rust + WebAssembly

All-screen responsive (`320px`–`2560px`) landing page for **Mondal Book House** (`Medical Book Store`), built with pure Rust + WebAssembly (`wasm-bindgen`).

- **Live Site**: https://cyberia-org.github.io/mondal-book-house/
- **Verified Location**: `Mohunbagan Ave, B-Zone, Durgapur, West Bengal 713205` (`H8FM+V5`)
- **Phone**: `094746 40205`
- **Google Maps**: https://maps.app.goo.gl/xEsZJGU9Mqa4c4Bx5?g_st=ac
- **COCOMO II.2000 Report**: [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md) | [Web Report](https://cyberia-org.github.io/mondal-book-house/cocomo.html)

## Workspace

- `crates/bookhouse-core` — Pure Rust listing metadata, medical-book catalog filtering, reading-list counter, and viewport tier detection (`xs`, `mobile`, `tablet`, `desktop`, `ultrawide`).
- `crates/bookhouse-wasm` — `wasm-bindgen` exports consumed by `web/app.js`.
- `web/` — Responsive storefront UI with self-hosted 16:9 editorial illustration.
