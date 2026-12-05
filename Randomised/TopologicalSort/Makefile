# Build:  make      Run: ./main      View: make view      Clean: make clean
TARGET_EXE = main

all:
	cargo build --release
	cp target/release/$(TARGET_EXE) ./$(TARGET_EXE)

view:
	find ./images -name "*.png" | sort | xargs feh -g 1024x768  &

clean:
	cargo clean
	rm -rf $(TARGET_EXE) build
	find ./images -name "*.png" | xargs rm -f
	find ./images -name "*.dot" | xargs rm -f
