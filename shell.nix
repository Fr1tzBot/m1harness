{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
    packages = with pkgs; [
        arduino-cli
        arduino-language-server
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
