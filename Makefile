ELF := target/release/n6800-os
BIN := target/release/n6800-os.bin
MAX_FLASH := 5242880

.PHONY: all elf bin size test clean

all: size

elf:
	cargo build --release -p n6800-os

bin: elf
	objcopy -O binary $(ELF) $(BIN)

size: bin
	@SZ=$$(wc -c < $(BIN)); \
	echo "Firmware image: $(BIN) ($$SZ / $(MAX_FLASH) bytes)"; \
	if [ "$$SZ" -gt "$(MAX_FLASH)" ]; then \
		echo "ERROR: Firmware exceeds 5 MB Nokia 6800 internal flash!"; \
		exit 1; \
	fi

test:
	cargo test --lib --workspace

clean:
	cargo clean
