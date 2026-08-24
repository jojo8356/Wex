;;; wex-mode.el --- Major mode for Wex files -*- lexical-binding: t; -*-

;; Author: Wex Team
;; Keywords: languages, wasm, frontend
;; Version: 0.1.0

;;; Commentary:
;; Major mode providing syntax highlighting and indentation for Wex files.

;;; Code:

(defvar wex-mode-syntax-table
  (let ((st (make-syntax-table)))
    ;; Comments
    (modify-syntax-entry ?/ ". 124b" st)
    (modify-syntax-entry ?* ". 23" st)
    (modify-syntax-entry ?\n "> b" st)
    ;; Strings
    (modify-syntax-entry ?\" "\"" st)
    (modify-syntax-entry ?\\ "\\" st)
    ;; Symbols
    (modify-syntax-entry ?_ "_" st)
    (modify-syntax-entry ?- "_" st)
    (modify-syntax-entry ?@ "'" st)
    st)
  "Syntax table for `wex-mode'.")

(defvar wex-font-lock-keywords
  (let* ((keywords '("import" "from" "icons" "type" "seo" "tokens" "page" "component" "client" "server"
                     "scoped" "uses" "fixture" "table" "repeat" "actions" "Event[]"
                     "events" "state" "view" "style" "if" "else" "match" "when"
                     "for" "in" "key" "return"))
         (builtins '("Some" "None" "true" "false" "null"))
         (types '("String" "Int" "Bool" "Url" "Option" "Array"))
         (elements '("article" "div" "span" "p" "h1" "h2" "h3" "h4" "h5" "h6"
                     "button" "img" "a" "input" "form" "header" "footer" "nav"
                     "main" "section" "ul" "ol" "li" "table" "tr" "td" "th"
                     "tbody" "thead" "tfoot" "label" "select" "option" "textarea"
                     "details" "summary" "dialog" "svg" "path" "text" "strong"
                     "icon" "fragment"))
         (helpers '("tw" "token")))
    `((,(regexp-opt keywords 'words) . font-lock-keyword-face)
      (,(regexp-opt builtins 'words) . font-lock-constant-face)
      (,(regexp-opt types 'words) . font-lock-type-face)
      (,(regexp-opt elements 'words) . font-lock-function-name-face)
      (,(regexp-opt helpers 'words) . font-lock-builtin-face)
      ("\\<[A-Z][a-zA-Z0-9_]*\\>" . font-lock-type-face)
      ("@[a-zA-Z0-9_]+" . font-lock-preprocessor-face)
      ("\\<\\(aria\\|data\\)-[a-zA-Z0-9_-]+\\ze\\s*:" . font-lock-variable-name-face)
      ("\\<[a-zA-Z_][a-zA-Z0-9_-]*\\ze\\s*:" . font-lock-variable-name-face)
      ("#[0-9a-fA-F]\\{3,8\\}\\>" . font-lock-constant-face)
      ("\\<[0-9]+\\(\\.[0-9]+\\)?\\(px\\|rem\\|em\\|%\\|vh\\|vw\\|ms\\|s\\)?\\>" . font-lock-constant-face)))
  "Font lock keywords for `wex-mode'.")

;;;###autoload
(define-derived-mode wex-mode prog-mode "Wex"
  "Major mode for editing Wex files."
  :syntax-table wex-mode-syntax-table
  (setq-local font-lock-defaults '(wex-font-lock-keywords))
  (setq-local comment-start "// ")
  (setq-local comment-end "")
  (setq-local tab-width 2))

;;;###autoload
(add-to-list 'auto-mode-alist '("\\.wex\\'" . wex-mode))

(provide 'wex-mode)
;;; wex-mode.el ends here
