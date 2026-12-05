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
#                                                                 COMP9024
####################################################################################
TARGET_EXE = main

all:
	cargo build --release
	cp target/release/$(TARGET_EXE) ./$(TARGET_EXE)

view:
	find ./images -name "*.png" | sort | xargs feh --scale-down -g 1024x768  &

normalize:
	find ./images -name "*.png" | xargs -I {} convert -resize 1024x768\> -gravity center -background white {} {}

animation:
	convert -extent 1024x768 -gravity center -background white -delay 200 -loop 0 images/*.png $(TARGET_EXE).gif

# clean all the files generated
clean:
	cargo clean
	rm -rf $(TARGET_EXE) $(TARGET_EXE).gif
	find ./images -name "*.dot" | xargs rm -f
	find ./images -name "*.png" | xargs rm -f

.PHONY: all view normalize animation clean
