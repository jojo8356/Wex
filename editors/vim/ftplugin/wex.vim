" Vim filetype plugin for Wex
" Language: Wex
" Maintainer: Wex Team
" Last Change: 2026

if exists("b:did_ftplugin")
  finish
endif
let b:did_ftplugin = 1

" Set comment formatting
setlocal comments=s1:/*,mb:*,ex:*/,://
setlocal commentstring=//\ %s

" Allow hyphen in keywords for CSS classes and HTML attributes (aria-*, data-*)
setlocal iskeyword+=-

" Standard indentation defaults
setlocal tabstop=2
setlocal shiftwidth=2
setlocal softtabstop=2
setlocal expandtab
setlocal autoindent
setlocal smartindent

let b:undo_ftplugin = "setlocal comments< commentstring< iskeyword< tabstop< shiftwidth< softtabstop< expandtab< autoindent< smartindent<"
