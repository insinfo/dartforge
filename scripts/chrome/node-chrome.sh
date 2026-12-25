#!/bin/bash
# Stands for NODE in run-language-suite.py: `run.cjs` of a test is run by a page of Chrome.
exec "${REAL_NODE:-node}" "$(cd "$(dirname "$0")" && pwd)/run-page.mjs" "$PWD" "$@"
