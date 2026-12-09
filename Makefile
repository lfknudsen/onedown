

out/release/onedown.exe: src/main.rs Cargo.toml
	cargo build -r --target-dir out

release: out/release/onedown.exe

out/debug/onedown.exe: src/main.rs Cargo.toml
	cargo build --target-dir out

debug: out/debug/onedown.exe
