# Build image untuk Cloud Run. Binary Rust tunggal, tanpa runtime lain.
FROM rust:1-bookworm AS build
WORKDIR /app

# Cache dependensi: build dulu dengan main kosong, lalu salin kode sebenarnya.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release --locked && rm -rf src

COPY src ./src
COPY migrations ./migrations
# touch: pastikan cargo membangun ulang main.rs yang asli, bukan hasil cache main kosong.
RUN touch src/main.rs && cargo build --release --locked

# Runtime minimal (glibc, tanpa shell). Sertifikat TLS sudah tertanam di binary (rustls + webpki).
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /app/target/release/malang-tani-backend /malang-tani-backend
# Cloud Run mengisi PORT (8080); server membaca PORT dan mendengar di 0.0.0.0.
ENV RUST_LOG=info
EXPOSE 8080
ENTRYPOINT ["/malang-tani-backend"]
