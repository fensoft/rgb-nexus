#!/usr/bin/env bash
# Type-check Windows code and build the native dependencies on a non-Windows host.
# Set STUDIO_WINDOWS_BUILD=1 to link the executable instead. For example:
#   STUDIO_WINDOWS_BUILD=1 bash studio/tools/check-windows.sh --locked
# Pass --tests to link the test harness instead of the GUI.
# Prerequisites: Zig, LLVM and rustup target add x86_64-pc-windows-gnu.
set -euo pipefail

# cc-rs and the icon build scripts expect individual tool executables.
case "${0##*/}" in
    x86_64-w64-mingw32-gcc|x86_64-w64-mingw32-g++|zig-link)
        compiler=cc
        if [[ "$0" == *g++ ]]; then compiler=c++; fi
        # cc-rs detects Clang and injects Rust's target triple, which Zig rejects.
        args=("$compiler" -target x86_64-windows-gnu)
        for arg in "$@"; do
            case "$arg" in
                --target=x86_64-pc-windows-gnu) ;;
                # Zig supplies compiler-rt, winpthreads and its own MinGW CRT.
                -lgcc_eh) args+=(-lunwind) ;;
                -lgcc|-lgcc_s|-lmsvcrt|-lmingwex|-lmingw32|-l:libpthread.a|-nodefaultlibs) ;;
                # Rust passes the windows-targets import archives after
                # -Bdynamic. Zig interprets it as "DLL only", unlike MinGW.
                -Wl,-Bstatic|-Wl,-Bdynamic|-Wl,--disable-auto-image-base) ;;
                *) args+=("$arg") ;;
            esac
        done
        exec zig "${args[@]}" ;;
    x86_64-w64-mingw32-ar) exec zig ar "$@" ;;
    x86_64-w64-mingw32-dlltool) exec llvm-dlltool "$@" ;;
    # Without an explicit COFF target, LLVM uses the host architecture.
    windres) exec llvm-windres --target=pe-x86-64 "$@" ;;
esac

cd "$(dirname "$0")/../.."
tools="$PWD/target/windows-tools"
mkdir -p "$tools"
for name in x86_64-w64-mingw32-{gcc,g++,ar,dlltool} zig-link windres; do
    ln -sf "$PWD/studio/tools/check-windows.sh" "$tools/$name"
done
export PATH="$tools:$PATH:/opt/homebrew/opt/llvm/bin:/usr/local/opt/llvm/bin"
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc
export CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++
export AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar
export WINDRES="$tools/windres"
if [[ "${STUDIO_WINDOWS_BUILD:-0}" == 1 ]]; then
    export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$tools/zig-link"
    exec cargo build --target x86_64-pc-windows-gnu "$@"
fi
exec cargo check --workspace --features rgb-hub/windows-bridge --target x86_64-pc-windows-gnu --all-targets "$@"
