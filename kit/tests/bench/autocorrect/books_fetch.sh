#!/bin/sh
# Streams Google Books Ngram's English and German 1-grams (version 20200217; 12.8 GB and 7.5 GB,
# CC BY 3.0) through books_reduce.py, four at a time at low priority, into DIR/counts-LANG-N.tsv
# (about 1 GB of counts in all). Nothing else is kept; a file already reduced is skipped, so a
# stopped run can be started again.
#
#     books_fetch.sh DIR
set -u
here=$(cd "$(dirname "$0")" && pwd)
dir=${1:?usage: books_fetch.sh DIR}
mkdir -p "$dir" && cd "$dir" || exit 1
base=http://storage.googleapis.com/books/ngrams/books/20200217
one() {
  out="counts-$1-$2.tsv"
  [ -s "$out" ] && return
  f=$(printf "1-%05d-of-%05d.gz" "$2" "$3")
  curl -fsS --retry 3 "$base/$1/$f" | nice -n 19 python3 -I "$here/books_reduce.py" "$out.part" && mv "$out.part" "$out"
  echo "$1 $2 done"
}
for spec in ger:8 eng:24; do
  lang=${spec%:*}; n=${spec#*:}; i=0
  while [ "$i" -lt "$n" ]; do
    one "$lang" "$i" "$n" &
    i=$((i + 1))
    while [ "$(jobs -p | wc -l)" -ge 4 ]; do sleep 2; done
  done
done
wait
