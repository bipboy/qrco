#!/bin/bash
# Wrapper that launches Windows Chrome from WSL for testem.
# Converts --user-data-dir from Linux paths to Windows native paths on C: drive
# and adds flags needed for headless operation via WSL.

CHROME="/mnt/c/Program Files/Google/Chrome/Application/chrome.exe"

# Use a Windows-native temp dir for the user data dir (avoids UNC/LockFileEx issues)
WIN_TEMP_BASE="/mnt/c/tmp/testem-chrome-$$"
mkdir -p "$WIN_TEMP_BASE"

ARGS=("--disable-gpu" "--no-sandbox" "--disable-software-rasterizer")
USED_CUSTOM_DATADIR=false

for arg in "$@"; do
  if [[ "$arg" == --user-data-dir=* ]]; then
    # Override with our Windows-native path
    ARGS+=("--user-data-dir=$(wslpath -w "$WIN_TEMP_BASE")")
    USED_CUSTOM_DATADIR=true
  elif [[ "$arg" == --crash-dumps-dir=* ]]; then
    # Skip crash dumps on WSL paths
    continue
  else
    ARGS+=("$arg")
  fi
done

# If testem didn't pass --user-data-dir, add one anyway
if [ "$USED_CUSTOM_DATADIR" = false ]; then
  ARGS+=("--user-data-dir=$(wslpath -w "$WIN_TEMP_BASE")")
fi

"$CHROME" "${ARGS[@]}"
EXIT_CODE=$?

# Clean up temp dir
rm -rf "$WIN_TEMP_BASE" 2>/dev/null

exit $EXIT_CODE
