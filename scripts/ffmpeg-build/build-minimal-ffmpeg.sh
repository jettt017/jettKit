#!/usr/bin/env bash
set -euo pipefail

# ==============================================================================
# JettKit Custom Minimal FFmpeg Windows x64 Build Script (MSYS2 / MINGW64)
# GPLv3 (--enable-gpl --enable-version3, NO --enable-nonfree, NO UPX)
# ==============================================================================

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
MANIFEST_PATH="${MANIFEST_PATH:-$REPO_ROOT/scripts/ffmpeg-build-sources.json}"
WORK_DIR="${WORK_DIR:-/c/ffbuild}"
SOURCES_DIR="$WORK_DIR/sources"
BUILD_DIR="$WORK_DIR/build"
PREFIX="$WORK_DIR/prefix"
OUT_DIR="${OUT_DIR:-$WORK_DIR/out}"
BIN_OUT="$OUT_DIR/bin"
META_OUT="$OUT_DIR/metadata"
LIC_OUT="$OUT_DIR/licenses"
NPROC="${NPROC:-$(nproc)}"

mkdir -p "$SOURCES_DIR" "$BUILD_DIR" "$PREFIX/include" "$PREFIX/lib/pkgconfig" \
         "$BIN_OUT" "$META_OUT" "$LIC_OUT"

export PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig"
export PKG_CONFIG_LIBDIR="$PREFIX/lib/pkgconfig"
export PATH="$PREFIX/bin:$PATH"
export CFLAGS="-O2 -I$PREFIX/include"
export CXXFLAGS="-O2 -I$PREFIX/include"
export LDFLAGS="-L$PREFIX/lib"

echo "=================================================================="
echo "  JettKit Custom Minimal FFmpeg Build (Windows x64 / MINGW64)"
echo "=================================================================="
echo "Repo root  : $REPO_ROOT"
echo "Manifest   : $MANIFEST_PATH"
echo "Work dir   : $WORK_DIR"
echo "Output dir : $OUT_DIR"
echo "CPU cores  : $NPROC"
echo "Compiler   : $(gcc --version | head -n 1)"

# ------------------------------------------------------------------------------
# 1. Download & strictly verify SHA-256 of all 13 pinned upstream tarballs
# ------------------------------------------------------------------------------
echo ""
echo "=== [1/14] Downloading & verifying pinned upstream sources ==="
python3 - "$MANIFEST_PATH" "$SOURCES_DIR" <<'PY'
import hashlib, json, os, subprocess, sys

manifest_path, sources_dir = sys.argv[1], sys.argv[2]
with open(manifest_path, "r", encoding="utf-8") as f:
    data = json.load(f)

for src in data["sources"]:
    dest = os.path.join(sources_dir, src["fileName"])
    expected = src["sha256"].lower()
    if not os.path.exists(dest):
        print(f"Downloading {src['id']} ({src['version']}) from {src['url']}...", flush=True)
        subprocess.run(
            ["curl", "-fsSL", "--retry", "4", "--retry-delay", "3", "--retry-all-errors", "-o", dest, src["url"]],
            check=True,
        )
    h = hashlib.sha256()
    with open(dest, "rb") as fp:
        for chunk in iter(lambda: fp.read(1024 * 1024), b""):
            h.update(chunk)
    actual = h.hexdigest().lower()
    if actual != expected:
        raise SystemExit(f"SHA-256 MISMATCH for {src['id']} ({src['fileName']}): expected {expected}, got {actual}")
    size = os.path.getsize(dest)
    print(f"  [PASS] {src['id']:<18} {size:>10} B  {actual}", flush=True)
PY

# Helper to extract a verified tarball and copy its license file
extract_source() {
  local id="$1"
  local file_name="$2"
  local lic_path="$3"
  local target_dir="$BUILD_DIR/$id"
  rm -rf "$target_dir"
  mkdir -p "$target_dir"
  tar -xf "$SOURCES_DIR/$file_name" -C "$target_dir" --strip-components=1

  if [[ -n "$lic_path" ]]; then
    local rel_lic="${lic_path#*/}"
    if [[ -f "$target_dir/$rel_lic" ]]; then
      cp "$target_dir/$rel_lic" "$LIC_OUT/${id}-LICENSE.txt"
    else
      echo "ERROR: Expected license file '$rel_lic' not found in $id" >&2
      exit 1
    fi
  fi
}

# Copy GPLv3 full license
cp "$REPO_ROOT/licenses/LICENSE.GPLv3" "$LIC_OUT/LICENSE.GPLv3"

