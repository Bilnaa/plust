<p align="center">
  <img src="docs/logo.png" alt="Plust" width="160">
</p>

<h1 align="center">Plust</h1>

<p align="center"><a href="README.md">English</a> · <b>Français</b></p>

<p align="center">
  Un langage pour écrire les règles d'un jeu de société, et y jouer directement dans le terminal.<br>
  Interpréteur en Rust, REPL et extension VS Code.
</p>

<p align="center">
  <img src="docs/bad-apple.gif" alt="Bad Apple!! joué par un programme Plust" width="720">
  <br><sub>Oui, c'est Bad Apple!!, rendu image par image par un programme Plust (<a href="examples/bad_apple.plust"><code>examples/bad_apple.plust</code></a>).</sub>
</p>

---

## Un jeu en quelques lignes

Un programme Plust décrit une partie en phases : `setup` prépare le plateau, `input` lit le coup du joueur, `rules` le valide, `play` l'applique et `end` décide si la partie est finie. Le moteur gère le tour par tour, l'affichage et les erreurs.

```plust
game Morpion {
  setup {
    Game.players([Player("Croix", "X"), Player("Rond", "O")]);
    var board = Board(3, 3);
  }

  input {
    board.show();
    return Game.current.input_cell();
  }

  rules(cell) {
    if (not board.inside(cell.row, cell.col)) {
      Game.error("Case hors du plateau");
    }
  }

  play(cell) {
    board.set(cell.row, cell.col, Game.current);
  }

  end(cell) {
    if (board.aligned(cell, 3)) { Game.win(Game.current); }
    if (board.is_full()) { Game.draw(); }
  }
}
```

Le langage a aussi des fonctions, des tableaux, des boucles `for` et `while`, du pattern matching (`match` avec gardes), des imports entre fichiers, et des built-ins pensés pour les jeux : `Board`, `Player`, `Game`, et `roll` pour les dés.

## Installer

```sh
curl -fsSL https://raw.githubusercontent.com/Bilnaa/plust/main/install.sh | sh
```

Le script installe Rust s'il manque, compile Plust et place le binaire `plust` dans `~/.cargo/bin`. Depuis un clone, `sh install.sh` fait la même chose.

```sh
plust examples/morpion.plust          # lance une partie
plust --check examples/morpion.plust  # vérifie la syntaxe sans jouer
plust                                 # ouvre le REPL
```

D'autres jeux sont dans `tests/fixtures/` : puissance 4 et jeu de l'oie.

## Le REPL

<p align="center">
  <img src="docs/repl-demo.gif" alt="Démo du REPL Plust" width="640">
</p>

Les variables et les fonctions restent disponibles d'une ligne à l'autre. L'historique se parcourt avec les flèches, et `Tab` complète les mots-clés, les variables et les built-ins. `:help` affiche l'aide, `Ctrl-D` quitte.

## L'extension VS Code

<img src="docs/logo.png" alt="" width="48" align="left">

L'extension se trouve dans [`editors/vscode`](editors/vscode). Elle apporte la coloration syntaxique, une icône pour les fichiers `.plust`, les erreurs de syntaxe soulignées à la sauvegarde (le `;` oublié, entre autres) et un bouton ▶ (ou `F5`) qui lance le fichier dans le terminal intégré pour jouer la partie.

```sh
cd editors/vscode && npm ci && npx vsce package
code --install-extension plust-0.1.0.vsix
```

## Sous le capot

- **Lexer et parser écrits à la main** : descente récursive, et Pratt pour les expressions. Le parser remonte plusieurs erreurs à la fois au lieu de s'arrêter à la première.
- **Un second parser, généré par ANTLR**, gardé comme référence : les tests vérifient que les deux produisent le même arbre. `--parser=generated` permet de l'utiliser.
- **Un interpréteur d'arbre**, avec des scopes, une pile d'appels et des erreurs d'exécution qui donnent la ligne, la colonne et la trace des appels.
- **Plus de 400 tests** (`cargo test`).

Les choix de conception sont détaillés dans [`DECISIONS.md`](DECISIONS.md).

```
src/
├── lexer.rs, token.rs   lexer
├── parser.rs            parser manuel
├── antlr/               parser ANTLR (référence pour les tests)
├── parsing.rs           choix du parser
├── runtime/             interpréteur, valeurs, built-ins
├── game/                moteur de jeu : plateau, joueurs, boucle des phases
└── repl.rs              REPL
```

## Équipe

Plust est né d'un projet de groupe en master. D'autres personnes y ont participé, mais pour des raisons de confidentialité je n'ai pas pu les ajouter ici. Ce projet est aussi le leur.

## Licence

MIT, voir [`LICENSE`](LICENSE).
