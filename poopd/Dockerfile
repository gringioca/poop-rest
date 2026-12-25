FROM docker.io/library/rust:alpine AS builder

RUN apk add --no-cache musl-dev
RUN rustup target add x86_64-unknown-linux-musl

WORKDIR /app
COPY . .

RUN cargo build --locked --release \
    --target x86_64-unknown-linux-musl \
    --bin poopd

FROM scratch

COPY --from=builder \
    /app/target/x86_64-unknown-linux-musl/release/poopd \
    /poopd

USER 65532:65532

ENTRYPOINT ["/poopd"]
CMD ["--ip", "::"]
