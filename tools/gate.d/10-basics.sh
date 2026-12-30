step "Repository basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "Parts list (SBOM) and pkg-config file of the C library"
cargo build --offline --locked $J --release -p ricemath-padic-capi
basics_tmp="$(mktemp -d)"
python3 -I tools/make_sbom.py ricemath-padic-capi "$basics_tmp/capi.cdx.json"
test -s "$basics_tmp/capi.cdx.json"
mkdir -p "$basics_tmp/pkg/include" "$basics_tmp/pkg/lib"
cp capi/include/* "$basics_tmp/pkg/include/"
cp target/release/libricemath_padic_capi.so "$basics_tmp/pkg/lib/" 2>/dev/null || cp target/release/libricemath_padic_capi.dylib "$basics_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_tmp/pkg" ricemath_padic_capi
PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_padic_capi
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $(PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_padic_capi) -Wl,-rpath,"$basics_tmp/pkg/lib" -o "$basics_tmp/example"
"$basics_tmp/example" > /dev/null
