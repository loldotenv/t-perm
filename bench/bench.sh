#!/bin/sh
cd "$(dirname "$0")"
unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS
rounds=${1:-3}
for round in $(seq "$rounds"); do
    for event in 333 222 444 555 666 777 clock minx pyram skewb sq1 fto; do
        for library in ours cubing cstimer cubingcenter cubekit; do
            timeout 60 node one.js $library $event 300 2000 | grep '^{'
        done
        java -cp "lib/*:." Tnoodle $event 300 2000 2>/dev/null | grep '^{'
    done
    for event in 333 sq1; do
        for library in ours large; do
            node one.js $library $event 5000 6000 | grep '^{'
        done
    done
done
for round in $(seq 14); do
    for event in 333 444 fto; do
        for library in ours cubingcenter; do
            node one.js $library $event 1 1 | grep '^{'
        done
    done
done
