# Build argument for runtime base image
ARG BUILD_FROM

# Stage 1: Build the Rust binary
FROM rust:1-alpine AS builder

# Install build dependencies
RUN apk add --no-cache \
    musl-dev \
    openssl-dev \
    openssl-libs-static \
    pkgconf

# Set up the build directory
WORKDIR /build

# Copy the project files
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/

# Enable static OpenSSL linking
ENV OPENSSL_STATIC=1

# Build the release binary
RUN cargo build --release --package ha-client

# Stage 2: Create the runtime image
FROM ${BUILD_FROM}

# Install runtime dependencies
RUN apk add --no-cache \
    ca-certificates \
    tini \
    jq \
    bash

# Copy the binary from builder
COPY --from=builder /build/target/release/ha-client /usr/local/bin/network-reporter

# Copy the run script
COPY addon/network-lab-reporter/run.sh /run.sh
RUN chmod +x /run.sh

# Use tini as the entrypoint for proper signal handling
ENTRYPOINT ["/sbin/tini", "--"]
CMD ["/run.sh"]

# Home Assistant add-on labels
LABEL \
    io.hass.name="Network Lab Reporter" \
    io.hass.description="Query Omada devices and generate network status reports" \
    io.hass.version="0.1.0" \
    io.hass.type="addon" \
    io.hass.arch="amd64|aarch64|armv7"
