####################################################################################
#                 How to Use
#
# (1) Build the project
#   make
# (2) Run the executable
#   ./main
# (3) Clean the project
#   make clean
#
# This Makefile simply wraps cargo.
#                                                                 COMP9024
####################################################################################
TARGET_EXE = main

all:
	cargo build --release
	cp target/release/$(TARGET_EXE) ./$(TARGET_EXE)

clean:
	cargo clean
	rm -rf $(TARGET_EXE) build

view:
	find ./images -name "*.png" | sort | xargs feh -g 1280x720  &

clean: clean-dot
clean-dot:
	find ./images -name "*.dot" | xargs rm -f
