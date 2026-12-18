# Malang Tani Backend (Rust)

REST API toko pertanian Malang Tani: Rust + axum + sqlx + PostgreSQL (Neon). Menggantikan backend NestJS lama.

## Menjalankan

Pengembangan memakai **Postgres lokal**, bukan Neon (Neon dipakai bersama; jangan diisi data uji). Buat database lokal sekali:

```bash
createdb malang_dev && psql -d malang_dev -f docs/skema-dasar-lokal.sql
```

```bash
cp .env.example .env      # DATABASE_URL=postgres://localhost/malang_dev, isi JWT_SECRET (min. 32 karakter), ADMIN_PASSWORD
cargo run                 # http://localhost:4000/api
cargo test                # unit test ringan (slugify, Argon2, JWT, aturan status)
cargo fmt --check && cargo clippy --all-targets -- -D warnings   # wajib hijau sebelum review
```

Saat start, server menjalankan `migrations/` (hanya menambah, idempoten) dan membuat admin pertama dari
`ADMIN_USERNAME` / `ADMIN_PASSWORD` bila username itu belum ada. Tidak ada data contoh (seed).
Nilai `.env` yang mengandung spasi harus diberi tanda kutip.

FE dan CMS: `NEXT_PUBLIC_API_URL=http://localhost:4000/api`.

## Endpoint (awalan `/api`)

| Metode | Path | Akses |
|---|---|---|
| GET | `/health` | publik |
| POST | `/auth/login` → `{access_token, user}` | publik |
| GET | `/auth/me` | admin |
| GET | `/categories`, `/categories/{id}` | publik |
| POST, PUT/PATCH, DELETE | `/categories`, `/categories/{id}` | admin |
| GET | `/products?search=&category=<slug>`, `/products/{id}`, `/products/slug/{slug}` | publik (admin juga melihat produk nonaktif) |
| POST, PUT/PATCH, DELETE | `/products`, `/products/{id}` | admin |
| POST | `/orders` | publik |
| GET | `/orders`, `/orders/{id}` | admin |
| PUT/PATCH | `/orders/{id}/status` (`MENUNGGU`, `DIPROSES`, `SELESAI`, `BATAL`) | admin |

JSON camelCase. Error selalu `{"message": "..."}`.

## Aturan penting

- **Stok:** berkurang saat pesanan dibuat, dalam satu transaksi dengan `SELECT … FOR UPDATE` (urut id).
  Dikembalikan satu kali saat `BATAL`.
- **Status pesanan:** `MENUNGGU → DIPROSES → SELESAI` (boleh langsung `SELESAI`); `BATAL` dari `MENUNGGU`/`DIPROSES`.
  `SELESAI` dan `BATAL` final (409 bila diubah).
- **Skema database** mengikuti tabel Neon yang sudah ada (snake_case; status di DB huruf kecil, `dibatalkan` = `BATAL`).
  Migrasi hanya menambah tabel `users`, kolom `products.emoji`, `categories.description`.
- Rahasia hanya dari variabel lingkungan; server menolak start tanpa `JWT_SECRET` (min. 32 karakter) dan `DATABASE_URL`.

## Untuk tim

- Aturan clean code dan keamanan (wajib): [docs/aturan-kode.md](docs/aturan-kode.md)
- Keputusan, pertanyaan terbuka, dan backlog: [docs/keputusan-dan-backlog.md](docs/keputusan-dan-backlog.md)

## Deploy

Cloud Run: lihat [docs/deploy-cloud-run.md](docs/deploy-cloud-run.md). Commit `Cargo.lock` (Dockerfile memakai `--locked`).

## Keamanan (ringkas)

- Tanpa `unsafe` (`#![forbid(unsafe_code)]`); clippy menolak `unwrap`/`expect`/indeks/`panic`/cast yang bisa terpotong (`cargo clippy --all-targets`).
- Batas: body 256 KB, 50 barang x qty 1000 per pesanan, request 25 detik, Argon2 maks 2 hash bersamaan (permit ikut ke thread hash,
  tahan pembatalan request), pool DB 5, panic per-request jadi 500 JSON.
- Dependensi dicek ke OSV (18 Des 2026): curve25519-dalek dinaikkan ke 5.1.0; chrono hanya "unmaintained".

## Belum ada (sengaja ditunda)

Rate limit per IP (login dan `POST /orders` publik; saat ini hanya pagar `--max-instances`/`--concurrency` di Cloud Run), batas/halaman untuk `GET /orders` (dashboard CMS butuh semua pesanan; perlu endpoint statistik), pengaturan toko (`pengaturan_toko`, `store_hours` belum dipakai),
unggah foto (R2), token admin tidak dicek ulang ke DB (berlaku sampai 7 hari).
