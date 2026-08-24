" Vim indent file for Wex
" Language: Wex
" Maintainer: Wex Team
" Last Change: 2026

if exists("b:did_indent")
  finish
endif
let b:did_indent = 1

setlocal indentexpr=GetWexIndent(v:lnum)
setlocal indentkeys=0{,0},0),0],:,!^F,o,O,e

if exists("*GetWexIndent")
  finish
endif

function! GetWexIndent(lnum)
  " Find a non-blank line above the current line.
  let prevlnum = prevnonblank(a:lnum - 1)

  " If the start of the file, use zero indent.
  if prevlnum == 0
    return 0
  endif

  let prevline = getline(prevlnum)
  let curline = getline(a:lnum)
  let ind = indent(prevlnum)

  " Increase indent after lines ending in opening brackets or ->
  if prevline =~ '{\s*$' || prevline =~ '(\s*$' || prevline =~ '\[\s*$' || prevline =~ '->\s*$'
    let ind = ind + shiftwidth()
  endif

  " Decrease indent for lines starting with closing brackets
  if curline =~ '^\s*[}\])]'
    let ind = ind - shiftwidth()
  endif

  " Decrease indent for else after if
  if curline =~ '^\s*else\b' && prevline !~ '}\s*$'
    let ind = ind - shiftwidth()
  endif

  return ind < 0 ? 0 : ind
endfunction
