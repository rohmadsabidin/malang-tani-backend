-- Skema dasar Neon (salinan struktur tabel lama, tanpa data) untuk Postgres LOKAL.
-- Hanya untuk pengembangan/uji di komputer sendiri. JANGAN dijalankan ke Neon: tabel sudah ada di sana.
-- Setelah ini, `cargo run` menjalankan migrations/ (menambah users, emoji, description).

CREATE TABLE categories (id serial PRIMARY KEY, name varchar(100) NOT NULL, slug varchar(120) NOT NULL UNIQUE, created_at timestamp DEFAULT CURRENT_TIMESTAMP);
CREATE TABLE products (id serial PRIMARY KEY, category_id int REFERENCES categories(id), name varchar(200) NOT NULL, slug varchar(220) NOT NULL UNIQUE, description text, price numeric NOT NULL DEFAULT 0, stock int NOT NULL DEFAULT 0, image_url text, is_featured boolean DEFAULT false, is_active boolean DEFAULT true, created_at timestamp DEFAULT CURRENT_TIMESTAMP, updated_at timestamp DEFAULT CURRENT_TIMESTAMP, cocok_untuk text, dosis_cara_pakai text, kandungan text, no_pendaftaran text);
CREATE TABLE orders (id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY, order_no varchar(50) NOT NULL UNIQUE, customer_name varchar(150) NOT NULL, customer_phone varchar(20) NOT NULL, customer_address text NOT NULL, total bigint NOT NULL DEFAULT 0, status varchar(20) NOT NULL DEFAULT 'menunggu' CHECK (status IN ('menunggu','diproses','selesai','dibatalkan')), created_at timestamp DEFAULT CURRENT_TIMESTAMP, updated_at timestamp DEFAULT CURRENT_TIMESTAMP);
CREATE TABLE order_items (id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY, order_id bigint NOT NULL, product_id bigint, product_name varchar(150) NOT NULL, price bigint NOT NULL CHECK (price >= 0), qty int NOT NULL DEFAULT 1 CHECK (qty > 0), subtotal bigint NOT NULL, created_at timestamp DEFAULT CURRENT_TIMESTAMP, CONSTRAINT fk_order_items_order FOREIGN KEY (order_id) REFERENCES orders(id) ON DELETE CASCADE);
CREATE TABLE pengaturan_toko (id bigint, nomor_wa integer, alamat text);
CREATE TABLE store_hours (id bigint, day_of_week smallint, open_time time, close_time time, open boolean);
