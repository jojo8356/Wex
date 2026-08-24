# Wex Support for Emacs

Support for Wex files in GNU Emacs:
- **`wex-mode.el`** : Mode majeur traditionnel compatible toutes versions d'Emacs (via `font-lock`).
- **`wex-ts-mode.el`** : Mode majeur moderne pour Emacs 29+ utilisant Tree-sitter.

---

## 📦 Installation

Dans votre `~/.emacs.d/init.el` ou `~/.config/emacs/init.el` :

```elisp
;; Charger le mode
(add-to-list 'load-path "~/path/to/Wex/editors/emacs")
(require 'wex-mode)

;; Ou pour Emacs 29+ avec tree-sitter :
;; (require 'wex-ts-mode)
```
