# tree-sitter-wex

Tree-sitter grammar and queries for the **Wex** language.

Compatible with:
- **Neovim** (>= 0.9.0 via built-in `vim.treesitter` or `nvim-treesitter`)
- **Helix**
- **Zed**
- **Emacs** (29+ via `treesit`)

---

## 🚀 Utilisation dans Neovim

### 1. Configuration automatique locale
Ajoutez dans votre `init.lua` :

```lua
-- Associer l'extension .wex au filetype wex
vim.filetype.add({
  extension = {
    wex = 'wex',
  },
})

-- Déclarer le parser tree-sitter
local parser_config = require('nvim-treesitter.parsers').get_parser_configs()
parser_config.wex = {
  install_info = {
    url = 'https://github.com/wex-lang/tree-sitter-wex', -- ou chemin absolu local
    files = { 'src/parser.c' },
    branch = 'main',
    generate_requires_npm = false,
  },
  filetype = 'wex',
}
```

### 2. Copier les requêtes
Assurez-vous que le dossier `queries/` est accessible dans votre `runtimepath` Neovim :
```bash
mkdir -p ~/.config/nvim/queries/wex
cp queries/* ~/.config/nvim/queries/wex/
```

---

## ⚡ Utilisation dans Helix

Ajoutez dans votre `~/.config/helix/languages.toml` :

```toml
[[language]]
name = "wex"
scope = "source.wex"
injection-regex = "wex"
file-types = ["wex"]
roots = ["wex-project.json", "wex.json"]
comment-token = "//"
indent = { tab-width = 2, unit = "  " }

[[grammar]]
name = "wex"
source = { git = "https://github.com/wex-lang/tree-sitter-wex", rev = "main" }
```

Copiez `queries/highlights.scm` dans `~/.config/helix/runtime/queries/wex/highlights.scm`.

---

## 💎 Utilisation dans Zed

1. Créez une extension Zed ou pointez vers le dépôt Tree-sitter.
2. Déclarez `languages/wex/config.toml` et incluez `highlights.scm`.
