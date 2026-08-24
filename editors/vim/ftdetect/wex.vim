" Vim filetype detection file for Wex (.wex)
" Language: Wex
" Maintainer: Wex Team
" Latest Revision: 2026

if exists("did_load_filetypes")
  finish
endif

augroup wex_ftdetect
  autocmd!
  autocmd BufRead,BufNewFile *.wex setfiletype wex
augroup END
