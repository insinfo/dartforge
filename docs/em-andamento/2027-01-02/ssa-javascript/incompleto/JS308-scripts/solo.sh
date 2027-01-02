#!/bin/bash
# JS308 alone on the machine: main, the form of the spec, and both versions of dart2js
. @ROOT@/target/tmp-js-ssa/env.sh
/usr/bin/python3 -I $W/out/modp/pw.py $W/out/modp/o2 "node chrome jsc sm140.0 v16.20.2" "b y e d" 9
