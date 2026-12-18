# Keputusan dan backlog (BE Malang Tani, Rust)

Catatan: ID `K*`/`S*`/`B*` pada daftar task lama (17 Des) berbeda dari ID aturan di aturan-kode.md; di sini ditulis "task lama".

Catatan hidup untuk tim: apa yang sudah diputuskan, apa yang masih menunggu keputusan, dan risiko yang diterima.
Perbarui berkas ini bersama setiap perubahan yang menyangkut keputusan. Aturan penulisan kode ada di [aturan-kode.md](aturan-kode.md).

Status per **18 Des 2026**.

## 1. Keputusan yang sudah diambil

| Tanggal | Keputusan | Alasan / catatan |
|---|---|---|
| 18 Des 2026 | BE NestJS dihapus total, diganti Rust (axum + sqlx + Neon) | Perintah owner. Kode lama ada di riwayat git. |
| 18 Des 2026 | Memakai skema Neon yang **sudah ada** (snake_case), bukan skema TypeORM | Skema Neon berbeda dari NestJS; JSON ke FE/CMS dipetakan ke camelCase supaya FE/CMS tak berubah. |
| 18 Des 2026 | Migrasi hanya **menambah** (`users`, `products.emoji`, `categories.description`) | Tabel lama tidak boleh dihapus/diubah tipenya tanpa pemeriksaan. |
| 18 Des 2026 | API di `/api/*`, PUT dan PATCH sama-sama diterima | FE/CMS memakai PATCH; spesifikasi awal PUT. |
| 18 Des 2026 | Status pesanan: `MENUNGGU → DIPROSES → SELESAI` (boleh langsung `SELESAI`), `BATAL` dari `MENUNGGU`/`DIPROSES`; `SELESAI`/`BATAL` final | Stok kembali tepat sekali saat batal. Lebih ketat dari NestJS lama. |
| 18 Des 2026 | Stok berkurang saat pesanan dibuat (satu transaksi, `FOR UPDATE` urut id) | Keputusan owner (daftar task lama: K3, 17 Des). |
| 18 Des 2026 | Deploy ke **Google Cloud Run** (bukan Vercel) | Teruji penuh di lokal, bukan Beta, tanpa syarat non-komersial. Lihat [deploy-cloud-run.md](deploy-cloud-run.md). |
| 18 Des 2026 | Admin awal dari variabel lingkungan; kata sandi di-hash Argon2; tanpa data contoh (seed) | Menutup butir task lama S1/S2. |
| 18 Des 2026 | Telepon pesanan maks. 20 karakter | Kolom Neon `varchar(20)`. |

## 2. Menunggu keputusan owner

| # | Pokok | Pilihan dan fakta | Dampak bila ditunda |
|---|---|---|---|
| D1 | **Rate limit per IP** untuk `POST /auth/login` dan `POST /orders` (publik) | (a) `tower_governor`: crate komunitas (bukan bagian Rust/axum), pembungkus `governor`; matikan fitur bawaan `tonic`, aktifkan `axum`; hitungan di memori per instance (2 instance = batas efektif 2x); IP asli dibaca dari `X-Forwarded-For` karena ada proxy Cloud Run, salah baca bisa dipalsukan; kompatibilitas axum 0.8 belum diuji. (b) Cloud Armor di depan Cloud Run: nol dependensi baru, berbayar. (c) Penghitung sederhana buatan sendiri. | Anonim bisa menghabiskan stok, memenuhi tabel pesanan, dan membuat login admin sering 429. Pagar sementara: `--max-instances 2`, `--concurrency 20`. |
| D2 | **`GET /orders` tanpa batas** | Dashboard CMS menghitung pendapatan dari semua pesanan, jadi batas membuat angka salah diam-diam. Solusi benar: endpoint statistik di server + ubah CMS, lalu beri paginasi. | Memori dan waktu respons tumbuh bersama jumlah pesanan. |
| D3 | **Masa berlaku token admin** | Sekarang 7 hari, tanpa pencabutan. Usul 12-24 jam (admin login lebih sering), atau cek peran ke DB untuk aksi tulis. | Token bocor / admin dinonaktifkan tetap berlaku sampai 7 hari. |
| D4 | **Kategori "Alat Pertanian"** masih ada di Neon | Keputusan owner (17 Des): tidak dijual (task lama B7). Belum dihapus dari Neon (0 produk, aman dihapus). | Muncul di web. |
| D5 | **Kata sandi Neon** | `docs/neon.txt` berisi kredensial dan sebelumnya belum di-gitignore pada repo publik. Sekarang di-gitignore. Bila pernah ter-commit/ter-push, ganti kata sandi Neon. | Kredensial database bisa bocor. |

## 3. Backlog teknis (belum dikerjakan)

- **CI**: belum ada. Usul GitHub Actions yang menjalankan `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, dan cek OSV pada `Cargo.lock`.
- **Test**: baru 7 unit test (slugify, panjang isian, `opt_len`, Argon2, JWT, status). Belum ada test untuk validasi pesanan/produk, middleware admin, `config`, dan alur stok (perlu Postgres lokal sementara).
- **Docker**: image belum pernah di-build; build pertama di Cloud Build saat deploy. `rust:1-bookworm` belum dipin (digest).
- **Pengaturan toko (task lama B1)**: tabel `pengaturan_toko` dan `store_hours` sudah ada di Neon tetapi kosong dan belum dipakai. `nomor_wa` bertipe `integer`, terlalu kecil untuk nomor 62xxxxxxxxxxx; perlu `bigint`/teks.
- **Foto produk (task lama B8)**: Cloudflare R2 (riset RS1-RS11 belum dikerjakan). Kolom `image_url` sudah ada dan divalidasi `http(s)://`.
- **Lost update stok**: form edit produk CMS selalu mengirim `stock`, sehingga menimpa pengurangan yang terjadi sejak form dibuka. Perlu perubahan CMS (kirim stok hanya bila diubah) atau endpoint penyesuaian stok.
- **Respons 405** (metode salah) masih berisi kosong, bukan `{message}`.
- **`Cargo.lock` harus di-commit** (Dockerfile memakai `--locked`).
- **Deploy**: belum dijalankan (butuh akun Google Cloud dan kartu). Setelah deploy: set `NEXT_PUBLIC_API_URL` FE/CMS ke `<URL>/api` dan `CORS_ORIGINS` ke domain asli; hapus secret `ADMIN_PASSWORD`.

## 4. Risiko yang diterima (sadar)

- Token admin tidak dicek ulang ke DB (lihat D3). NestJS lama sama.
- `chrono` berstatus "unmaintained" (RUSTSEC-2026-0543), bukan celah; dipakai juga oleh sqlx. `curve25519-dalek` sudah dinaikkan ke 5.1.0 (RUSTSEC-2026-0620).
- Variabel lingkungan `ADMIN_PASSWORD` tetap ada di proses selama berjalan (salinan di `Config` sudah dibuang). Mitigasi: hapus secret setelah admin terbuat.
- Migrasi dijalankan tiap start (menambah sedikit waktu cold start). Tabel `_sqlx_migrations` dibuat di Neon.

## 5. Sudah diverifikasi (jangan diulang tanpa alasan)

Dua review independen + review keamanan khusus + clippy ketat + cek OSV (262 paket) + uji end-to-end di Postgres lokal bersalinan skema Neon +
SQL tulis pesanan di skema Neon asli (dalam transaksi yang di-ROLLBACK) + uji balapan 6 pesanan serentak untuk stok 1 (hanya 1 berhasil) +
60 login yang diputus klien (memori puncak 54 MB, batas 2 hash terjaga).
