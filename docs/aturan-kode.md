# Aturan kode: clean code dan keamanan (BE Malang Tani, Rust)

Berlaku untuk semua orang dan alat (termasuk asisten AI) yang mengubah repo ini. Tujuannya seragam dan aman, bukan banyak aturan.
Tiap aturan punya ID (K = kode bersih, S = keamanan) agar bisa dirujuk di review: "melanggar S4".

Tanda di kolom **Dijaga oleh**: `kompiler`/`clippy`/`fmt` = otomatis (gagal bila dilanggar); `review` = manusia wajib memeriksa di PR.
Aturan yang belum terpenuhi sepenuhnya dicatat jujur di bagian 5.

## 1. Sebelum minta review (wajib hijau)

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Ketiganya harus lolos tanpa peringatan. `Cargo.lock` ikut di-commit. Jangan commit `.env`, `docs/neon.txt`, atau `target/`.

## 2. Struktur dan kode bersih

| ID | Aturan | Dijaga oleh |
|---|---|---|
| K1 | Satu modul per domain di `src/<modul>/`: `mod.rs` (hanya deklarasi submodul + rute), `handler.rs` (HTTP + SQL), `model.rs` (tipe baris DB, DTO, tipe JSON). Modul `auth` menambah `middleware.rs`, `password.rs` (Argon2), dan `token.rs` (JWT). Hal lintas modul di akar `src/`: `main.rs` (hanya start/stop), `routes.rs` (susunan router + lapisan HTTP), `state.rs` (`AppState`), `config.rs`, `database.rs`, `error.rs`, `util.rs`. Jangan menambah lapisan baru (service/repository) tanpa keputusan tim yang dicatat di `docs/keputusan-dan-backlog.md`. | review |
| K2 | Setiap modul rute (`auth`, `categories`, `products`, `orders`) mengekspor dua router: `public()` dan `admin()`; rute admin **wajib** di `admin()`. `routes.rs` memasang `require_admin` pada seluruh `admin()` dan menggabungkan semuanya di bawah `/api`; `/health` didaftarkan di sana. | review |
| K3 | Nama kode (fungsi, tipe, variabel) bahasa Inggris, `snake_case`/`CamelCase`. Pesan ke pengguna dan komentar bahasa Indonesia. Kolom DB `snake_case`; JSON ke FE/CMS `camelCase` lewat `#[serde(rename_all = "camelCase")]`. | review |
| K4 | Semua handler mengembalikan `AppResult<T>` dan memakai `?`. Error dibuat lewat `AppError` (`BadRequest`/`Unauthorized`/`NotFound`/`Conflict`/`TooBusy`/`TooLarge`/`Internal`). Jangan membuat bentuk respons error sendiri: klien membaca `{"message": "..."}`. Pengecualian yang diketahui ada di bagian 5. | review |
| K5 | Pakai ulang yang ada sebelum menulis baru: `ApiJson`/`ApiPath`/`ApiQuery` (bukan `Json`/`Path`/`Query` mentah), `require_len`, `opt_len`, `non_negative`, `to_i32`, `slugify` di `util.rs`. Logika yang dipakai dua tempat dipindah ke `util.rs`. | review |
| K6 | Fungsi pendek dan satu tujuan; batas lunak 80 baris. `orders::handler::create` melebihi batas itu (satu transaksi) dan bukan contoh: bila menyentuhnya, pecah. | review |
| K7 | Batas dan angka bermakna jadi konstanta bernama (`MAX_PRICE`, `MAX_STOCK`, `MAX_TEXT`, ...), satu sumber per batas. Kode lama masih punya literal (lihat bagian 5): rapikan saat Anda menyentuh barisnya, jangan menambah literal baru. | review |
| K8 | Komentar menjelaskan **mengapa** (keputusan, jebakan), bukan mengulang kode. Tanpa kode yang di-comment. Tanpa `TODO` tanpa tautan ke butir backlog. | review |
| K9 | Logika murni (validasi, pemetaan, aturan status) wajib punya unit test di berkas yang sama (`#[cfg(test)] mod tests`). Memperbaiki bug logika murni = menambah test yang gagal sebelum perbaikan. Jalur yang menyentuh DB belum punya infrastruktur test otomatis (lihat bagian 5); sementara itu buktikan di Postgres lokal (S14) dan tulis langkah uji di PR. Test tidak boleh menyentuh Neon. | review |
| K10 | Kontrak API (path, metode, bentuk JSON, kode status) tidak berubah diam-diam: FE dan CMS membacanya. Perubahan yang mematahkan harus dikabarkan ke tim FE/CMS dan dicatat di README (tabel endpoint) dan `docs/keputusan-dan-backlog.md`. | review |
| K11 | Format dan lint seragam: `rustfmt.toml` (lebar 120) dan `[lints.clippy]` di `Cargo.toml` adalah sumber kebenaran. Jangan menonaktifkan lint dengan `#[allow]` kecuali di blok test, atau dengan komentar alasan dan persetujuan reviewer. | fmt, clippy |
| K12 | Satu perubahan = satu tujuan. Commit kecil, pesan menjelaskan alasan. Perubahan skema/keputusan selalu ikut memperbarui dokumen terkait. | review |

