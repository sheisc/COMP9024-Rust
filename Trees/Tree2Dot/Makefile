####################################################################################
# 				How to Use
#
# (1) Build the project
#   make
# (2) Run the executable
#   ./main
# (3) Clean the project
#   make clean
#
# This Makefile simply wraps cargo.
#
#                                                                 COMP9024
####################################################################################

TARGET_EXE = main

all:
	cargo build --release
	cp target/release/$(TARGET_EXE) ./$(TARGET_EXE)

view:
	find ./images -name "*.png" | sort | xargs feh -g 720x540 &

tree:
	python3 FractalTree.py &

tree3:
	python3 FractalTree3.py &

# clean all the files generated
clean:
	cargo clean
	rm -rf $(TARGET_EXE) build
	find ./images -name "*.dot" | xargs rm -f

.PHONY: all view tree tree3 clean
