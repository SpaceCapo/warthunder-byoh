# Pin the osxcross image and match the Ubuntu base it was built on.
# Upstream revision 8ff04bcd ships SDK 26.5 and builds on Ubuntu 26.04.
FROM crazymax/osxcross:latest-ubuntu@sha256:b5f18b2cf1a8e7b45c746db8a48d0e88a48e995cbb23d6d0fa06f55b9a939e34 AS osxcross
FROM ubuntu:26.04

RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential curl ca-certificates git \
        libssl-dev pkg-config \
        libclang-dev clang lld cmake \
        libx11-dev libxrandr-dev libxinerama-dev libxcursor-dev libxi-dev \
    && rm -rf /var/lib/apt/lists/*

COPY --from=osxcross /osxcross /osxcross
ENV PATH=/osxcross/bin:$PATH
ENV SDKROOT=/opt/MacOSX.sdk

# o64/oa64 are osxcross's version-independent compiler aliases. Give the
# SDK and cctools archivers stable names too, since cc-rs consumes them.
RUN set -eux; \
    set -- /osxcross/SDK/MacOSX*.sdk; \
    test "$#" -eq 1; test -d "$1"; ln -s "$1" "$SDKROOT"; \
    for arch in x86_64 aarch64; do \
        set -- /osxcross/bin/"$arch"-apple-darwin[0-9]*-ar; \
        test "$#" -eq 1; test -x "$1"; \
        ln -s "$1" "/usr/local/bin/osxcross-$arch-ar"; \
    done; \
    echo /osxcross/lib > /etc/ld.so.conf.d/osxcross.conf; ldconfig

ENV CC_x86_64_apple_darwin=o64-clang \
    CXX_x86_64_apple_darwin=o64-clang++ \
    AR_x86_64_apple_darwin=osxcross-x86_64-ar \
    CARGO_TARGET_X86_64_APPLE_DARWIN_LINKER=o64-clang \
    CC_aarch64_apple_darwin=oa64-clang \
    CXX_aarch64_apple_darwin=oa64-clang++ \
    AR_aarch64_apple_darwin=osxcross-aarch64-ar \
    CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=oa64-clang

# Fail while building the image if the wrappers, SDK or libraries are unusable.
RUN set -eux; \
    printf 'int main(void) { return 0; }\n' > /tmp/macos-probe.c; \
    o64-clang -c /tmp/macos-probe.c -o /tmp/macos-x64.o; \
    oa64-clang -c /tmp/macos-probe.c -o /tmp/macos-arm64.o; \
    osxcross-x86_64-ar rcs /tmp/macos-x64.a /tmp/macos-x64.o; \
    osxcross-aarch64-ar rcs /tmp/macos-arm64.a /tmp/macos-arm64.o; \
    o64-clang /tmp/macos-x64.o -o /tmp/macos-x64; \
    oa64-clang /tmp/macos-arm64.o -o /tmp/macos-arm64; \
    lipo -create /tmp/macos-x64 /tmp/macos-arm64 -output /tmp/macos-universal; \
    lipo /tmp/macos-universal -verify_arch x86_64 arm64; \
    rm -f /tmp/macos-probe.c /tmp/macos-x64* /tmp/macos-arm64* /tmp/macos-universal

RUN curl https://sh.rustup.rs -sSf | sh -s -- -y
ENV PATH=/root/.cargo/bin:$PATH
RUN rustup target add x86_64-apple-darwin aarch64-apple-darwin

WORKDIR /work
