#!/bin/sh
# Génère le parser ANTLR (Rust) à partir de grammar/Plust.g4.
# Utilise le tool ANTLR du fork antlr4rust (compatible avec la crate antlr4rust 0.6.0).
#
# Usage : ./scripts/gen-antlr.sh
# Le jar est téléchargé à la première exécution (Java requis).
set -eu

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
JAR="$ROOT/tools/antlr/antlr.jar"
JAR_URL="https://github.com/antlr4rust/antlr4/releases/download/v0.6.0/antlr4-4.13.3-SNAPSHOT-complete.jar"
# Somme de contrôle du jar ci-dessus : vérifiée avant chaque génération, pour
# qu'un jar corrompu ou substitué ne puisse pas produire du code exécuté ensuite.
JAR_SHA256="391e77311794f7c8fed2bc6d291f54b04725e37456d79e1981edfd3fc919b677"
OUT="$ROOT/src/antlr"

verify_jar() {
    actual="$(sha256sum "$JAR" | cut -d' ' -f1)"
    if [ "$actual" != "$JAR_SHA256" ]; then
        echo "Checksum invalide pour $JAR" >&2
        echo "  attendu : $JAR_SHA256" >&2
        echo "  obtenu  : $actual" >&2
        rm -f "$JAR"
        exit 1
    fi
}

if [ ! -f "$JAR" ]; then
    echo "Téléchargement du tool ANTLR (antlr4rust)…"
    mkdir -p "$(dirname "$JAR")"
    curl -fsSL -o "$JAR" "$JAR_URL"
fi
verify_jar

mkdir -p "$OUT"
# Note : antlr4rust 0.6.0 impose le listener (BaseParser exige Listenable)
# Chemin relatif depuis $ROOT pour que l'en-tête généré soit déterministe
cd "$ROOT"
java -jar "$JAR" -Dlanguage=Rust -Xexact-output-dir \
    -o "$OUT" grammar/Plust.g4
rm -f "$OUT"/*.tokens "$OUT"/*.interp
echo "Parser généré dans $OUT"
