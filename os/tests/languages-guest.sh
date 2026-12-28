#!/bin/bash
# Inside an image, booted or as a container (task T172, D262): can a text in
# each language of the first release be drawn, in its own shapes, and does the
# image have the language's regions? Run by integrity test F1 and, in every
# image, by the lint job.
#
# Prints one line a question, `ok` or `BAD` first, and ends with 1 if one was
# BAD:
#   font    LANGUAGE  GENERIC: the family fontconfig gives for the whole text
#           (all of its characters, named as a program that draws it names
#           them), and whether that family has every one of them. For Chinese,
#           Korean and Japanese the family must also be the language's own: the
#           same Han character is drawn differently in each.
#   locale  LANGUAGE  the regions that are missing or say a wrong Monday
set -u
export LC_ALL=C.UTF-8
bad=0
say() { [ "$1" = ok ] || bad=1; printf '%s\t%s\t%s\t%s\n' "$@"; }
t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
export HOME=$t XDG_CACHE_HOME=$t/cache XDG_CONFIG_HOME=$t/config XDG_DATA_HOME=$t/data

# The characters of a text, once each, as fontconfig's list of hexadecimal
# numbers. UTF-32 without a mark, four bytes a character.
chars() { printf %s "$1" | iconv -f UTF-8 -t UTF-32BE | od -An -v -tx1 -w4 | tr -d ' ' | sed 's/^0*//' | sort -u | tr '\n' ' ' | sed 's/ $//'; }

# LANGUAGE|the family's end that is its own, empty where any will do|text
while IFS='|' read -r lang own text; do
  set="$(chars "$text")"
  for generic in sans-serif serif monospace; do
    family=$(fc-match -f '%{family[0]}' "$generic:lang=$lang:charset=$set" 2>&1)
    whole=$(fc-list "$family:charset=$set" family 2>&1 | head -1)
    if [ -z "$whole" ]; then say BAD font "$lang" "$generic: $family lacks characters of the text"
    elif [ -n "$own" ] && [[ "$family" != *" CJK $own" ]]; then say BAD font "$lang" "$generic: $family, not the shapes of $lang"
    else say ok font "$lang" "$generic: $family"; fi
  done
done <<'TEXTS'
en||“The quick brown fox jumps over the lazy dog” – it’s 5 o’clock… £3 €4
de||„Zwölf Boxkämpfer jagen Viktor quer über den großen Sylter Deich“ – ÄÖÜ ẞ €
fr||« Dès Noël, où un zéphyr haï me vêt de glaçons würmiens, je dîne d’exquis rôtis de bœuf au kir, à l’aÿ d’âge mûr, & cætera » ÇÉŒ €
es||¿Quién? ¡El pingüino Wenceslao hizo kilómetros bajo exhaustiva lluvia y frío, añoraba a su querido cachorro! ÁÉÍÑÓÚÜ «1.º, 2.ª» €
pt-br||Luís argüia à Júlia que «brações, fé, chá, óxido, pôr, zângão» eram palavras do português. ÃÇÕÊ R$ º ª
it||Pranzo d’acqua fa volti sghembi: perché, città, così, però, più, cioè. ÀÈÉÌÒÙ «sì» €
zh-cn|SC|“设置”里直接关门，将骨头与海角放在一边；语言、网络、声音和电池：已连接！（简体中文）￥
ko|KR|“설정”에서 언어를 고르세요. 다람쥐 헌 쳇바퀴에 타고파, 뷁 똠방각하 (大韓民國) ₩
zh-tw|TC|「設定」裡直接關門，將骨頭與海角放在一邊；語言、網路、聲音和電池。
ja|JP|「設定」で直接ドアを閉めて、骨と角を海辺に置く。いろはにほへと ガギグゲゴ ￥
TEXTS

# LANGUAGE|Monday|the regions of the eight languages where people live by them
while IFS='|' read -r lang monday regions; do
  wrong=
  for r in $regions; do
    [ "$(LC_ALL=$r.UTF-8 locale charmap 2>/dev/null)" = UTF-8 ] || { wrong="$wrong $r(missing)"; continue; }
    m=$(LC_ALL=$r.UTF-8 date -d 2026-12-28 +%A 2>/dev/null)
    [ "$m" = "$monday" ] || wrong="$wrong $r($m)"
  done
  if [ -n "$wrong" ]; then say BAD locale "$lang" "$wrong"; else say ok locale "$lang" "$regions"; fi
done <<'REGIONS'
en|Monday|en_US en_GB en_AU en_CA en_IE en_IN en_NZ en_SG en_ZA en_HK en_PH en_NG en_SC
de|Montag|de_DE de_AT de_CH de_BE de_LI de_LU
fr|lundi|fr_FR fr_BE fr_CA fr_CH fr_LU
es|lunes|es_ES es_AR es_BO es_CL es_CO es_CR es_CU es_DO es_EC es_GT es_HN es_MX es_NI es_PA es_PE es_PR es_PY es_SV es_US es_UY es_VE
pt|segunda|pt_BR pt_PT
it|lunedì|it_IT it_CH
zh|星期一|zh_CN zh_SG
ko|월요일|ko_KR
REGIONS
exit $bad
