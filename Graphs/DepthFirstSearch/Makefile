####################################################################################
# 				How to Use
#
# (1) Build the project (cargo build --release, then copy the binary to ./main)
#   make
# (2) Run the executable
#   ./main
# (3) Clean the project
#   make clean
#
#                                                                 COMP9024
####################################################################################
TARGET_EXE = main

all:
	cargo build --release
	cp target/release/$(TARGET_EXE) ./$(TARGET_EXE)

view:
	find ./images -name "*.png" | sort | xargs feh -g 720x540 &

clean:
	cargo clean
	rm -rf $(TARGET_EXE) build
	find ./images -name "*.dot" | xargs rm -f
	find ./images -name "*.png" | xargs rm -f

.PHONY: all view clean
