#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

echo "Building all tiny-rust variants in release mode..."
echo

# 01 is excluded from workspace to have its own profile (no panic=abort)
echo "--- Building 01-release-opts (standalone) ---"
cargo build --release --manifest-path 01-release-opts/Cargo.toml 2>&1

echo "--- Building workspace members (02-04, 09-46) ---"
cargo build --release 2>&1

echo "--- Building 05-tiny-wasm (wasm32, standalone) ---"
cargo build --release --manifest-path 05-tiny-wasm/Cargo.toml --target wasm32-unknown-unknown 2>&1
# Copy wasm next to index.html for easy serving
cp 05-tiny-wasm/target/wasm32-unknown-unknown/release/tiny_wasm.wasm 05-tiny-wasm/tiny_wasm.wasm

echo
echo "=== Binary Sizes ==="
printf "%-20s %10s %12s\n" "Variant" "Size" "Bytes"
printf "%-20s %10s %12s\n" "-------" "----" "-----"

bins=(
    "01-release-opts/target/release/release-opts"
    "target/release/panic-abort"
    "target/release/no-std"
    "target/release/raw-syscall"
    "05-tiny-wasm/tiny_wasm.wasm"
    "target/release/tiny-yes"
    "target/release/tiny-base64"
    "target/release/tiny-hash"
    "target/release/tiny-random"
    "target/release/xor-packer"
    "target/release/tiny-cat"
    "target/release/tiny-wc"
    "target/release/tiny-multicall"
    "target/release/tiny-alloc"
    "target/release/tiny-signal"
    "target/release/tiny-mmap"
    "target/release/tiny-server"
    "target/release/tiny-sha256"
    "target/release/tiny-pipe"
    "target/release/tiny-portscan"
    "target/release/tiny-sandbox"
    "target/release/tiny-udp-echo"
    "target/release/tiny-x11"
    "target/release/tiny-proxy"
    "target/release/tiny-revproxy"
    "target/release/tiny-lb"
    "target/release/tiny-lb-sticky"
    "target/release/tiny-smtp"
    "target/release/tiny-blockchain"
    "target/release/tiny-kv"
    "target/release/tiny-objstore"
    "target/release/tiny-transformer"
    "target/release/tiny-gpt2"
    "target/release/tiny-sql-db"
    "target/release/tiny-kafka-broker"
    "target/release/tiny-kafka-pubsub"
    "target/release/tiny-kafka-cluster"
    "target/release/tiny-chip8"
)
names=(
    "01-release-opts"
    "02-panic-abort"
    "03-no-std"
    "04-raw-syscall"
    "05-tiny-wasm"
    "09-tiny-yes"
    "10-tiny-base64"
    "11-tiny-hash"
    "12-tiny-random"
    "13-xor-packer"
    "14-tiny-cat"
    "15-tiny-wc"
    "16-tiny-multicall"
    "17-tiny-alloc"
    "18-tiny-signal"
    "19-tiny-mmap"
    "20-tiny-server"
    "21-tiny-sha256"
    "22-tiny-pipe"
    "23-tiny-portscan"
    "24-tiny-sandbox"
    "25-tiny-udp-echo"
    "26-tiny-x11"
    "27-tiny-proxy"
    "28-tiny-revproxy"
    "29-tiny-lb"
    "30-tiny-lb-sticky"
    "31-tiny-smtp"
    "32-tiny-blockchain"
    "33-tiny-kv"
    "34-tiny-objstore"
    "35-tiny-transformer"
    "36-tiny-gpt2"
    "37-tiny-sql-db"
    "38-tiny-kafka-broker"
    "39-tiny-kafka-pubsub"
    "40-tiny-kafka-cluster"
    "46-tiny-chip8"
)

for i in "${!bins[@]}"; do
    path="${bins[$i]}"
    name="${names[$i]}"
    if [ -f "$path" ]; then
        size=$(ls -lh "$path" | awk '{print $5}')
        bytes=$(stat --format=%s "$path")
        printf "%-20s %10s %12s\n" "$name" "$size" "$bytes"
    else
        printf "%-20s %10s\n" "$name" "NOT FOUND"
    fi
done

echo
echo "=== Section Sizes ==="
for i in "${!bins[@]}"; do
    path="${bins[$i]}"
    name="${names[$i]}"
    if [ -f "$path" ]; then
        echo "--- $name ---"
        if [[ "$path" == *.wasm ]]; then
            echo "  (wasm binary - use wasm-objdump for details)"
        else
            size "$path" 2>/dev/null || echo "  (size command failed)"
        fi
    fi
done
