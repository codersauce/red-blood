#!/usr/bin/env bash
# A comment
set -euo pipefail
readonly NAME="red ${1:-default}"
declare -A map=([one]=1 [two]=2)
list=(a "b c" $'d\n')

usage() {
  cat <<EOF
Usage: $0 [-v] ${NAME}
  $(date +%s) \$escaped
EOF
}

function main {
  local count=0 file
  while getopts ":vh" option; do
    case "$option" in
      v) set -x ;;
      h | help) usage; exit 0 ;;
      *) echo "bad $OPTARG" >&2; return 1 ;;
    esac
  done
  for file in "${list[@]}" *.txt; do
    if [[ -f "$file" && $file =~ ^a.*z$ ]]; then
      ((count += 1))
    elif [ "$count" -gt 3 ]; then
      break
    else
      grep -c 'x y' < "$file" | sort -n > /dev/null || true
    fi
  done
  until test $((count * 2)) -ge 10; do count=$((count + 1)); done
  echo "Total: ${#list[@]} ${map[one]} `uname`"
}

main "$@" &
wait $!
