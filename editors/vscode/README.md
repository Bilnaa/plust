# Plust pour VS Code

Extension VS Code pour le langage Plust.

## Fonctionnalités

- Reconnaissance des fichiers `.plust`, avec l'icône Plust.
- Coloration syntaxique (grammaire TextMate) : mots-clés, phases du bloc `game` (`setup`, `input`, `rules`, `play`, `end`), chaînes, commentaires `//`, nombres, `true`/`false`/`null`, built-ins (`Game`, `Player`, `Board`, `print`, `roll`), appels de fonctions et opérateurs.
- Commentaire de ligne (`Ctrl+/`), fermeture automatique des accolades, crochets, parenthèses et guillemets.
- Erreurs de syntaxe soulignées dans l'éditeur à l'ouverture et à chaque sauvegarde (`;` manquant, expression invalide, import introuvable...), via `plust --check`.
- Commande **Plust: Run File** : bouton ▶ en haut de l'éditeur, ou `F5` (hors session de debug). Elle lance le fichier dans un nouveau terminal intégré, ce qui permet de jouer les parties.

## Exécution

La commande choisit l'interpréteur dans cet ordre :

1. le réglage `plust.executablePath`, s'il est renseigné ;
2. le binaire `plust` du `PATH` (`plust demo.plust`) ;
3. à défaut, `cargo run -q` sur le projet Plust, si le fichier se trouve dans le dépôt.

Le réglage `plust.parser` (`custom` par défaut, ou `generated`) est transmis via `--parser=`.

## Installer en local

Le `.vsix` et les binaires `plust` (Linux, macOS, Windows) sont aussi attachés à chaque release GitHub, et en artefacts de chaque run de la CI.

```sh
cd editors/vscode
npm ci
npx vsce package                  # compile puis produit plust-0.1.0.vsix
code --install-extension plust-0.1.0.vsix
```

Pour développer : ouvrir `editors/vscode` dans VS Code, puis `F5` lance une fenêtre de test avec l'extension.

## Tests

```sh
cd editors/vscode
npm ci
npm test     # compile, tokenise les .plust du dépôt et teste le placement des erreurs de --check
```
