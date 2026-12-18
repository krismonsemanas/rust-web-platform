# Rust Web Platform

Fondasi aplikasi web modular berbasis Rust, Axum, dan Tokio. Pengorganisasian folder mengambil inspirasi dari Laravel agar tanggung jawab kode mudah ditemukan, sambil mengikuti sistem module dan kebiasaan Rust.

## Arsitektur saat ini

Alur startup aplikasi:

1. `src/main.rs` menjalankan bootstrap konfigurasi.
2. `src/bootstrap/app.rs` membaca `.env` dan membangun `Config`.
3. `src/bootstrap/logging.rs` menginisialisasi logging.
4. `AppState` dibuat dari konfigurasi aplikasi.
5. `src/http/server.rs` menjalankan HTTP server.
6. `src/http/router.rs` merangkai route API, middleware tracing, dan state.
7. `src/routes/api.rs` mencocokkan method dan path ke controller.

Route menentukan endpoint dan controller tujuan. Controller menangani request dan menghasilkan response.

## Struktur source saat ini

```text
src/
├── app/
│   ├── http/
│   │   ├── controllers/
│   │   │   ├── health_controller.rs
│   │   │   ├── mod.rs
│   │   │   └── root_controller.rs
│   │   └── mod.rs
│   ├── mod.rs
│   └── state.rs
├── bootstrap/
│   ├── app.rs
│   ├── logging.rs
│   └── mod.rs
├── config/
├── foundation/
│   ├── mod.rs
│   └── paths.rs
├── http/
│   ├── mod.rs
│   ├── router.rs
│   └── server.rs
├── routes/
│   ├── api.rs
│   └── mod.rs
├── lib.rs
└── main.rs

tests/
├── http.rs
├── integration/
│   └── http/
│       └── health.rs
└── unit/
    ├── app/
    │   └── app_state.rs
    ├── bootstrap/
    │   ├── app.rs
    │   └── logging.rs
    ├── config/
    └── foundation/
        └── project_paths.rs
```
