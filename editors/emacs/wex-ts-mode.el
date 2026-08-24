;;; wex-ts-mode.el --- Tree-sitter major mode for Wex files -*- lexical-binding: t; -*-

;; Author: Wex Team
;; Keywords: languages, wasm, tree-sitter
;; Version: 0.1.0
;; Package-Requires: ((emacs "29.1"))

;;; Commentary:
;; Major mode for Wex powered by Tree-sitter.

;;; Code:

(require 'treesit)

(defvar wex-ts-mode--font-lock-settings
  (treesit-font-lock-rules
   :language 'wex
   :feature 'keyword
   '([ "import" "from" "icons" "type" "seo" "tokens" "page" "component" "fixture"
       "table" "repeat" "actions" "Event[]" "events" "state" "view"
       "style" "client" "server" "scoped" "uses" "if" "else" "match"
       "when" "for" "in" "key" "return" ] @font-lock-keyword-face)

   :language 'wex
   :feature 'type
   '((type_identifier) @font-lock-type-face)

   :language 'wex
   :feature 'constant
   '([ "true" "false" "null" "Some" "None" ] @font-lock-constant-face)

   :language 'wex
   :feature 'tag
   '((view_element tag: (identifier) @font-lock-function-name-face)
     (arrow_element tag: (identifier) @font-lock-function-name-face))

   :language 'wex
   :feature 'string
   '((string) @font-lock-string-face)

   :language 'wex
   :feature 'comment
   '((comment) @font-lock-comment-face)

   :language 'wex
   :feature 'number
   '((number) @font-lock-number-face
     (color) @font-lock-constant-face)

   :language 'wex
   :feature 'property
   '((attribute key: (_) @font-lock-variable-name-face)
     (type_field name: (identifier) @font-lock-property-name-face))))

;;;###autoload
(define-derived-mode wex-ts-mode prog-mode "Wex[TS]"
  "Major mode for editing Wex files with tree-sitter."
  :syntax-table (make-syntax-table)
  (when (treesit-ready-p 'wex)
    (treesit-parser-create 'wex)
    (setq-local treesit-font-lock-settings wex-ts-mode--font-lock-settings)
    (setq-local treesit-font-lock-feature-list
                '((comment keyword type)
                  (constant string number)
                  (tag property)))
    (treesit-major-mode-setup)))

(provide 'wex-ts-mode)
;;; wex-ts-mode.el ends here
