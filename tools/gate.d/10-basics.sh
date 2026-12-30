step "Basics: the small rules of the repository (self-test, then the check)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list (SBOM) and pkg-config file of the archive"
BASICS_TMP=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-cubic-eos-capi "$BASICS_TMP/capi.cdx.json"
grep -q '"bomFormat": "CycloneDX"' "$BASICS_TMP/capi.cdx.json"
mkdir -p "$BASICS_TMP/pkg/include" "$BASICS_TMP/pkg/lib"
cp capi/include/*.h "$BASICS_TMP/pkg/include/"
cp target/release/libricemath_cubic_eos_capi.so "$BASICS_TMP/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_TMP/pkg" ricemath_cubic_eos_capi
PKG_CONFIG_PATH="$BASICS_TMP/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_cubic_eos_capi > "$BASICS_TMP/flags.txt"
# shellcheck disable=SC2046
cc -std=c99 capi/examples/example.c $(cat "$BASICS_TMP/flags.txt") -lm -o "$BASICS_TMP/example"
LD_LIBRARY_PATH="$BASICS_TMP/pkg/lib" "$BASICS_TMP/example" > /dev/null
