{
  description = "Rust, Cryptography & Networking Development Environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
      lib = pkgs.lib;

      # Native C/C++, Cryptography & Networking libraries linked by Rust `-sys` crates
      buildLibs = with pkgs; [
        openssl
        nettle
        gmp
        libsodium
        sqlite
        xz
        zstd
        zlib
        bzip2
        pcsclite
        libpcap
        curl
        libssh2
      ];
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        name = "rust-net-crypto-devshell";

        nativeBuildInputs = with pkgs; [
          # --- Compilers, Linkers & Build Systems ---
          gcc
          clang
          llvm
          lld
          mold                     # Ultra-fast linker for Rust
          sccache                  # Shared compilation cache across Cargo workspaces
          pkg-config
          cmake
          gnumake
          protobuf
          python3
          just                     # Command runner
        ];

        buildInputs = buildLibs;

        packages = with pkgs; [
          # --- Rust Toolchain & Cargo Extensions ---
          rustc
          cargo
          clippy
          rustfmt
          rust-analyzer
          rustPlatform.rustLibSrc
          cargo-nextest            # Fast parallel test runner
          cargo-watch              # Auto-recompile on file save
          cargo-edit               # cargo add/rm/upgrade utilities
          cargo-audit              # Security vulnerability scanner for Cargo.lock
          cargo-expand             # Macro expansion inspector
          cargo-outdated           # Dependency version checker
          cargo-flamegraph         # Profiling & flamegraphs
          cargo-binutils           # LLVM objdump/nm/size wrappers for Rust
          gdb                      # GNU Debugger
          lldb                     # LLVM Debugger (for Rust debugging)

          # --- Cryptography CLI Tools ---
          sequoia-sq               # Modern OpenPGP CLI (`sq`) written in Rust
          age                      # Simple, modern file encryption
          gnupg                    # GnuPG suite
          mkcert                   # Zero-config local trusted TLS certificates
          step-cli                 # Smallstep crypto & X.509/TLS Swiss-army knife
          wireguard-tools          # WireGuard key & tunnel management (`wg`, `wg-quick`)

          # --- Networking & Packet Analysis ---
          wireshark
          tcpdump
          nmap
          rustscan                 # Fast port scanner in Rust
          socat                    # Multipurpose relay (TCP/UDP/UNIX/TLS sockets)
          netcat-gnu               # Classic netcat (`nc`)
          iperf3                   # Network bandwidth measurement
          mtr                      # Network diagnostic traceroute
          dnsutils                 # `dig`, `nslookup`, `nsupdate`
          whois
          iproute2                 # `ip`, `ss`, `tc`, `bridge`
          ethtool
          nftables
          conntrack-tools
          arti                     # Tor implementation in Rust (`arti`)
          tor                      # Standard Tor daemon/relay
          xh                       # Fast HTTP/HTTPS/TLS CLI client in Rust
          websocat                 # CLI WebSocket client/server debugger in Rust
        ];

        env = {
          # Rust stdlib sources for rust-analyzer & backtraces
          RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
          RUST_BACKTRACE = "1";

          # Accelerated compilation (sccache) & linking (clang + mold)
          RUSTC_WRAPPER = "${pkgs.sccache}/bin/sccache";
          CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER = "${pkgs.clang}/bin/clang";
          CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS = "-C link-arg=-fuse-ld=${pkgs.mold}/bin/mold";

          # Dynamic library search path & bindgen/clang headers for `-sys` crates
          LD_LIBRARY_PATH = lib.makeLibraryPath ([ pkgs.stdenv.cc.cc ] ++ buildLibs);
          LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";
          BINDGEN_EXTRA_CLANG_ARGS = "-isystem ${pkgs.llvmPackages.libclang.lib}/lib/clang/${lib.versions.major pkgs.llvmPackages.clang.version}/include -isystem ${pkgs.glibc.dev}/include";

          # Explicit OpenSSL paths for `openssl-sys` / `native-tls`
          OPENSSL_DIR = "${pkgs.openssl.dev}";
          OPENSSL_LIB_DIR = "${pkgs.openssl.out}/lib";
          OPENSSL_INCLUDE_DIR = "${pkgs.openssl.dev}/include";
        };
      };
    };
}
