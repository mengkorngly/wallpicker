SHELL := /bin/bash
.DEFAULT_GOAL := help

.PHONY: help watch test clean watch-debug watch-release

help: ## make help - Display this help message
	@awk 'BEGIN {FS = ":.*## "} /^[a-zA-Z_-]+:.*## / {printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2} /^## / {printf "\n\033[1m%s\033[0m\n", substr($$0, 4)}' $(MAKEFILE_LIST)
	@echo

watch: ## Run in watch mode with bacon
	bacon --watch run

watch-debug: ## Run debug in watch mode with bacon
	RUST_BACKTRACE=1 bacon --watch run

release:
	cargo build --release

watch-release:
	bacon --watch build -- --release

test: ## Run the tests
	cargo test

ci: ## Run the same checks as CI
	cargo fmt --all -- --check
	cargo clippy --all-targets --all-features -- -D warnings
	cargo test --all-features

clean: ## Clean up built cache
	cargo clean
