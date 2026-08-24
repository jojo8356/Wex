# Wex Support for Helix Editor

1. Ajoutez le contenu de `languages.toml` à `~/.config/helix/languages.toml`.
2. Créez le dossier de requêtes Tree-sitter :
   ```bash
   mkdir -p ~/.config/helix/runtime/queries/wex
   cp ../tree-sitter-wex/queries/* ~/.config/helix/runtime/queries/wex/
   ```
3. Exécutez :
   ```bash
   hx --grammar fetch
   hx --grammar build
   ```
