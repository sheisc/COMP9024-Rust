# Rust port of COMP9024 Strings/BoyerMooreGoodSuffix
#
#   make        # cargo build --release && cp target/release/main ./main
#   ./main
#   make clean

TARGET_EXE = main

all:
	cargo build --release && cp target/release/main ./$(TARGET_EXE)

view:
	find ./images -name "*.png" | sort | xargs feh -g 1024x768  &

clean:
	cargo clean
	rm -f $(TARGET_EXE)
	find ./images -name "*.dot" | xargs rm -f
