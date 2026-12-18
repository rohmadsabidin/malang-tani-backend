# Deploy ke Google Cloud Run

Dockerfile ada di root repo ini (binary Rust tunggal, image distroless). **Belum pernah di-build di mesin pengembang**:
build pertama terjadi di Cloud Build saat deploy, jadi periksa lognya.

## Sekali saja

1. Proyek Google Cloud dengan penagihan aktif (perlu kartu; jatah gratis tetap berlaku).
2. `gcloud auth login` lalu `gcloud config set project <ID_PROYEK>`.
3. Aktifkan API: `gcloud services enable run.googleapis.com cloudbuild.googleapis.com artifactregistry.googleapis.com secretmanager.googleapis.com`
4. Simpan rahasia di Secret Manager (nilai diketik/di-pipe, jangan ditulis di berkas yang di-commit):

```bash
printf '%s' "$DATABASE_URL"   | gcloud secrets create malang-database-url --data-file=-
printf '%s' "$JWT_SECRET"     | gcloud secrets create malang-jwt-secret --data-file=-
printf '%s' "$ADMIN_PASSWORD" | gcloud secrets create malang-admin-password --data-file=-
```

5. Beri akun layanan Cloud Run akses baca ke ketiga secret (`roles/secretmanager.secretAccessor`).

## Deploy

Wilayah: pilih yang dekat Neon (`us-east-1`, Virginia), misalnya `us-east1`. Perjalanan BE ke database lebih sering
daripada BE ke pengunjung. (Tingkat harga wilayah belum diverifikasi; cek halaman harga Cloud Run.)

```bash
gcloud run deploy malang-tani-api \
  --source . \
  --region us-east1 \
  --allow-unauthenticated \
  --min-instances 0 --max-instances 2 --concurrency 20 \
  --memory 512Mi --cpu 1 \
  --set-env-vars "^@^ADMIN_USERNAME=admin@ADMIN_NAME=Admin Malang Tani@CORS_ORIGINS=https://DOMAIN-FE,https://DOMAIN-CMS" \
  --set-secrets "DATABASE_URL=malang-database-url:latest,JWT_SECRET=malang-jwt-secret:latest,ADMIN_PASSWORD=malang-admin-password:latest"
```

Catatan: awalan `^@^` mengganti pemisah gcloud dari koma menjadi `@`, supaya `CORS_ORIGINS` boleh berisi koma.
`--max-instances 2` dan `--concurrency 20` adalah pagar biaya dan memori (pool database hanya 5 koneksi per instance):
Cloud Run tidak punya batas biaya otomatis, dan peringatan anggaran hanya memberi tahu, tidak menghentikan.

## Setelah deploy

- Cek: `curl https://<URL-LAYANAN>/api/health` lalu login dari CMS.
- Di proyek FE dan CMS (Vercel), set `NEXT_PUBLIC_API_URL=https://<URL-LAYANAN>/api` dan deploy ulang.
- `CORS_ORIGINS` harus berisi domain FE dan CMS yang sebenarnya (tanpa garis miring di akhir).
- Permintaan pertama setelah sepi lebih lambat (Cloud Run dan Neon sama-sama bisa tidur).
- Deploy berikutnya: buang `ADMIN_PASSWORD=...` dari `--set-secrets` pada perintah di atas, kalau tidak secret itu terpasang lagi.
- Setelah admin terbuat di deploy pertama, hapus `ADMIN_PASSWORD` dari layanan (`gcloud run services update malang-tani-api --region us-east1 --remove-secrets ADMIN_PASSWORD`) dan hapus secret-nya.
- `ADMIN_PASSWORD` hanya dipakai saat admin belum ada. Mengubahnya sesudah itu tidak mengganti kata sandi admin.
- `DATABASE_URL` boleh memakai alamat `-pooler` Neon (sudah diuji berjalan, termasuk migrasi).
- Argon2 memakai sekitar 19 MiB per hash dan dibatasi 2 sekaligus; 512 MiB cukup.
