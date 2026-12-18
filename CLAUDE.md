# Malang Tani Backend (Rust)

Wajib baca dan patuhi sebelum mengubah kode: @docs/aturan-kode.md (aturan clean code K1-K12 dan keamanan S1-S16).
Keputusan dan backlog: @docs/keputusan-dan-backlog.md. Cara menjalankan dan daftar endpoint: @README.md.

Sebelum menyatakan selesai, jalankan dan pastikan hijau:

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

Larangan keras: jangan baca/tampilkan/commit `.env` dan `docs/neon.txt`; jangan menulis data uji ke database Neon; jangan menghapus/mengubah tipe
tabel lama; jangan menambah `unsafe`, `unwrap`/`expect`/indeks di kode produksi, atau SQL yang disusun dari input pengguna.
