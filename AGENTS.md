# Agent Instructions

## Recherche dans le code

Pour eviter de consommer trop de tokens, utiliser d'abord l'index local du projet au lieu d'un `rg` large.

Construire ou rafraichir l'index :

```sh
npm run search:index
```

Recherche standard, sortie courte :

```sh
npm run search -- "termes a chercher" --limit 5 --lines 3
```

Limiter a une zone du projet :

```sh
npm run search -- "wexc serve" --include "crates/wexc/src/*" --limit 5 --lines 3
```

Ajouter un peu de contexte seulement si necessaire :

```sh
npm run search -- "build project" --limit 5 --lines 3 --context 1
```

Si l'index ne trouve pas assez, utiliser `rg` avec une portee stricte :

```sh
rg -n "termes a chercher" crates/wexc/src tests fixtures --max-count 10
```

Eviter les recherches globales sans filtre, par exemple `rg -n "build"` sur tout le repo, car les dossiers de docs et d'artefacts peuvent produire une sortie massive.

## Commandes projet

Les commandes Cargo de haut niveau passent par `xtask`.

Compiler pour hebergeur statique dans `dist/` et verifier les artefacts :

```sh
cargo deploy
```

Lancer en local en mode dev :

```sh
cargo run-dev
```

Lancer en local en mode production, avec verification avant serveur :

```sh
cargo run-prod
```

Changer le fichier projet ou le dossier de sortie :

```sh
cargo deploy --config fixtures/wexboard-project.json --out dist
```

Changer host/port pour tester sur un autre appareil du reseau :

```sh
cargo run-dev --host 0.0.0.0 --port 4173
```

Par defaut, les commandes cherchent un fichier config dans cet ordre :

```text
wex-project.json
fixtures/wexboard-project.json
fixtures/wex-project.json
```

Pour heberger, envoyer le contenu du dossier `dist/` sur l'hebergeur statique. Le serveur doit servir les fichiers `.wasm` avec le type MIME `application/wasm`.
