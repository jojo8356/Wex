" Vim syntax file for Wex
" Language:    Wex (.wex)
" Maintainer:  Wex Team
" Last Change: 2026

if exists("b:current_syntax")
  finish
endif

" Enable syncing from start for accurate nested region coloring
syntax sync minlines=50 maxlines=500

" --- Comments ---
syntax keyword wexTodo TODO FIXME XXX NOTE BUG contained
syntax match wexCommentLine "//.*$" contains=wexTodo,@Spell
syntax region wexCommentBlock start="/\*" end="\*/" contains=wexTodo,@Spell

" --- Strings and Escapes ---
syntax match wexEscape "\\[nrt\"'\\0]" contained
syntax match wexInterpolation "{[a-zA-Z0-9_]\+}" contained
syntax region wexString start='"' skip='\\"' end='"' contains=wexEscape,wexInterpolation,@Spell

" --- Directives & Top-Level Declarations ---
syntax keyword wexImport import from icons
syntax keyword wexDeclaration type seo tokens page component fixture actions events
syntax keyword wexModifier client server scoped uses
syntax keyword wexFixtureKind table repeat
syntax keyword wexState state view style

" --- Control Flow & Keywords ---
syntax keyword wexConditional if else match when
syntax keyword wexRepeat for in key
syntax keyword wexStatement return

" --- Option Constructors & Built-in Values ---
syntax keyword wexConstructor Some None
syntax keyword wexBoolean true false
syntax keyword wexConstant null

" --- Built-in Types ---
syntax keyword wexBuiltinType String Int Bool Url Option Array

" --- Annotations / Decorators ---
syntax match wexAnnotation "@[a-zA-Z0-9_]\+"

" --- User Types (Capitalized identifiers) ---
syntax match wexType "\<[A-Z][a-zA-Z0-9_]*\>"

" --- Built-in View Elements ---
syntax keyword wexElement article div span p h1 h2 h3 h4 h5 h6 button img a input form
syntax keyword wexElement header footer nav main section ul ol li table tr td th tbody thead tfoot
syntax keyword wexElement label select option textarea details summary dialog svg path text strong icon fragment

" --- Built-in Functions & Utilities ---
syntax keyword wexBuiltinFunc tw token

" --- HTML & Wex Attributes / Event Handlers ---
syntax keyword wexEventHandler onClick onInput onChange onSubmit onBlur onFocus onKeyDown onKeyUp contained
syntax match wexEventHandlerMatch "\<on[A-Z][a-zA-Z0-9_]*\ze\s*:"
syntax match wexCustomAttr "\<\(aria\|data\)-[a-zA-Z0-9_-]\+\ze\s*:"
syntax keyword wexAttribute class id style href src alt name type value placeholder disabled action method canonical title description lang image sitemap contained
syntax match wexAttributeMatch "\<[a-zA-Z_][a-zA-Z0-9_-]*\ze\s*:" contains=wexAttribute,wexEventHandler

" --- CSS Specifics (Colors, Units, Pseudo-classes) ---
syntax match wexHexColor "#\([0-9a-fA-F]\{3,4\}\|[0-9a-fA-F]\{6\}\|[0-9a-fA-F]\{8\}\)\>"
syntax match wexCssFunction "\<\(rgb\|rgba\|hsl\|hsla\|calc\|var\|min\|max\|clamp\)\ze("
syntax match wexCssPseudo ":\<\(hover\|focus\|active\|disabled\|visited\|first-child\|last-child\|nth-child\)\>"
syntax match wexCssAtRule "@\<media\|keyframes\|import\|supports\>"

" --- Numbers & Measurements ---
syntax match wexNumber "\<\d\+\(\.\d\+\)\?\(px\|rem\|em\|%\|vh\|vw\|vmin\|vmax\|ms\|s\|deg\|fr\)\?\>"

" --- Operators and Delimiters ---
syntax match wexArrow "=>\|->"
syntax match wexOperator "==\|!=\|<=\|>=\|+=\|-=\|\*=\|/=\|<\|>\|=\|&&\|||\|!\|+\|-\|\*\|/"
syntax match wexDelimiter "[,;:.]"
syntax match wexBracket "[\[\]{}()]"

" --- Highlight Links ---
highlight default link wexCommentLine      Comment
highlight default link wexCommentBlock     Comment
highlight default link wexTodo             Todo
highlight default link wexString           String
highlight default link wexEscape           SpecialChar
highlight default link wexInterpolation    Special
highlight default link wexImport           Include
highlight default link wexDeclaration      Keyword
highlight default link wexModifier         StorageClass
highlight default link wexFixtureKind      Keyword
highlight default link wexState            Keyword
highlight default link wexConditional      Conditional
highlight default link wexRepeat           Repeat
highlight default link wexStatement        Statement
highlight default link wexConstructor      Constant
highlight default link wexBoolean          Boolean
highlight default link wexConstant         Constant
highlight default link wexBuiltinType      Type
highlight default link wexType             Type
highlight default link wexAnnotation       PreProc
highlight default link wexElement          Tag
highlight default link wexBuiltinFunc      Function
highlight default link wexEventHandler     Function
highlight default link wexEventHandlerMatch Function
highlight default link wexCustomAttr       Identifier
highlight default link wexAttribute        Identifier
highlight default link wexAttributeMatch   Identifier
highlight default link wexHexColor         Number
highlight default link wexCssFunction      Function
highlight default link wexCssPseudo        Special
highlight default link wexCssAtRule        PreProc
highlight default link wexNumber           Number
highlight default link wexArrow            Operator
highlight default link wexOperator         Operator
highlight default link wexDelimiter        Delimiter
highlight default link wexBracket          Delimiter

let b:current_syntax = "wex"