# ------------------------------------------------------------------------------
# 2. zlib 1.3.1 (static)
# ------------------------------------------------------------------------------
echo ""
echo "=== [2/14] Building zlib 1.3.1 (static) ==="
extract_source "zlib" "zlib-1.3.1.tar.gz" "zlib-1.3.1/LICENSE"
pushd "$BUILD_DIR/zlib" >/dev/null
make -f win32/Makefile.gcc -j"$NPROC" libz.a
cp zlib.h zconf.h "$PREFIX/include/"
cp libz.a "$PREFIX/lib/"
cat > "$PREFIX/lib/pkgconfig/zlib.pc" <<EOF
prefix=$PREFIX
exec_prefix=\${prefix}
libdir=\${exec_prefix}/lib
includedir=\${prefix}/include

Name: zlib
Description: zlib compression library
Version: 1.3.1
Libs: -L\${libdir} -lz
Cflags: -I\${includedir}
EOF
popd >/dev/null

# ------------------------------------------------------------------------------
# 3. libogg 1.3.5 (static)
# ------------------------------------------------------------------------------
echo ""
echo "=== [3/14] Building libogg 1.3.5 (static) ==="
extract_source "libogg" "libogg-1.3.5.tar.gz" "libogg-1.3.5/COPYING"
cmake -G Ninja -S "$BUILD_DIR/libogg" -B "$BUILD_DIR/libogg/build" \
  -DCMAKE_INSTALL_PREFIX="$PREFIX" \
  -DCMAKE_BUILD_TYPE=Release \
  -DBUILD_SHARED_LIBS=OFF \
  -DINSTALL_DOCS=OFF \
  -DCMAKE_POLICY_VERSION_MINIMUM=3.5
cmake --build "$BUILD_DIR/libogg/build" -j"$NPROC"
cmake --install "$BUILD_DIR/libogg/build"

# ------------------------------------------------------------------------------
# 4. libvorbis 1.3.7 (static)
# ------------------------------------------------------------------------------
echo ""
echo "=== [4/14] Building libvorbis 1.3.7 (static) ==="
extract_source "libvorbis" "libvorbis-1.3.7.tar.gz" "libvorbis-1.3.7/COPYING"
cmake -G Ninja -S "$BUILD_DIR/libvorbis" -B "$BUILD_DIR/libvorbis/build" \
  -DCMAKE_INSTALL_PREFIX="$PREFIX" \
  -DCMAKE_PREFIX_PATH="$PREFIX" \
  -DCMAKE_BUILD_TYPE=Release \
  -DBUILD_SHARED_LIBS=OFF \
  -DCMAKE_POLICY_VERSION_MINIMUM=3.5
cmake --build "$BUILD_DIR/libvorbis/build" -j"$NPROC"
cmake --install "$BUILD_DIR/libvorbis/build"

# ------------------------------------------------------------------------------
# 5. opus 1.5.2 (static)
# ------------------------------------------------------------------------------
echo ""
echo "=== [5/14] Building opus 1.5.2 (static) ==="
extract_source "opus" "opus-1.5.2.tar.gz" "opus-1.5.2/COPYING"
cmake -G Ninja -S "$BUILD_DIR/opus" -B "$BUILD_DIR/opus/build" \
  -DCMAKE_INSTALL_PREFIX="$PREFIX" \
  -DCMAKE_BUILD_TYPE=Release \
  -DBUILD_SHARED_LIBS=OFF \
  -DOPUS_BUILD_PROGRAMS=OFF \
  -DOPUS_BUILD_TESTING=OFF \
  -DOPUS_INSTALL_PKG_CONFIG_MODULE=ON \
  -DCMAKE_POLICY_VERSION_MINIMUM=3.5
cmake --build "$BUILD_DIR/opus/build" -j"$NPROC"
cmake --install "$BUILD_DIR/opus/build"

# ------------------------------------------------------------------------------
# 6. lame 3.100 (static)
# ------------------------------------------------------------------------------
echo ""
echo "=== [6/14] Building lame 3.100 (static) ==="
extract_source "lame" "lame-3.100.tar.gz" "lame-3.100/COPYING"
pushd "$BUILD_DIR/lame" >/dev/null
./configure \
  --prefix="$PREFIX" \
  --host=x86_64-w64-mingw32 \
  --enable-static \
  --disable-shared \
  --disable-frontend \
  --disable-decoder \
  --enable-nasm
make -j"$NPROC"
make install
popd >/dev/null

