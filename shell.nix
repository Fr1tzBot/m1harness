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
        pkg-config
        rustc
        rustfmt
        clippy
        rust-analyzer
        udev
    ];

buildInputs = with pkgs; [
    openssl
    libssh2
    zlib
  ];

# Lets rust-analyzer find the standard library source
    RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
}
