#!/bin/bash
cd @ROOT@/target/tmp-js-ssa/out/lit; @TOOLS@/tools/dart/3.6.2/dart-sdk/bin/dart compile js -O4 -o e4.js lit.dart > /dev/null; rm -f e4.js.map e4.js.deps; grep -c 6e6 e4.js