# ------------------------------------------------------------------------------
# 7. libvpx 1.15.2 (static)
# ------------------------------------------------------------------------------
echo ""
echo "=== [7/14] Building libvpx 1.15.2 (static) ==="
extract_source "libvpx" "libvpx-1.15.2.tar.gz" "libvpx-1.15.2/LICENSE"
pushd "$BUILD_DIR/libvpx" >/dev/null
./configure \
  --prefix="$PREFIX" \
  --target=x86_64-win64-gcc \
  --enable-static \
  --disable-shared \
  --disable-examples \
  --disable-tools \
  --disable-docs \
  --disable-unit-tests \
  --enable-vp9-highbitdepth \
  --as=nasm
make -j"$NPROC"
make install
popd >/dev/null

# ------------------------------------------------------------------------------
# 8. x264 (static, win32thread)
# ------------------------------------------------------------------------------
echo ""
echo "=== [8/14] Building x264 (static) ==="
extract_source "x264" "x264-0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee.tar.gz" "x264-0480cb05fa188d37ae87e8f4fd8f1aea3711f7ee/COPYING"
pushd "$BUILD_DIR/x264" >/dev/null
./configure \
  --prefix="$PREFIX" \
  --host=x86_64-w64-mingw32 \
  --enable-static \
  --disable-shared \
  --disable-cli \
  --enable-strip \
  --disable-opencl \
  --disable-lavf \
  --disable-ffms \
  --disable-gpac \
  --disable-lsmash \
  --enable-win32thread
make -j"$NPROC"
make install
popd >/dev/null

# ------------------------------------------------------------------------------
# 9. x265 4.4 (static)
# ------------------------------------------------------------------------------
echo ""
echo "=== [9/14] Building x265 4.4 (static) ==="
extract_source "x265" "x265-4.4.tar.gz" "x265-4.4/COPYING"
cmake -G Ninja -S "$BUILD_DIR/x265/source" -B "$BUILD_DIR/x265/build" \
  -DCMAKE_INSTALL_PREFIX="$PREFIX" \
  -DCMAKE_BUILD_TYPE=Release \
  -DENABLE_SHARED=OFF \
  -DENABLE_CLI=OFF \
  -DENABLE_LIBNUMA=OFF \
  -DENABLE_ASSEMBLY=ON \
  -DCMAKE_POLICY_VERSION_MINIMUM=3.5
cmake --build "$BUILD_DIR/x265/build" -j"$NPROC"
cmake --install "$BUILD_DIR/x265/build"
# Ensure x265.pc includes -lstdc++ for static linking into C linker
if ! grep -q -- '-lstdc++' "$PREFIX/lib/pkgconfig/x265.pc"; then
  sed -i 's/Libs.private:/Libs.private: -lstdc++ /' "$PREFIX/lib/pkgconfig/x265.pc"
fi

# ------------------------------------------------------------------------------
# 10. dav1d 1.5.2 (static)
# ------------------------------------------------------------------------------
echo ""
echo "=== [10/14] Building dav1d 1.5.2 (static) ==="
extract_source "dav1d" "dav1d-1.5.2.tar.gz" "dav1d-1.5.2/COPYING"
meson setup "$BUILD_DIR/dav1d/build" "$BUILD_DIR/dav1d" \
  --prefix="$PREFIX" \
  --libdir=lib \
  --default-library=static \
  --buildtype=release \
  -Denable_tools=false \
  -Denable_tests=false \
  -Denable_examples=false \
  -Denable_docs=false
ninja -C "$BUILD_DIR/dav1d/build" -j"$NPROC" install

# ------------------------------------------------------------------------------
# 11. nv-codec-headers 12.2.72.0 (header-only)
# ------------------------------------------------------------------------------
echo ""
echo "=== [11/14] Installing nv-codec-headers 12.2.72.0 ==="
extract_source "nv-codec-headers" "nv-codec-headers-12.2.72.0.tar.gz" "nv-codec-headers-12.2.72.0/README"
make -C "$BUILD_DIR/nv-codec-headers" PREFIX="$PREFIX" install

# ------------------------------------------------------------------------------
# 12. AMD AMF Headers 1.4.36 (header-only)
# ------------------------------------------------------------------------------
echo ""
echo "=== [12/14] Installing AMD AMF headers 1.4.36 ==="
extract_source "amf" "AMF-headers-v1.4.36.tar.gz" "amf-headers-v1.4.36/AMF/core/Version.h"
mkdir -p "$PREFIX/include/AMF"
cp -r "$BUILD_DIR/amf/AMF/"* "$PREFIX/include/AMF/"

