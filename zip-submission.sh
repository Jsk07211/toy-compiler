#!/usr/bin/env zsh

# Enable strict mode for better error handling
set -euo pipefail

rm -f submission.zip
zip -9 -r submission.zip src
