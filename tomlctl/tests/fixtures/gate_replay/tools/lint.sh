# A linter over named files: a leftover `dbg!(` is a failure.
st=0
for f; do
  if grep -q 'dbg!(' "$f"; then
    echo "$f:1: lint: leftover dbg! call"
    st=1
  fi
done
exit $st