# ------------------------------------------------------------------------------
# 13. Intel libvpl 2.18.0 (static)
# ------------------------------------------------------------------------------
echo ""
echo "=== [13/14] Building Intel libvpl 2.18.0 (static) ==="
extract_source "libvpl" "libvpl-2.18.0.tar.gz" "libvpl-2.18.0/LICENSE"
cmake -G Ninja -S "$BUILD_DIR/libvpl" -B "$BUILD_DIR/libvpl/build" \
  -DCMAKE_INSTALL_PREFIX="$PREFIX" \
  -DCMAKE_BUILD_TYPE=Release \
  -DBUILD_SHARED_LIBS=OFF \
  -DBUILD_TESTS=OFF \
  -DBUILD_EXAMPLES=OFF \
  -DINSTALL_EXAMPLES=OFF \
  -DINSTALL_DEV=ON \
  -DCMAKE_POLICY_VERSION_MINIMUM=3.5
cmake --build "$BUILD_DIR/libvpl/build" -j"$NPROC"
cmake --install "$BUILD_DIR/libvpl/build"
# Ensure vpl.pc includes -lstdc++ -lole32 for static linking on MinGW
if [[ -f "$PREFIX/lib/pkgconfig/vpl.pc" ]]; then
  if ! grep -q -- '-lstdc++' "$PREFIX/lib/pkgconfig/vpl.pc"; then
    sed -i 's/^Libs:/Libs: -lstdc++ -lole32 /' "$PREFIX/lib/pkgconfig/vpl.pc"
  fi
fi

# ------------------------------------------------------------------------------
# 14. FFmpeg 7.1.3 (Shared DLLs, GPLv3, NO nonfree, stripped)
# ------------------------------------------------------------------------------
echo ""
echo "=== [14/14] Building FFmpeg 7.1.3 (minimal win64-gpl-shared) ==="
extract_source "ffmpeg" "ffmpeg-7.1.3.tar.xz" "ffmpeg-7.1.3/COPYING.GPLv3"

FFMPEG_CONFIGURE_FLAGS=(
  "--prefix=$PREFIX"
  "--arch=x86_64"
  "--target-os=mingw32"
  "--pkg-config=pkg-config"
  "--pkg-config-flags=--static"
  "--enable-gpl"
  "--enable-version3"
  "--disable-nonfree"
  "--enable-shared"
  "--disable-static"
  "--disable-debug"
  "--disable-doc"
  "--disable-ffplay"
  "--disable-autodetect"
  "--enable-w32threads"
  "--disable-pthreads"
  "--enable-zlib"
  "--enable-libx264"
  "--enable-libx265"
  "--enable-libvpx"
  "--enable-libmp3lame"
  "--enable-libopus"
  "--enable-libvorbis"
  "--enable-libdav1d"
  "--enable-ffnvcodec"
  "--enable-nvenc"
  "--enable-amf"
  "--enable-libvpl"
  "--disable-outdevs"
  "--disable-indevs"
  "--enable-indev=lavfi"
  "--disable-network"
  "--extra-cflags=-O2 -I$PREFIX/include"
  "--extra-ldflags=-L$PREFIX/lib -static-libgcc -static-libstdc++ -Wl,-Bstatic -lwinpthread -Wl,-Bdynamic"
  "--extra-libs=-lm -lstdc++ -lole32 -luser32"
)

printf '%s\n' "${FFMPEG_CONFIGURE_FLAGS[@]}" > "$META_OUT/ffmpeg-configure-flags.txt"

pushd "$BUILD_DIR/ffmpeg" >/dev/null
./configure "${FFMPEG_CONFIGURE_FLAGS[@]}"
make -j"$NPROC"
make install
popd >/dev/null

# Stage binaries and strip debug symbols (NO UPX)
echo ""
echo "=== Staging & stripping binaries ==="
cp "$PREFIX/bin/ffmpeg.exe" "$BIN_OUT/"
cp "$PREFIX/bin/ffprobe.exe" "$BIN_OUT/"
cp "$PREFIX/bin/"*.dll "$BIN_OUT/"

strip --strip-all "$BIN_OUT/ffmpeg.exe" "$BIN_OUT/ffprobe.exe"
strip --strip-unneeded "$BIN_OUT/"*.dll

