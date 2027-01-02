# Maintainer: Nik <n.zernyshkin@gmail.com>
pkgname=ripidle
pkgver=0.3.0
pkgrel=1
pkgdesc="Idle and sleep lifecycle daemon for Wayland"
arch=('x86_64')
url="https://github.com/nikzernyshkin/ripidle"
license=('MIT')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::https://github.com/nikzernyshkin/$pkgname/archive/v$pkgver.tar.gz")
sha256sums=('0bf61bc959c3038033d697d749fa48a91d81a38697f6f2107d0816e41d296d73')

build() {
    cd "$srcdir/$pkgname-$pkgver"
    export CARGO_TARGET_DIR="$srcdir/target"
    cargo build --release --locked
}

package() {
    install -Dm755 "$srcdir/target/release/ripidle" "$pkgdir/usr/bin/ripidle"
    install -Dm644 "completions/ripidle.bash" "$pkgdir/usr/share/bash-completion/completions/ripidle"
    install -Dm644 "$srcdir/$pkgname-$pkgver/LICENSE" "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}
