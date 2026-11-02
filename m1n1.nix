# Shell for building m1n1 and running its proxyclient/hypervisor tools.
# Kept separate from shell.nix so its Rust toolchain doesn't clash with the harness's.
#   nix-shell m1n1.nix --run 'make -C m1n1 -j$(nproc)'
let
    # Pinned: m1n1's Rust lib needs the aarch64-unknown-none-softfloat target, which nixpkgs' rustc doesn't ship
    rustOverlay = import (builtins.fetchTarball {
        url = "https://github.com/oxalica/rust-overlay/archive/c85ccd343087c57da6021cafa1647142ad03e32e.tar.gz";
        sha256 = "0irpfh3g1gbhw9mcvlh38nvy1kfxbad0rgdm92ny8mvddh8f6wxw";
    });
    pkgs = import <nixpkgs> {overlays = [rustOverlay];};
in
    pkgs.mkShell {
        packages = with pkgs; [
            # m1n1 build (USE_CLANG=1 default): unwrapped clang so no host flags leak into the freestanding build
            llvmPackages.clang-unwrapped
            llvmPackages.bintools-unwrapped # llvm-objcopy
            lld
            gnumake
            (rust-bin.stable.latest.minimal.override {targets = ["aarch64-unknown-none-softfloat"];})

            # proxyclient / hypervisor
            (python3.withPackages (ps: with ps; [construct pyserial asn1]))
            img4tool # unwraps the macOS kernelcache (pyimg4 is marked broken in nixpkgs)
            picocom
        ];

        # m1n1 only defaults to clang on macOS
        USE_CLANG = "1";
    }
