FROM rust:1.99 AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
RUN cargo build --release --locked
FROM debian:trixie-slim
RUN useradd --system --no-create-home app
COPY --from=build /app/target/release/koruna-api /usr/local/bin/koruna-api
USER app
EXPOSE 8080
CMD ["koruna-api"]
