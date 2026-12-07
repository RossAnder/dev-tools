# A smoke check against a service the environment names. ./smoke.fail, when
# present, holds a failure it reports instead.
[ -n "$REPLAY_CALLS" ] && echo "smoke $PWD $*" >> "$REPLAY_CALLS"
if [ -f smoke.fail ]; then
  cat smoke.fail
  exit 1
fi
if [ -z "$REPLAY_SERVICE_URL" ]; then
  echo "error: REPLAY_SERVICE_URL is not set, so no service answers"
  exit 1
fi
echo "smoke: ok"
