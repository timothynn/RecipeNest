{
  description = "RecipeNest - Tauri + React dev environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-24.05";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };
        rustToolchain = pkgs.rust-bin.stable.latest.default;
      in {
        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            rustToolchain
            cargo
            pkg-config
            openssl
            sqlite
            nodejs_20
            # Use pnpm or npm; project scripts use npm by default
            pnpm
            # Tauri CLI
            tauri-cli
            # Linux runtime deps for Tauri (webkitgtk)
            webkitgtk_4_1
            gtk3
            glib
            cairo
            pango
            atk
            gdk-pixbuf
          ];
          RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";
          shellHook = ''
            export XDG_CACHE_HOME=${toString ./.}/.cache
            echo "RecipeNest dev shell ready. Node $(node -v), Rust $(rustc --version)"
          '';
        };
      });
}


