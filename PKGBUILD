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
    install -Dm644 "completions/_ripidle" "$pkgdir/usr/share/zsh/site-functions/_ripidle"
    install -Dm644 "completions/ripidle.fish" "$pkgdir/usr/share/fish/vendor_completions.d/ripidle.fish"
    install -Dm644 "doc/ripidle.1" "$pkgdir/usr/share/man/man1/ripidle.1"
    install -Dm644 "config.example.toml" "$pkgdir/usr/share/doc/$pkgname/config.example.toml"
    install -Dm644 "systemd/user/ripidle.service" "$pkgdir/usr/lib/systemd/user/ripidle.service"
    install -Dm644 "LICENSE" "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}
