# Wex Vim / Neovim Plugin

Syntax highlighting, filetype detection, indentation, and buffer configuration for the **Wex** language (`.wex` files).

---

## 📦 Installation

### 1. Avec `lazy.nvim` (Neovim)
Ajoutez dans votre configuration de plugins :

```lua
{
  'wex-lang/wex.vim',
  ft = { 'wex' },
}
```

Ou en développement local :
```lua
{
  dir = '~/path/to/Wex/editors/vim',
  ft = { 'wex' },
}
```

### 2. Avec `vim-plug` (Vim / Neovim)
Dans votre `~/.vimrc` ou `init.vim` :

```vim
Plug 'wex-lang/wex.vim'
```

### 3. Sans gestionnaire de plugin (Vim 8/9 / Neovim `packpath`)
```bash
mkdir -p ~/.vim/pack/plugins/start
cp -r editors/vim ~/.vim/pack/plugins/start/wex.vim
```

Pour Neovim :
```bash
mkdir -p ~/.local/share/nvim/site/pack/plugins/start
cp -r editors/vim ~/.local/share/nvim/site/pack/plugins/start/wex.vim
```

---

## ✨ Fonctionnalités incluses

- **Coloration syntaxique complète** :
  - Directives (`import`, `type`, `page`, `client component`, `seo`, `tokens`, `fixture`, `actions`, `events`)
  - Contrôle de flux (`if`, `else`, `match`, `for`, `in`, `key`, `when`)
  - Constructeurs & Types (`Some`, `None`, `String`, `Int`, `Bool`, `Url`, `Option<T>`, `Array<T>`)
  - Éléments Wex (`article`, `button`, `div`, `text`, `fragment`, `icon`, etc.)
  - Gestionnaires d'événements (`onClick`, `onInput`, `onChange`...)
  - Attributs HTML, ARIA (`aria-*`) et data (`data-*`)
  - Styles imbriqués, tokens (`token(space.2)`), couleurs hex/rgba et unités CSS (`px`, `rem`, `ms`, etc.)
  - Commentaires mono-ligne (`//`) et multi-lignes (`/* */`)
- **Indentation automatique** des blocs `{ ... }`, listes et chaînes `->`.
- **Commentaires automatiques** compatibles avec `commentstring` (`// %s`) pour `comment.nvim`, `mini.comment`, `vim-commentary` ou `gc`.
