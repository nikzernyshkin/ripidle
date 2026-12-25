pkgname=ripidle
pkgver=0.1.0
pkgrel=1
pkgdesc="Idle and sleep lifecycle daemon for Wayland"
arch=('x86_64')
url="https://github.com/nikzernyshkin/ripidle"
license=('MIT')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::[https://github.com/nikzernyshkin/$pkgname/archive/v$pkgver.tar.gz](https://github.com/nikzernyshkin/$pkgname/archive/v$pkgver.tar.gz)")

build() {
    cd "$_srcdir"
    export CARGO_TARGET_DIR="$srcdir/target"
    cargo build --release --locked
}

package() {
    install -Dm755 "$srcdir/target/release/ripidle" "$pkgdir/usr/bin/ripidle"
}
