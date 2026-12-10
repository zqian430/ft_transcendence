# Prebuilt static binary: the -gnu build needs GLIBC 2.39 (Ubuntu 22.04 ships 2.35)
TRUNK_VERSION := v0.22.2
TRUNK_TRIPLE  := x86_64-unknown-linux-musl
TRUNK_TARBALL := trunk-$(TRUNK_TRIPLE).tar.gz
TRUNK_URL     := https://github.com/trunk-rs/trunk/releases/download/$(TRUNK_VERSION)/$(TRUNK_TARBALL)

install: trunk
	rustup target add wasm32-unknown-unknown

trunk: $(TRUNK_TARBALL)
	tar -xzf $(TRUNK_TARBALL)

$(TRUNK_TARBALL):
	curl -fLO $(TRUNK_URL)

web: trunk
	./trunk serve --open

web-release: trunk
	./trunk build --release

bin:
	cargo build

bin-release:
	cargo build --release

clean:
	rm -fr target dist

fclean: clean
	rm -fr trunk $(TRUNK_TARBALL)
