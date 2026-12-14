let SessionLoad = 1
let s:so_save = &g:so | let s:siso_save = &g:siso | setg so=0 siso=0 | setl so=-1 siso=-1
let v:this_session=expand("<sfile>:p")
doautoall SessionLoadPre
silent only
silent tabonly
if expand('%') == '' && !&modified && line('$') <= 1 && getline(1) == ''
  let s:wipebuf = bufnr('%')
endif
let s:shortmess_save = &shortmess
set shortmess+=aoO
badd +6 ~/proj/rustapp/Cargo.toml
badd +7 ~/proj/rustapp/ui/Cargo.toml
badd +8 ~/proj/rustapp/ui/src/lib.rs
badd +9 ~/proj/rustapp/preview/Cargo.toml
badd +78 ~/proj/rustapp/preview/src/main.rs
badd +32 ~/proj/rustapp/app/Cargo.toml
badd +19 ~/proj/rustapp/app/src/lib.rs
badd +1 ~/proj/rustapp/.github/workflows/apk.yml
badd +14 ~/.config/nvim/lua/server/LowLevel/rust_analyzer.lua
argglobal
%argdel
$argadd ~/proj/rustapp/Cargo.toml
edit ~/.config/nvim/lua/server/LowLevel/rust_analyzer.lua
wincmd t
let s:save_winminheight = &winminheight
let s:save_winminwidth = &winminwidth
set winminheight=0
set winheight=1
set winminwidth=0
set winwidth=1
argglobal
balt ~/proj/rustapp/Cargo.toml
let s:l = 14 - ((13 * winheight(0) + 14) / 29)
if s:l < 1 | let s:l = 1 | endif
keepjumps exe s:l
normal! zt
keepjumps 14
normal! 02|
tabnext 1
if exists('s:wipebuf') && len(win_findbuf(s:wipebuf)) == 0 && getbufvar(s:wipebuf, '&buftype') isnot# 'terminal'
  silent exe 'bwipe ' . s:wipebuf
endif
unlet! s:wipebuf
set winheight=1 winwidth=20
let &shortmess = s:shortmess_save
let &winminheight = s:save_winminheight
let &winminwidth = s:save_winminwidth
let s:sx = expand("<sfile>:p:r")."x.vim"
if filereadable(s:sx)
  exe "source " . fnameescape(s:sx)
endif
let &g:so = s:so_save | let &g:siso = s:siso_save
set hlsearch
doautoall SessionLoadPost
unlet SessionLoad
" vim: set ft=vim :
