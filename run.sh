# Steps to run the kernel from building to creating the boot-image to running the qemu vm
#
# This file is somewhat redundant as 
#       [target.'cfg(target_os = "none")']
#       runner = "bootimage runner"
# (.config/config.toml)
# makes '$ cargo run' execute those exact steps


# Build kernel binary
cargo build --target x86_64_config.json # possibly handled already by [build] in Cargo.toml

# Build the bootimage
cargo bootimage --target x86_64_config.json 

# Run qemu
qemu-system-x86_64 -drive format=raw,file=target/x86_64_config/debug/bootimage-os_in_rust.bin

