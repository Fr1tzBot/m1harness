{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
    packages = with pkgs; [
        arduino-cli
        arduino-language-server
        bacon
        cargo
        clang
        clippy
        dfu-programmer
        pkg-config
        rust-analyzer
        rustc
        rustfmt
        udev
        unzip
        usbutils
        v4l-utils

        # 16U2 USB firmware (LUFA)
        pkgsCross.avr.buildPackages.gcc
        pkgsCross.avr.buildPackages.binutils
    ];

buildInputs = with pkgs; [
    libssh2
    linuxHeaders
    openssl
    zlib
    libv4l
  ];

# Lets rust-analyzer find the standard library source
    RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
    LIBCLANG_PATH = "${pkgs.libclang.lib}/lib";

  # bindgen needs to find the system headers (stdint.h, linux/videodev2.h, etc.)
  BINDGEN_EXTRA_CLANG_ARGS = builtins.concatStringsSep " " [
    "-I${pkgs.glibc.dev}/include"
    "-I${pkgs.libv4l.dev}/include"
    "-I${pkgs.linuxHeaders}/include"
    "-I${pkgs.libclang.lib}/lib/clang/${pkgs.lib.versions.major pkgs.libclang.version}/include"
  ];
}
