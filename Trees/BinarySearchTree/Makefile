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
	find . -name "*.png" -a -not -name  "*NodeState.png" -a -not -path "./target/*" | sort | xargs feh -g 720x540 &

# clean all the files generated
clean:
	cargo clean
	rm -rf $(TARGET_EXE) build
	find ./images -name "*.dot" | xargs rm -f

.PHONY: all view clean
