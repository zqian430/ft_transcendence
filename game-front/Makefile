install:
	rustup target add wasm32-unknown-unknown
	cargo install --locked trunk

web:
	trunk serve --open

web-release:
	trunk build  --release

bin:
	cargo build

bin-release:
	cargo build --release
