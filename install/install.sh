#!/bin/sh
# Installs red-blood next to an installed red, which stays as it is. A draft: there are no public releases yet, so it
# takes an archive from tools/package, or RED_RELEASES_URL has to say where the archives are.
#
#     install.sh [red-blood-TARGET.tar.gz]
#
# RED_INSTALL_DIR chooses the folder (~/.local/bin), RED_VERSION the version (the latest).
set -eu

releases_url="${RED_RELEASES_URL:-}"
version="${RED_VERSION:-latest}"
install_dir="${RED_INSTALL_DIR:-${HOME:-}/.local/bin}"

fail() {
  printf 'red-blood installer: %s\n' "$*" >&2
  exit 1
}

[ "${RED_INSTALL_DIR:-}${HOME:-}" ] || fail 'HOME is not set; set RED_INSTALL_DIR to choose an installation directory'
[ $# -le 1 ] || fail 'give one archive, or none'

os="$(uname -s)"
arch="$(uname -m)"
# In a shell that runs under Rosetta, a Mac with an Apple processor says that it's an Intel Mac.
if [ "$os:$arch" = Darwin:x86_64 ] && [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ]; then arch=arm64; fi
case "$os:$arch" in
  Darwin:arm64)
    target=aarch64-apple-darwin
    macos="$(sw_vers -productVersion)"
    [ "${macos%%.*}" -ge 15 ] || fail "macOS 15 or newer is required, this is $macos"
    ;;
  Linux:x86_64|Linux:amd64)
    target=x86_64-unknown-linux-gnu
    grep -qw avx2 /proc/cpuinfo || fail 'this processor has no AVX2, which red-blood needs'
    ;;
  Linux:arm64|Linux:aarch64) target=aarch64-unknown-linux-gnu ;;
  *) fail "unsupported platform: $os $arch" ;;
esac
if [ "$os" = Linux ]; then
  # Such as `glibc 2.39`. Other C libraries don't know this name.
  glibc="$(getconf GNU_LIBC_VERSION 2>/dev/null)" || fail 'glibc 2.34 or newer is required, and this system has another C library'
  glibc="${glibc#glibc }"
  minor="${glibc#*.}"
  [ "${glibc%%.*}" -gt 2 ] || [ "${minor%%.*}" -ge 34 ] || fail "glibc 2.34 or newer is required, this is $glibc"
fi

command -v tar >/dev/null 2>&1 || fail 'tar is required'
tmp_dir="$(mktemp -d "${TMPDIR:-/tmp}/red-blood-install.XXXXXX")" || fail 'could not create a temporary directory'
staged=""
cleanup() {
  rm -rf "$tmp_dir"
  [ -z "$staged" ] || rm -f "$staged"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

name="red-blood-$target"
archive="$name.tar.gz"
if [ $# = 1 ]; then
  [ -f "$1" ] || fail "there is no file $1"
  [ "$(basename "$1")" = "$archive" ] || fail "this computer needs $archive"
  cp "$1" "$tmp_dir/$archive"
  # Without the sums next to it, the archive is what you chose yourself.
  sums="$(dirname "$1")/SHA256SUMS.txt"
  [ ! -f "$sums" ] || cp "$sums" "$tmp_dir/SHA256SUMS.txt"
else
  [ "$releases_url" ] || fail 'there are no public releases yet; give the archive, or set RED_RELEASES_URL'
  command -v curl >/dev/null 2>&1 || fail 'curl is required'
  case "$version" in
    latest) from="$releases_url/latest/download" ;;
    v*) from="$releases_url/download/$version" ;;
    *) from="$releases_url/download/v$version" ;;
  esac
  for file in "$archive" SHA256SUMS.txt; do
    printf 'Downloading %s\n' "$file"
    curl --fail --location --silent --show-error "$from/$file" --output "$tmp_dir/$file" || fail "could not download $file"
  done
fi

if [ -f "$tmp_dir/SHA256SUMS.txt" ]; then
  expected="$(awk -v archive="$archive" '$2 == archive || $2 == "*" archive { print $1; exit }' "$tmp_dir/SHA256SUMS.txt")"
  [ "$expected" ] || fail "SHA256SUMS.txt has no line for $archive"
  if command -v sha256sum >/dev/null 2>&1; then actual="$(sha256sum "$tmp_dir/$archive")"
  elif command -v shasum >/dev/null 2>&1; then actual="$(shasum -a 256 "$tmp_dir/$archive")"
  else fail 'sha256sum or shasum is required'
  fi
  [ "${actual%% *}" = "$expected" ] || fail "the checksum of $archive is wrong"
fi

# Only the program comes out of the archive, so nothing else in it can land anywhere.
tar -xzf "$tmp_dir/$archive" -C "$tmp_dir" "$name/red-blood" || fail "$archive has no red-blood in it"
[ -f "$tmp_dir/$name/red-blood" ] && [ ! -L "$tmp_dir/$name/red-blood" ] || fail "$archive has no red-blood in it"

mkdir -p "$install_dir"
[ ! -d "$install_dir/red-blood" ] || fail "$install_dir/red-blood is a folder"
staged="$install_dir/.red-blood.install.$$"
cp "$tmp_dir/$name/red-blood" "$staged"
chmod 755 "$staged"

# In an empty home, so that the check neither reads nor creates files of yours.
mkdir "$tmp_dir/home"
check() { env -u XDG_CONFIG_HOME -u XDG_DATA_HOME -u XDG_STATE_HOME -u XDG_CACHE_HOME HOME="$tmp_dir/home" NO_COLOR=1 "$staged" "$1"; }
installed="$(check --version)" || fail 'the program does not start on this computer'
checked="$(check --self-check)" || fail 'the program failed its self-check'
[ "$(printf '%s\n' "$checked" | tail -n 1)" = 'red self-check ok' ] || fail 'the self-check ended in an unexpected way'

mv -f "$staged" "$install_dir/red-blood"
staged=""

printf '%s is installed at %s/red-blood.\n' "$installed" "$install_dir"
case ":${PATH:-}:" in
  *":$install_dir:"*) ;;
  *) printf 'Add %s to PATH to run it from any directory.\n' "$install_dir" ;;
esac
printf 'Your red and its files stay as they are. red-blood keeps its own in ~/.config/red-blood.\n'
