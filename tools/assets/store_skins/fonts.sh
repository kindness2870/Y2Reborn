#!/bin/sh
# Fetch the fonts of the store's own skins (SIL OFL 1.1) from Google Fonts into the folder $1.
set -eu
commit=d50d12f162efc7bde4ce60f64b03949c56c9f317
cd "$1"
while read -r family file; do
  mkdir -p "$family"
  for name in "$file" OFL.txt; do
    curl -sSfg -o "$family/$name" "https://raw.githubusercontent.com/google/fonts/$commit/ofl/$family/$(printf %s "$name" | sed 's/\[/%5B/;s/]/%5D/;s/,/%2C/')"
  done
done <<'LIST'
righteous Righteous-Regular.ttf
jost Jost[wght].ttf
b612mono B612Mono-Regular.ttf
b612mono B612Mono-Bold.ttf
bangers Bangers-Regular.ttf
comicneue ComicNeue-Bold.ttf
cormorantgaramond CormorantGaramond-Italic[wght].ttf
fredoka Fredoka[wdth,wght].ttf
barlowcondensed BarlowCondensed-Medium.ttf
barlowcondensed BarlowCondensed-SemiBold.ttf
archivo Archivo[wdth,wght].ttf
spacegrotesk SpaceGrotesk[wght].ttf
sharetechmono ShareTechMono-Regular.ttf
architectsdaughter ArchitectsDaughter-Regular.ttf
unifrakturcook UnifrakturCook-Bold.ttf
playfairdisplay PlayfairDisplay[wght].ttf
oldstandardtt OldStandard-Regular.ttf
oldstandardtt OldStandard-Italic.ttf
tiltneon TiltNeon[XROT,YROT].ttf
doto Doto[ROND,wght].ttf
lilitaone LilitaOne-Regular.ttf
nunito Nunito[wght].ttf
jersey20 Jersey20-Regular.ttf
silkscreen Silkscreen-Regular.ttf
dotgothic16 DotGothic16-Regular.ttf
martianmono MartianMono[wdth,wght].ttf
LIST
