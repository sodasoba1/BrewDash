#!/bin/sh
# Install the built .ipk on a rooted TV over SSH (Homebrew Channel root, SSH enabled), wait
# until the TV reports it installed, then start it.
#   BREWDASH_TV_SSH=<ssh host> sh tools/install-tv.sh
# The host belongs in your ~/.ssh/config or local settings, never in the repo.
set -eu
ROOT=$(dirname "$(dirname "$(realpath "$0")")")
: "${BREWDASH_TV_SSH:?Set BREWDASH_TV_SSH to the TV's SSH host}"
ID=$(node -p "require('$ROOT/appinfo.json').id")
VERSION=$(node -p "require('$ROOT/appinfo.json').version")
IPK="$ROOT/dist/${ID}_${VERSION}_arm.ipk"
[ -f "$IPK" ] || { echo "Missing $IPK (build it first)" >&2; exit 1; }
SIZE=$(wc -c < "$IPK" | tr -d ' ')
echo "Copying $(basename "$IPK") ($SIZE bytes)"
scp -q -O "$IPK" "$BREWDASH_TV_SSH:/tmp/brewdash.ipk"
# The TV installs in the background and luna-send buffers its replies, so instead of reading
# them, wait until the installed program matches the one in the package.
WANT=$(ar p "$IPK" data.tar.gz | tar -xzO "usr/palm/applications/$ID/brewdash" 2>/dev/null | sha256sum | cut -d' ' -f1)
[ -n "$WANT" ] && [ "$WANT" != e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 ] || { echo "Could not read the program from $IPK" >&2; exit 1; }
ssh -tt "$BREWDASH_TV_SSH" "
luna-send -n 1 -w 5000 luna://com.webos.applicationManager/closeByAppId '{\"id\":\"$ID\"}' >/dev/null 2>&1
luna-send -n 1 -w 10000 luna://com.webos.appInstallService/dev/install '{\"id\":\"$ID\",\"ipkUrl\":\"/tmp/brewdash.ipk\",\"subscribe\":true}' >/dev/null 2>&1
for i in \$(seq 1 120); do
  for dir in /media/developer/apps/usr/palm/applications/$ID /media/cryptofs/apps/usr/palm/applications/$ID; do
    if [ \"\$(sha256sum \$dir/brewdash 2>/dev/null | cut -d' ' -f1)\" = '$WANT' ]; then echo \"Installed after \$i s.\"; exit 0; fi
  done
  sleep 1
done
exit 1
" || { echo "The TV did not finish installing within 2 minutes." >&2; exit 1; }
ssh -tt "$BREWDASH_TV_SSH" "luna-send -n 1 -w 5000 luna://com.webos.applicationManager/launch '{\"id\":\"$ID\"}'; echo"
echo "Started. The app log is brewdash.log next to its settings (for example /media/developer/temp/$ID/)."
