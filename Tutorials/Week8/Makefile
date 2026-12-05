# Build:  make      Run: ./main      Clean: make clean
TARGET_EXE = main

all:
	cargo build --release
	cp target/release/$(TARGET_EXE) ./$(TARGET_EXE)

view:
	find . -name "*.png" -a -not -name  "*NodeState.png" | sort | xargs feh -g 720x540 &	

clean:
	cargo clean
	rm -rf $(TARGET_EXE) build
	find ./images -name "*.dot" | xargs rm -f