### Menambah endpoint (resep)

1. Tentukan akses: publik atau admin. Tidak jelas = admin.
2. DTO di `model.rs` (`Deserialize`, `camelCase`), respons di `model.rs` (`Serialize`).
3. Validasi **semua** isian di awal handler (S3). Panjang, rentang, karakter.
4. SQL dengan bind parameter (S4). Tulis hanya kolom yang perlu.
5. Beberapa tulis berurutan = satu transaksi (S11).
6. Daftarkan rute di `public()` atau `admin()` pada `mod.rs`.
7. Unit test untuk logika murni (K9); uji manual end-to-end di Postgres lokal (S14); perbarui tabel endpoint di `README.md`.

## 3. Keamanan

| ID | Aturan | Dijaga oleh |
|---|---|---|
| S1 | **Tolak secara bawaan.** Rute baru dianggap admin sampai terbukti perlu publik. Jangan menambahkan jalur yang melewati `require_admin`. `MaybeAdmin` hanya untuk menyesuaikan isi respons rute publik (mis. admin melihat produk nonaktif) dan menelan token tidak valid: **jangan dipakai untuk keputusan otorisasi**. | review |
| S2 | Tanpa `unsafe` di kode kita (`#![forbid(unsafe_code)]`). Bila dependensi butuh `unsafe`, itu urusan dependensi (lihat S12). | kompiler |
| S3 | Semua input dari luar divalidasi di batas (handler): panjang, rentang, karakter, jumlah elemen. Tidak ada string/array/angka tanpa batas. Batas yang ada: body 256 KB, 50 barang x qty 1000 per pesanan, login (username 100, password 200), `search` dan filter kategori 100 karakter, teks produk 2000 karakter (`MAX_TEXT`), `image_url` 500 karakter dan wajib `http(s)://`; admin awal dari env: `ADMIN_USERNAME` maks 100 dan `ADMIN_PASSWORD` 8-200 karakter (sama dengan batas login). | review |
| S4 | SQL hanya dengan bind parameter (`$1`, `.bind(...)`). Makro `sql!` (`AssertSqlSafe`) **hanya** boleh membungkus teks yang tersusun dari konstanta (daftar kolom, potongan `SELECT`); tidak pernah dari input pengguna, termasuk lewat `format!`. | review |
| S5 | Tanpa jalur panic di kode produksi: dilarang `unwrap`, `expect`, `panic!`, indeks `a[i]`, dan cast yang terpotong atau kehilangan tanda (clippy menolak `cast_possible_truncation` dan `cast_sign_loss`; `cast_possible_wrap`, mis. `u64 as i64`, **tidak** dijaga lint, jadi hindari `as` untuk integer). Pakai `?`, `.get()`, `try_from`/`to_i32`. Aritmetika dari input pakai `checked_*` (ini **tidak** dijaga lint: dijaga review); hindari juga `unreachable!`, `todo!`, `assert!` di jalur produksi. Di blok test boleh. | clippy + review |
| S6 | Rahasia (`DATABASE_URL`, `JWT_SECRET`, `ADMIN_PASSWORD`) hanya dari variabel lingkungan/Secret Manager. Tidak ada nilai bawaan untuk rahasia, tidak ditulis di kode/dokumen/commit/log, tidak dikirim ke layanan luar. `config.rs` menolak start tanpa `DATABASE_URL` dan `JWT_SECRET` (min. 32 karakter). `ADMIN_PASSWORD` opsional: hanya dipakai membuat admin pertama, lalu dihapus dari lingkungan (lihat `deploy-cloud-run.md`). | review |
| S7 | Jangan mencatat (log) data pribadi atau rahasia: kata sandi, token, hash, isi `Authorization`, nama/telepon/alamat pemesan. Catat id dan jenis kesalahan saja. | review |
| S8 | Jangan membocorkan internal ke klien. `AppError::Internal` hanya masuk log; klien menerima pesan umum. Pesan login seragam ("Username atau password salah.") untuk username tak dikenal maupun sandi salah. Pengecualian yang diterima: galat JSON yang tidak valid meneruskan teks penolakan serde (nama field) agar mudah dilacak FE/CMS; jangan meniru pola ini untuk galat lain. | review |
| S9 | Kata sandi: hanya Argon2id, dihitung di `spawn_blocking`, dengan permit semaphore **dipindah ke dalam closure** (agar batas 2 hash tetap berlaku saat klien memutus). Token JWT: HS256 yang dipin, `exp` wajib, rahasia minimal 32 karakter. Jangan melonggarkan. | review |
| S10 | Batasi sumber daya: batas body, `TimeoutLayer` 25 detik, pool DB kecil, `--concurrency`/`--max-instances` di Cloud Run. Jangan menambah endpoint yang memuat data tanpa batas ke memori; bila terpaksa, catat di backlog (lihat D2). | review |
| S11 | Beberapa tulis yang harus berhasil bersama = satu transaksi. Baris yang akan diubah dikunci `ORDER BY id ... FOR UPDATE` (urutan sama di semua jalur, agar tidak deadlock). Cek stok **setelah** kunci. Status final (`SELESAI`/`BATAL`) tidak boleh diubah. | review |
| S12 | Dependensi **baru** wajib ada alasannya di PR: kenapa tidak cukup yang ada, siapa pengelolanya, lisensi. Matikan fitur bawaan yang tidak dipakai (`default-features = false`); dependensi lama yang belum begitu dicatat di bagian 5. Sebelum merge cek `Cargo.lock` ke OSV (https://osv.dev; `osv-scanner --lockfile Cargo.lock`, atau API OSV) dan tulis hasilnya di PR. Tidak ada dependensi dari git/path. Versi dikunci di `Cargo.lock` (di-commit). | review |
| S13 | Skema DB: migrasi hanya menambah (`ADD COLUMN IF NOT EXISTS`, `CREATE TABLE IF NOT EXISTS`) dan idempoten. `DROP`, ubah tipe, atau hapus kolom/tabel = butuh persetujuan owner dan pemeriksaan data. Jangan mengedit migrasi yang sudah jalan (checksum sqlx); buat berkas baru. **Migrasi berjalan otomatis di setiap start instance (termasuk Cloud Run ke Neon)**: migrasi baru wajib dicoba dulu di Postgres lokal (S14) dan direview sebelum merge. | review |
| S14 | Jangan menulis data uji ke Neon yang dipakai bersama. Kembangkan dan uji di Postgres lokal: `createdb malang_dev && psql -d malang_dev -f docs/skema-dasar-lokal.sql`, lalu `.env` menunjuk ke sana (lihat README). Pastikan `DATABASE_URL` di `.env` Anda bukan Neon sebelum `cargo run`/`cargo test`. Bila memakai `#[sqlx::test]`, beri URL khusus test (ia membuat database sementara). Uji tulis ke Neon hanya di dalam transaksi yang di-`ROLLBACK`. | review |
| S15 | CORS: daftar origin eksplisit dari `CORS_ORIGINS` (tanpa wildcard, karena `credentials` aktif; bila tidak diisi, bawaannya hanya localhost 3000-3002, jadi produksi **wajib** mengisinya). Uang selalu bilangan bulat rupiah (`i64`), tidak pernah float. | review |
| S16 | Tipe yang memegang rahasia tidak boleh `Debug`: `Config` tanpa `Debug`/`Clone`; `AppState` hanya `Clone` (dibutuhkan axum, isinya `Arc`) tanpa `Debug`. Jangan mencetak error dengan `{:?}`; pakai `{e}` (`AppError` punya `Display`). | review |

## 4. Review: apa yang dicek reviewer

Salin ke deskripsi PR dan centang:

- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` hijau
- [ ] Rute baru: akses publik/admin sudah benar (S1, K2); semua isian divalidasi (S3)
- [ ] SQL pakai bind; `sql!` hanya konstanta (S4); tidak ada `unwrap`/indeks/`as` baru (S5)
- [ ] Tidak ada rahasia/PII di kode, log, atau dokumen (S6, S7); error tidak membocorkan internal (S8)
- [ ] Tulis berantai dalam transaksi + urutan kunci konsisten (S11)
- [ ] Dependensi baru: alasan + cek OSV (S12); migrasi hanya menambah (S13)
- [ ] Kontrak FE/CMS tidak berubah, atau perubahan sudah dikabarkan dan dicatat (K10)
- [ ] Test untuk logika baru / regresi bug (K9); README dan `docs/keputusan-dan-backlog.md` diperbarui (K12)

## 5. Kesenjangan yang diketahui (jangan ditiru, jangan disembunyikan)

- **Belum ada CI**: ketiga perintah di bagian 1 dijalankan manual. S5, K11 hanya terjaga bila clippy/fmt dijalankan.
- **Test tipis**: baru 7 unit test. Validasi pesanan/produk, middleware admin, `config`, dan alur stok belum punya test otomatis (K9 belum terpenuhi untuk kode lama).
- **Belum ada rate limit** untuk login dan `POST /orders` publik (S10 belum terpenuhi); lihat D1 di `docs/keputusan-dan-backlog.md`.
- `orders::handler::create` melebihi batas K6; `GET /orders` tidak berbatas (S10, lihat D2).
- Token admin 7 hari tanpa pencabutan (S9; lihat D3).
- Respons yang bukan `{message}` (K4): 405 (metode salah) berbody kosong, 408 dari `TimeoutLayer` berbody kosong, `/api/health` mengembalikan `{status}`.
- K7: literal lama belum jadi konstanta (50 barang, qty 1000, nama 100/alamat 500 pada pesanan, `max_connections(5)`, dsb.).
- K9/S14: belum ada infrastruktur test untuk jalur DB (`#[sqlx::test]` atau skrip uji); uji end-to-end masih manual di Postgres lokal.
- S12: sebagian dependensi lama belum memakai `default-features = false` (argon2, axum, chrono, serde, serde_json, tracing, tracing-subscriber, jsonwebtoken, dotenvy).
- `docs/skema-dasar-lokal.sql` adalah salinan struktur Neon per 18 Des 2026; bila skema Neon berubah di luar `migrations/`, salinan ini harus diperbarui.