# Inspect DLL imports and bundle any required MinGW runtime DLL (expected: 0)
echo ""
echo "=== Auditing PE DLL imports ==="
: > "$META_OUT/dll-imports.txt"
MINGW_DLLS_COPIED=0
for bin in "$BIN_OUT/ffmpeg.exe" "$BIN_OUT/ffprobe.exe" "$BIN_OUT/"*.dll; do
  bname="$(basename "$bin")"
  echo "--- $bname ---" >> "$META_OUT/dll-imports.txt"
  imports="$(objdump -p "$bin" | awk '/DLL Name:/{print $3}')"
  echo "$imports" >> "$META_OUT/dll-imports.txt"
  for dll in $imports; do
    dll_lower="$(echo "$dll" | tr '[:upper:]' '[:lower:]')"
    case "$dll_lower" in
      kernel32.dll|msvcrt.dll|ucrtbase.dll|user32.dll|gdi32.dll|advapi32.dll|shell32.dll|ole32.dll|ws2_32.dll|bcrypt.dll|secur32.dll|crypt32.dll|ncrypt.dll|shlwapi.dll|oleaut32.dll|psapi.dll|winmm.dll|mfplat.dll|strmiids.dll|vfw32.dll|api-ms-win-*.dll|avcodec-*.dll|avdevice-*.dll|avfilter-*.dll|avformat-*.dll|avutil-*.dll|swresample-*.dll|swscale-*.dll|postproc-*.dll)
        ;;
      *)
        if [[ -f "${MINGW_PREFIX:-/ucrt64}/bin/$dll" && ! -f "$BIN_OUT/$dll" ]]; then
          echo "  [INFO] Copying required MinGW runtime DLL: $dll"
          cp "${MINGW_PREFIX:-/ucrt64}/bin/$dll" "$BIN_OUT/$dll"
          strip --strip-unneeded "$BIN_OUT/$dll" || true
          MINGW_DLLS_COPIED=$((MINGW_DLLS_COPIED + 1))
        fi
        ;;
    esac
  done
done
echo "MinGW runtime DLLs copied: $MINGW_DLLS_COPIED"

# Record MinGW runtime package versions & copy GCC Runtime Library Exception + MinGW-w64 winpthreads licenses
if [[ "$MINGW_DLLS_COPIED" -gt 0 ]]; then
  echo "=== Capturing MinGW runtime package metadata & licenses ==="
  if command -v pacman >/dev/null 2>&1; then
    pacman -Q mingw-w64-ucrt-x86_64-gcc-libs mingw-w64-ucrt-x86_64-libwinpthread > "$META_OUT/mingw-runtime-packages.txt" 2>&1 || true
  fi
  if [[ -f "${MINGW_PREFIX:-/ucrt64}/share/licenses/gcc-libs/RUNTIME.LIBRARY.EXCEPTION" ]]; then
    cp "${MINGW_PREFIX:-/ucrt64}/share/licenses/gcc-libs/RUNTIME.LIBRARY.EXCEPTION" "$LIC_OUT/gcc-runtime-library-exception-3.1.txt"
  elif [[ -f "$REPO_ROOT/licenses/LICENSE.GCC-EXCEPTION-3.1.txt" ]]; then
    cp "$REPO_ROOT/licenses/LICENSE.GCC-EXCEPTION-3.1.txt" "$LIC_OUT/gcc-runtime-library-exception-3.1.txt"
  fi
  if [[ -f "${MINGW_PREFIX:-/ucrt64}/share/licenses/libwinpthread/COPYING" ]]; then
    cp "${MINGW_PREFIX:-/ucrt64}/share/licenses/libwinpthread/COPYING" "$LIC_OUT/mingw-w64-winpthreads-LICENSE.txt"
  elif [[ -f "$REPO_ROOT/licenses/LICENSE.MINGW-W64-WINPTHREADS.txt" ]]; then
    cp "$REPO_ROOT/licenses/LICENSE.MINGW-W64-WINPTHREADS.txt" "$LIC_OUT/mingw-w64-winpthreads-LICENSE.txt"
  fi
fi

# Capture live version & buildconf outputs
"$BIN_OUT/ffmpeg.exe" -version > "$META_OUT/ffmpeg-version.txt"
"$BIN_OUT/ffmpeg.exe" -buildconf > "$META_OUT/ffmpeg-buildconf.txt"
"$BIN_OUT/ffprobe.exe" -version > "$META_OUT/ffprobe-version.txt"

echo ""
echo "=== Output binary inventory ==="
ls -lh "$BIN_OUT"
echo ""
echo "[OK] Custom Minimal FFmpeg build complete."
