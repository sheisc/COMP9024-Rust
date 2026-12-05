# Rust port of COMP9024 Strings/FormatString
#
#   make        # cargo build --release && cp target/release/main ./main
#   ./main
#   make clean

TARGET_EXE = main

all:
	cargo build --release && cp target/release/main ./$(TARGET_EXE)

clean:
	cargo clean
	rm -f $(TARGET_EXE)
