# 🎨 Wex Editor Ecosystem & Syntax Highlighters

Ce dossier rassemble l'ensemble des intégrations éditeurs et colorateurs syntaxiques pour le langage **Wex** (`.wex`).

---

## 🗂️ Sommaire des éditeurs supportés

| Éditeur / IDE | Emplacement | Technologie | Statut |
| :--- | :--- | :--- | :--- |
| **Neovim** | `editors/vim/` & `editors/tree-sitter-wex/` | Tree-sitter + Vimscript classique | ✅ Complet |
| **Vim (8 / 9)** | `editors/vim/` | Regex Syntax Vimscript | ✅ Complet |
| **VS Code / Cursor / Windsurf** | `editors/vscode/` | TextMate Grammar (`.tmLanguage.json`) | ✅ Complet |
| **JetBrains** (IntelliJ, WebStorm...) | `editors/vscode/` | TextMate Bundle Import | ✅ Complet |
| **Helix** | `editors/helix/` | Tree-sitter + queries | ✅ Complet |
| **Zed** | `editors/zed/` | Extension Tree-sitter | ✅ Complet |
| **Emacs** | `editors/emacs/` | `wex-mode.el` (font-lock) & `wex-ts-mode.el` (Tree-sitter) | ✅ Complet |

---

## 🚀 Guide d'installation rapide

### 1. Neovim / Vim
- **Neovim avec lazy.nvim** :
  ```lua
  { 'wex-lang/wex.vim', ft = { 'wex' } }
  ```
- **Vim classique (packpath)** :
  ```bash
  mkdir -p ~/.vim/pack/plugins/start
  cp -r editors/vim ~/.vim/pack/plugins/start/wex.vim
  ```

### 2. VS Code / Cursor / Windsurf
```bash
cp -r editors/vscode ~/.vscode/extensions/wex-language-support
```

### 3. JetBrains (IntelliJ IDEA, WebStorm, etc.)
- Allez dans **Settings → Editor → TextMate Bundles**.
- Ajoutez le dossier `editors/vscode`.

### 4. Helix
Ajoutez la configuration de `editors/helix/languages.toml` dans votre `~/.config/helix/languages.toml` et copiez les queries Tree-sitter dans `~/.config/helix/runtime/queries/wex/`.
