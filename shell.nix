{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
    packages = with pkgs; [
        arduino-cli
        dfu-programmer
        usbutils
        unzip
        bacon
        cargo
        rustc
        rustfmt
        clippy
        rust-analyzer
    ];

# Lets rust-analyzer find the standard library source
    RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
}
