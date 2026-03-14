# Makefile for Boa Compiler
# Uses macho64 on macOS, elf64 on Linux

UNAME := $(shell uname)
ifeq ($(UNAME), Darwin)
  NASM_FORMAT = macho64
else
  NASM_FORMAT = elf64
endif

# Pattern rule: compile .snek -> .s
test/%.s: test/%.snek src/main.rs
	cargo run -- $< test/$*.s

# On macOS (including Apple Silicon), link for x86_64 so nasm object matches
ifeq ($(UNAME), Darwin)
  RUSTC_TARGET = --target x86_64-apple-darwin
else
  RUSTC_TARGET =
endif

# Pattern rule: assemble .s and link into executable
test/%.run: test/%.s runtime/start.rs
	nasm -f $(NASM_FORMAT) test/$*.s -o runtime/our_code.o
	ar rcs runtime/libour_code.a runtime/our_code.o
	rustc $(RUSTC_TARGET) -L runtime/ runtime/start.rs -o test/$*.run

clean:
	cargo clean
	rm -f test/*.s test/*.run runtime/*.o runtime/*.a

# Boa test targets (run with: make test)
TEST_NAMES = example let_simple let_add let_nested shadowing example1 example2 example3 example4 add1_var sub1_var negate_var minus times number_only arith_chain triple_nested

test: $(addsuffix .run,$(addprefix test/,$(TEST_NAMES)))
	@echo "=== Running Boa tests ==="
	@echo "example (42):" && ./test/example.run
	@echo "let_simple (5):" && ./test/let_simple.run
	@echo "let_add (15):" && ./test/let_add.run
	@echo "let_nested (11):" && ./test/let_nested.run
	@echo "shadowing (10):" && ./test/shadowing.run
	@echo "example1 (6):" && ./test/example1.run
	@echo "example2 (15):" && ./test/example2.run
	@echo "example3 (150):" && ./test/example3.run
	@echo "example4 (9):" && ./test/example4.run
	@echo "add1_var (42):" && ./test/add1_var.run
	@echo "sub1_var (6):" && ./test/sub1_var.run
	@echo "negate_var (-3):" && ./test/negate_var.run
	@echo "minus (7):" && ./test/minus.run
	@echo "times (42):" && ./test/times.run
	@echo "number_only (42):" && ./test/number_only.run
	@echo "arith_chain (4):" && ./test/arith_chain.run
	@echo "triple_nested (9):" && ./test/triple_nested.run
	@echo "=== All tests passed ==="

.PHONY: clean test
