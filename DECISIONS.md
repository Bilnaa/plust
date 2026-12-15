# Décisions de conception

## Nombres

Deux types numériques : les **entiers** (`42`) et les **décimaux** (`3.14`, toujours avec un chiffre de chaque côté du point).

- `+`, `-`, `*`, `%` entre deux entiers donnent un entier ; si l'un des deux est décimal, le résultat est décimal.
- `/` donne **toujours un décimal** : `7 / 2` vaut `3.5`, `6 / 2` vaut `3.0`. Division par zéro = erreur d'exécution.
- Les positions sur le plateau (`row`, `col`) et l'argument de `roll` doivent être des entiers (sinon erreur d'exécution).
- Les entiers sont sur 64 bits. Un littéral trop grand est une erreur de syntaxe ; un dépassement de capacité pendant un calcul est une erreur d'exécution.
- Le lexer distingue directement les deux : token `Int` (`42`) ou `Float` (`3.14`).

## Chaînes

Délimitées par `"`, **sans séquence d'échappement**.

- Une chaîne ne peut pas contenir de `"` : utiliser `'` ou `« »` à la place (`"Case 'A1' déjà prise"`).
- `+` entre deux chaînes les concatène (`"a" + "b"` vaut `"ab"`). Mélanger une chaîne et un autre type (`"Score : " + 3`) est une erreur de type : pas de conversion implicite.
- `\` est un caractère normal : `"a\nb"` contient littéralement `\` puis `n`, pas un retour à la ligne.
- Une chaîne peut s'étendre sur plusieurs lignes ; le retour à la ligne fait partie de la chaîne.
- Chaîne non terminée = erreur lexicale, signalée à la position du `"` ouvrant.

## Fins de ligne

Le lexer maison accepte les trois conventions : `\n` (Linux, macOS), `\r\n` (Windows) et `\r` seul (ancien Mac). Les tokens et leurs positions (ligne, colonne) sont identiques dans les trois cas : `\r\n` compte pour une seule fin de ligne, un `\r` seul en compte une, et un commentaire `//` s'arrête sur l'un comme sur l'autre (#60).

Le parser ANTLR lit lui aussi les trois, mais son runtime ne compte les lignes que sur `\n` : avec des `\r` seuls, ses erreurs et les positions de son arbre restent toutes en ligne 1. On ne corrige pas le code généré ; le parser maison, utilisé par défaut, donne les bonnes positions.

## Mots réservés

Les mots-clés sont réservés partout (pas seulement dans le bloc `game`) : ils ne peuvent pas servir de nom de variable, de fonction ou de paramètre.

- Langage : `true false null and or not if else while for in fun var return match import case _`
- Phases du jeu : `game setup input rules play end`

Le lexer est sensible à la casse : `Game` (classe built-in) n'est pas le mot-clé `game`. `input_number`, `endgame` ou `_score` sont des identifiants normaux.

## Positions dans l'AST

Chaque `Expression`, `Statement` et `FunctionDeclaration` stocke sa `line` **et** sa `column` (comptées à partir de 1, position du premier caractère), pour des erreurs d'exécution précises. Côté parser ANTLR : `ctx.start.column + 1` (ANTLR compte à partir de 0).

## Précédence et syntaxe des expressions

Précédence des opérateurs, du plus fort au plus faible :

| Priorité | Opérateurs | Associativité |
| --- | --- | --- |
| 1 (forte) | `f(...)`, `a.b` (appel, accès propriété) | gauche |
| 2 | `-`, `not` (unaires) | préfixe |
| 3 | `*`, `/`, `%` | gauche |
| 4 | `+`, `-` | gauche |
| 5 | `<`, `<=`, `>`, `>=` | gauche |
| 6 | `==`, `!=` | gauche |
| 7 | `and` | gauche |
| 8 | `or` | gauche |
| 9 (faible) | `=` (assignation) | droite |

Règles associées :

- `not a == b` se parse `(not a) == b` (`not` est prioritaire sur `==`).
- `a == b == c` associe à gauche (`(a == b) == c`).
- Les parenthèses sont effacées à la construction de l'AST (pas de nœud `Grouping`), donc `(x) = 1` est une assignation valide.
- La position (`line`, `column`) d'une expression composée (binaire, logique, appel, accès propriété, assignation) est celle de son opérande gauche (parenthèses effacées : `(1 + 2) * 3` porte la position de `1`).
- Les littéraux négatifs ne sont pas autorisés dans les patterns de `match`.
- Un `match (x) {}` vide est syntaxiquement accepté.
- Les fonctions `fun` ne peuvent être déclarées qu'après le bloc `game`.

## Pattern matching (`match`)

`match` est une **expression** : elle renvoie la valeur du premier cas dont le motif et la garde acceptent le sujet (`var y = match (x) { … };`, `return match (pos) { … };`).

```plust
match (board.get(row, col)) {
  case null => null
  case c if c > 10 => c
  case 1 | 2 | 3 => 0
  case _ => -1
}
```

- Syntaxe : `match '(' expr ')' '{' matchCase* '}'`, chaque cas étant `case pattern ('if' expr)? '=>' expr` **sans séparateur** (le `case` suivant ou le `}` termine le résultat du cas précédent).
- Motifs atomiques : littéraux (`Int`, `Float`, `String`, `true`, `false`, `null`), `_` (joker) et identifiant (liaison, ex. `case c`). Un motif peut être une alternative de plusieurs atomes séparés par `|` (`case 9 | 18 | 27`).
- Le sujet est évalué **une seule fois**. Les cas sont essayés de haut en bas ; le premier qui correspond l'emporte (un `_` ou un `case c` avant un autre cas rend les suivants inaccessibles, sans erreur).
- L'égalité des motifs littéraux est celle de `==` : `case 1` filtre `1.0` et inversement (voir « Égalité »).
- Une garde `if` doit être un **booléen** (même règle que `if`/`while`). Elle est évaluée après la liaison et avant le résultat du cas.
- La liaison d'un motif (`case c`) et le résultat du cas vivent dans un **scope propre** au cas : `c` ne fuit pas dans le scope englobant et masque une éventuelle variable homonyme le temps du cas.
- Aucun cas ne correspond (y compris `match (x) {}`) = **erreur d'exécution** « No match case matched … », à la position du `match` : une expression `match` doit toujours produire une valeur.

