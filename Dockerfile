# syntax=docker/dockerfile:1

# ---------- Build ----------
FROM rust:1.100-slim-trixie AS builder
WORKDIR /app

COPY . .
# Cache registry và target giữa các lần build; copy binary ra ngoài vì cache mount không vào image.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/masoibipbom /usr/local/bin/masoibipbom

# ---------- Runtime ----------
# distroless/cc: có glibc + libgcc, không shell, chạy user nonroot.
FROM gcr.io/distroless/cc-debian13:nonroot AS runtime

COPY --from=builder /usr/local/bin/masoibipbom /usr/local/bin/masoibipbom

ENV APP_HOST=0.0.0.0 \
    APP_PORT=8080 \
    LOG_FORMAT=json

EXPOSE 8080
USER nonroot:nonroot
ENTRYPOINT ["/usr/local/bin/masoibipbom"]
