FROM rust:1.75-slim as builder

ARG FEATURES

WORKDIR /app

COPY Cargo.toml Cargo.lock ./

COPY src ./src

COPY benches ./benches

RUN apt-get update && apt-get install -y pkg-config libssl-dev

RUN cargo build --release --features $FEATURES

FROM debian:bullseye-slim

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/oxide .

CMD ["./oxide"]