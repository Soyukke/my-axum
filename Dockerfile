FROM rust:1.91 as chef
RUN cargo install cargo-chef

WORKDIR /app

# 依存関係レシピを作成
FROM chef as planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# 依存関係のみビルド
FROM chef as builder
RUN rustup target add aarch64-unknown-linux-musl
RUN apt-get update && apt-get install -y musl-tools
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

# ソースコードをコピーして本ビルド
COPY . .
RUN cargo build --release --target aarch64-unknown-linux-musl

# 実行用イメージ
FROM alpine:3.19
RUN apk add --no-cache libgcc
WORKDIR /app
COPY --from=builder /app/target/aarch64-unknown-linux-musl/release/my-axum /app/app
CMD ["./app"]
