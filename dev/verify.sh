# Project-local dev.sh module: ./dev.sh verify

cmd_verify() {
    inf "Verifying (non-mutating)..."
    if cargo +nightly fmt --version >/dev/null 2>&1; then
        cargo +nightly fmt --all -- --check
    else
        wrn "SKIP fmt: nightly rustfmt not installed (CI enforces it)"
    fi
    cargo clippy --workspace --all-targets --all-features --no-deps -- -D warnings
    cargo test --workspace --all-targets --all-features --no-fail-fast
    scs "Verify completed"
}
dev_desc verify "Check fmt, clippy -D warnings and every test without changing files"

cmd_verify_ui() {
    inf "Checking the headless UI verification environment..."
    scripts/verify/preflight.sh
}
dev_desc verify-ui "Build and report what the headless settings/overlay proof can drive"
