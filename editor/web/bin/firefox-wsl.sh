#!/bin/bash
# Wrapper that launches Windows Firefox from WSL, converting the
# -profile path argument to a Windows-native temp directory.

FIREFOX="/mnt/c/Program Files/Mozilla Firefox/firefox.exe"

# Windows-native temp for profile (avoids UNC path issues)
WIN_PROFILE="/mnt/c/tmp/testem-firefox-$$"
mkdir -p "$WIN_PROFILE"

ARGS=()
SKIP_NEXT=false

for arg in "$@"; do
  if [ "$SKIP_NEXT" = true ]; then
    # This is the profile path argument - replace with Windows path
    ARGS+=("$(wslpath -w "$WIN_PROFILE")")
    SKIP_NEXT=false
  elif [ "$arg" = "-profile" ]; then
    ARGS+=("$arg")
    SKIP_NEXT=true
  else
    ARGS+=("$arg")
  fi
done

"$FIREFOX" "${ARGS[@]}"
EXIT_CODE=$?

# Clean up
rm -rf "$WIN_PROFILE" 2>/dev/null

exit $EXIT_CODE
