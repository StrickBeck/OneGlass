# syntax=docker/dockerfile:1
# Контекст сборки — корень репозитория Aisana (см. docker-compose.yml): серверу нужны
# исходники детектора из src/ и модель из models/.
# Что попадает в контекст, задаёт Dockerfile.dockerignore рядом с этим файлом.
# Debian trixie, а не bookworm: готовой ONNX Runtime из ort нужны glibc 2.38+ и GCC 13+.

FROM rust:1-trixie AS build
WORKDIR /src
COPY src/detector.rs src/analysis.rs src/
COPY OneGlassWeb/backend/Cargo.toml OneGlassWeb/backend/Cargo.lock OneGlassWeb/backend/
COPY OneGlassWeb/backend/src OneGlassWeb/backend/src
WORKDIR /src/OneGlassWeb/backend
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/OneGlassWeb/backend/target \
    cargo build --release --locked \
    && cp target/release/oneglass-server /usr/local/bin/oneglass-server

FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libstdc++6 \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /usr/local/bin/oneglass-server /app/oneglass-server
# Только то, что нужно для распознавания (без weights.pt и старой языковой модели).
COPY models/rfdetr-small.onnx models/classes.txt /app/models/
USER nobody
ENV PORT=8080
EXPOSE 8080
CMD ["/app/oneglass-server"]
