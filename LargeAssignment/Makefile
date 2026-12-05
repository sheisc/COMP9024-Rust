####################################################################################
# How to Use in CSE VLAB
# 
# 1. Test all testcases in tests
#
#   make
#   make compileAll
#   make runAll
#
# 2. Test one testcase
#
#   make 
#   make compileOne SCC_SRC_FILE=tests/Factorial.scc
#   make runOne SCC_SRC_FILE=tests/Factorial.scc
#
####################################################################################


PROJ_ROOT_PATH = $(shell pwd)

RS_SRC_FILES = $(shell find ./src -name "*.rs") Cargo.toml

#ALL_SCC_SRC_FILES = $(shell find ./tests -name "*.scc")
#ALL_SCC_SRC_FILES = ./tests/Factorial.scc ./tests/Stack.scc ./tests/BinaryTree.scc ./tests/EnvVars.scc ./tests/MultipleArguments.scc ./tests/DoWhile.scc ./tests/Associativity.scc ./tests/SystemPython3.scc
ALL_SCC_SRC_FILES = ./tests/Factorial.scc ./tests/Stack.scc ./tests/BinaryTree.scc ./tests/EnvVars.scc ./tests/MultipleArguments.scc ./tests/Associativity.scc ./tests/SystemPython3.scc


SCC_SRC_FILE = tests/Factorial.scc

# scc itself is written in Rust (built with cargo);
# gcc is still used to assemble/link the generated x86_64 code with the C runtime in libs/.
CC          = gcc -g

all:
	make scc

scc:  $(RS_SRC_FILES)
	cargo build --release
	cp target/release/scc ./scc

compileOne: scc
	./scc < ${SCC_SRC_FILE} > ${SCC_SRC_FILE}.s
	@echo "\n\n   x86_64 assembly code generated in ${SCC_SRC_FILE}.s\n\n"
	
runOne: scc
	./scc < ${SCC_SRC_FILE} > ${SCC_SRC_FILE}.s
	$(CC) -no-pie ${SCC_SRC_FILE}.s libs/SccHeap.c libs/SccLib.c -I ${PROJ_ROOT_PATH}/libs -o ${SCC_SRC_FILE}.exe
	${SCC_SRC_FILE}.exe


compileAll: scc
	@for testCase in ${ALL_SCC_SRC_FILES}; do \
		echo "\n\n...... $$testCase .... \n\n"; \
		./scc < $$testCase > $$testCase.s; \
		echo "   x86_64 assembly code generated in $$testCase.s\n"; \
	done

runAll: scc
	@for testCase in ${ALL_SCC_SRC_FILES}; do \
		echo "\n\n...... $$testCase .... \n\n"; \
		./scc < $$testCase > $$testCase.s; \
		$(CC) -no-pie $$testCase.s libs/SccHeap.c libs/SccLib.c -I ${PROJ_ROOT_PATH}/libs -o $$testCase.exe; \
		$$testCase.exe; \
	done
	
# https://gcc.gnu.org/onlinedocs/gcc-4.9.2/gcc/Preprocessor-Options.html	
testHeap:
	$(CC) -D USE_OUR_MALLOC_FREE libs/TestSccHeap.c libs/SccHeap.c -I ${PROJ_ROOT_PATH}/libs -o TestSccHeap
	./TestSccHeap
	
clean:
	rm -f *.o *.scc.s scc TestSccHeap
	cargo clean
	make -C tests
	


