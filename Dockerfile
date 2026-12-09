FROM rust:1.93-bookworm AS rust-build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY apps/server apps/server
RUN cargo build --release -p server

FROM ghcr.io/cirruslabs/flutter:stable AS flutter-build
WORKDIR /src
COPY apps/app apps/app
RUN cd apps/app && flutter build web --release

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends python3 python3-venv ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=rust-build /src/target/release/server /app/server
COPY --from=flutter-build /src/apps/app/build/web /app/web
COPY apps/assistant /app/assistant
RUN python3 -m venv /app/venv \
    && /app/venv/bin/pip install --no-cache-dir -r /app/assistant/requirements.txt
ENV BUDGET_BIND=0.0.0.0
ENV BUDGET_PORT=8787
ENV BUDGET_DATA_DIR=/data
ENV BUDGET_WEB_DIR=/app/web
ENV ASSISTANT_PYTHON=/app/venv/bin/python
ENV ASSISTANT_SCRIPT=/app/assistant/assistant.py
EXPOSE 8787
VOLUME /data
CMD ["/app/server"]
