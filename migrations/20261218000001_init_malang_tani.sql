-- Hanya penambahan (additive). Tabel yang sudah ada di Neon TIDAK dihapus/diubah tipenya.
-- Skema acuan: categories, products, orders, order_items sudah ada (snake_case).

-- Admin CMS (sebelumnya tidak ada tabel users di Neon).
CREATE TABLE IF NOT EXISTS users (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    username      VARCHAR(100) NOT NULL UNIQUE,
    password_hash TEXT         NOT NULL,
    name          VARCHAR(150) NOT NULL,
    role          VARCHAR(20)  NOT NULL DEFAULT 'admin',
    created_at    TIMESTAMP    DEFAULT CURRENT_TIMESTAMP
);

-- FE/CMS memakai emoji produk dan keterangan kategori; kolomnya belum ada di Neon.
ALTER TABLE products   ADD COLUMN IF NOT EXISTS emoji       VARCHAR(16);
ALTER TABLE categories ADD COLUMN IF NOT EXISTS description VARCHAR(255);
