# Maintainer: Nik <n.zernyshkin@gmail.com>
pkgname=ripidle
pkgver=0.1.0
pkgrel=1
pkgdesc="Idle and sleep lifecycle daemon for Wayland"
arch=('x86_64')
url="https://github.com/nikzernyshkin/ripidle"
license=('MIT')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::https://github.com/nikzernyshkin/$pkgname/archive/v$pkgver.tar.gz")
sha256sums=('4660f26cb740c14635bd20761539b75aa31d3b911bf5218ba23cb12abaaaa924')

build() {
    cd "$srcdir/$pkgname-$pkgver"
    export CARGO_TARGET_DIR="$srcdir/target"
    cargo build --release --locked
}

package() {
    install -Dm755 "$srcdir/target/release/ripidle" "$pkgdir/usr/bin/ripidle"
    install -Dm644 "$srcdir/$pkgname-$pkgver/LICENSE" "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}
