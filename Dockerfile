FROM rust:1-bookworm

RUN rustup component add rustfmt clippy \
    && cargo install cargo-watch --version 8.5.3 --locked --debug

WORKDIR /app
EXPOSE 5150
CMD ["cargo", "watch", "--poll", "-w", "src", "-w", "migration", "-w", "config", "-w", "Cargo.toml", "-x", "loco start --binding 0.0.0.0 --port 5150"]