## Parser ANTLR (oracle)

Le parser bootstrap (#03) utilise **antlr4rust 0.6.0** (runtime Rust) avec le tool jar du fork `antlr4rust/antlr4` (4.13.3-SNAPSHOT, tourne sur Java 25).

- L'ANTLR officiel 4.13.2 n'a pas de cible Rust ; `antlr-rust` 0.3.0-beta est figé depuis 2022 ; `antlr-rust-codegen` (pur Rust, sans Java) était une alternative mais s'éloigne du tool ANTLR vu en cours.
- La grammaire `grammar/Plust.g4` a **son propre lexer** : le parser oracle est indépendant de `src/lexer.rs` (comparaison de deux chaînes lexer+parser complètes, pas juste deux parsers), et ça évite le boilerplate d'adaptateur de tokens.
- Génération : `scripts/gen-antlr.sh`, code généré committé dans `src/antlr/`. Le script vérifie la somme SHA-256 du jar téléchargé (`391e77311794f7c8fed2bc6d291f54b04725e37456d79e1981edfd3fc919b677`) avant de générer : un jar substitué ne peut pas produire du code compilé ensuite.
- Le code généré est compilé dans le binaire (`mod antlr;` dans `src/main.rs`) : depuis #13, `--parser=generated` l'utilise à l'exécution, en plus de son rôle d'oracle dans les tests.
- Les en-têtes `// Generated from grammar/Plust.g4 by ANTLR 4.13.2` viennent du template du fork, pas de la version du jar (qui est bien 4.13.3-SNAPSHOT). Ne pas s'y fier pour identifier l'outil.
- Après toute modification de `grammar/Plust.g4`, régénérer et committer : `./scripts/gen-antlr.sh && git diff --exit-code src/antlr` doit sortir vide.

## Parser maison : programme et bloc `game` (story #55)

Le parser maison lit un programme complet et produit le même `Program` que l'oracle ANTLR.

- **Trois points d'entrée** : `Parser::parse_file` lit les éléments d'un fichier (imports, `game`, fonctions, instructions) et renvoie un `ParsedFile` ; `Parser::parse` en fait un `Program` ; `Parser::parse_module` en fait un `Module` (voir « Système d'imports »). Le paramètre `allow_game` de `parse_file` n'autorise le mot-clé `game` que pour un programme.
- **Règles d'un programme** : exactement un `game` (`Missing game declaration.` s'il manque, `Only one game declaration is allowed.` s'il y en a deux), aucune instruction au premier niveau, imports en tête, fonctions **après** le `game` (`Functions must be declared after the game declaration.`). Les erreurs de lecture sont renvoyées avant ces contrôles.
- **Bloc `game`** : `game Nom { … }` contient cinq phases dans n'importe quel ordre. `setup`, `input`, `play` et `end` sont obligatoires, `rules` est facultative. `rules`, `play` et `end` acceptent un paramètre facultatif (`play(coup)`), `setup` et `input` n'en acceptent pas.
- **Messages alignés sur l'oracle** : `Duplicate 'play' phase in game 'G'.` (position du second mot-clé), `Missing required 'play' phase in game 'G'.` et `Invalid phase in game 'G'.` (position du mot `game`).
- **Récupération d'erreurs** : le corps d'une phase est un bloc, il réutilise `parse_block_body` : une erreur dans `setup` n'empêche pas de signaler une erreur dans `play`. Une erreur d'en-tête (nom manquant, `{` absente, phase inconnue) abandonne le reste du bloc `game`.
- **Expressions et instructions ajoutées** pour lire les jeux : appel `f(x)`, accès `a.b`, assignation de propriété `a.b = v`, tableau `[a, b]` (niveau `parse_postfix`, plus fort que tous les opérateurs, positionnés sur l'opérande de gauche) et boucle `for (x in liste) …`. Code repris de la PR brouillon #51 (REPL) pour limiter les conflits à sa réouverture.
- **Équivalence avec l'oracle** : `test_custom_parser_matches_the_oracle_on_the_game_files` compare le `Program` des deux parsers, positions comprises, sur les trois fixtures et `examples/morpion.plust`.
- **Limite connue** : un nom de jeu absent produit `Expect game name. Found '…'.` et non le `Missing game name.` de l'oracle, car `consume` ajoute toujours le token trouvé.

## Choix du parser dans le CLI (story #13)

`plust [--parser=custom|generated] <file.plust>` : le parser maison est utilisé par défaut, le parser ANTLR reste disponible comme oracle de test et pour déboguer.

- **Un seul point d'entrée** : `src/parsing.rs` (`parse_program`, `parse_module`) choisit le parser selon `ParserKind`. `main.rs` l'utilise pour le fichier principal, `modules.rs` pour les fichiers importés : le flag s'applique aussi aux imports.
- **`enum ParserKind` plutôt qu'une `String`** : le compilateur vérifie que chaque `match` traite les deux parsers.
- **Erreurs structurées** : les deux parsers renvoient des `ParseError` (message, ligne, colonne) ; les erreurs du lexer maison et d'ANTLR sont converties dans ce type. C'est l'appelant qui choisit l'affichage : `main` affiche toutes les erreurs (`ligne:colonne: message`), `modules` les convertit toutes en `RuntimeError` avec le fichier importé : la première porte les suivantes dans `related`.
- **Deux fonctions plutôt qu'une générique** : `parse_program` et `parse_module` se ressemblent (seuls l'appel ANTLR et la méthode du parser maison changent). Les fusionner demandait des génériques et des pointeurs de fonction pour une quinzaine de lignes : on a gardé la lisibilité.
- **Codes de sortie** : `2` pour une erreur d'usage (`--parser` inconnu, fichier absent ou illisible), `1` pour une erreur du programme `.plust`.
- **Tests** : l'équivalence des arbres sur les jeux est couverte par le test oracle de #55 ; `src/parsing/tests.rs` vérifie le refus d'un `--parser` inconnu et que les deux parsers signalent une erreur (lexer ou parser) à la même position.

## Moteur de jeu (feature phare #15)

Les objets runtime du moteur (`Cell`, `Board<T>`, `Player`, `GameState`, `GameSignal`, `GameError`) sont implémentés en Rust pur dans `src/game.rs` et `src/game/board.rs`, sans dépendance sur l'évaluateur (stories #5/#8).

- **Positions 0-based sur le plateau** : `Cell { row, column }` compte à partir de 0 (`row = 0` en haut, `row = board.height - 1` en bas), justifié par l'exemple Puissance 4 du `ONE_PAGER.md` (`var row = board.height - 1;` pour partir de la ligne la plus basse). Le champ Rust s'appelle `column` et correspond à `col` côté Plust.
- **Contrat de `Board<T>` et frontière `i64 → usize`** : `Board<T>` est générique sur le contenu des cases (`Option<T>`, `None` = case vide) pour accepter n'importe quelle valeur Plust. `Board::new` rejette les dimensions nulles (`0`), les dépassements de capacité (`checked_mul` / allocation) et tout plateau de plus de `MAX_CELLS = 1_000_000` cases (plafond explicite : sur macOS, l'overcommit laisserait réserver puis remplir un plateau de plusieurs gigaoctets au lieu d'échouer). `get`, `set` et `top` renvoient un `Result<_, GameError>` (type d'erreur unifié avec `GameState`, converti en `RuntimeError` par l'évaluateur plus tard) ; les prédicats (`inside`, `is_column_full`, `aligned`) renvoient simplement `false` hors limites. Côté évaluateur (#5/#8), les coordonnées venant du langage Plust sont des `i64` : les valeurs négatives devront être rejetées avant d'appeler `inside`/`get`/`set`/`top`/`aligned` (qui attendent des `usize`).
- **Vider une case et mapping `Value::Null → None`** : `Board::set(row, col, value: Option<T>)` accepte `None` pour vider une case (qui n'est alors plus comptée par `top`, `is_full`, `is_column_full` ni `aligned`). À l'intégration (#5/#8), l'évaluateur devra toujours mapper `Value::Null` vers `None` (jamais `Some(Value::Null)`), sinon des cases `null` seraient traitées comme des pièces identiques occupées.
- **Les builtins restent des primitives** : les calculs purs du domaine s'écrivent EN Plust, pas en builtin Rust. Exemple : la détection de position morte (`is_dead(board, n)`, nul inévitable avant plateau plein) est une fonction Plust dans `examples/morpion.plust` composée de `while` + `board.inside` + `board.get`. Les builtins couvrent uniquement ce qui touche l'hôte : E/S (`print`, `input_number`, `input_cell`, `wait`, `board.show()`), hasard (`roll`) et le plateau natif (`Board`/`Player`/`Game`). Un rendu scriptable en Plust demanderait des primitives de conversion (`string(v)`) et un print sans retour à la ligne — décision de langage à prendre en équipe si besoin.
- **Sémantique de `aligned(cell, n)`** : vrai si au moins `n` pièces identiques (`Some(v)` comparées par `PartialEq`) sont alignées en passant par `cell` sur l'un des 4 axes (ligne, colonne, diagonale NO-SE, diagonale SO-NE), en comptant dans les deux sens à partir de `cell`. Renvoie `false` si `n <= 1`, si la case est vide ou hors plateau. Pour `Player`, `PartialEq` et `Hash` ne considèrent que `(name, symbol)` (champs privés pour préserver l'invariant d'unicité de `GameState`) et ignorent `skip` afin qu'un joueur garde la même identité de pièce quel que soit son état de tour.
- **Gestion des tours et avance rapide des `skip`** : `GameState::new` (et `register_players`) rejette les listes vides, les doublons de `(name, symbol)` ainsi que tout `symbol` identique même avec des noms différents (pièces ambiguës à l'affichage). `advance_turn()` passe au premier joueur disponible en décrémentant le compteur `skip` des joueurs sautés (y compris en chaîne). Si tous les joueurs ont `skip > 0`, `advance_turn()` calcule `min_skip` (le minimum des compteurs) et le soustrait à tous les joueurs avant de dérouler la boucle : au moins un joueur atteint `0` et reçoit le tour sans jamais faire jouer un joueur qui doit encore passer (même en cas de compteurs asymétriques, ex. `A.skip=5, B.skip=1`).
- **Signaux = contrôle de flux ≠ `RuntimeError`** : `GameSignal::{Error(String), Win(usize), Draw}` modélise les interruptions de phase (`Game.error`, `Game.win`, `Game.draw`) qui rendent la main au moteur (décision prise dans #12), et non des erreurs d'exécution fatales. `set_signal` renvoie `Result<(), GameError>` et refuse un `Win(index)` hors bornes, un signal posé après fin de partie (`is_over() == true`), ou l'écrasement d'un signal encore en attente. Seuls `Win` et `Draw` font passer `is_over()` à `true` (y compris après `take_signal()`). En PR2, `Game.error`, `Game.win` et `Game.draw` déclenchent une interruption interne (`EvalInterrupt::Signal` → `Flow::Signal`) qui court-circuite immédiatement la phase en cours (et toute fonction appelée) en refermant tous les scopes, sans empiler de `StackFrame` d'erreur.
- **Boucle du moteur (`src/game/engine.rs`)** : `GameEngine` associe un `Program`, un `GameState` partagé (`Rc<RefCell<GameState>>`) et un `Interpreter` (via `Interpreter::from_program` puis `interpreter.attach_game(...)`). `run(&mut self, input: &mut dyn BufRead, output: &mut dyn Write)` exécute :
  1. Si `state.is_over()` est déjà vrai, renvoie immédiatement le `GameOutcome` enregistré sans ré-exécuter `setup`.
  2. `setup` directement dans le scope global (`execute_in_global_with_console`, sans `push_scope`, tandis que les blocs internes `{ ... }` restent locaux). `Game.error(...)` dans `setup` lève une `RuntimeError` ; si aucun joueur n'a été enregistré via `Game.players(...)`, le moteur renvoie également une `RuntimeError`.
  3. Boucle par tour tant que `!state.is_over()` :
     - `input` dans un scope frais : doit retourner une valeur (`Flow::Return(Some(coup))`), sinon `RuntimeError`.
     - `rules(coup)` (optionnel) dans un scope frais avec le paramètre lié au coup.
     - `play(coup)` dans un scope frais avec le paramètre lié au coup.
     - `end(coup)` (paramètre optionnel) dans un scope frais.
  4. Après **chaque** phase de la boucle, le moteur consomme `take_signal()` : `Error(msg)` affiche `msg` et relance `input` sans changer de joueur ; `Win(i)` affiche `"{nom} gagne !"` et renvoie `GameOutcome::win(nom)` ; `Draw` affiche `"Match nul !"` et renvoie `GameOutcome::draw()` ; aucun signal après `end` appelle `advance_turn()` et passe au tour suivant. `Error(msg)` n'est accepté qu'avant que le coup soit appliqué (`input`, `rules`) : dans `play` ou `end` c'est une `RuntimeError` (« Game.error is not allowed in … »), car relancer `input` rejouerait le joueur alors que `play` a déjà posé la pièce et avancé les compteurs, sans possibilité d'annuler.
- **`Game` en tant que classe statique attachée** : `Game` n'est pas une variable dans `Environment` mais un identifiant reconnu spécialement dans `PropertyGet`, `PropertySet` et `FunctionCall` lorsque l'objet est `Variable { name: "Game" }`. `Game.current` lit le joueur courant dans le `GameState` attaché (sans maintenir d'emprunt `RefCell` actif pendant l'évaluation). `Game.players(liste)` n'est autorisé qu'une seule fois (`GameState::register_players` refuse un second appel).
- **Objets partagés, propriétés libres et lecture seule** : `Value` porte `Player(Rc<RefCell<Player>>)`, `Board(Rc<RefCell<Board<Value>>>)` et `Cell(Cell)`. `GameState` stocke les mêmes `Rc<RefCell<Player>>` que le script afin que les mutations (`for (p in players) { p.pos = 0; }`, `Game.current.skip(1)`) opèrent sur le même joueur. `Player` stocke ses propriétés libres dans `props: HashMap<String, Value>` (ignorées par `PartialEq` et `Hash`, comme `skip`). Les propriétés intégrées `Game.*`, `Board.*` (`height`, `width`), `Cell.*` (`row`, `col`) ainsi que `Player.name` et `Player.symbol` sont **en lecture seule** : toute assignation lève une `RuntimeError`.
- **Cycles `Rc` et égalité de `Board`** : des cycles de références créés par un script (`p.me = p;`, `b.set(0, 0, b);`) fuient jusqu'à la fin du processus — compromis assumé sans GC pour un CLI mono-partie. `Value::Board` se compare par identité (`Rc::ptr_eq`) pour éviter toute récursion infinie sur un plateau auto-référentiel.
- **Rendu terminal (`Board::render` / `board.show()`)** : grille bordée ASCII produite sans saut de ligne final, avec les coordonnées (numéros de colonnes en en-tête, numéros de lignes à gauche, 0-based), au format :
  ```text
     0   1   2
    +---+---+---+
  0 | X | O | . |
    +---+---+---+
  1 | . | . | . |
    +---+---+---+
  ```
  Une case vide s'affiche `.`, une case occupée s'affiche via `Value::display` (le symbole pour un `Player`). Si une pièce dépasse 1 caractère, la largeur des colonnes s'adapte au maximum observé pour préserver l'alignement.
- **Représentation d'affichage (`Value::display`)** : partagée par `print` et `board.show()` — `Int` en décimal (`"42"`), `Float` toujours avec un point (`"3.0"` pour un entier fini, `"3.5"` sinon), `String` telle quelle, `Boolean` (`"true"` / `"false"`), `Null` (`"null"`), `Array` récursif (`"[a, b]"`), `Player` → son symbole, `Board` → `"Board(HxW)"`, `Cell` → `"(row, col)"`.
- **Entrées/sorties (`std::io`)** : toutes les E/S passent par `std::io::{BufRead, Write}` — pas de trait `Console` custom : `main` passe `stdin().lock()`/`stdout().lock()`, et les tests substituent un `Cursor` (entrée scriptée) + `Vec<u8>` (sortie capturée). Formats d'entrée : `input_number()` lit une ligne et parse un `i64` (espaces de bord ignorés) ; `input_cell()` lit une ligne au format `"row col"` (deux entiers non négatifs séparés par des espaces) et renvoie une `Value::Cell` ; `wait(msg)` affiche `msg` puis lit une ligne. Une entrée malformée n'est jamais fatale à `input_number`/`input_cell` : le message « Invalid … input » est affiché et la saisie est redemandée (une démo jouable doit survivre à une faute de frappe) ; seul l'EOF lève une `RuntimeError` « Unexpected end of input » à la position de l'appel. Les coordonnées sont parsées en `i64` puis les négatifs rejetés, jamais reconverties modulo.
- **PRNG de `roll(n)`** : générateur xorshift64 pur Rust (aucune dépendance externe), stocké dans `Interpreter` et seedé une fois par `SystemTime` (mélangé à un compteur atomique pour distinguer deux instances créées dans la même nanoseconde, avec repli non nul). `roll(n)` exige un `Int >= 1` et renvoie un entier uniforme dans `1..=n`.

## Conditions (booléens stricts)

- Les conditions de `if` et `while`, ainsi que les opérandes de `not`, `and` et `or`, doivent être des **booléens**. Toute autre valeur (`Int`, `Float`, `String`, `Null`…) déclenche une `RuntimeError` à la position de l'expression concernée.
- Pas de « truthiness » à la Lox / JS / Python : `if (0)`, `if ("")` et `if (null)` sont des erreurs d'exécution. Pour tester une case vide, comparer explicitement : `board.get(r, c) == null`.
- Choix motivé par le domaine : des règles de jeu doivent être explicites, et une condition qui n'est pas un booléen est presque toujours une erreur de logique.

## Variables et scopes (runtime #5)

- `Environment` (`src/runtime/environment.rs`) est une **pile de scopes** (`Vec<HashMap<String, Value>>`) : `scopes[0]` est le scope global (variables de `setup`), le dernier est le scope courant. L'interpréteur appelle `push_scope()` en entrant dans un bloc et `pop_scope()` en sortant.
- `define` écrit toujours dans le scope courant (un `var` peut masquer une variable d'un scope englobant). `get` et `assign` cherchent du scope courant vers le global ; un nom introuvable est une `RuntimeError` (« Variable inconnue » / « Variable non déclarée »). `assign` ne crée jamais de variable : il faut un `var` avant.
- **Pourquoi une pile et pas une chaîne de parents (`Rc<RefCell<Environment>>`)** : en Plust, `fun` n'existe qu'au niveau du fichier (pas de fonctions imbriquées ni de lambdas), donc aucune fonction ne peut capturer un scope local : les closures n'existent pas. Une pile suffit et reste beaucoup plus simple en Rust.
- **Appels de fonction (#10)** : une fonction ne voit que le scope global, pas les variables locales de la phase qui l'appelle. Utiliser `let saved_scopes = env.enter_function();` (met de côté les scopes de l'appelant et ouvre celui de la fonction, où l'on `define` les paramètres) puis `env.exit_function(saved_scopes);` après le corps. Ne pas utiliser `push_scope()` pour un appel.
- **Toujours refermer (#8 / #10)** : `pop_scope()` et `exit_function()` doivent être appelés même quand on sort du bloc ou de la fonction par `return` ou par une erreur propagée avec `?` ; sinon les variables du bloc restent visibles et la pile grossit à chaque tour. `pop_scope()` ne retire jamais le scope global (un appel en trop est ignoré).
- **Phases (#15)** : `setup` s'exécute directement dans le scope global (ses `var` sont globales). Les autres phases (`input`, `rules`, `play`, `end`) s'exécutent dans un `push_scope()` / `pop_scope()`, pour que leurs variables restent locales à la phase et ne persistent pas d'un tour à l'autre.
- **Redéclaration** : un second `var x` dans le même scope remplace la valeur sans erreur (comme Lox) ; dans un scope interne, il masque la variable externe.
- **Valeurs (`src/runtime/value.rs`)** : `Value` (`Int`, `Float`, `String`, `Boolean`, `Null`) est la valeur à l'exécution, distincte de `LiteralValue` (AST). À la charge de #8 : convertir `LiteralValue` → `Value`, et `GameError` (sans position) → `RuntimeError` à la position du nœud concerné. Les variantes tableaux, fonctions (#10) et objets `Player` / `Board` (#15) seront ajoutées à `Value` par ces stories.
- **Égalité (#8, tranché)** : `==` / `!=` comparent un Int et un Float par valeur (`1 == 1.0` et `6 / 2 == 3` valent `true`), comme `<`, `<=`, `>`, `>=`. Entre autres types différents, l'égalité reste stricte (`1 == "1"` vaut `false`). Le pattern matching suit la même règle (`case 1` filtre `1.0`). L'égalité `Int`/`Float` est exacte même au-delà de 2^53 (on ne convertit pas l'entier en `f64`), et les comparaisons `<`, `<=`, `>`, `>=` suivent la même comparaison exacte, alors que les opérations arithmétiques mixtes restent décimales (voir « Nombres »). Les flottants non finis sont refusés à la création (littéral hors plage, débordement d'opération « Float overflow ») : `Value` peut donc implémenter `Eq` (réflexif et transitif).

## Gestion des erreurs

- **Erreurs = valeurs (`Result`)** : tout l'interpréteur renvoie `PlustResult<T> = Result<T, RuntimeError>` (pas d'exceptions, jamais de `panic!` sur du code utilisateur). Choix idiomatique en Rust (propagation avec `?`) et cohérent avec les `ParseError` / `LexerError` existants. `RuntimeError` couvre uniquement les erreurs fatales d'exécution ; `Game.error(msg)`, `Game.win`, `Game.draw` et `return` sont du contrôle de flux du moteur de jeu, pas des `RuntimeError`.
- **Propagation** : l'interpréteur remonte chaque `RuntimeError` jusqu'à la racine (`main`), qui l'affiche via `Display` (`RuntimeError: <message>` suivi de la stack trace, une frame par ligne).
- **Contrat `RuntimeError` (`src/error.rs`)** : porte toujours `message`, `line`, `column` (1-based), un champ `file: Option<String>` (optionnel en attendant le système d'imports #11) et une `stack: Vec<StackFrame>` remplie au déroulage des appels de fonction (story #10) via `push_frame` / `with_frame` (ajout en fin de vecteur : l'appel le plus profond est empilé en premier et apparaît donc à l'index 0, sommet de la trace). Chaque `StackFrame` porte son propre `file: Option<String>` (repli sur celui de l'erreur si absent) pour les traces multi-fichiers (#11).
- **Convention des frames** : dans une `StackFrame`, `name` est la fonction appelante (celle en cours d'exécution) et `line`/`column` est la position du site d'appel dans cette fonction (ce que l'interpréteur connaît au moment d'évaluer un `FunctionCall`).
- **Position d'une erreur d'exécution** : celle du nœud AST concerné (convention documentée dans *Positions dans l'AST*) ; par exemple, pour une division par zéro, la position de l'expression binaire concernée.
- **Erreurs de parsing** : la récupération en *panic-mode* reste de la responsabilité du frontend (story #9), et les parsers conservent leurs types `ParseError { message, line, column }` (et `PlustParseError` côté oracle ANTLR). Le modèle d'erreur (`message` + `line` + `column`, complété par `file` à l'exécution) reste commun aux deux équipes.
- **Messages en anglais** : les messages d'erreur du runtime (y compris `GameError`/`BoardError`) sont en anglais, avec le même style court et impératif que ceux du frontend (ex. « Division by zero », « Unknown variable 'x' », « for expects an Array, got Int »).

## Fonctions et appels (runtime #10)

- **Registre dans `Interpreter`, pas de `Value::Function`** : en Plust, `fun` n'existe qu'au niveau du fichier (ni fonctions imbriquées, ni lambdas, ni fonctions de première classe). `Interpreter` stocke un registre `HashMap<String, Rc<FunctionDeclaration>>`. `Rc` permet de libérer l'emprunt sur `self` pendant les appels récursifs en coût O(1) sans recloner l'AST à chaque appel.
- **Enregistrement depuis `&Program`** : l'AST dérive `Clone` (`src/ast.rs`), donc `Interpreter::from_program(&Program) -> PlustResult<Self>` copie les déclarations de fonctions avec le `Clone` dérivé (plus de walker manuel) en laissant `program.game` intact pour le moteur de jeu (#15). Deux fonctions homonymes sont rejetées avec une erreur « Fonction 'x' déclarée plusieurs fois » ; `define_function(&mut self, decl: FunctionDeclaration)` prend la déclaration complète (clé = `decl.name`).
- **Contrôle de flux `Flow`** : `Interpreter::execute` renvoie `PlustResult<Flow>` (`Flow::Normal` ou `Flow::Return(Option<Value>)`), propagé par `Block`, `If`, `While` et `For`, intercepté par les appels de fonction et réutilisable par la phase `input { return ... }` (#15). Un `return;` sans expression ou la fin naturelle d'une fonction renvoient `Value::Null`.
- **Ordre d'évaluation et vérifications d'appel** : existence de la fonction, arité et plafond de récursion sont vérifiés avant l'évaluation des arguments (évalués de gauche à droite dans le scope de l'appelant). Seules les cibles `ExpressionKind::Variable` sont supportées en #10 (les méthodes `obj.meth(...)` arrivent en #15).
- **Plafond de récursion (`MAX_CALL_DEPTH = 256`)** : un dépassement lève une `RuntimeError` à la position de l'appel au lieu d'un stack overflow Rust. En interne, `EvalResult<T> = Result<T, EvalInterrupt>` : `EvalInterrupt::Error(Box<RuntimeError>)` garde l'erreur boxée (8 octets) pour que les frames Rust restent légères jusqu'à `MAX_CALL_DEPTH`, et `EvalInterrupt::Signal` court-circuite la phase courante pour un signal moteur sans empiler de frame d'erreur (voir « Signaux »). Les branches non critiques sont isolées (`#[cfg_attr(debug_assertions, inline(never))]`, inlinées en release) pour la même raison.
- **Stack frames au top-level** : la fonction appelante courante est suivie dans `Interpreter` ; hors fonction (top-level), le nom de frame est `"<main>"`.
- **Boucle `for` et tableaux** : `Value::Array(Vec<Value>)` (`type_name() == "Array"`) est évalué élément par élément de gauche à droite et comparé avec la même égalité numérique `Int`/`Float` que les scalaires. `for` n'accepte que `Value::Array` et ouvre/ferme un scope par itération (y compris sur `return` ou erreur).
- **`for` et mutabilité (tranché)** : les éléments d'un tableau sont itérés **par valeur** (sémantique snapshot : le tableau est évalué en un `Vec<Value>`, réassigner la variable de boucle ne modifie pas le tableau). En #15, `for (p in players) { p.pos = 0; }` ne mutera le bon joueur **que** parce que `Player` partagera son état via `Rc<RefCell<...>>` (déjà noté dans « Moteur de jeu ») : la variable de boucle contiendra un handle partagé, pas une copie.

## REPL (bonus #20)

- **Point d'entrée** : `plust` sans fichier lance le REPL ; `plust <file.plust>` garde le mode fichier, avec le parser choisi par `--parser` (`custom` par défaut). Le REPL utilise toujours le parser maison (`parsing::parse_chunk`, qui appelle `parse_file(false)`) : `plust --parser=generated` sans fichier est refusé. Il couvre les expressions, `var` et `fun`. Un bloc `game` ou un `import` y est refusé avec un message explicite, car un import se résout par rapport au dossier d'un fichier et une partie se lance depuis un fichier. Un `return` hors fonction ou un signal de partie (`win`, `draw`, `error`) est signalé comme une erreur au lieu d'arrêter le chunk en silence.
- **Entrée incomplète** : détectée sur les tokens du lexer, pas sur le texte brut (les accolades dans les chaînes et les commentaires ne comptent pas). D'abord la profondeur des `{}`, `()` et `[]` ; ensuite le dernier token, s'il ne peut pas terminer une instruction (opérateur, `=`, `,`, `.`, `=>`, ou mot-clé qui attend une suite comme `else` ou `var`). Une fermeture en trop n'est pas une attente : le parser signale l'erreur. Une erreur de lexing non plus (guillemet non fermé → erreur immédiate, comme en Python) : on évite ainsi qu'une faute de frappe bloque la session.
- **État de session** : un seul `Interpreter` vit toute la session. Les `var` du top-level restent dans le scope global ; chaque `fun` est enregistrée via `define_function` avant l'exécution du chunk, et redéfinir une fonction est permis. Un chunk qui échoue n'est pas annulé : les instructions déjà exécutées et les `fun` déjà enregistrées restent en place (pas de rollback, comme en Python), seule la suite du chunk est abandonnée.
- **Écho** : un chunk qui est exactement une `StatementKind::Expression` affiche sa valeur, tout le reste s'exécute sans écho. L'affichage passe par `Value::pretty`, distinct de `Value::display` : chaînes entre guillemets (on distingue `"abc"` de `abc`), listes longues sur plusieurs lignes, plateau dessiné via `Board::render` uniquement au premier niveau (dans une liste, la grille casserait la ligne et `display` donne `Board(2x2)`). `display` reste le contrat de `print` et `board.show` (voir « Moteur de jeu »), pour ne pas changer la sortie des parties ni les tests existants.
- **Éditeur de ligne** : `rustyline` fournit l'historique (flèches haut/bas), la complétion (`Tab` : mots-clés, commandes `:help`/`:quit`, variables, fonctions et built-ins via `Interpreter::completion_names`) et la coloration (mots-clés, nombres, chaînes, commentaires). Le `Validator` de rustyline réutilise `is_incomplete` ; `Tab` ne propose rien sur une ligne vide ou après un `.`.
- **Entrée redirigée** : pas de rustyline hors TTY. La boucle lit stdin ligne par ligne, accumule tant que `is_incomplete`, et signale `Unexpected end of input` si le flux se termine au milieu d'un bloc. Elle renvoie un code de sortie ≠ 0 si un chunk a échoué, pour que `echo ... | plust` reste utilisable dans un script ; la bannière est réservée au TTY (`IsTerminal`).
- **Coloration** : scan de la ligne caractère par caractère, pas réutilisation des tokens du lexer. `Token` ne porte que `line`/`column` (pas d'offset octet) et les commentaires ne sont pas tokenisés : impossible de reconstruire les spans sans dupliquer le lexer. Le scanner est tolérant par construction (guillemet ouvert, accolade manquante) et ne change pas la largeur de la ligne, ce qu'exige rustyline.
- **Testabilité** : `is_incomplete`, `eval_chunk` et `run_lines` (mode redirigé) ne dépendent pas de rustyline et sont testés avec des `Cursor` en entrée/sortie ; rustyline n'est qu'un adaptateur d'entrée. Le REPL n'écrit jamais de couleur dans un pipe : la coloration ne s'applique qu'à la ligne en cours d'édition.
- **Limites connues** : la récursion du parser n'est pas bornée (une expression très imbriquée fait déborder la pile ; préexistant, le runtime a son propre plafond à 256) et une boucle infinie au REPL n'est pas interruptible (Ctrl-C annule la ligne en cours, pas le chunk déjà lancé). En mode redirigé, les numéros de ligne des erreurs sont comptés depuis le début du chunk, pas depuis le début du flux.

## Système d'imports (story #11)

Un programme peut être réparti sur plusieurs fichiers `.plust`. Chaque module importé a son propre espace de noms : ses fonctions ne s'appellent que par le nom du module.

```plust
import "lib/utils";

game Morpion { ... }

fun main_helper(x) { return utils.double(x); }
```

### Syntaxe et fichiers

- **Syntaxe** : `import "chemin";`, en tête de fichier, avant `game`. `import` est un mot réservé, comme les autres mots-clés.
- **Imports en tête** : un `import` placé après une instruction ou une fonction est refusé (`Imports must appear at the top of the file.`). L'import fautif est tout de même lu, pour éviter une cascade d'erreurs.
- **Deux sortes de fichiers** : un *programme* (imports, un `game`, des fonctions) et un *module* (imports, des fonctions). Un module ne contient ni `game` ni `var` global. La grammaire a donc deux règles de départ, `program` et `module`, pour qu'un fichier principal sans `game` reste une erreur.
- **Parser maison** : `parse()` renvoie un `ParsedFile { imports, statements, functions }`. `parse_module()` réutilise `parse()` puis refuse chaque instruction (`Only imports and functions are allowed in a module.`) ; un bloc `game` y est refusé aussi. L'oracle ANTLR expose `parse_module` de son côté, et un test compare les deux parsers sur un module complet (positions comprises).
- **Reprise sur erreur** : `import` fait partie des points de reprise de `synchronize()`, pour qu'une erreur sur un import n'avale pas l'import suivant.

### Chemins et noms

- **Nom exposé** : dernier segment du chemin. `import "lib/utils";` expose `utils`, et ses fonctions s'appellent `utils.nom(...)`.
- **Extension** : un chemin d'import n'écrit jamais l'extension, `.plust` est ajoutée automatiquement. `import "utils.plust";` est refusé à l'analyse, par les deux parsers, avec `Import path must not include the '.plust' extension.` positionné sur la chaîne. Il n'y a donc qu'une seule écriture possible pour un même fichier.
- **Chemin vide** : `import "";` est refusé à l'analyse, par les deux parsers, avec `Import path cannot be empty.` positionné sur la chaîne.
- **Résolution du chemin** : relative au dossier du fichier qui contient l'`import` (pas au dossier de lancement). Un chemin absolu est accepté tel quel.
- **Nom valide** : le nom du module doit être un identifiant (`my-lib` serait importable mais inutilisable : `Invalid module name in import 'my-lib'`). Il est vérifié **avant** la lecture du fichier.
- **Noms réservés** : un module ne peut pas porter le nom d'un mot-clé (`if`, `game`...), de `Game`, ni d'une fonction ou classe native (`print`, `roll`, `Player`, `Board`) : `Reserved module name 'Game' in import '...'`. Sans cela, `lib/Game.plust` remplacerait `Game.players(...)`.
- **Noms en double** : deux fichiers différents qui donnent le même nom court (`lib/utils` et `other/utils`) sont refusés (`Module name 'utils' is already used by another file`), sans quoi leurs fonctions se télescoperaient.

### Chargement (`src/modules.rs`)

- **Chargeur** : `load_modules(fichier_principal, imports)` charge les imports puis, récursivement, ceux de chaque module. Chaque niveau résout ses chemins par rapport à **son** fichier.
- **Cache** : un fichier est identifié par son chemin absolu (`canonicalize`, avec repli sur le chemin tel quel si le fichier n'existe pas : l'erreur de lecture vient alors de `read_module`). Il n'est lu, analysé et enregistré qu'une seule fois, même importé par plusieurs fichiers.
- **Cycles** : gérés par ce même cache (un fichier est marqué avant de charger ses propres imports). Un import circulaire ne déborde donc pas la pile, ce qui va plus loin que ce que demandait la DoD de #11.
- **Fichier principal** : un module ne peut pas importer le fichier principal (`Cannot import the main file '...'`), qui serait lu comme un module et échouerait sur `game`.

### Exécution

- **Pas de valeur « module »** : les fonctions d'un module sont enregistrées dans la table globale de l'interpréteur sous un nom qualifié, `"utils.double"` (`Interpreter::register_module`, relayé par `GameEngine::register_module`). Aucune nouvelle variante de `Value`.
- **Appel `utils.f(...)`** : reconnu quand `utils` est un module chargé **et** qu'aucune variable ne porte ce nom : une variable locale ou globale passe avant le module (`var utils = Board(2, 2); utils.is_full()` appelle la méthode du plateau). Si le module n'a pas cette fonction : `Module 'utils' has no function 'f'`.
- **Visibilité** : chaque fichier ne voit que les modules qu'il a **lui-même** importés. Si `main` importe `utils` et que `utils` importe `math`, `main` ne peut pas appeler `math.twice(...)` : `Module 'math' is not imported in this file`. L'interpréteur garde, pour le fichier principal et pour chaque module, l'ensemble des noms importés.
- **Appel sans préfixe dans un module** : `helper()` se résout d'abord dans le module en cours (déduit du nom qualifié de la fonction courante), puis parmi les fonctions natives (`print`, `roll`...). Les fonctions du fichier principal ne sont **jamais** visibles depuis un module. Deux modules peuvent donc avoir chacun leur `helper`.
- **Doublon dans un module** : deux fonctions de même nom dans le même module sont refusées (`Function 'utils.f' declared multiple times`).
- **Traces d'appel** : les fonctions de module apparaissent sous leur nom qualifié (`utils.double`).
- **Fichier dans les erreurs** : une erreur d'exécution levée dans une fonction de module porte le fichier de ce module, et chaque frame de la trace porte le fichier de la fonction appelante (le fichier principal ou un module). L'interpréteur connaît le fichier de chaque module (`register_module(nom, module, fichier)`) et celui du fichier principal (`set_main_file`). Toute erreur d'une fonction affiche désormais aussi le fichier principal.

### Limites connues

- **Variables globales** : celles déclarées dans `setup` restent visibles depuis les fonctions d'un module, comme depuis n'importe quelle fonction (une fonction voit toujours le scope global). L'isolation porte sur les noms de fonctions, pas sur ces variables.
- **Parser** : les modules sont lus par le parser choisi avec `--parser` (maison par défaut, ANTLR avec `--parser=generated`, voir « Choix du parser dans le CLI ») ; les deux parsers produisent le même arbre.

### Erreurs

- **Fichier introuvable ou illisible** : `Cannot read module '<chemin>': <cause>`, positionnée sur l'`import` et attribuée au fichier qui importe.
- **Erreur de syntaxe dans un module** : positionnée dans le module, attribuée au fichier du module.
- **Nom de module invalide ou réservé, fichier principal importé, doublon de fonction** : positionnés sur l'`import` ou la fonction fautifs, et attribués au fichier qui les contient.
- **Erreur d'exécution dans un module** : attribuée au fichier du module (voir « Fichier dans les erreurs »).
- **Programme de bout en bout** : `tests/imports.rs` lance le binaire sur `tests/fixtures/imports/` (un programme, un module qui en importe un autre) et vérifie la sortie et le code de sortie.
