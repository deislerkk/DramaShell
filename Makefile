# Makefile —— 本地统一门禁（与 GitHub Actions 保持一致）

.PHONY: check check-frontend check-rust

check: check-frontend check-rust

check-frontend:
	npm run typecheck
	npm run test
	npm run build

check-rust:
	cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
	cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
	cargo test --manifest-path src-tauri/Cargo.toml
	cargo check --manifest-path src-tauri/Cargo.toml
