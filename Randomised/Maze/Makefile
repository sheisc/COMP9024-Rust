# Build:  make      Run: ./main      View: make view      Clean: make clean
TARGET_EXE = main
EXTRA_EXES = CounterLock CounterNoLock AccessImage ASLR

all:
	cargo build --release
	cp target/release/$(TARGET_EXE) ./$(TARGET_EXE)
	for e in $(EXTRA_EXES); do cp target/release/$$e ./$$e; done

game:
	python3 MineSweeper.py

clean:
	cargo clean
	rm -rf $(TARGET_EXE) $(EXTRA_EXES) build $(TARGET_EXE).gif
	find ./images -name "*.png" | xargs rm -f
	find ./images -name "*.dot" | xargs rm -f

view:
	find ./images -name "*.png" | sort | xargs feh -g 720x540 &

normalize:
	find ./images -name "*.png" | xargs -I {} convert -resize 720x540\> -gravity center -background white {} {}

animation:
	convert -extent 720x540 -gravity center -background white -delay 30 -loop 0 images/*.png $(TARGET_EXE).gif
