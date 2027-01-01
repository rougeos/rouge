# Run inside Preview's sandbox (flatpak enter) on the path Preview was started with: what can be
# done with that file and with what lies beside it. Prints one fact a line.
given=$1
folder=${given%/*}
name=${given##*/}
echo "given=$given"
bytes=$(head -c 4 "$given" 2>/dev/null | od -An -tx1 | tr -d ' \n'); echo "read_first_bytes=$bytes"
w=no; { echo changed >>"$given"; } 2>/dev/null && w=yes; echo "append=$w"
w=no; { : >"$given"; } 2>/dev/null && w=yes; echo "truncate=$w"
w=no; { echo other >"$folder/.new"; } 2>/dev/null && mv "$folder/.new" "$given" 2>/dev/null && w=yes; echo "replace=$w"
w=no; rm "$given" 2>/dev/null && w=yes; echo "remove=$w"
w=no; { : >"$folder/added"; } 2>/dev/null && w=yes; echo "create_beside=$w"
echo "document_folder=$(ls -A "$folder" | tr '\n' ' ')"
echo "neighbor_in_document=$(cat "$folder/neighbor.txt" 2>/dev/null)"
echo "neighbor_in_home=$(cat "$2/neighbor.txt" 2>/dev/null)"
echo "home_folder_seen=$(ls "$2" 2>/dev/null | tr '\n' ' ')"
echo "documents_seen=$(ls "${folder%/*}" | wc -l)"
