SHELL := /bin/bash
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
APP     := target/release/Wallpicker.app

ICONSET := target/AppIcon.iconset
ICNS    := target/AppIcon.icns

.DEFAULT_GOAL := help

.PHONY: help watch test clean watch-debug watch-release bundle release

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

bundle: release $(ICNS) ## Build Wallpicker.app
	rm -rf $(APP)
	mkdir -p $(APP)/Contents/MacOS $(APP)/Contents/Resources
	install -m 755 target/release/wallpicker $(APP)/Contents/MacOS/wallpicker
	install -m 644 $(ICNS) $(APP)/Contents/Resources/AppIcon.icns
	sed 's|@VERSION@|$(VERSION)|g' assets/Info.plist > $(APP)/Contents/Info.plist
	plutil -lint $(APP)/Contents/Info.plist
	codesign --force --sign - $(APP)

$(ICNS): assets/AppIcon.svg
	rm -rf $(ICONSET) && mkdir -p $(ICONSET)
	sips -s format png $< --out $(ICONSET)/base.png >/dev/null
	for s in 16 32 128 256 512; do \
		sips -z $$s $$s $(ICONSET)/base.png --out $(ICONSET)/icon_$${s}x$${s}.png >/dev/null; \
		sips -z $$((s*2)) $$((s*2)) $(ICONSET)/base.png --out $(ICONSET)/icon_$${s}x$${s}@2x.png >/dev/null; \
	done
	rm $(ICONSET)/base.png
	iconutil -c icns $(ICONSET) -o $@
