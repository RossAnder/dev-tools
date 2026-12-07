# A formatter over named files: `--check` reports a line ending in a space,
# `--apply` strips such spaces.
mode=$1
shift
st=0
for f; do
  if [ "$mode" = --apply ]; then
    sed 's/ *$//' "$f" > "$f.tmp" && mv "$f.tmp" "$f"
  elif grep -q ' $' "$f"; then
    echo "$f:1: trailing whitespace"
    st=1
  fi
done
exit $st
