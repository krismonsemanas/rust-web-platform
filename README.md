# Rust Web Platform

Fondasi aplikasi web modular berbasis Rust, Axum, dan Tokio. Organisasi foldernya mengambil inspirasi dari Laravel agar tanggung jawab kode mudah ditemukan, sambil mengikuti sistem module dan kebiasaan Rust.

Struktur ini terinspirasi Laravel, bukan salinan framework Laravel.

## Alur aplikasi

1. `main.rs` memulai startup.
2. `foundation/bootstrap.rs` membaca environment dan membangun konfigurasi.
3. `foundation/logging.rs` menginisialisasi logging.
4. `AppState` dibuat dari konfigurasi dan dibagikan ke router.
5. `http/server.rs` menjalankan server.
6. `http/router.rs` merangkai route API, middleware tracing, dan state.
7. `routes/api.rs` mencocokkan method dan path ke controller.

Route menentukan endpoint dan controller yang menangani request. Controller memproses request lalu menghasilkan response.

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
├── config/
├── foundation/
│   ├── bootstrap.rs
│   ├── logging.rs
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
    ├── config/
    └── foundation/
```
