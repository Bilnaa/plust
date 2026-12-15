#!/bin/sh
# Installe le binaire `plust` dans ~/.cargo/bin (déjà dans le PATH après rustup).
#
#   curl -fsSL https://raw.githubusercontent.com/Bilnaa/plust/main/install.sh | sh
#
# Depuis un clone du dépôt : `sh install.sh` compile la copie locale.
# Variables : PLUST_REF (branche, défaut main).
set -eu

REPO="https://github.com/Bilnaa/plust.git"
REF="${PLUST_REF:-main}"

CARGO_BIN="${CARGO_HOME:-$HOME/.cargo}/bin"

say() { printf 'plust-install: %s\n' "$1"; }
fail() { printf 'plust-install: erreur : %s\n' "$1" >&2; exit 1; }

# 1. Rust : installer rustup (profil minimal) s'il manque.
if ! command -v cargo >/dev/null 2>&1; then
  if [ -x "$CARGO_BIN/cargo" ]; then
    PATH="$CARGO_BIN:$PATH"
  else
    command -v curl >/dev/null 2>&1 || fail "curl est requis pour installer Rust."
    say "Rust absent, installation de rustup (profil minimal)..."
    # Download first: with `curl | sh`, a failed download would go unnoticed (no pipefail in POSIX sh).
    rustup_init=$(mktemp)
    trap 'rm -f "$rustup_init"' EXIT
    curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs -o "$rustup_init" || fail "rustup download failed."
    sh "$rustup_init" -y --profile minimal
    PATH="$CARGO_BIN:$PATH"
  fi
fi

# 2. Compiler et installer plust.
# Only when run as a file: with `curl | sh`, $0 is "sh" and must not point at the current directory.
SCRIPT_DIR=""
if [ -f "$0" ]; then
  SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
fi
if [ -n "$SCRIPT_DIR" ] && [ -f "$SCRIPT_DIR/Cargo.toml" ] && grep -q '^name = "plust"' "$SCRIPT_DIR/Cargo.toml"; then
  say "Compilation depuis $SCRIPT_DIR..."
  cargo install --locked --force --path "$SCRIPT_DIR"
else
  command -v git >/dev/null 2>&1 || fail "git est requis."
  say "Compilation depuis $REPO ($REF)..."
  # Utilise git et ses identifiants (dépôt privé).
  CARGO_NET_GIT_FETCH_WITH_CLI=true cargo install --locked --force --git "$REPO" --branch "$REF" plust
fi

# 3. Vérifier le PATH.
BIN="$CARGO_BIN/plust"
[ -x "$BIN" ] || fail "binaire introuvable après installation ($BIN)."
say "installé : $BIN"
if [ "$(command -v plust 2>/dev/null)" = "$BIN" ]; then
  say "prêt : plust demo.plust"
else
  say "$CARGO_BIN doit passer en tête du PATH, par exemple :"
  say "  echo 'export PATH=\"\$HOME/.cargo/bin:\$PATH\"' >> ~/.bashrc  (ou ~/.zshrc), puis rouvrez le terminal."
fi
