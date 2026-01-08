{ pkgs ? import <nixpkgs> {} }:
pkgs.mkShell {
  buildInputs = [
    pkgs.udev
    pkgs.pkg-config
    pkgs.rustup
    pkgs.python3
    pkgs.python3Packages.noise
  ];
}
